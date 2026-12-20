"""Exercise the public file API with real local renders."""

import socket
from pathlib import Path
from struct import unpack

import pytest
from lxml import etree

from libsbgnpy import (
    RenderError,
    Sbgn,
    core,
    read_sbgn_from_file,
    render_sbgn,
    rendering,
)

ADH = Path(__file__).parent.parent / "examples/sbgn/adh.sbgn"


@pytest.fixture
def sbgn() -> Sbgn:
    """Load a legacy dataclass document."""
    return read_sbgn_from_file(ADH)


@pytest.fixture(autouse=True)
def offline(monkeypatch: pytest.MonkeyPatch) -> None:
    """No map should leave the machine, even as a fallback."""

    def fail(*args: object, **kwargs: object) -> None:
        pytest.fail("Rendering attempted network access")

    monkeypatch.setattr(socket, "getaddrinfo", fail)
    monkeypatch.setattr(socket.socket, "connect", fail)


@pytest.mark.parametrize("suffix", ["png", "PNG", "svg", "SVG"])
def test_render_sbgn(tmp_path: Path, sbgn: Sbgn, suffix: str) -> None:
    """The extension selects real PNG or SVG output without requiring HTTP."""
    path = tmp_path / f"map.{suffix}"
    render_sbgn(sbgn, path, width=600)
    if suffix.lower() == "png":
        image = path.read_bytes()
        assert image.startswith(b"\x89PNG\r\n\x1a\n")
        assert unpack(">I", image[16:20])[0] == 600
        assert image == rendering.png(sbgn, width=600)
    else:
        root = etree.parse(str(path)).getroot()
        assert root.tag == "{http://www.w3.org/2000/svg}svg"
        assert root.get("width") == "600"
        assert path.read_text() == rendering.svg(sbgn, width=600)


def test_dictionary_and_explicit_format(tmp_path: Path) -> None:
    """Accept string paths and positional file_format as well as native options."""
    path = tmp_path / "out.SVG"
    doc = core.read(ADH.read_text())
    render_sbgn(doc, str(path), "svg", theme="dark")
    assert path.read_text() == core.render_svg(doc, theme="dark")
    render_sbgn(doc, path, file_format="SVG", background="transparent")
    assert path.read_text() == core.render_svg(doc, background="transparent")


@pytest.mark.parametrize(
    "filename,fmt,match",
    [
        ("map.jpg", None, "Unsupported image format"),
        ("map", None, "Unsupported image format"),
        ("map.png", "pdf", "Unsupported image format"),
        ("map.svg", "png", "must end in"),
    ],
)
def test_invalid_format(
    tmp_path: Path, sbgn: Sbgn, filename: str, fmt: str | None, match: str
) -> None:
    """Invalid formats and mismatched suffixes cannot overwrite a file."""
    path = tmp_path / filename
    path.write_bytes(b"original")
    with pytest.raises(ValueError, match=match):
        render_sbgn(sbgn, path, fmt)
    assert path.read_bytes() == b"original"


def test_failed_render_preserves_destination(tmp_path: Path, sbgn: Sbgn) -> None:
    """Keep local rendering errors catchable via the existing public exception."""
    path = tmp_path / "map.png"
    path.write_bytes(b"original")
    with pytest.raises(RenderError, match="Unknown map"):
        render_sbgn(sbgn, path, map_id="missing")
    assert path.read_bytes() == b"original"
    assert list(tmp_path.iterdir()) == [path]


def test_atomic_write(
    tmp_path: Path, sbgn: Sbgn, monkeypatch: pytest.MonkeyPatch
) -> None:
    """A failed replacement leaves no temporary image or partial write."""
    path = tmp_path / "map.svg"
    path.write_bytes(b"original")

    def fail(source: str, dest: Path) -> None:
        assert dest == path
        assert Path(source).read_bytes().startswith(b"<svg")
        raise PermissionError("locked")

    monkeypatch.setattr("os.replace", fail)
    with pytest.raises(PermissionError, match="locked"):
        render_sbgn(sbgn, path)
    assert path.read_bytes() == b"original"
    assert list(tmp_path.iterdir()) == [path]
