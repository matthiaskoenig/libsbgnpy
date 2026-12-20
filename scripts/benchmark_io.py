"""Measure the shared public operations before and after the Rust migration."""

from pathlib import Path
from timeit import repeat

from libsbgnpy import (
    Bbox,
    Glyph,
    GlyphClass,
    Map,
    MapLanguage,
    Sbgn,
    read_sbgn_from_string,
    write_sbgn_to_string,
)

XML = (Path(__file__).parents[1] / "examples/sbgn/adh.sbgn").read_text(encoding="utf-8")


def edit() -> str:
    """Read an existing map, change its first label and export it."""
    document = read_sbgn_from_string(XML)
    label = document.map[0].glyph[0].label
    assert label is not None
    label.text = "edit"
    return write_sbgn_to_string(document)


def create() -> str:
    """Build and export a map of one hundred glyphs."""
    glyphs = [
        Glyph(
            id=f"g{i}",
            class_value=GlyphClass.MACROMOLECULE,
            bbox=Bbox(x=i, y=i, w=10, h=10),
        )
        for i in range(100)
    ]
    document = Sbgn(
        map=[Map(id="m", language=MapLanguage.PROCESS_DESCRIPTION, glyph=glyphs)]
    )
    return write_sbgn_to_string(document)


if __name__ == "__main__":
    for operation in (edit, create):
        milliseconds = min(repeat(operation, number=30, repeat=3)) * 1000 / 30
        print(f"{operation.__name__} {milliseconds:.3f} ms")
