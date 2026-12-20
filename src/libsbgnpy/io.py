"""Compatibility adapters for the original generated dataclasses.

Use libsbgnpy.core for the dictionary API shared with Pyodide. XML parsing,
serialization and validation of SBGN and Render documents run in Rust.
"""

import logging
from dataclasses import is_dataclass
from enum import Enum
from functools import cache
from pathlib import Path
from typing import Any, TypeVar, get_args, get_origin, get_type_hints

from lxml import etree
from xsdata.exceptions import ParserError
from xsdata.formats.dataclass.models.generics import AnyElement

from libsbgnpy import core
from libsbgnpy._native import decode
from libsbgnpy.render import RenderInformation
from libsbgnpy.sbgn import Sbgn, Sbgnbase

logger = logging.getLogger(__name__)

#: namespace of the SBGN-ML version the bindings were generated from
SBGN_NAMESPACE = "http://sbgn.org/libsbgn/0.3"

#: namespace of the render extension, see `libsbgnpy.render`
RENDER_NAMESPACE = "http://www.sbml.org/sbml/level3/version1/render/version1"

#: earlier SBGN-ML namespaces, read by upconverting them to `SBGN_NAMESPACE`
SBGN_NAMESPACES_OLD = (
    "http://sbgn.org/libsbgn/0.1",
    "http://sbgn.org/libsbgn/0.2",
)

#: namespace of the earlier EML render extension, read by upconverting it to
#: `RENDER_NAMESPACE`
RENDER_NAMESPACES_OLD = ("http://projects.eml.org/bcb/sbml/render/level2",)


def _xml_parser(encoding: str | None = None) -> etree.XMLParser:
    """Create the lxml parser for untrusted documents.

    Entities are not resolved, nothing is loaded from the network and the
    limits of libxml2 against huge documents stay in place, so neither external
    entities (XXE) nor entity expansion are an issue. Comments and processing
    instructions are dropped, they have no representation in the bindings.

    Args:
        encoding: encoding which overrides the one declared by the document,
            used for documents which are already decoded into a string

    Returns:
        The parser.
    """
    return etree.XMLParser(
        encoding=encoding,
        resolve_entities=False,
        no_network=True,
        huge_tree=False,
        remove_comments=True,
        remove_pis=True,
    )


def parse_xml(source: str | bytes) -> etree._Element:
    """Parse an untrusted XML document.

    Entities are not resolved, nothing is loaded from the network, comments,
    processing instructions and unresolved entity references are dropped. A
    string is already decoded, so an encoding declared in it is ignored; bytes
    are decoded with the declared encoding, UTF-8 by default.

    Args:
        source: XML document

    Returns:
        The root element.

    Raises:
        lxml.etree.XMLSyntaxError: if the document is no well-formed XML
    """
    if isinstance(source, str):
        root = etree.fromstring(source.encode("utf-8"), _xml_parser("utf-8"))
    else:
        root = etree.fromstring(source, _xml_parser())
    etree.strip_elements(root, etree.Entity, with_tail=False)
    return root


def upconvert(xml_str: str) -> str:
    """Upgrade SBGN namespace declarations to SBGN-ML 0.3."""
    return core.upconvert(xml_str)


def upconvert_tree(root: etree._Element) -> etree._Element:
    """Upgrade the namespaces in an lxml tree."""
    return parse_xml(upconvert(etree.tostring(root, encoding="unicode")))


_NAMES = {
    "map": "maps",
    "glyph": "glyphs",
    "arc": "arcs",
    "port": "ports",
    "arcgroup": "arc_groups",
    "class_value": "kind",
    "w": "width",
    "h": "height",
    "clone": "clone_marker",
    "next": "waypoints",
    "extension": "extensions",
    "list_of_color_definitions": "colors",
    "list_of_gradient_definitions": "gradients",
    "list_of_styles": "styles",
    "g": "graphics",
    "id_list": "ids",
    "type_list": "types",
    "role_list": "roles",
    "stop": "stops",
    "stop_color": "color",
    "vtext_anchor": "vertical_text_anchor",
}
_T = TypeVar("_T")


@cache
def _fields(cls: type) -> list[tuple[str, str, type, bool]]:
    """Cache the mapping of dataclass names and types to the public model."""
    result = []
    for name, hint in get_type_hints(cls).items():
        many = get_origin(hint) is list
        inner = get_args(hint)[0] if get_args(hint) else hint
        key = "control_points" if many and name == "point" else _NAMES.get(name, name)
        result.append((name, key, inner, many))
    return result


