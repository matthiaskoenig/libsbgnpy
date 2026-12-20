"""Render the documentation example and a local comparison of the SBGN corpus."""

import argparse
import json
import re
from html import escape
from pathlib import Path
from urllib.parse import quote
from xml.etree import ElementTree

from libsbgnpy import core, rendering

ROOT = Path(__file__).resolve().parents[1]
GALLERY = ROOT / "dist/render-gallery"


def example() -> core.Document:
    """Create an original PD reaction with a catalyst and two substrates."""
    m = core.MapBuilder("hexokinase")
    m.glyph("glucose", "simple chemical", "Glucose", x=44, y=110, width=76, height=76)
    m.glyph("atp", "simple chemical", "ATP", x=140, y=182, width=54, height=54)
    m.glyph("hk", "macromolecule", "Hexokinase", x=220, y=24, width=128, height=42)
    m.process("p", x=220, y=110)
    m.glyph("adp", "simple chemical", "ADP", x=300, y=182, width=54, height=54)
    m.glyph(
        "g6p",
        "simple chemical",
        "Glucose\n6-phosphate",
        x=396,
        y=110,
        width=106,
        height=106,
    )
    m.connect("glucose", "p", "consumption")
    m.connect("atp", "p", "consumption")
    m.connect("hk", "p", "catalysis")
    m.connect("p", "adp", "production")
    m.connect("p", "g6p", "production")
    return m.build()


TITLES = {
    "activated_stat1alpha_induction_of_the_irf1_gene": "IRF1 induction by STAT1α",
    "adh": "Alcohol dehydrogenase",
    "and": "AND gate",
    "bool-expr-pd": "Boolean expression",
    "compartmentOrder1": "Compartment order 1",
    "compartmentOrder2": "Compartment order 2",
    "edgerouting": "Edge routing",
    "implicit_xor": "Implicit XOR",
    "labeledCloneMarker": "Labeled clone marker",
    "mapk_cascade": "MAPK cascade",
    "multimer2": "Multimer 2",
    "neuronal_muscle_signalling": "Neuromuscular signaling",
    "neuronal_muscle_signalling_color": "Neuromuscular signaling in color",
    "or-simple": "OR gate",
    "reversible-verticalpn": "Vertical reversible process",
    "statesType2": "States 2",
    "submaps_MAPKcascade": "MAPK cascade submaps",
    "submaps_all-in-one": "Activity flow submaps",
    "utf8_test_case_with_byte_order_mark": "UTF-8 with byte order mark",
    "utf8_test_case_without_byte_order_mark": "UTF-8 without byte order mark",
}
FEATURED = [
    "pd-adh",
    "af-modulation",
    "er-phosphorylation",
    "pd-glycolysis",
    "pd-neuronal-muscle-signalling-color",
    "pd-mapk-cascade",
]


