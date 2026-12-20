"""Create local SVG and PNG images from dictionaries or SBGN dataclasses."""

from __future__ import annotations

import os
import tempfile
from pathlib import Path
from typing import TYPE_CHECKING, Any

from libsbgnpy import core

if TYPE_CHECKING:
    from libsbgnpy.sbgn import Sbgn


def _document(document: core.Document | Sbgn) -> core.Document:
    """Load the dataclass adapter only for native Python dataclasses."""
    if isinstance(document, dict):
        return document
    from libsbgnpy.io import _data

    return _data(document)


def svg(document: core.Document | Sbgn, **options: Any) -> str:
    """Return a standalone SVG string. See the rendering guide for style options."""
    return core.render_svg(_document(document), **options)


def png(document: core.Document | Sbgn, **options: Any) -> bytes:
    """Return PNG bytes using the bundled font, without a network or browser."""
    return core.render_png(_document(document), **options)


def save(document: core.Document | Sbgn, path: str | Path, **options: Any) -> None:
    """Write an SVG or PNG. Infer the image format from the filename."""
    target = Path(path)
    match target.suffix.lower():
        case ".svg":
            content = svg(document, **options).encode("utf-8")
        case ".png":
            content = png(document, **options)
        case _:
            raise ValueError("Expected an .svg or .png output path")
    _write_atomic(target, content)


def _write_atomic(path: Path, content: bytes) -> None:
    """Write a file atomically, via a temporary file in the same directory.

    Args:
        path: file to write
        content: content of the file

    Raises:
        OSError: if the file cannot be written
    """
    fd, tmp_name = tempfile.mkstemp(dir=path.parent, prefix=f".{path.name}.")
    try:
        with os.fdopen(fd, "wb") as f_out:
            f_out.write(content)
        os.replace(tmp_name, path)
    except BaseException:
        Path(tmp_name).unlink(missing_ok=True)
        raise
