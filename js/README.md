# libsbgn-wasm

Use the Rust SBGN-ML engine in Node or in a browser. Each instance has its own
memory. The WebAssembly module requires no imports or external services.

```js
import {createLibSbgn} from "./index.mjs";

const sbgn = await createLibSbgn();
const map = sbgn.mapBuilder("conversion", "PD")
  .glyph("a", "simple chemical", {label: "Glucose", x: 40, y: 50})
  .process("p", {x: 150, y: 50})
  .glyph("b", "simple chemical", {label: "Product", x: 260, y: 50})
  .connect("a", "p", "consumption")
  .connect("p", "b", "production");
const xml = sbgn.write(map.build());
const document = sbgn.read(xml);
document.maps[0].glyphs[0].label.text = "Fructose";
console.log(sbgn.write(document));
console.log(sbgn.validate(xml));
```

Serve `index.mjs` alongside `runtime/libsbgn-core.wasm`, or pass a URL, bytes or
a compiled WebAssembly module to `createLibSbgn`. The methods are synchronous
once the factory resolves. Requests are limited to 64 MiB of UTF-8 JSON.
Reading malformed XML throws `SbgnError`. Validation returns findings with
severity, code, message, element ID and one-based source coordinates.

- `validate` checks the schema, language, geometry and references. Run `validateSchema` or
  `check` for one set and `validateSchematron` for the separate basic rules.
- `newDocument("m", "PD")` starts a versioned map. `mapLanguage(map)` resolves the language.
- `specifications()` lists versions and language vocabularies.
- `renderFromExtension(map.extensions ?? [])` extracts style data.
- `upconvert(xml)` updates older namespaces.
- `readRender`, `writeRender` and `validateRender` handle Render extension XML.
- [Type declarations](index.d.mts) describe the data model.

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
