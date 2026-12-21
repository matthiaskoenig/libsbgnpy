"""Mutable SBGN dictionaries shared by native Python and Pyodide.

Build a document with ordinary dicts and lists, or read one from XML.
Use "kind" for the SBGN class and plural names for collections.
"""

from __future__ import annotations

import json
from dataclasses import dataclass, field
from enum import Enum
from typing import Any

from libsbgnpy._lookup import IdList, find_by_id
from libsbgnpy._native import render as _render
from libsbgnpy._native import request
from libsbgnpy.sbgn import ArcClass, GlyphClass, MapLanguage

Document = dict[str, Any]
Finding = dict[str, Any]


def _encode(value: Any) -> Any:
    """Use the XML value of schema enums in requests and render options."""
    if isinstance(value, Enum):
        return value.value
    raise TypeError(f"Object of type {type(value).__name__} is not JSON serializable")


def _children(obj: Document) -> Document:
    """Keep ordered document collections directly addressable by ID."""
    for name in ("maps", "glyphs", "arcs", "ports"):
        if name in obj:
            obj[name] = IdList(obj[name])
    return obj


def get_by_id(root: Document, identifier: str) -> Document | None:
    """Find a map, glyph, arc or port anywhere under root, or return None.

    The result is the original dictionary. Changes affect the document directly.
    """
    return find_by_id(root, identifier)


def _image(document: Document, fmt: str, options: dict[str, Any]) -> bytes:
    payload = {"document": document, "format": fmt, "options": options}
    return bytes(_render(json.dumps(payload, allow_nan=False, default=_encode)))


def render_svg(document: Document, **options: Any) -> str:
    """Draw a map locally. Select map_id, theme, padding, background, width or styles."""
    return _image(document, "svg", options).decode("utf-8")


def render_png(document: Document, **options: Any) -> bytes:
    """Rasterize a document locally. Use scale or width to adjust the resolution."""
    return _image(document, "png", options)


def _run(op: str, **kwargs: Any) -> Any:
    """Call the same JSON interface on CPython and Pyodide."""
    payload = json.dumps({"op": op, **kwargs}, allow_nan=False, default=_encode)
    hook = _children if op in {"build", "new_document", "read"} else None
    response = json.loads(request(payload), object_hook=hook)
    if not response["ok"]:
        raise ValueError(response["error"])
    return response["result"]


def new_document(id: str, language: str | MapLanguage) -> Document:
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


_catalogue = specifications()
_languages = {MapLanguage(key): value for key, value in _catalogue["languages"].items()}
GLYPH_CLASSES = {
    lang: frozenset(map(GlyphClass, info["glyphs"]))
    for lang, info in _languages.items()
}
"""Glyph classes by map language, including auxiliary units."""
ARC_CLASSES = {
    lang: frozenset(map(ArcClass, info["arcs"])) for lang, info in _languages.items()
}
"""Arc classes by map language."""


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


class _BuilderOperations:
    """Allow chaining from the builder or from the last object created."""

    @property
    def _builder(self) -> MapBuilder:
        raise NotImplementedError

    def glyph(
        self,
        id: str,
        kind: str | GlyphClass,
        label: str | None = None,
        *,
        x: float,
        y: float,
        width: float | None = None,
        height: float | None = None,
    ) -> BuilderGlyph:
        """Add a glyph and return its editable definition."""
        glyph = BuilderGlyph(self._builder, id, kind, label, x, y, width, height)
        self._builder._steps.append(glyph)
        return glyph

    def process(self, id: str, *, x: float, y: float) -> BuilderGlyph:
        """Add a horizontal process with two ports and return its definition."""
        return self.glyph(id, GlyphClass.PROCESS, x=x, y=y)

    def connect(
        self,
        source: str | BuilderGlyph,
        target: str | BuilderGlyph,
        kind: str | ArcClass,
        *,
        id: str | None = None,
    ) -> BuilderArc:
        """Connect two glyphs by object or ID and return the editable arc."""
        arc = BuilderArc(self._builder, id, kind, source, target)
        self._builder._steps.append(arc)
        return arc

    def build(self) -> Document:
        """Resolve IDs and return a fresh document with computed geometry."""
        builder = self._builder
        return _run(
            "build",
            id=builder.id,
            language=builder.language,
            steps=[step._step() for step in builder._steps],
        )


class MapBuilder(_BuilderOperations):
    """Build a map using center coordinates. Add endpoints before connecting them.

    Edit the returned glyphs and arcs before calling build(). Each build returns
    an independent document. Use GLYPH_CLASSES and ARC_CLASSES to select classes
    for a MapLanguage. Run check(write(doc)) to report language mismatches.
    """

    def __init__(self, id: str, language: str | MapLanguage = "PD") -> None:
        """Start a PD, ER or AF map at its latest specification."""
        self.id = id
        self.language = (
            language.value if isinstance(language, MapLanguage) else language
        )
        self._steps: IdList[BuilderGlyph | BuilderArc] = IdList()

    @property
    def _builder(self) -> MapBuilder:
        return self

    def __getitem__(self, key: int | str) -> BuilderGlyph | BuilderArc:
        """Find a definition by ID or creation order."""
        return self._steps[key]


@dataclass(slots=True)
class BuilderGlyph(_BuilderOperations):
    """Mutable glyph definition. Coordinates describe the center of the glyph."""

    _owner: MapBuilder = field(repr=False)
    id: str
    kind: str | GlyphClass
    label: str | None
    x: float
    y: float
    width: float | None
    height: float | None

    @property
    def _builder(self) -> MapBuilder:
        return self._owner

    def _step(self) -> dict[str, Any]:
        return {
            "type": "glyph",
            "id": self.id,
            "kind": self.kind,
            "label": self.label,
            "x": self.x,
            "y": self.y,
            "size": {"width": self.width, "height": self.height},
        }


@dataclass(slots=True)
class BuilderArc(_BuilderOperations):
    """Mutable connection. Omit the ID to let Rust assign one at build time."""

    _owner: MapBuilder = field(repr=False)
    id: str | None
    kind: str | ArcClass
    source: str | BuilderGlyph
    target: str | BuilderGlyph

    @property
    def _builder(self) -> MapBuilder:
        return self._owner

    def _endpoint(self, endpoint: str | BuilderGlyph) -> str:
        if isinstance(endpoint, str):
            return endpoint
        if not isinstance(endpoint, BuilderGlyph):
            raise TypeError("Expected a glyph or its ID")
        if endpoint._owner is not self._owner:
            raise ValueError(f"Glyph '{endpoint.id}' belongs to another builder")
        return endpoint.id

    def _step(self) -> dict[str, Any]:
        return {
            "type": "connect",
            "id": self.id,
            "kind": self.kind,
            "source": self._endpoint(self.source),
            "target": self._endpoint(self.target),
        }
