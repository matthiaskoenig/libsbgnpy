# Draw a map locally

[libsbgnpy](installation.md) 0.10.0 includes `libsbgn-render`.
It draws Process Description, Activity Flow and Entity Relationship maps in Rust.
SVG and PNG export work offline. The renderer uses the coordinates in the document.
Browse the [map gallery](gallery.md) or try the [interactive preview](pyodide.md) to pan, zoom and inspect individual elements.

![Hexokinase reaction drawn with the colorful theme](images/hexokinase.svg)

## Python

```python
from libsbgnpy import core, rendering

m = core.MapBuilder("reaction")
m.glyph("a", "simple chemical", "A", x=40, y=50)
m.process("p", x=150, y=50)
m.glyph("b", "simple chemical", "B", x=260, y=50)
m.connect("a", "p", "consumption")
m.connect("p", "b", "production")
doc = m.build()

svg = rendering.svg(doc, theme="publication")
png = rendering.png(doc, scale=2)
rendering.save(doc, "reaction.svg", styles={"b": {"fill": "#f8c79e"}})
rendering.save(doc, "reaction.png", width=1200)
```

[`rendering`](api/rendering.md) accepts both dictionaries and `Sbgn` dataclasses.
The `render` module holds the existing Render extension dataclasses.
For dictionary operations in native Python and Pyodide, use `core.render_svg(doc)`
and `core.render_png(doc)`. The return values are a string and bytes respectively.

## Rust

Install the document model and renderer with `cargo add libsbgn-core libsbgn-render`.

```rust
use libsbgn_render::{Renderer, Theme};

fn draw(doc: &libsbgn_core::Document) -> Result<Vec<u8>, String> {
    Renderer::new().theme(Theme::Publication).width(1200).render_png(doc)
}
```

`render_svg` draws a document and `render_map` draws a single map as SVG.
The model and validation crate can still be used independently.

## JavaScript

Install the [WASM bindings](core.md#javascript) with `npm install libsbgn-wasm`.
The same calls work in Node.js and the browser.

```js
import {createLibSbgn} from "libsbgn-wasm";

const sbgn = await createLibSbgn();
const doc = sbgn.read(xml);
const svg = sbgn.renderSvg(doc, {theme: "colorful", padding: 20});
const png = sbgn.renderPng(doc, {width: 1200, background: "transparent"});
```

`png` is a `Uint8Array`. SVG groups expose the original element identifiers
and classes in `data-sbgn-id` and `data-sbgn-class`.

## Options and limits

- Draw the first map by default. Choose another by its `map_id` in Python, `mapId` in JavaScript or `.map_id("id")` in Rust.
- Set `theme` to `default`, `publication`, `light`, `dark` or `colorful`. The publication theme is monochrome. Embedded [Render styles](render.md) override the theme.
- Apply `styles` by `*`, `glyph` or `arc`, class name, ID, then `#id` in increasing priority. Each override changes only the supplied properties. Examples include `fill`, `stroke`, `stroke_width`, `dash`, `opacity`, `font_size` and `font_color`. Use hex colors or named colors. External paint URLs are rejected.
- Use `background="transparent"` for transparent output. Hollow arrowheads use an opaque interior for legibility.
- Padding defaults to 16 map units. Width in pixels overrides scale. PNG output is limited to 16,384 pixels per side and 16,777,216 pixels overall.
- SVG text remains selectable and uses the requested font when available. PNG uses the bundled DejaVu Sans regular face for consistent offline rendering. Letter shapes and weight can differ between a browser and the PNG.
- Labels can wrap or shrink within their boxes. The renderer honors ports, control points, nested glyphs, clone markers and arc groups. It does not compute a new layout. Unknown glyph classes fall back to rectangles, so [validate](validation.md) the map separately.

## Using render_sbgn

The existing [`render_sbgn`](api/image.md) function now uses the same local Rust renderer.
Both dictionary documents and generated Python dataclasses are accepted. For example,
from the repository root run

```python
from pathlib import Path
from libsbgnpy import read_sbgn_from_file, render_sbgn

sbgn = read_sbgn_from_file(Path("examples/sbgn/adh.sbgn"))
render_sbgn(sbgn, "adh.png", width=1200)
render_sbgn(sbgn, "adh.svg", theme="publication")
```

The suffix selects the output type. Existing calls with `file_format="png"` continue
to work, and `file_format="svg"` is supported. A mismatched suffix raises
`ValueError`. Both file APIs replace the destination atomically.

In 0.9.0, `render_sbgn` sent the document to a remote service. Since 0.10.0,
rendering runs locally without a network fallback. `RenderError` now
inherits from `ValueError` and describes a local rendering failure. It has no HTTP
request or response. Catch `OSError` for file system failures.

See [the ethanol example](https://github.com/matthiaskoenig/libsbgnpy/blob/develop/examples/ethanol.py)
for a map drawn in three stages, from glyphs through arcs to the final colors.
