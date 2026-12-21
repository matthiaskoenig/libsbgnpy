"""Cross-check the native engine against the packaged XSD and Schematron."""

import copy
from pathlib import Path

import pytest
from lxml import etree, isoschematron

from libsbgnpy import core
from libsbgnpy.io import SBGN_NAMESPACE, parse_xml
from libsbgnpy.schematron import RULES
from libsbgnpy.specification import language_of
from libsbgnpy.validator import XSD_SCHEMA

DATA = Path(__file__).parent / "data"
SVRL = "{http://purl.oclc.org/dsdl/svrl}"


def test_native_profiles_against_xml_processors() -> None:
    """Compare every assertion in source order, including repeated findings."""
    schema = etree.XMLSchema(etree.parse(XSD_SCHEMA))
    validators = {
        lang: isoschematron.Schematron(
            etree.parse(path), phase="basic", store_report=True, validate_schema=False
        )
        for lang, path in RULES.items()
    }
    total = 0
    for path in sorted(DATA.rglob("*.sbgn")):
        xml = path.read_text(encoding="utf-8-sig")
        root = parse_xml(core.upconvert(xml))
        assert schema.validate(root) == (not core.validate_schema(xml)), path
        expected = []
        maps = root.findall(f"{{{SBGN_NAMESPACE}}}map")
        for index, sbgn_map in enumerate(maps):
            language = language_of(sbgn_map.get("version"), sbgn_map.get("language"))
            assert language is not None
            validator = validators[language]
            isolated = copy.deepcopy(root)
            for i, child in enumerate(isolated.findall(f"{{{SBGN_NAMESPACE}}}map")):
                if i != index:
                    isolated.remove(child)
            validator.validate(isolated)
            report = validator.validation_report
            assert report is not None
            for result in report.iter(
                SVRL + "failed-assert", SVRL + "successful-report"
            ):
                diagnostic = result.findtext(
                    SVRL + "diagnostic-reference[@diagnostic='id']"
                )
                expected.append(
                    (
                        result.get("id"),
                        result.get("role") or "error",
                        " ".join((result.findtext(SVRL + "text") or "").split()),
                        (diagnostic or "").strip() or None,
                    )
                )
        actual = core.validate_schematron(xml)
        assert [
            (i["code"], i["severity"], i["message"], i["element_id"]) for i in actual
        ] == expected, path
        total += len(expected)
    assert total == 149


@pytest.mark.parametrize("language", ["PD", "ER", "AF"])
def test_new_document(language: str) -> None:
    """The latest version declares the language without a deprecated attribute."""
    doc = core.new_document("m", language)
    sbgn_map = doc["maps"][0]
    name = core.map_language(sbgn_map)
    assert name
    assert sbgn_map["version"] == core.specifications()["languages"][name]["latest"]
    xml = core.write(doc)
    assert core.read(xml) == doc
    assert core.validate(xml) == []


def test_edit_nested_objects() -> None:
    """Nested glyphs, curve control points and custom attributes survive edits."""
    doc = core.new_document("example", "PD")
    model = doc["maps"][0]
    box = {"x": 0, "y": 0, "width": 20, "height": 20}
    model["glyphs"] = [
        {
            "id": "g",
            "kind": "simple chemical",
            "bbox": box,
            "clone_marker": {"label": {"text": "A"}},
        },
        {
            "id": "p",
            "kind": "process",
            "bbox": box,
            "ports": [{"id": "in", "x": 5, "y": 6}],
        },
    ]
    model["arcs"] = [
        {
            "id": "consume",
            "kind": "consumption",
            "source": "g",
            "target": "in",
            "start": {"x": 0, "y": 1},
            "waypoints": [{"x": 3, "y": 4, "control_points": [{"x": 2, "y": 1}]}],
            "end": {"x": 5, "y": 6},
        }
    ]
    xml = core.write(doc)
    assert core.validate(xml) == []
    changed = core.read(xml)
    arc = changed["maps"][0]["arcs"][0]
    arc["waypoints"][0]["control_points"][0]["x"] = 1.5
    assert core.read(core.write(changed)) == changed
    arc["target"] = "absent"
    (issue,) = core.validate(core.write(changed))
    assert issue["code"] == "reference.unresolved"
    assert issue["element_id"] == "consume"


def test_invalid_input() -> None:
    """Reject misspelled field names, invalid XML and non-finite numbers."""
    with pytest.raises(ValueError, match="unknown field"):
        core.write({"map": []})
    with pytest.raises(ValueError):
        core.read("<sbgn>")
    with pytest.raises(ValueError):
        core.write({"maps": [{"id": "m", "bbox": {"x": float("inf")}}]})


def test_builder() -> None:
    """One native batch creates an editable document with stable IDs."""
    m = core.MapBuilder("reaction")
    m.glyph("a", "simple chemical", "A", x=0, y=0)
    m.process("p", x=140, y=0)
    m.glyph("b", "simple chemical", "B", x=280, y=0)
    m.connect("a", "p", "consumption").connect("p", "b", "production", id="out")
    doc = m.build()
    assert doc["maps"][0]["arcs"][0]["target"] == "p.in"
    assert doc["maps"][0]["arcs"][1]["id"] == "out"
    xml = core.write(doc)
    assert core.validate(xml) == core.validate_schematron(xml) == []
    doc["maps"].clear()
    assert m.build()["maps"]
    with pytest.raises(ValueError, match="Duplicate ID"):
        m.process("p", x=0, y=0).build()


