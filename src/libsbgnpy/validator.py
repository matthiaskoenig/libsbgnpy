"""File-based compatibility wrappers around the native validation profiles."""

import logging
from pathlib import Path

from libsbgnpy import core
from libsbgnpy._native import decode

logger = logging.getLogger(__name__)
XSD_SCHEMA = Path(__file__).parent / "schema" / "SBGN.xsd"


def _errors(findings: list[core.Finding]) -> list[str]:
    """Format findings for clients of the original file API."""
    errors = []
    for issue in findings:
        message = issue["message"]
        if issue["severity"] == "warning":
            logger.warning("%s", message)
        elif issue["code"].startswith("SCHEMAV_"):
            errors.append(
                f"<string>:{issue['line']}:0:ERROR:SCHEMASV:{issue['code']}: {message}"
            )
        else:
            errors.append(message)
    return errors


def _validate(f: Path, op: str) -> list[str]:
    """Decode a file according to its declared encoding."""
    try:
        xml = decode(Path(f).read_bytes())
    except ValueError as exc:
        return [str(exc)]
    errors = _errors(core._run(op, xml=xml))
    if errors:
        logger.info("SBGN file is invalid: '%s' (%s errors)", f, len(errors))
    return errors


def validate_xsd(f: Path) -> list[str]:
    """Return structural errors against the bundled SBGN-ML schema."""
    return _validate(f, "validate_schema")


def validate(f: Path) -> list[str]:
    """Return structural, language and reference errors in an SBGN file."""
    return _validate(f, "validate")
