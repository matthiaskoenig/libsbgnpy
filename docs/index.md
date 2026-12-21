![libsbgnpy](images/brand/logo.svg#only-light){ .brand-lockup width="358" height="96" }
![libsbgnpy](images/brand/logo-dark.svg#only-dark){ .brand-lockup width="358" height="96" }

# Build and validate SBGN maps

Create a pathway, edit an existing map or check an SBGN-ML file. [libsbgn-core](core.md) provides the Rust API and powers Python and JavaScript. It supports Process Description, Activity Flow and Entity Relationship.

[Create a map](core.md){ .md-button .md-button--primary }
[Install packages](installation.md){ .md-button }
[Read a file](io.md){ .md-button }
[Browse the map gallery](gallery.md){ .md-button }

## Try libsbgnpy

Change `Signal` to a new label and inspect the preview. Choose **Local rendering** to edit the enzyme color, then download an SVG or PNG. Choose **Process description** to see how ports connect a reaction, or open a local file. The [scratchpad](pyodide.md) loads Python and Rust in your browser on first use.

<sbgn-scratchpad>
  <noscript>Enable JavaScript to run the examples in your browser.</noscript>
</sbgn-scratchpad>

[Scratchpad guide](pyodide.md) · [Validation](validation.md) · [Schematron audit](schematron-triage.md)

## Quickstart

[Install libsbgnpy](installation.md) or run this example in the scratchpad. The builder chooses a specification, places each glyph around its center and calculates arc endpoints.

```python
from libsbgnpy import core

m = core.MapBuilder("activity", "AF")
m.glyph("a", "biological activity", "Signal", x=0, y=0)
m.glyph("b", "biological activity", "Response", x=180, y=0)
m.connect("a", "b", "positive influence")
doc = m.build()
xml = core.write(doc)
print(core.validate(xml))
```

[Use Rust or JavaScript](core.md#rust) · [Work with Python dataclasses](maps.md)

## Background

A pathway drawn by hand is a picture: a human sees what it means, a machine sees pixels. SBGN fixes this by defining what every shape in a biological map means ([Le Novère et al. 2009](https://doi.org/10.1038/nbt.1558)). A rounded rectangle is a macromolecule, a circle is a simple chemical, a square with two ports is a process, an arrow with a filled head is production. Three languages cover what is usually drawn:

- **Process Description (PD)** — what is converted into what, e.g., a metabolic or a signalling network,
- **Entity Relationship (ER)** — which entity influences which other entity, without ordering the events,
- **Activity Flow (AF)** — the flow of activity between the entities, the level of a cartoon in a review.

**SBGN-ML** is the exchange format of such a map ([van Iersel et al. 2012](https://doi.org/10.1186/1471-2105-13-S6-S12)): an XML document which stores the glyphs, the arcs between them, and the coordinates they are drawn at, so a map travels between the tools that draw it. `libsbgnpy` reads, writes and validates these documents, following SBGN-ML 0.3 ([Bergmann et al. 2020](https://doi.org/10.1515/jib-2020-0016)) and the latest language specifications, see [SBGN specifications](specifications.md).

## Features

- [Rust, Python and JavaScript](core.md) covers the shared document model and structured diagnostics.
- **[SBGN specifications](specifications.md)** - the versions of the language specifications, up to PD Level 1 Version 2.1, and the glyphs and arcs of every language.
- **[SBGN maps](maps.md)** - the complete SBGN-ML schema as python classes, generated with [xsdata](https://github.com/tefra/xsdata): maps, glyphs, arcs, ports and bounding boxes, with the classes of the three languages as enums.
- **[Reading and writing](io.md)** - read and write SBGN-ML documents from files or strings; SBGN-ML 0.1 and 0.2 documents are upconverted while reading.
- **[Notes and extensions](extensions.md)** - the arbitrary XML which SBGN elements carry, written and read back as XML.
- **[Render information](render.md)** - colors, gradients and styles of a map, stored as an extension.
- **[Validation](validation.md)** - validation of a document against the SBGN XSD schema, the rules of the SBGN specifications which the schema lacks and the schematron rules of the SBGN languages.
- **[Images](images.md)** - draw a map locally as SVG or PNG and customize colors and resolution.

## For agents

The documentation is published as markdown as well, following the [llms.txt convention](https://llmstxt.org/):

- [llms.txt](https://matthiaskoenig.github.io/libsbgnpy/llms.txt) — an annotated index of every page
- [llms-full.txt](https://matthiaskoenig.github.io/libsbgnpy/llms-full.txt) — the complete documentation in a single file
- the markdown of every page next to its html, i.e., [io.md](https://matthiaskoenig.github.io/libsbgnpy/io.md) for [io](io.md)

## How to cite
[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.597155.svg)](https://doi.org/10.5281/zenodo.597155)

If you use `libsbgnpy` please cite the archived software on Zenodo. [10.5281/zenodo.597155](https://doi.org/10.5281/zenodo.597155) is the concept DOI, which always resolves to the latest version; the DOI below is the one of this release:

> König, M. (2026). *libsbgnpy: python library for SBGN* (Version 0.10.0) [Computer software]. Zenodo. https://doi.org/10.5281/zenodo.25464021

```bibtex
@software{konig_libsbgnpy,
  author    = {König, Matthias},
  title     = {libsbgnpy: python library for SBGN},
  year      = {2026},
  month     = {12},
  version   = {0.10.0},
  publisher = {Zenodo},
  doi       = {10.5281/zenodo.25464021},
  url       = {https://doi.org/10.5281/zenodo.25464021},
}
```

## License
- Source Code: [MIT](https://opensource.org/license/MIT)
- Documentation: [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/)

## Funding
Matthias König (MK) was supported by the Federal Ministry of Education and Research (BMBF, Germany) within the research network Systems Medicine of the Liver (LiSyM, grant number 031L0054). MK is supported by the Federal Ministry of Education and Research (BMBF, Germany) within ATLAS by grant number 031L0304B and by the German Research Foundation (DFG) within the Research Unit Program FOR 5151 QuaLiPerF (Quantifying Liver Perfusion-Function Relationship in Complex Resection - A Systems Medicine Approach) by grant number 436883643 and by grant number 465194077 (Priority Programme SPP 2311, Subproject SimLivA).

© 2016-2026 Matthias König
