"""libsbgnpy - python utilities for working with SBGN.

The package provides the python bindings of the [SBGN-ML](https://sbgn.github.io/)
schema, generated with [xsdata](https://github.com/tefra/xsdata), together with
the functions to read, write, validate and render SBGN documents.
"""

import logging

from libsbgnpy import core
from libsbgnpy.core import (
    ARC_CLASSES,
    GLYPH_CLASSES,
    MapBuilder,
    get_by_id,
    read,
    validate_schema,
    write,
)
from libsbgnpy.image import RenderError, render_sbgn
from libsbgnpy.io import (
    element_from_string,
    element_to_string,
    read_render_from_extension,
    read_render_from_string,
    read_sbgn_from_file,
    read_sbgn_from_string,
    write_render_to_string,
    write_sbgn_to_file,
    write_sbgn_to_string,
)
from libsbgnpy.render import (
    ColorDefinition,
    G,
    LinearGradient,
    ListOfColorDefinitions,
    ListOfGradientDefinitions,
    ListOfStyles,
    RenderInformation,
    Style,
)
from libsbgnpy.rendering import png as render_png
from libsbgnpy.rendering import svg as render_svg
from libsbgnpy.sbgn import (
    Arc,
    ArcClass,
    Arcgroup,
    ArcgroupClass,
    Bbox,
    EntityName,
    Glyph,
    GlyphClass,
    GlyphOrientation,
    Label,
    Map,
    MapLanguage,
    MapVersion,
    Point,
    Port,
    Sbgn,
    Sbgnbase,
)
from libsbgnpy.schematron import Issue, validate_schematron
from libsbgnpy.specification import (
    LATEST,
    LATEST_MAP_VERSIONS,
    SPECIFICATIONS,
    Specification,
    check_map,
    check_sbgn,
    map_language,
)
from libsbgnpy.validator import validate, validate_xsd

__author__ = "Matthias Koenig"
__version__ = "0.11.0"

# the package does not configure logging, see `libsbgnpy.log`
logging.getLogger(__name__).addHandler(logging.NullHandler())

__all__ = [
    "ARC_CLASSES",
    "GLYPH_CLASSES",
    "LATEST",
    "LATEST_MAP_VERSIONS",
    "SPECIFICATIONS",
    "Arc",
    "ArcClass",
    "Arcgroup",
    "ArcgroupClass",
    "Bbox",
    "ColorDefinition",
    "EntityName",
    "G",
    "Glyph",
    "GlyphClass",
    "GlyphOrientation",
    "Issue",
    "Label",
    "LinearGradient",
    "ListOfColorDefinitions",
    "ListOfGradientDefinitions",
    "ListOfStyles",
    "Map",
    "MapBuilder",
    "MapLanguage",
    "MapVersion",
    "Point",
    "Port",
    "RenderError",
    "RenderInformation",
    "Sbgn",
    "Sbgnbase",
    "Specification",
    "Style",
    "check_map",
    "check_sbgn",
    "core",
    "element_from_string",
    "element_to_string",
    "get_by_id",
    "map_language",
    "read",
    "read_render_from_extension",
    "read_render_from_string",
    "read_sbgn_from_file",
    "read_sbgn_from_string",
    "render_png",
    "render_sbgn",
    "render_svg",
    "validate",
    "validate_schema",
    "validate_schematron",
    "validate_xsd",
    "write",
    "write_render_to_string",
    "write_sbgn_to_file",
    "write_sbgn_to_string",
]
