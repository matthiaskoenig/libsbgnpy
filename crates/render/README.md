# libsbgn-render

Draw Process Description, Activity Flow and Entity Relationship maps as SVG and PNG using the coordinates in an SBGN-ML document. The same renderer runs in Rust, the Python extension and WebAssembly.

Install both crates with Rust 1.90 or later. [libsbgn-core](https://docs.rs/libsbgn-core/) provides the document model and [libsbgn-render](https://docs.rs/libsbgn-render/) draws it.

```sh
cargo add libsbgn-core libsbgn-render
```

```rust
use libsbgn_core::MapBuilder;
use libsbgn_render::{Renderer, Style, Theme};

fn main() -> Result<(), String> {
    let mut m = MapBuilder::new("activity", "AF")?;
    m.glyph("a", "biological activity", "Signal", 50., 30.)?;
    m.glyph("b", "biological activity", "Response", 230., 30.)?;
    m.connect("a", "b", "positive influence")?;
    let doc = m.build();

    let renderer = Renderer::new()
        .theme(Theme::Publication)
        .style("a", Style { fill: Some("#e7f2ff".into()), ..Style::default() })
        .padding(20.);
    let svg = renderer.render_svg(&doc)?;
    let png = renderer.width(800).render_png(&doc)?;
    assert!(svg.contains("Response"));
    assert!(png.starts_with(b"\x89PNG"));
    Ok(())
}
```

By default the renderer draws the first map. Use `.map_id("id")` to select another map, or call `render_map(&map)` to draw an individual map as SVG. Rendering does not perform validation or layout.

Themes provide defaults. Embedded Render colors, linear gradients and styles override them. Use `.style(selector, style)` for per-export overrides, with selectors in increasing order of specificity from `*` through `glyph` or `arc`, class name, ID, and `#id`.

SVG labels remain text. PNG uses the bundled DejaVu Sans regular font and does not search the host or download resources. Use `.background("transparent")` to omit the canvas. Width takes priority over scale. PNG dimensions are limited to 16,384 pixels per side and 16,777,216 pixels overall.

## License

The renderer is an independent MIT implementation. DejaVu Sans carries the accompanying Bitstream Vera license in `assets/LICENSE-DejaVu.txt`. See `assets/THIRD-PARTY.txt` for dependency notices.
