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
