"""Mutable SBGN dictionaries shared by native Python and Pyodide.

Build a document with ordinary dicts and lists, or read one from XML.
Use "kind" for the SBGN class and plural names for collections.
"""

import json
from typing import Any

from libsbgnpy._native import render as _render
from libsbgnpy._native import request

Document = dict[str, Any]
Finding = dict[str, Any]


def _image(document: Document, fmt: str, options: dict[str, Any]) -> bytes:
    payload = {"document": document, "format": fmt, "options": options}
    return bytes(_render(json.dumps(payload, allow_nan=False)))


def render_svg(document: Document, **options: Any) -> str:
    """Draw a map locally. Select map_id, theme, padding, background, width or styles."""
    return _image(document, "svg", options).decode("utf-8")


def render_png(document: Document, **options: Any) -> bytes:
    """Rasterize a document locally. Use scale or width to adjust the resolution."""
    return _image(document, "png", options)


def _run(op: str, **kwargs: Any) -> Any:
    """Call the same JSON interface on CPython and Pyodide."""
    response = json.loads(request(json.dumps({"op": op, **kwargs}, allow_nan=False)))
    if not response["ok"]:
        raise ValueError(response["error"])
    return response["result"]


def new_document(id: str, language: str) -> Document:
    """Start a map at the latest specification for PD, ER or AF."""
    return _run("new_document", id=id, language=language)


def map_language(sbgn_map: Document) -> str | None:
    """Resolve the language from a map's version or legacy language."""
    return _run(
        "language_of",
        version=sbgn_map.get("version"),
        language=sbgn_map.get("language"),
    )


def render_from_extension(extensions: list[str]) -> Document | None:
    """Find Render information in a collection of extension fragments."""
    return _run("render_from_extension", extensions=extensions)


def read(xml: str) -> Document:
    """Read an SBGN-ML string, retaining unknown vocabulary for validation."""
    return _run("read", xml=xml)


def write(document: Document) -> str:
    """Serialize a document as SBGN-ML 0.3."""
    return _run("write", document=document)


def validate(xml: str) -> list[Finding]:
    """Return structure, language, geometry and reference diagnostics in source coordinates."""
    return _run("validate", xml=xml)


def validate_schema(xml: str) -> list[Finding]:
    """Check only the SBGN-ML schema."""
    return _run("validate_schema", xml=xml)


def validate_schematron(xml: str) -> list[Finding]:
    """Apply the upstream basic rules independently to each map."""
    return _run("validate_schematron", xml=xml)


def specifications() -> Document:
    """Return specification metadata and the vocabulary of each language."""
    return _run("specifications")


def read_render(xml: str) -> Document:
    """Read a Render information extension."""
    return _run("read_render", xml=xml)


def write_render(document: Document) -> str:
    """Serialize Render information as XML."""
    return _run("write_render", document=document)


def validate_render(xml: str) -> list[Finding]:
    """Check a standalone Render information extension."""
    return _run("validate_render", xml=xml)


def upconvert(xml: str) -> str:
    """Upgrade legacy SBGN namespace declarations to SBGN-ML 0.3."""
    return _run("upconvert", xml=xml)


def check(xml: str) -> list[Finding]:
    """Check map languages and class membership."""
    return _run("check", xml=xml)


class MapBuilder:
    """Collect a single map and construct it in Rust with one call to build().

    Coordinates are centers. Add both endpoints before connecting them.
    Each build returns a fresh document. Errors are raised at build time.
    """

    def __init__(self, id: str, language: str = "PD") -> None:
        """Start a PD, ER or AF map at its latest specification."""
        self.id = id
        self.language = language
        self._steps: list[dict[str, Any]] = []

    def glyph(
        self,
        id: str,
        kind: str,
        label: str | None = None,
        *,
        x: float,
        y: float,
        width: float | None = None,
        height: float | None = None,
    ) -> "MapBuilder":
        """Add a glyph, optionally overriding the default dimensions."""
        self._steps.append(
            {
                "type": "glyph",
                "id": id,
                "kind": kind,
                "label": label,
                "x": x,
                "y": y,
                "size": {"width": width, "height": height},
            }
        )
        return self

    def process(self, id: str, *, x: float, y: float) -> "MapBuilder":
        """Add a horizontal process with two ports."""
        return self.glyph(id, "process", x=x, y=y)

    def connect(
        self, source: str, target: str, kind: str, *, id: str | None = None
    ) -> "MapBuilder":
        """Connect two glyphs using an optional explicit arc ID."""
        self._steps.append(
            {
                "type": "connect",
                "id": id,
                "kind": kind,
                "source": source,
                "target": target,
            }
        )
        return self

    def build(self) -> Document:
        """Resolve IDs, compute geometry and return a mutable document."""
        return _run("build", id=self.id, language=self.language, steps=self._steps)
