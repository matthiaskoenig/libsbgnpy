![libsbgnpy](images/brand/logo.svg#only-light){ .brand-lockup width="358" height="96" }
![libsbgnpy](images/brand/logo-dark.svg#only-dark){ .brand-lockup width="358" height="96" }

# Build and validate SBGN maps

Create a pathway, edit an existing map or check an SBGN-ML file. [libsbgn-core](core.md) provides the Rust API and powers Python and JavaScript. It supports Process Description, Activity Flow and Entity Relationship.

[Create a map](maps.md){ .md-button .md-button--primary }
[Install packages](installation.md){ .md-button }
[Read a file](io.md){ .md-button }

## Try libsbgnpy

Change `Signal` to a new label and inspect the preview. Choose **Local rendering** to edit the enzyme color, then download an SVG or PNG. Choose **Process description** to see how ports connect a reaction, or open a local file. The [scratchpad](pyodide.md) loads Python and Rust in your browser on first use.

<sbgn-scratchpad>
  <noscript>Enable JavaScript to run the examples in your browser.</noscript>
</sbgn-scratchpad>

[Scratchpad guide](pyodide.md) · [Validation](validation.md) · [Render](images.md)

## Create your first map

Run this example in the scratchpad above or [install libsbgnpy](installation.md). Change the label or move a glyph, then call `build()` again to update the map.

```python
from libsbgnpy import ArcClass, GlyphClass
from libsbgnpy import MapBuilder, MapLanguage

m = MapBuilder("activity", MapLanguage.ACTIVITY_FLOW)
activity = GlyphClass.BIOLOGICAL_ACTIVITY
signal = m.glyph("a", activity, "Signal", x=0, y=0)
response = m.glyph("b", activity, "Response", x=180, y=0)
m.connect(signal, response, ArcClass.POSITIVE_INFLUENCE)
doc = m.build()
```

[Edit a map by ID](maps.md#find-and-edit-elements) · [Examples in Python, Rust and JavaScript](core.md) · [Browse the gallery](gallery.md)

## Background

A pathway drawn by hand is a picture: a human sees what it means, a machine sees pixels. SBGN fixes this by defining what every shape in a biological map means ([Le Novère et al. 2009](https://doi.org/10.1038/nbt.1558)). A rounded rectangle is a macromolecule, a circle is a simple chemical, a square with two ports is a process, an arrow with a filled head is production. Three languages cover what is usually drawn:

- **Process Description (PD)** — what is converted into what, e.g., a metabolic or a signalling network,
- **Entity Relationship (ER)** — which entity influences which other entity, without ordering the events,
- **Activity Flow (AF)** — the flow of activity between the entities, the level of a cartoon in a review.

**SBGN-ML** is the exchange format of such a map ([van Iersel et al. 2012](https://doi.org/10.1186/1471-2105-13-S6-S12)): an XML document which stores the glyphs, the arcs between them, and the coordinates they are drawn at, so a map travels between the tools that draw it. `libsbgnpy` reads, writes and validates these documents, following SBGN-ML 0.3 ([Bergmann et al. 2020](https://doi.org/10.1515/jib-2020-0016)) and the latest language specifications, see [SBGN specifications](specifications.md).

## What to try next

- [Read an SBGN-ML file](io.md) and [edit a glyph by ID](maps.md#find-and-edit-elements).
- [Validate your map](validation.md) and check which [glyphs and arcs](specifications.md) the language allows.
- [Render SVG or PNG](images.md) and customize [colors and styles](render.md).
- [Add notes or extensions](extensions.md) to preserve extra information in the XML.

## For agents

The documentation is published as markdown as well, following the [llms.txt convention](https://llmstxt.org/):

- [llms.txt](https://matthiaskoenig.github.io/libsbgnpy/llms.txt) — an annotated index of every page
- [llms-full.txt](https://matthiaskoenig.github.io/libsbgnpy/llms-full.txt) — the complete documentation in a single file
- the markdown of every page next to its html, i.e., [io.md](https://matthiaskoenig.github.io/libsbgnpy/io.md) for [io](io.md)

## How to cite
[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.597155.svg)](https://doi.org/10.5281/zenodo.597155)

If you use `libsbgnpy` please cite the archived software on Zenodo. [10.5281/zenodo.597155](https://doi.org/10.5281/zenodo.597155) is the concept DOI, which always resolves to the latest version; the DOI below is the one of this release:

> König, M. (2026). *libsbgnpy: python library for SBGN* (Version 0.11.1) [Computer software]. Zenodo. https://doi.org/10.5281/zenodo.25499748

```bibtex
@software{konig_libsbgnpy,
  author    = {König, Matthias},
  title     = {libsbgnpy: python library for SBGN},
  year      = {2026},
  month     = {12},
  version   = {0.11.1},
  publisher = {Zenodo},
  doi       = {10.5281/zenodo.25499748},
  url       = {https://doi.org/10.5281/zenodo.25499748},
}
```

## License
- Source Code: [MIT](https://opensource.org/license/MIT)
- Documentation: [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/)

## Funding
Matthias König (MK) was supported by the Federal Ministry of Education and Research (BMBF, Germany) within the research network Systems Medicine of the Liver (LiSyM, grant number 031L0054). MK is supported by the Federal Ministry of Education and Research (BMBF, Germany) within ATLAS by grant number 031L0304B and by the German Research Foundation (DFG) within the Research Unit Program FOR 5151 QuaLiPerF (Quantifying Liver Perfusion-Function Relationship in Complex Resection - A Systems Medicine Approach) by grant number 436883643 and by grant number 465194077 (Priority Programme SPP 2311, Subproject SimLivA).

© 2016-2026 Matthias König
