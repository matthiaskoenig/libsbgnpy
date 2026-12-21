<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/matthiaskoenig/libsbgnpy/develop/docs/images/brand/logo-dark.svg">
  <img src="https://raw.githubusercontent.com/matthiaskoenig/libsbgnpy/develop/docs/images/brand/logo.svg" alt="libsbgnpy" width="358">
</picture>

# libsbgnpy and libsbgn-core

[![GitHub Actions CI/CD Status](https://github.com/matthiaskoenig/libsbgnpy/actions/workflows/ci-cd.yml/badge.svg)](https://github.com/matthiaskoenig/libsbgnpy/actions/workflows/ci-cd.yml)
[![Documentation](https://img.shields.io/badge/docs-libsbgnpy-3f51b5.svg)](https://matthiaskoenig.github.io/libsbgnpy)
[![Version](https://img.shields.io/pypi/v/libsbgnpy.svg)](https://pypi.org/project/libsbgnpy/)
[![Python Versions](https://img.shields.io/pypi/pyversions/libsbgnpy.svg)](https://pypi.org/project/libsbgnpy/)
[![MIT License](https://img.shields.io/pypi/l/libsbgnpy.svg)](https://opensource.org/licenses/MIT)
[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.597155.svg)](https://doi.org/10.5281/zenodo.597155)

`libsbgn-core` implements [Systems Biology Graphical Notation](https://sbgn.github.io/) document creation, editing and validation in Rust. Use it through native Python, JavaScript and WebAssembly, or the Pyodide scratchpad. The original Python dataclasses remain available.

| Language | Install | What you get |
| --- | --- | --- |
| [Python](#python) | `uv add libsbgnpy` | Native extension, Python dictionaries and dataclasses, SVG and PNG |
| [Rust](#rust) | `cargo add libsbgn-core` | Typed documents, XML I/O, map builder and validation |
| [Rust rendering](https://docs.rs/libsbgn-render/) | `cargo add libsbgn-render` | SVG and PNG for documents from the core crate |
| [JavaScript and TypeScript](#javascript-and-typescript) | [Download the package](https://github.com/matthiaskoenig/libsbgnpy/releases/download/libsbgn-wasm-0.1.0/libsbgn-wasm-0.1.0.tgz), then `npm install ./libsbgn-wasm-0.1.0.tgz` | WebAssembly engine, type declarations and rendering for Node.js and browsers |

## Python

The development branch supports Python 3.12 through 3.15. Install the latest release with `uv add libsbgnpy` or `pip install libsbgnpy`. The platform wheels include the Rust engine. Building from source requires Rust 1.90 or later with Cargo.

```python
from libsbgnpy import core

m = core.MapBuilder("activity", "AF")
m.glyph("a", "biological activity", "Signal", x=0, y=0)
m.glyph("b", "biological activity", "Response", x=180, y=0)
m.connect("a", "b", "positive influence")
xml = core.write(m.build())
assert not core.validate(xml)
print(xml)
```

### Local images

Browse the [map gallery](https://matthiaskoenig.github.io/libsbgnpy/gallery/) to preview and download rendered examples.

The independent `libsbgn-render` crate draws existing map coordinates as SVG or PNG.
The [rendering guide](https://matthiaskoenig.github.io/libsbgnpy/images/) covers themes, styling and image resolution.

```python
from libsbgnpy import rendering, render_sbgn

doc = core.read(xml)
svg = rendering.svg(doc, theme="publication")
render_sbgn(doc, "activity.png", width=1200)
```

## Rust

Add the Rust crate with `cargo add libsbgn-core`. The [Rust API](https://docs.rs/libsbgn-core/) includes a map builder, a typed document model, XML I/O, schema checks and the libSBGN Schematron basic phase.

```rust
use libsbgn_core::{MapBuilder, validate, write};

fn main() -> Result<(), String> {
    let mut m = MapBuilder::new("activity", "AF")?;
    m.glyph("a", "biological activity", "Signal", 0., 0.)?;
    m.glyph("b", "biological activity", "Response", 180., 0.)?;
    m.connect("a", "b", "positive influence")?;
    let xml = write(&m.build())?;
    assert!(validate(&xml).is_empty());
    Ok(())
}
```

Add `libsbgn-render` to draw the same document with `libsbgn_render::Renderer::new().render_svg(&m.build())?`. See the [rendering examples](https://matthiaskoenig.github.io/libsbgnpy/images/#rust).

## JavaScript and TypeScript

Download [libsbgn-wasm-0.1.0.tgz](https://github.com/matthiaskoenig/libsbgnpy/releases/download/libsbgn-wasm-0.1.0/libsbgn-wasm-0.1.0.tgz) from the GitHub release. In the directory containing the file, run `npm install ./libsbgn-wasm-0.1.0.tgz`.

Save this ES module as `map.mjs` and run `node map.mjs`. The package includes the compiled engine and TypeScript declarations.

```js
import {createLibSbgn} from "libsbgn-wasm";

const sbgn = await createLibSbgn();
const doc = sbgn.mapBuilder("activity", "AF")
  .glyph("a", "biological activity", {label: "Signal", x: 0, y: 0})
  .glyph("b", "biological activity", {label: "Response", x: 180, y: 0})
  .connect("a", "b", "positive influence")
  .build();
console.log(sbgn.validate(sbgn.write(doc)));
console.log(sbgn.renderSvg(doc));
```

## Documentation and development

Start with the [core guide](https://matthiaskoenig.github.io/libsbgnpy/core/), [JavaScript bindings](https://github.com/matthiaskoenig/libsbgnpy/tree/develop/js) or [browser scratchpad](https://matthiaskoenig.github.io/libsbgnpy/pyodide/). To run this checkout, install Rust, then run `uv sync --extra dev` and `cargo test --workspace`. See [the development guide](https://github.com/matthiaskoenig/libsbgnpy/blob/develop/docs/development.md#documentation) to build the scratchpad.

The documentation is at **[matthiaskoenig.github.io/libsbgnpy](https://matthiaskoenig.github.io/libsbgnpy)**:

- [Installation](https://matthiaskoenig.github.io/libsbgnpy/installation/)
- [SBGN maps](https://matthiaskoenig.github.io/libsbgnpy/maps/) — the object model
- [Reading and writing](https://matthiaskoenig.github.io/libsbgnpy/io/), [notes and extensions](https://matthiaskoenig.github.io/libsbgnpy/extensions/), [render information](https://matthiaskoenig.github.io/libsbgnpy/render/), [validation](https://matthiaskoenig.github.io/libsbgnpy/validation/), [images](https://matthiaskoenig.github.io/libsbgnpy/images/)
- [API reference](https://matthiaskoenig.github.io/libsbgnpy/api/)

Runnable examples are in [`examples/`](./examples), the release notes in [`release-notes/`](./release-notes).

## For agents

The documentation is published as markdown as well, following the [llms.txt convention](https://llmstxt.org/): [llms.txt](https://matthiaskoenig.github.io/libsbgnpy/llms.txt) is an annotated index of every page, [llms-full.txt](https://matthiaskoenig.github.io/libsbgnpy/llms-full.txt) the complete documentation in a single file, and the markdown of every page sits next to its html.

## How to cite

[![DOI](https://zenodo.org/badge/DOI/10.5281/zenodo.597155.svg)](https://doi.org/10.5281/zenodo.597155)

If you use `libsbgnpy` please cite the archived software on Zenodo, see [`CITATION.cff`](./CITATION.cff).

## License

- Source Code: [MIT](https://opensource.org/license/MIT)
- Documentation: [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/)

## Funding

Matthias König (MK) was supported by the Federal Ministry of Education and Research (BMBF, Germany) within the research network Systems Medicine of the Liver (LiSyM, grant number 031L0054). MK is supported by the Federal Ministry of Education and Research (BMBF, Germany) within ATLAS by grant number 031L0304B and by the German Research Foundation (DFG) within the Research Unit Program FOR 5151 QuaLiPerF (Quantifying Liver Perfusion-Function Relationship in Complex Resection - A Systems Medicine Approach) by grant number 436883643 and by grant number 465194077 (Priority Programme SPP 2311, Subproject SimLivA).

© 2016-2026 Matthias König, [https://livermetabolism.com](https://livermetabolism.com)
