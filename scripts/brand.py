# /// script
# requires-python = ">=3.14"
# dependencies = [
#     "cairosvg==2.9.1", "fonttools[woff]==4.69.1", "numpy==2.5.5",
#     "pillow==13.0.0", "uharfbuzz==0.57.0",
# ]
# ///
"""Render the libsbgnpy mark with the family artwork tools.

Run `uv run scripts/brand.py /path/to/brand` from the repository. The argument
is the trusted source workspace shared with sbmlsim. Its exporter rebuilds its
entire export tree, so only run it against an isolated copy.
"""

import argparse
import importlib
import shutil
import sys
import tempfile
from pathlib import Path
from typing import Any

DOCS = Path(__file__).resolve().parents[1] / "docs"


def pathway(field: Any) -> None:
    """Two inputs meet at a process and leave through a single output."""
    for y in (0, 12):
        field.r(0, y, 3, 3, "v0")
        field.r(3, y + 1, 5, 1, "v1")
    field.r(7, 2, 1, 11, "v1")
    field.r(8, 7, 4, 1, "v1")
    field.r(12, 6, 3, 3, "v0")
    field.r(6, 6, 3, 3, "v2")


def render(source: Path, work: Path) -> None:
    """Register one mark in a temporary copy of the family exporter."""
    (work / "src").mkdir()
    for name in ("family.py", "export.py"):
        shutil.copyfile(source / "src" / name, work / "src" / name)
    # The exporter expects the variable TrueType font at a fixed path.
    (work / "fonts").mkdir()
    # FontTools is supplied by the script environment, outside the project lock.
    ttlib = importlib.import_module("fontTools.ttLib")
    with ttlib.TTFont(
        DOCS / "stylesheets/fonts/jetbrains-mono-latin-wght-normal.woff2"
    ) as font:
        font.flavor = None
        font.save(work / "fonts/JetBrainsMono.ttf")
    sys.path.insert(0, str(work / "src"))
    export: Any = importlib.import_module("export")
    family = importlib.import_module("family")

    def mark(origin: float) -> list[tuple[str, str]]:
        field = family.F(origin)
        pathway(field)
        return field.parts

    name = "libsbgnpy"
    family.MARKS[name] = mark
    export.EXPORT = work / "export"
    export.PRODUCTS = {name: (name, name, None, name, name, "browser")}
    export.export()
    assets = work / "export" / name
    (assets / "LICENSE-NOTE.md").rename(assets / "LICENSE-NOTE.txt")
    (assets / "site.webmanifest").unlink()
    shutil.copytree(assets, DOCS / "images/brand", dirs_exist_ok=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "source", type=Path, help="Workspace containing src/family.py and src/export.py"
    )
    with tempfile.TemporaryDirectory() as temp:
        render(parser.parse_args().source, Path(temp))
