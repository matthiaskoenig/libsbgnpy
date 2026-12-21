# Language Bindings

Build the same reaction in [Python](#python), [Rust](#rust) or [JavaScript](#javascript). Each example creates two chemicals and a process, connects them, changes a label and checks the resulting SBGN-ML.

[Install a package](installation.md) or try Python in the [browser scratchpad](pyodide.md). These examples require libsbgnpy 0.11.0 or libsbgn-core and libsbgn-wasm 0.2.0, depending on your language.

## Python

### Create and edit a map

```python
from libsbgnpy import ArcClass, GlyphClass, MapBuilder, core

m = MapBuilder("conversion")
a = m.glyph("a", GlyphClass.SIMPLE_CHEMICAL, "A", x=40, y=50)
p = m.process("p", x=150, y=50)
b = m.glyph("b", GlyphClass.SIMPLE_CHEMICAL, "B", x=260, y=50)
m.connect(a, p, ArcClass.CONSUMPTION)
m.connect(p, b, ArcClass.PRODUCTION)
doc = m.build()

doc["maps"]["conversion"]["glyphs"]["b"]["label"]["text"] = "Product"
xml = core.write(doc)
assert not core.validate(xml)
```

The Python wheel includes the renderer. Call `core.render_svg(doc)` for SVG text or `core.render_png(doc)` for PNG bytes. For file I/O and the dataclass API, see [Reading and writing](io.md).

## Rust

Use `libsbgn-core` for documents and add `libsbgn-render` for [SVG and PNG](images.md#rust). Methods that look up an ID return `Option`. Use the `_mut` variant to edit the original object.

```rust
use libsbgn_core::{ArcClass, GlyphClass, MapBuilder, MapLanguage, validate, write};

fn main() -> Result<(), String> {
    let mut m = MapBuilder::new("conversion", MapLanguage::ProcessDescription)?;
    let a = m.glyph("a", GlyphClass::SimpleChemical, "A", 40., 50.)?;
    let p = m.process("p", 150., 50.)?;
    let b = m.glyph("b", GlyphClass::SimpleChemical, "B", 260., 50.)?;
    m.connect(&a, &p, ArcClass::Consumption)?;
    m.connect(&p, &b, ArcClass::Production)?;

    let mut doc = m.build();
    let map = doc.map_mut("conversion").ok_or("Missing map")?;
    map.glyph_mut(&b.id).ok_or("Missing product")?.set_label("Product");
    let xml = write(&doc)?;
    assert!(validate(&xml).is_empty());
    Ok(())
}
```

The builder returns a `GlyphRef` that you can reuse across connections. Use `map.glyph("a")` or `map.arc("arc1")` to inspect elements, including those inside groups. Use `glyph.port("p.in")` to find a port.

## JavaScript

The [npm package](https://www.npmjs.com/package/libsbgn-wasm) includes WebAssembly and TypeScript declarations. Initialize the engine once, then reuse it. Save the example as `map.mjs` and run `node map.mjs`.

```js
import {ArcClass, GlyphClass, createLibSbgn} from "libsbgn-wasm";

const sbgn = await createLibSbgn();
const m = sbgn.mapBuilder("conversion");
const a = m.glyph("a", GlyphClass.SIMPLE_CHEMICAL, {label: "A", x: 40, y: 50});
const p = m.process("p", {x: 150, y: 50});
const b = m.glyph("b", GlyphClass.SIMPLE_CHEMICAL, {label: "B", x: 260, y: 50});
m.connect(a, p, ArcClass.CONSUMPTION);
m.connect(p, b, ArcClass.PRODUCTION);
const doc = m.build();

const product = sbgn.getById(doc, "b");
if (product && "label" in product && product.label) product.label.text = "Product";
const xml = sbgn.write(doc);
console.log(sbgn.validate(xml));
```

`getById` returns the original object or `undefined`. Use `sbgn.renderSvg(doc)` for an SVG string and `sbgn.renderPng(doc)` for a `Uint8Array`. For native browser modules, serve the package's `.mjs` files alongside its `runtime/` directory and import from the URL of `index.mjs`.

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
