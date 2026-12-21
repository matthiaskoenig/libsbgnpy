# libsbgn-core

Create, edit and validate [Systems Biology Graphical Notation](https://sbgn.github.io/) maps in Rust. This crate powers [libsbgnpy](https://github.com/matthiaskoenig/libsbgnpy) and its WebAssembly bindings. It has no native XML dependency and does not access the network.

```sh
cargo add libsbgn-core
```

## Create a process description

```rust
use libsbgn_core::{ArcClass, GlyphClass, MapBuilder, read, validate, validate_schematron, write};

fn main() -> Result<(), String> {
    let mut m = MapBuilder::new("conversion", "PD")?;
    let a = m.glyph("a", GlyphClass::SimpleChemical, "A", 40., 50.)?;
    let p = m.process("p", 150., 50.)?;
    let b = m.glyph("b", GlyphClass::SimpleChemical, "B", 260., 50.)?;
    m.connect(&a, &p, ArcClass::Consumption)?;
    m.connect(&p, &b, ArcClass::Production)?;

    let xml = write(&m.build())?;
    assert!(validate(&xml).is_empty());
    assert!(validate_schematron(&xml).is_empty());

    let mut doc = read(&xml)?;
    doc.map_mut("conversion").unwrap().glyph_mut(&b.id).unwrap().set_label("Product");
    println!("{}", write(&doc)?);
    Ok(())
}
```

The builder accepts PD, AF and ER. Coordinates are centers. It sizes glyphs, creates horizontal process ports and connects straight arcs. Use the owned document model for custom bounding boxes, nested glyphs, groups, notes, extension fragments and Bézier controls.

## Read and validate

- `read_file` decodes the BOM or XML encoding declaration. `read` accepts decoded text. Both accept SBGN-ML 0.1, 0.2 and 0.3. The writer emits 0.3.
- `validate` checks the bundled schema, language, geometry and references. `validate_schema` checks only structure. Each finding includes a code, severity, element ID where available and source coordinates.
- `validate_schematron` implements libSBGN's basic phase separately for each map. Older rules can flag legitimate newer constructs. See the [rule audit](https://matthiaskoenig.github.io/libsbgnpy/schematron-triage/).
- `specifications` provides version identifiers, languages, publication metadata and class vocabularies. `render_from_extension` reads styles. There is no image renderer.

The model reader rejects DTDs, non-finite coordinates and XML nesting deeper than 64 levels. The bundled validation profiles are specific to SBGN. XML formatting is normalized during serialization.

## License

The Rust code is MIT licensed. The bundled schemas and rule files are distributed under Apache-2.0. Their source, modifications and license notice are in `src/libsbgnpy/schema/`.