def site() -> None:
    """Build the website gallery from every map in the reference corpus."""
    output = ROOT / "docs/playground/runtime/gallery"
    output.mkdir(parents=True, exist_ok=True)
    records = []
    used = set()
    for path in sorted((ROOT / "tests/data").glob("*/*.sbgn")):
        language = path.parent.name
        slug = re.sub("[^a-z0-9]+", "-", f"{language}-{path.stem}".lower())
        title = TITLES.get(path.stem, path.stem.replace("_", " ").replace("-", " "))
        title = title[0].upper() + title[1:]
        source = path.read_bytes()
        doc = core.read(source.decode("utf-8"))
        maps = ElementTree.fromstring(source).findall("{*}map")
        if slug in used or not maps or len(maps) != len(doc["maps"]):
            raise ValueError(f"Check gallery source {path}")
        used.add(slug)
        (output / f"{slug}.sbgn").write_bytes(source)
        for index, (model, node) in enumerate(zip(doc["maps"], maps, strict=True)):
            key = f"{slug}-{index + 1}" if len(maps) > 1 else slug
            for fmt in ("svg", "png"):
                rendering.save(
                    doc, output / f"{key}.{fmt}", map_id=model["id"], theme="colorful"
                )
            records.append(
                {
                    "key": key,
                    "language": language,
                    "file": path.name,
                    "source": slug,
                    "title": f"{title} · {index + 1}" if len(maps) > 1 else title,
                    "index": index,
                    "id": model["id"],
                    "glyphs": len(node.findall(".//{*}glyph")),
                    "arcs": len(node.findall(".//{*}arc")),
                }
            )
    if not records:
        raise ValueError("No SBGN examples found")
    priority = {key: i for i, key in enumerate(FEATURED)}
    records.sort(
        key=lambda r: (priority.get(r["key"], len(priority)), str(r["title"]).lower())
    )
    (output / "maps.json").write_text(
        json.dumps(records, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    print(f"Rendered {len(records)} maps from {len(used)} files.")


def gallery() -> None:
    """Compare every map to its reference image when one is available."""
    GALLERY.mkdir(parents=True, exist_ok=True)
    sections = []
    for path in sorted((ROOT / "tests/data").glob("*/*.sbgn")):
        doc = core.read(path.read_text(encoding="utf-8"))
        for index, model in enumerate(doc["maps"]):
            stem = f"{path.parent.name}-{path.stem}-{index}"
            title = escape(f"{path.parent.name} / {path.stem} / {model['id']}")
            ref = path.with_suffix(".png")
            reference = "No matching reference image"
            if index == 0 and ref.exists():
                url = quote("../../" + ref.relative_to(ROOT).as_posix())
                reference = f'<a href="{url}"><img loading="lazy" src="{url}" alt="Reference"></a>'
            for fmt in ("svg", "png"):
                rendering.save(doc, GALLERY / f"{stem}.{fmt}", map_id=model["id"])
            name = quote(stem)
            sections.append(f"""<section><h2>{title}</h2><div>
                <figure><figcaption>Reference</figcaption>{reference}</figure>
                <figure><figcaption>Rust · <a href="{name}.svg">SVG</a> · <a href="{name}.png">PNG</a></figcaption>
                <a href="{name}.svg"><img loading="lazy" src="{name}.svg" alt="Rendered map"></a></figure></div></section>""")
    page = f"""<!doctype html><meta charset="utf-8"><title>SBGN rendering gallery</title>
    <style>body{{margin:3vw;background:#f7f7f5;font:16px system-ui;color:#1d2024}}
    section{{margin:3em 0}}h2{{font-size:1.1rem}}a{{color:#ad381c}}
    div{{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,28rem),1fr));gap:1em}}
    figure{{margin:0;padding:1rem;background:white}}figcaption{{margin-bottom:1em}}
    img{{width:100%;height:26rem;object-fit:contain}}</style>
    <h1>SBGN rendering gallery</h1><p>{len(sections)} maps. Select an image to inspect it at full size.</p>
    {"".join(sections)}"""
    (GALLERY / "index.html").write_text(page, encoding="utf-8")


def update_fixtures() -> None:
    """Regenerate the checked-in rendering example and visual baseline."""
    document = example()
    (ROOT / "docs/images/hexokinase.svg").write_text(
        rendering.svg(document, theme="colorful", width=720) + "\n", encoding="utf-8"
    )
    fixtures = ROOT / "crates/render/tests/fixtures"
    fixtures.mkdir(exist_ok=True)
    (fixtures / "hexokinase.sbgn").write_text(
        core.write(document).rstrip() + "\n", encoding="utf-8"
    )
    rendering.save(document, fixtures / "hexokinase.png", theme="colorful", width=720)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--update-fixtures", action="store_true", help=update_fixtures.__doc__
    )
    parser.add_argument("--site", action="store_true", help=site.__doc__)
    args = parser.parse_args()
    if args.update_fixtures:
        update_fixtures()
    if args.site:
        site()
    else:
        gallery()
