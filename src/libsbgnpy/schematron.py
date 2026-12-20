"""Validation of SBGN documents against the schematron rules of libsbgn.

The SBGN specifications define rules which the SBGN-ML schema cannot express,
e.g., that a consumption arc starts at an entity pool node and ends at a
process. [libsbgn](https://github.com/sbgn/libsbgn) implements them as
schematron rules, one file per map language. `validate_schematron` checks a
document against them and reports every broken rule as an `Issue`, the results
are the ones of the Java library.

```python
from pathlib import Path

from libsbgnpy import validate_schematron

for issue in validate_schematron(Path("map.sbgn")):
    print(issue.rule_id, issue.element_id)
    print(f"  {issue.message}")
```

The Rust predicates implement the basic phase of the rules packaged in
`libsbgnpy/schema/`. See the reference map audit for coverage and exceptions.
"""

import logging
from dataclasses import dataclass
from pathlib import Path

from lxml import etree

from libsbgnpy import core
from libsbgnpy._native import decode
from libsbgnpy.io import SBGN_NAMESPACE, parse_xml, upconvert_tree
from libsbgnpy.sbgn import MapLanguage
from libsbgnpy.specification import language_of

logger = logging.getLogger(__name__)

#: folder of the packaged schemas and rules
_SCHEMA_DIR = Path(__file__).parent / "schema"

#: schematron rules of every map language
RULES: dict[MapLanguage, Path] = {
    MapLanguage.PROCESS_DESCRIPTION: _SCHEMA_DIR / "sbgn_pd.sch",
    MapLanguage.ENTITY_RELATIONSHIP: _SCHEMA_DIR / "sbgn_er.sch",
    MapLanguage.ACTIVITY_FLOW: _SCHEMA_DIR / "sbgn_af.sch",
}


@dataclass(frozen=True, kw_only=True)
class Issue:
    """A rule of the SBGN specifications which a map breaks.

    Attributes:
        severity: the role of the rule, `error` for all rules which are checked.
        rule_id: id of the rule, e.g., `pd10101`, the language followed by the
            number of the rule.
        message: what the rule requires.
        element_id: id of the glyph or arc which breaks the rule, None if the
            rule does not name it.
    """

    severity: str
    rule_id: str
    message: str
    element_id: str | None


def validate_schematron(f: Path) -> list[Issue]:
    """Validate an SBGN file against the schematron rules of libsbgn.

    The file is read like [`validate_xsd`][libsbgnpy.validator.validate_xsd]
    reads it: decoded with the encoding of its XML declaration and upconverted
    from SBGN-ML 0.1 and 0.2. Every map is checked on its own with the rules of
    its language, which is taken from its `version` or else its `language`, see
    [`language_of`][libsbgnpy.specification.language_of]; a map of an unknown
    language is not checked. As in the Java library, the `basic` phase of the
    rules is checked.

    The rules do not check the structure of the document, a document without
    maps, e.g., another XML document, has no issues; validate it with
    [`validate_xsd`][libsbgnpy.validator.validate_xsd] first.

    Args:
        f: path of the SBGN file

    Returns:
        The broken rules, in the order of the maps and of the rules; empty if
        the document breaks none.

    Raises:
        OSError: if the file cannot be read
        lxml.etree.XMLSyntaxError: if the file is no well-formed XML
    """
    try:
        xml = decode(Path(f).read_bytes())
    except ValueError as exc:
        raise etree.XMLSyntaxError(str(exc), 0, 1, 1) from exc
    findings = core.validate_schematron(xml)
    if findings and findings[0]["code"] == "xml":
        error = findings[0]
        raise etree.XMLSyntaxError(error["message"], 0, error["line"], error["column"])
    if logger.isEnabledFor(logging.INFO):
        root = upconvert_tree(parse_xml(xml))
        for sbgn_map in root.iterchildren(f"{{{SBGN_NAMESPACE}}}map"):
            if language_of(sbgn_map.get("version"), sbgn_map.get("language")) is None:
                logger.info("Skipping map '%s' of unknown language", sbgn_map.get("id"))
    return [
        Issue(
            severity=finding["severity"],
            rule_id=finding["code"],
            message=finding["message"],
            element_id=finding["element_id"],
        )
        for finding in findings
    ]
