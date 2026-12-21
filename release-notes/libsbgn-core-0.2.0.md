# libsbgn-core 0.2.0

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/matthiaskoenig/libsbgnpy/libsbgn-core-0.2.0/docs/images/brand/mark-dark.svg">
  <img src="https://raw.githubusercontent.com/matthiaskoenig/libsbgnpy/libsbgn-core-0.2.0/docs/images/brand/mark.svg" alt="libsbgnpy" width="36">
</picture>

Install with `cargo add libsbgn-core@0.2.0`. See the [Rust example](https://matthiaskoenig.github.io/libsbgnpy/core/#rust) and [API reference](https://docs.rs/libsbgn-core/0.2.0/).

## 🧩 Create and connect glyphs

- Choose a language and classes with `MapLanguage`, `GlyphClass` and `ArcClass`. String arguments still work.
- Pass glyph references and string IDs together, for example `m.connect(&substrate, "p", ArcClass::Consumption)?`.

## 🔎 Edit by ID

- Find maps, glyphs, arcs and ports with `map`, `glyph`, `arc` and `port`. The corresponding `_mut` methods let you edit the object in place. Glyph lookup includes nested glyphs, arc decorations and interaction groups.
- Numeric indexing and the existing document model remain available.

## 🔧 Upgrading from 0.1.0

Builder methods no longer return `&mut MapBuilder`. Call them on separate lines. `glyph`, `place` and `process` return a `GlyphRef` on success. `connect` and `connect_as` return a reference to the created arc. Upgrade `libsbgn-render` to 0.2.0 if you draw the resulting documents.
