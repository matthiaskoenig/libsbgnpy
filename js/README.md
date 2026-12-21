# libsbgn-wasm

Create, edit, validate and render SBGN-ML maps in Node.js or a browser.
The package includes the compiled Rust engine, TypeScript declarations and
a bundled font. It has no runtime dependencies.

## Install

```sh
npm install libsbgn-wasm
```

Save this example as `map.mjs` and run `node map.mjs`.

```js
import {ArcClass, GlyphClass, createLibSbgn} from "libsbgn-wasm";

const sbgn = await createLibSbgn();
const map = sbgn.mapBuilder("conversion");
const a = map.glyph("a", GlyphClass.SIMPLE_CHEMICAL, {label: "Glucose", x: 40, y: 50});
const p = map.process("p", {x: 150, y: 50});
const b = map.glyph("b", GlyphClass.SIMPLE_CHEMICAL, {label: "Product", x: 260, y: 50});
map.connect(a, p, ArcClass.CONSUMPTION);
map.connect(p, b, ArcClass.PRODUCTION);
const xml = sbgn.write(map.build());
const document = sbgn.read(xml);
const product = sbgn.getById(document, "b");
if (product && "label" in product && product.label) product.label.text = "Fructose";
console.log(sbgn.write(document));
console.log(sbgn.validate(sbgn.write(document)));
```

## Browser loading

With a bundler, keep the WASM asset relative to `index.mjs`. For native browser
modules, copy the `.mjs` modules and the `runtime/` directory from
`node_modules/libsbgn-wasm/` to the same public directory. Import
`createLibSbgn` from the served URL of `index.mjs` in a module script.
To host the binary separately, pass its URL, bytes or a compiled WebAssembly
module to `createLibSbgn`. Each instance has its own memory.

## API

The methods are synchronous once the factory resolves. Requests are limited to 64 MiB of UTF-8 JSON.
Reading malformed XML throws `SbgnError`. Validation returns findings with
severity, code, message, element ID and one-based source coordinates.

- `validate` checks the schema, language, geometry and references. Run `validateSchema` or
  `check` for one set and `validateSchematron` for the separate basic rules.
- `newDocument("m", "PD")` starts a versioned map. `mapLanguage(map)` resolves the language.
- `specifications()` lists versions and language vocabularies.
- `renderFromExtension(map.extensions ?? [])` extracts style data.
- `upconvert(xml)` updates older namespaces.
- `readRender`, `writeRender` and `validateRender` handle Render extension XML.
- [Type declarations](https://github.com/matthiaskoenig/libsbgnpy/blob/develop/js/index.d.mts) describe the data model.

## Draw a map

```js
const svg = sbgn.renderSvg(document, {theme: "publication"});
const png = sbgn.renderPng(document, {width: 1200, styles: {a: {fill: "#f8c79e"}}});
```

Both methods run locally in the same WASM module. SVG is a string and PNG is
a standalone `Uint8Array`. The first map is drawn unless you supply `mapId`.
Use `background: "transparent"` to omit the canvas. Redistribution should
include the license notices in `runtime/`.

## Build and test

From the repository root with Rust and Node.js 22 or newer installed, run

```sh
rustup target add wasm32-unknown-unknown
npm ci --prefix js
npm run build --prefix js
npm test --prefix js
```

The build also stages the Pyodide distribution, Python wrapper and editor
under `docs/playground/runtime/`. Build and serve the docs after this step.
To exercise the examples in Chromium, run the following against the local site.

```sh
js/node_modules/.bin/playwright-core install chromium
SCRATCHPAD_URL=http://127.0.0.1:8000/pyodide/ npm run test:browser --prefix js
```

Set `CHROMIUM` to an existing Chromium executable to skip the install.
