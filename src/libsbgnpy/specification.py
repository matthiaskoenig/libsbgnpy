"""The SBGN specifications: versions, vocabularies and the checks beyond the schema.

The SBGN-ML schema has a single enumeration of glyph classes and of arc classes
for all three languages, it does not know which classes belong to which
language, and it cannot express that a map declares its language. This module
holds what the specifications add on top of the schema:

- the specification every `MapVersion` refers to, see `SPECIFICATIONS`, and the
  latest specification of every language, see `LATEST_MAP_VERSIONS`,
- the glyph and arc classes of every language, see `GLYPH_CLASSES` and
  `ARC_CLASSES`, and the classes which are deprecated, see
  `DEPRECATED_GLYPH_CLASSES`,
- the language of a map, which is given by its `version` or by its deprecated
  `language`, see `map_language`,
- the check of a document against these rules, see `check_sbgn`.

```python
from pathlib import Path

from libsbgnpy import check_sbgn, read_sbgn_from_file

sbgn = read_sbgn_from_file(Path("map.sbgn"))
for error in check_sbgn(sbgn):
    print(error)
```

The validation rules of the language specifications, e.g., which arcs may
connect which glyphs, are not checked.
"""

import logging
from dataclasses import dataclass

from libsbgnpy import core
from libsbgnpy.io import write_sbgn_to_string
from libsbgnpy.sbgn import (
    ArcClass,
    GlyphClass,
    Map,
    MapLanguage,
    MapVersion,
    Sbgn,
)
from libsbgnpy.validator import _errors

logger = logging.getLogger(__name__)


@dataclass(frozen=True, kw_only=True)
class Specification:
    """A specification of an SBGN language.

    Attributes:
        language: the language the specification defines.
        level: the level of the specification.
        version: the version of the specification, `"1"` stands for the latest
            version 1.x at the time the identifier was registered.
        year: the year the specification was published, None for `"1"`.
        doi: the DOI of the journal publication, None for the versions which
            were only published as a preprint.
    """

    language: MapLanguage
    level: int
    version: str
    year: int | None = None
    doi: str | None = None

    @property
    def name(self) -> str:
        """Short name of the specification, e.g., `"PD L1V2.1"`."""
        return f"{LANGUAGE_ABBREVIATIONS[self.language]} L{self.level}V{self.version}"


_catalogue = core.specifications()
_languages = {MapLanguage(key): value for key, value in _catalogue["languages"].items()}
LANGUAGE_ABBREVIATIONS = {
    lang: info["abbreviation"] for lang, info in _languages.items()
}
LATEST_MAP_VERSIONS = {
    lang: MapVersion(info["latest"]) for lang, info in _languages.items()
}
# Compatibility with releases through 0.10.0.
LATEST = LATEST_MAP_VERSIONS
GLYPH_CLASSES = {
    lang: frozenset(map(GlyphClass, info["glyphs"]))
    for lang, info in _languages.items()
}
ARC_CLASSES = {
    lang: frozenset(map(ArcClass, info["arcs"])) for lang, info in _languages.items()
}
DEPRECATED_GLYPH_CLASSES = {
    lang: frozenset(map(GlyphClass, info["deprecated"]))
    for lang, info in _languages.items()
}
SPECIFICATIONS = {}
for _version in MapVersion:
    _spec = _catalogue["versions"][_version.value]
    SPECIFICATIONS[_version] = Specification(
        language=MapLanguage(_spec["language"]),
        level=_spec["level"],
        version=_spec["version"],
        year=_spec["year"],
        doi=_spec["doi"],
    )


def map_language(map: Map) -> MapLanguage | None:
    """Get the language of a map.

    SBGN-ML 0.3 deprecated the `language` of a map in favour of its `version`,
    which names the language together with the level and the version of its
    specification. The language is therefore taken from the version, and from
    the deprecated language if the map has no version.

    Args:
        map: the map.

    Returns:
        The language of the map, None if neither its version nor its language
        is a known value.
    """
    return language_of(map.version, map.language)


def language_of(
    version: MapVersion | str | None, language: MapLanguage | str | None
) -> MapLanguage | None:
    """Get the language of a map from its version and its language.

    The rule of [`map_language`][libsbgnpy.specification.map_language] for the
    values of the attributes, e.g., as they are in a document which is not
    bound: the language is taken from the version, else from the language.

    Args:
        version: the version of the map, a member of `MapVersion` or its value.
        language: the language of the map, a member of `MapLanguage` or its
            value.

    Returns:
        The language, None if neither the version nor the language is a known
        value.
    """
    result = core.map_language(
        {
            "version": version.value if isinstance(version, MapVersion) else version,
            "language": language.value
            if isinstance(language, MapLanguage)
            else language,
        }
    )
    return MapLanguage(result) if result else None


def map_specification(map: Map) -> Specification | None:
    """Get the specification a map refers to with its version.

    Args:
        map: the map.

    Returns:
        The specification, None if the map has no known version.
    """
    if isinstance(map.version, MapVersion):
        return SPECIFICATIONS[map.version]
    return None


def check_map(map: Map) -> list[str]:
    """Check a map against the rules of the specifications the schema lacks.

    The checks are:

    - the map declares its language with a `version` or a `language`, one of
      them is required by SBGN-ML 0.3,
    - the `version` and the `language` name the same language,
    - every glyph and every arc has a class of the language of the map.

    Classes which are deprecated are allowed, they are logged as a warning.
    Unknown values of an enumeration are errors of the schema and not
    repeated here, see [`validate_xsd`][libsbgnpy.validator.validate_xsd].

    Args:
        map: the map.

    Returns:
        The errors, empty if the map follows the rules.
    """
    return check_sbgn(Sbgn(map=[map]))


def check_sbgn(sbgn: Sbgn) -> list[str]:
    """Return language declaration and vocabulary errors in every map."""
    return _errors(core.check(write_sbgn_to_string(sbgn)))
