"""Local SVG and PNG exports through the Python wheel."""

from pathlib import Path
from struct import unpack

import pytest
from lxml import etree

from libsbgnpy import core, read_sbgn_from_string, render_png, render_svg, rendering

DATA = Path(__file__).parent / "data"


@pytest.mark.parametrize("language,count", [("AF", 10), ("ER", 19), ("PD", 30)])
def test_reference_maps(language: str, count: int) -> None:
    """Check all maps, including nested groups, annotations and arc glyphs."""
    paths = sorted((DATA / language).glob("*.sbgn"))
    assert len(paths) == count
    for path in paths:
        xml = path.read_text(encoding="utf-8")
        doc = core.read(xml)
        sources = etree.fromstring(xml.encode()).findall("{*}map")
        for model, source in zip(doc["maps"], sources, strict=True):
            svg = core.render_svg(doc, map_id=model["id"])
            root = etree.fromstring(svg.encode())
            assert root.tag == "{http://www.w3.org/2000/svg}svg"
            elements = set(root.xpath("//@data-sbgn-id"))
            for node in source.iter("{*}glyph", "{*}arc"):
                if node.get("class") not in {"implicit xor", "influence target"}:
                    assert node.get("id") in elements, path.name
            png = core.render_png(doc, width=320, map_id=model["id"])
            assert png[:8] == b"\x89PNG\r\n\x1a\n"
            assert unpack(">I", png[16:20])[0] == 320


def test_local_exports(tmp_path: Path) -> None:
    """Dict and dataclass inputs can be drawn offline with the same API."""
    m = core.MapBuilder("reaction")
    m.glyph("a", "simple chemical", "ATP", x=0, y=0)
    doc = m.build()
    sbgn = read_sbgn_from_string(core.write(doc))
    assert render_svg(doc) == rendering.svg(sbgn)
    assert render_png(sbgn) == rendering.png(doc)
    for fmt in ["png", "svg"]:
        path = tmp_path / f"map.{fmt}"
        rendering.save(sbgn, path, theme="dark")
        assert path.stat().st_size > 100
    with pytest.raises(ValueError, match="output path"):
        rendering.save(doc, tmp_path / "unsafe.html")
    with pytest.raises(ValueError, match="background"):
        render_svg(doc, background='red" onclick="alert(1)')
    with pytest.raises(ValueError, match="unknown field"):
        render_png(doc, filll="orange")
    assert "#123456" in render_svg(doc, styles={"a": {"fill": "#123456"}})
    assert "#123456" not in render_svg(doc)


def test_extension_and_clone() -> None:
    """Render color gradients and clipped clone bands without external assets."""
    colored = core.read((DATA / "PD/neuronal_muscle_signalling_color.sbgn").read_text())
    svg = render_svg(colored)
    assert "<linearGradient" in svg and "url(#sbgn-gradient-" in svg
    labeled = core.read((DATA / "PD/labeledCloneMarker.sbgn").read_text())
    svg = render_svg(labeled)
    assert "<clipPath" in svg and ">marker<" in svg