def _bind(cls: type[_T], data: Any) -> _T:
    """Build the compatibility object tree, retaining unknown enum values."""
    if issubclass(cls, Enum):
        try:
            return cls(data)
        except ValueError:
            logger.warning("Unknown %s value %r", cls.__name__, data)
            return data
    if not is_dataclass(cls):
        return data
    values: dict[str, Any] = {}
    for name, key, inner, many in _fields(cls):
        if cls in (Sbgnbase.Notes, Sbgnbase.Extension):
            values[name] = [element_from_string(xml) for xml in data]
            continue
        value = data if isinstance(data, list) else data.get(key)
        if value is not None:
            values[name] = (
                [_bind(inner, item) for item in value] if many else _bind(inner, value)
            )
    return cls(**values)


def _data(value: Any) -> Any:
    """Adapt legacy field names and XML wildcards without copying the tree first."""
    if isinstance(value, Enum):
        return value.value
    if isinstance(value, Sbgnbase.Notes):
        return [element_to_string(entry) for entry in value.w3_org_1999_xhtml_element]
    if isinstance(value, Sbgnbase.Extension):
        return [element_to_string(entry) for entry in value.any_element]
    if isinstance(value, list):
        return [_data(item) for item in value]
    if not is_dataclass(value):
        return value
    result = {}
    for name, key, _, _ in _fields(type(value)):
        field = getattr(value, name)
        if name in ("color_definition", "linear_gradient", "style"):
            return _data(field)
        if field is not None:
            result[key] = _data(field)
    return result


def _xml(source: str | bytes) -> str:
    """Keep the original API's treatment of unresolved entities in DTDs."""
    xml = decode(source) if isinstance(source, bytes) else source
    if "<!DOCTYPE" in xml:
        return etree.tostring(parse_xml(xml), encoding="unicode")
    return xml


def _read_sbgn(source: str | bytes) -> Sbgn:
    """Read an SBGN document into the original bindings."""
    try:
        return _bind(Sbgn, core.read(_xml(source)))
    except (ValueError, TypeError, etree.XMLSyntaxError) as err:
        raise ParserError(f"The document is no valid SBGN-ML: {err}") from err


def read_sbgn_from_file(f: Path) -> Sbgn:
    """Read an SBGN document from a file.

    The document is not validated against the schema, see
    [`validate_xsd`][libsbgnpy.validator.validate_xsd]. SBGN-ML 0.1 and 0.2
    documents are upconverted while reading.

    Args:
        f: path of the SBGN file

    Returns:
        The SBGN document.

    The file is decoded with the encoding its XML declaration names, UTF-8 by
    default.

    Raises:
        OSError: if the file cannot be read
        xsdata.exceptions.ParserError: if the content is no SBGN-ML
    """
    try:
        return _read_sbgn(Path(f).read_bytes())
    except ParserError:
        logger.error("SBGN file could not be parsed: '%s'", f)
        raise


def read_sbgn_from_string(xml_str: str) -> Sbgn:
    """Read an SBGN document from a string.

    The string is already decoded, an encoding named by its XML declaration is
    ignored. SBGN-ML 0.1 and 0.2 documents are upconverted while reading.

    Args:
        xml_str: SBGN-ML document

    Returns:
        The SBGN document.

    Raises:
        xsdata.exceptions.ParserError: if the content is no SBGN-ML
    """
    return _read_sbgn(xml_str)


def write_sbgn_to_file(sbgn: Sbgn, f: Path) -> None:
    """Write an SBGN document to a file.

    Args:
        sbgn: SBGN document
        f: path of the file to write

    Raises:
        OSError: if the file cannot be written
    """
    with open(f, "w", encoding="utf-8") as f_out:
        f_out.write(write_sbgn_to_string(sbgn))


def write_sbgn_to_string(sbgn: Sbgn) -> str:
    """Serialize a dataclass document to SBGN-ML 0.3."""
    return core.write(_data(sbgn))


def read_render_from_string(xml_str: str) -> RenderInformation:
    """Read Render information with the Rust XML reader."""
    try:
        return _bind(RenderInformation, core.read_render(_xml(xml_str)))
    except (ValueError, TypeError, etree.XMLSyntaxError) as err:
        message = str(err)
        if "never closed" in message:
            message = f"Premature end: {message}"
        raise ParserError(message) from err


def write_render_to_string(render_info: RenderInformation) -> str:
    """Write a Render information extension."""
    return core.write_render(_data(render_info))


