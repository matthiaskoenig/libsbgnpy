"""Save SBGN maps locally with the Rust renderer."""

from __future__ import annotations

from pathlib import Path
from typing import TYPE_CHECKING, Any

from libsbgnpy import core, rendering

if TYPE_CHECKING:
    from libsbgnpy.sbgn import Sbgn

RENDER_FORMATS = ("png", "svg")


class RenderError(ValueError):
    """The local renderer could not draw the map with the supplied options."""


def render_sbgn(
    sbgn: Sbgn | core.Document,
    image_file: str | Path,
    file_format: str | None = None,
    **options: Any,
) -> None:
    """Draw a map locally and atomically replace the destination file.

    Accepts an SBGN dataclass or a dictionary from `core.read` or `MapBuilder`.
    The filename selects PNG or SVG. An explicit format must match the suffix.
    Options such as `theme`, `width`, `scale`, `map_id` and `styles` are forwarded
    to the Rust renderer. The original map coordinates are preserved.

    Raises:
        ValueError: Unsupported format or mismatched filename suffix.
        RenderError: Invalid map geometry or rendering options.
        OSError: The destination could not be written.
    """
    target = Path(image_file)
    fmt = target.suffix[1:].lower() if file_format is None else file_format.lower()
    if fmt not in RENDER_FORMATS:
        raise ValueError(f"Unsupported image format {fmt!r}. Expected PNG or SVG.")
    if target.suffix.lower() != f".{fmt}":
        raise ValueError(f"The image file must end in '.{fmt}', but is '{target}'.")
    try:
        rendering.save(sbgn, target, **options)
    except ValueError as exc:
        raise RenderError(str(exc)) from exc
