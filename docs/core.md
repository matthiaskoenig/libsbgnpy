# Working with the Rust core

`libsbgn-core` reads and writes SBGN-ML, resolves specification versions and validates maps. Python, Pyodide and JavaScript use the same Rust engine. [Install the packages](installation.md) or try the [browser scratchpad](pyodide.md). The Python wheel and JavaScript package include the renderer. In Rust, add the renderer separately when you need images.

| Operation | Python | [Rust](#rust) | [JavaScript](#javascript) |
| --- | --- | --- | --- |
| Create a map | `core.MapBuilder` | `MapBuilder::new` | `sbgn.mapBuilder` |
| Parse and serialize XML | `core.read`, `core.write` | `read`, `write` | `sbgn.read`, `sbgn.write` |
| Check a map | `core.validate` | `validate` | `sbgn.validate` |
| Draw an SVG | `core.render_svg` | `Renderer::render_svg` | `sbgn.renderSvg` |
| Draw a PNG | `core.render_png` | `Renderer::render_png` | `sbgn.renderPng` |

## Create and edit a map

This example makes a complete Process Description map. It connects a process to its substrate and product without requiring port IDs, bounding boxes or arc coordinates.

```python
from libsbgnpy import core

m = core.MapBuilder("conversion", "PD")
m.glyph("a", "simple chemical", "A", x=40, y=50)
m.process("p", x=150, y=50)
m.glyph("b", "simple chemical", "B", x=260, y=50)
m.connect("a", "p", "consumption")
m.connect("p", "b", "production")
doc = m.build()
xml = core.write(doc)
print(core.validate(xml))
print(core.validate_schematron(xml))
```

The builder uses center coordinates. To override the class defaults, pass `width` and `height` to `glyph`. To name an arc explicitly, pass `id` to `connect`. Add endpoints before connecting them. The builder creates horizontal processes with ports named `p.in` and `p.out` for a process named `p`. It chooses these ports for flux arcs and the process body for modulation. Place inputs on the left and outputs on the right.

Python and JavaScript send all operations to Rust in one call to `build()`. Each call returns an independent document. An unknown endpoint, class, repeated ID or invalid size raises an error at build time. Run the separate validation checks for the semantic rules of each language.

Use the full model for curved arcs, annotations, custom geometry, submaps and arc groups. It is also available for reading and editing existing XML.

```python
from libsbgnpy import core

doc = core.new_document("activity", "AF")
m = doc["maps"][0]
m["glyphs"].append(
    {
        "id": "g1",
        "kind": "biological activity",
        "label": {"text": "Kinase"},
        "bbox": {"x": 20, "y": 10, "width": 80, "height": 40},
    }
)
xml = core.write(doc)
copy = core.read(xml)
copy["maps"][0]["glyphs"][0]["label"]["text"] = "Active kinase"
updated = core.write(copy)
print(core.map_language(m))
print(core.validate(updated))
```

`new_document` accepts PD, AF, ER or a full language name. It selects the latest registered version. A map read from XML keeps its original version and language declarations. Use `core.specifications()` for version identifiers, publication metadata and the classes of each language.

## Model names

Python dictionaries and JavaScript objects share the following names. Rust exposes typed structs with the same fields. A missing optional field is omitted. Each repeated field reads back as a list, including empty lists. Supply finite numbers for all coordinates. Store identifiers and references as strings.

| SBGN-ML | Field | Meaning |
| --- | --- | --- |
| `map`, `glyph`, `arc`, `arcgroup`, `port` | `maps`, `glyphs`, `arcs`, `arc_groups`, `ports` | Ordered children, including nested glyphs and interaction groups |
| `class` | `kind` | SBGN vocabulary string, including spaces |
| `bbox` | `bbox` | `x`, `y`, `width`, `height` |
| `clone` | `clone_marker` | Object with an optional label |
| `compartmentRef`, `compartmentOrder`, `mapRef`, `tagRef` | `compartment_ref`, `compartment_order`, `map_ref`, `tag_ref` | Compartment and submap relationships |
| `next` and nested `point` | `waypoints`, `control_points` | Intermediate arc points and Bézier controls. The end point can also carry control points. |
| `notes`, `extension` | `notes`, `extensions` | Lists of standalone XML strings with their namespace bindings |

Use `core.render_from_extension(m.get("extensions", []))` to find style data. Render information uses flat `colors`, `gradients` and `styles` lists. `read_render` and `write_render` convert this data to and from XML. The separate [Rust renderer](images.md) uses these styles to draw SVG and PNG images.

The [typed JavaScript definitions](https://github.com/matthiaskoenig/libsbgnpy/blob/develop/js/index.d.mts) describe the full object shape. Existing Python programs can keep using the [generated dataclasses](maps.md) and file functions. Their XML and validation operations now call Rust. The Python compatibility layer translates enum and field names, raw XML trees, exceptions and logging.

## Validation

`core.validate(xml)` checks structure, language, finite coordinates, nonnegative box sizes and references. `core.validate_schematron(xml)` runs the upstream basic phase independently for each map. See [the audit](schematron-triage.md) for the differences between the upstream rules and current specifications. The core checks the bundled schemas and rule sets only. It has no general XSD or XPath evaluator.

Each finding has a severity, code, message, optional element ID and one-based source line and column. Malformed input produces an XML finding. Reading instead raises `ValueError` in Python or `SbgnError` in JavaScript. The core rejects DTDs and limits model parsing to 64 XML levels. XML serialization normalizes formatting and writes SBGN-ML 0.3. Keep the original file when byte-for-byte preservation matters.

## Rust

With Rust 1.90 or later, run `cargo add libsbgn-core` for the [document API](https://docs.rs/libsbgn-core/). Add [libsbgn-render](https://docs.rs/libsbgn-render/) with `cargo add libsbgn-render` for [SVG and PNG](images.md#rust). `read_file` honors the BOM and encoding declaration. `read` accepts decoded text. Both return owned documents.

```rust
use libsbgn_core::{MapBuilder, validate, write};

fn main() -> Result<(), String> {
    let mut m = MapBuilder::new("activity", "AF")?;
    m.glyph("a", "biological activity", "Signal", 0., 0.)?;
    m.glyph("b", "biological activity", "Response", 180., 0.)?;
    m.connect("a", "b", "positive influence")?;
    let mut doc = m.build();
    doc.maps[0].glyph_mut("a").unwrap().set_label("New signal");
    let xml = write(&doc)?;
    assert!(validate(&xml).is_empty());
    Ok(())
}
```

## JavaScript

Download [libsbgn-wasm-0.1.0.tgz](https://github.com/matthiaskoenig/libsbgnpy/releases/download/libsbgn-wasm-0.1.0/libsbgn-wasm-0.1.0.tgz) from the GitHub release. In the directory containing the file, run `npm install ./libsbgn-wasm-0.1.0.tgz`.

The package includes the compiled WebAssembly module and TypeScript declarations. Save this example as `map.mjs` and run `node map.mjs`. Initialize once and reuse the instance for synchronous operations.

```js
import {createLibSbgn} from "libsbgn-wasm";

const sbgn = await createLibSbgn();
const doc = sbgn.mapBuilder("activity", "AF")
  .glyph("a", "biological activity", {label: "Signal", x: 0, y: 0})
  .glyph("b", "biological activity", {label: "Response", x: 180, y: 0})
  .connect("a", "b", "positive influence")
  .build();
console.log(sbgn.mapLanguage(doc.maps[0]));
console.log(sbgn.validate(sbgn.write(doc)));
const svg = sbgn.renderSvg(doc);
const png = sbgn.renderPng(doc, {width: 1200});
```

For a browser without a bundler, serve `index.mjs` and its sibling `runtime/` directory from `node_modules/libsbgn-wasm/`. Import the served `index.mjs` URL in a module script. If the binary lives elsewhere, pass its URL to `createLibSbgn`. Each instance owns its memory. See the [package guide](https://github.com/matthiaskoenig/libsbgnpy/tree/develop/js) for additional loading options.
