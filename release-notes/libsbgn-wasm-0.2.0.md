# libsbgn-wasm 0.2.0

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/matthiaskoenig/libsbgnpy/libsbgn-wasm-0.2.0/docs/images/brand/mark-dark.svg">
  <img src="https://raw.githubusercontent.com/matthiaskoenig/libsbgnpy/libsbgn-wasm-0.2.0/docs/images/brand/mark.svg" alt="libsbgnpy" width="36">
</picture>

Install with `npm install libsbgn-wasm@0.2.0`. The [JavaScript example](https://matthiaskoenig.github.io/libsbgnpy/core/#javascript) runs in Node.js and the browser.

## 🧩 Build maps with objects

- Import `MapLanguage`, `GlyphClass` and `ArcClass` from `libsbgn-wasm`. The package includes TypeScript declarations for the names and values.
- Keep the objects returned by `glyph`, `process` and `connect`. Mix objects and IDs in calls such as `m.connect(substrate, "p", ArcClass.CONSUMPTION)`. Edit the objects and call `build()` again to recompute geometry.

## 🔎 Edit by ID

Use `m.getById("a")` on the builder or `sbgn.getById(doc, "a")` on a document. The document search includes nested glyphs, ports and interaction groups. A missing ID returns `undefined`.

## 🔧 Upgrading from 0.1.0

Chains and string arguments still work. Creation methods now return the new object instead of the builder itself. When serving browser modules directly, copy `vocabulary.mjs` alongside `index.mjs` and the `runtime/` directory.