def test_builder_language_findings() -> None:
    """Keep the map editable and report every mismatch through normal checks."""
    from libsbgnpy import ArcClass, GlyphClass, MapBuilder

    builder = MapBuilder("reaction")
    activity = builder.glyph("a", GlyphClass.BIOLOGICAL_ACTIVITY, x=0, y=0)
    process = builder.process("p", x=120, y=0)
    arc = builder.connect(activity, process, "positive influence")
    xml = core.write(builder.build())
    findings = core.check(xml)
    assert findings == core.validate(xml)
    assert [(f["severity"], f["code"], f["element_id"]) for f in findings] == [
        ("error", "class.language", "a"),
        ("error", "class.language", "arc1"),
    ]
    kinds = ["biological activity", "positive influence"]
    for finding, kind in zip(findings, kinds, strict=True):
        assert kind in finding["message"]
        assert "process description" in finding["message"]
        assert "activity flow" in finding["message"]

    activity.kind = "simple chemical"
    arc.kind = ArcClass.CONSUMPTION
    assert core.validate(core.write(builder.build())) == []


def test_builder_class_sets() -> None:
    """The public class sets agree with validation for every map language."""
    from libsbgnpy import ARC_CLASSES, GLYPH_CLASSES, ArcClass, GlyphClass, MapLanguage
    from libsbgnpy.specification import DEPRECATED_GLYPH_CLASSES

    for language in MapLanguage:
        builder = core.MapBuilder("m", language)
        for glyph in GlyphClass:
            builder.glyph(glyph.name, glyph, x=240, y=0)
        for arc in ArcClass:
            builder.connect("AND", "OR", arc, id=f"arc_{arc.name}")

        findings = core.check(core.write(builder.build()))
        errors = {f["element_id"] for f in findings if f["severity"] == "error"}
        deprecated = DEPRECATED_GLYPH_CLASSES[language]
        invalid_glyphs = set(GlyphClass) - GLYPH_CLASSES[language] - deprecated
        invalid_arcs = set(ArcClass) - ARC_CLASSES[language]
        assert errors == {g.name for g in invalid_glyphs} | {
            f"arc_{a.name}" for a in invalid_arcs
        }
        assert {f["element_id"] for f in findings if f["severity"] == "warning"} == {
            g.name for g in deprecated
        }


def test_object_endpoints_and_edits() -> None:
    """Builder edits follow object identity and builds are independent."""
    from libsbgnpy import ArcClass, GlyphClass, MapBuilder, MapLanguage

    builder = MapBuilder("conversion", MapLanguage.PROCESS_DESCRIPTION)
    a = builder.glyph("a", GlyphClass.SIMPLE_CHEMICAL, "A", x=0, y=0)
    p = builder.process("p", x=120, y=0)
    b = builder.glyph("b", GlyphClass.SIMPLE_CHEMICAL, "B", x=240, y=0)
    arc = builder.connect(a, p, ArcClass.CONSUMPTION, id="input")
    builder.connect("p", b, "production")
    assert builder[0] is builder["a"] is a
    assert builder["input"] is arc and arc.source is a and arc.target is p
    before = builder.build()
    a.label = "Glucose"
    a.id = "glucose"
    arc.id = "consume"
    after = builder.build()
    assert before["maps"]["conversion"]["glyphs"]["a"]["label"]["text"] == "A"
    model = after["maps"]["conversion"]
    assert model["arcs"]["consume"]["source"] == "glucose"
    assert model["glyphs"]["p"]["ports"]["p.in"]["id"] == "p.in"
    assert model["glyphs"][-1] is model["glyphs"]["b"]
    assert model["glyphs"][:1] == [model["glyphs"]["glucose"]]
    model["glyphs"]["glucose"]["kind"] = GlyphClass.MACROMOLECULE
    assert not core.validate(core.write(after))
    assert "Glucose" in core.render_svg(after)
    other = MapBuilder("other").process("p", x=0, y=0)
    with pytest.raises(ValueError, match="another builder"):
        builder.connect(a, other, ArcClass.CONSUMPTION).build()


def test_lookup_after_read_and_mutation() -> None:
    """Find nested IDs and edit the same objects the writer uses."""
    from libsbgnpy import read_sbgn_from_string, write_sbgn_to_string

    doc = core.new_document("m", "ER")
    box = {"x": 0, "y": 0, "width": 20, "height": 20}
    child = {"id": "inner", "kind": "entity", "bbox": box}
    doc["maps"]["m"]["arc_groups"].append(
        {
            "kind": "interaction",
            "glyphs": [
                {"id": "parent", "kind": "entity", "bbox": box, "glyphs": [child]}
            ],
        }
    )
    xml = core.write(doc)
    doc = core.read(xml)
    glyphs = doc["maps"][0]["arc_groups"][0]["glyphs"]["parent"]["glyphs"]
    assert core.get_by_id(doc, "inner") is glyphs["inner"]
    glyphs[0]["id"] = "new"
    assert core.get_by_id(doc, "inner") is None
    with pytest.raises(KeyError, match="inner"):
        glyphs["inner"]
    assert glyphs.pop() is not None
    assert core.get_by_id(doc, "new") is None

    sbgn = read_sbgn_from_string(xml)
    nested = sbgn.get_by_id("parent").glyph
    assert nested["inner"] is nested[0]
    nested["inner"].id = "changed"
    assert sbgn.get_by_id("changed") is nested[0]
    assert 'id="changed"' in write_sbgn_to_string(sbgn)


def test_dataclass_id_collections() -> None:
    """Constructor lists, replacements and XML input support the same lookups."""
    from libsbgnpy import Map, Sbgn, read_sbgn_from_string, write_sbgn_to_string

    first = Map(id="first")
    doc = Sbgn(map=[first])
    assert doc.map["first"] is first
    doc.map = [Map(id="second")]
    assert doc.map["second"] is doc.map[0]
    with pytest.raises(KeyError):
        doc.map["first"]
    xml = write_sbgn_to_string(doc)
    assert read_sbgn_from_string(xml).map["second"].id == "second"