def element_to_string(element: object) -> str:
    """Serialize the raw XML of a `notes` or `extension` entry.

    The content of `notes` and `extension` is arbitrary XML. It is set as a
    string, but read back as an
    [`AnyElement`](https://xsdata.readthedocs.io/en/latest/api/models/) tree,
    so this function turns such an entry back into XML.

    Args:
        element: entry of `Sbgnbase.Notes` or `Sbgnbase.Extension`

    Element-only content is indented with two spaces, mixed content (text
    next to elements, as in XHTML notes) is written as it is.

    Returns:
        The XML of the entry.

    Raises:
        TypeError: if the entry is neither a string nor an element tree
        ValueError: if the element tree carries no element name

    Examples:
        >>> from libsbgnpy import element_to_string, read_sbgn_from_file
        >>> sbgn = read_sbgn_from_file(f)  # doctest: +SKIP
        >>> notes = sbgn.map[0].glyph[0].notes  # doctest: +SKIP
        >>> element_to_string(notes.w3_org_1999_xhtml_element[0])  # doctest: +SKIP
        '<html:body xmlns:html="http://www.w3.org/1999/xhtml">note</html:body>'
    """
    if isinstance(element, str):
        return element
    if not isinstance(element, AnyElement):
        raise TypeError(
            f"A `notes` or `extension` entry is a string or an `AnyElement`, "
            f"but is '{type(element)}'."
        )

    node = _element_to_node(element)
    if not _has_mixed_content(node):
        etree.indent(node, space="  ")
    return etree.tostring(node, encoding="unicode")


def _has_mixed_content(node: etree._Element) -> bool:
    """Check whether text stands next to child elements in a tree.

    Args:
        node: root of the tree

    Returns:
        True if an element has children and non-whitespace text or tails.
    """
    for element in node.iter(etree.Element):
        if len(element) == 0:
            continue
        if (element.text or "").strip():
            return True
        if any((child.tail or "").strip() for child in element):
            return True
    return False


def element_from_string(xml_str: str) -> AnyElement:
    """Parse raw XML into an entry of a `notes` or `extension` element.

    Args:
        xml_str: XML of a single element

    Returns:
        The element tree.

    Raises:
        lxml.etree.XMLSyntaxError: if the string is no well-formed XML
    """
    return _node_to_element(parse_xml(xml_str))


def _element_to_node(element: AnyElement) -> etree._Element:
    """Convert an `AnyElement` tree into an lxml element tree.

    Args:
        element: element to convert

    Returns:
        The lxml element.

    Raises:
        ValueError: if the element carries no name, i.e., it is text only
    """
    if element.qname is None:
        raise ValueError(f"The element carries no name (qname): {element}")

    node = etree.Element(element.qname, attrib=dict(element.attributes))
    node.text = element.text
    for child in element.children:
        if isinstance(child, AnyElement):
            child_node = _element_to_node(child)
            child_node.tail = child.tail
            node.append(child_node)
        elif isinstance(child, str):
            # text between the child elements, it follows the previous element
            if len(node):
                node[-1].tail = (node[-1].tail or "") + child
            else:
                node.text = (node.text or "") + child
    return node


def _node_to_element(node: etree._Element) -> AnyElement:
    """Convert an lxml element tree into an `AnyElement` tree.

    Comments and processing instructions are dropped, they have no
    representation in the bindings; the text after them is kept.

    Args:
        node: lxml element to convert

    Returns:
        The element tree.
    """
    text = node.text
    children: list[AnyElement] = []
    for child in node:
        if isinstance(child.tag, str):
            element = _node_to_element(child)
            element.tail = child.tail
            children.append(element)
        elif child.tail:
            if children:
                children[-1].tail = (children[-1].tail or "") + child.tail
            else:
                text = (text or "") + child.tail

    return AnyElement(
        qname=etree.QName(node).text,
        text=text,
        children=list(children),
        attributes=dict(node.attrib),
    )


def read_render_from_extension(
    extension: Sbgnbase.Extension | None,
) -> RenderInformation | None:
    """Read the render information stored in an extension.

    Render information is stored as raw XML in the `extension` of an SBGN
    element, see `libsbgnpy.render`; the first `renderInformation` entry of the
    extension is returned. Render information in the namespace of the earlier
    EML render extension is upconverted to `RENDER_NAMESPACE`.

    Args:
        extension: extension of an SBGN element, e.g., of a map

    Returns:
        The render information, or `None` if the extension contains none.

    Raises:
        xsdata.exceptions.ParserError: if the `renderInformation` entry is no
            valid render information
        lxml.etree.XMLSyntaxError: if an entry set as a string is no
            well-formed XML
    """
    if extension is None:
        return None

    fragments = [element_to_string(entry) for entry in extension.any_element]
    try:
        data = core.render_from_extension(fragments)
    except ValueError as exc:
        for xml in fragments:
            parse_xml(xml)
        raise ParserError(str(exc)) from exc
    return None if data is None else _bind(RenderInformation, data)
