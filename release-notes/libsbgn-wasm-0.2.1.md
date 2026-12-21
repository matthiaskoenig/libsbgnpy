# libsbgn-wasm 0.2.1

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/matthiaskoenig/libsbgnpy/libsbgn-wasm-0.2.1/docs/images/brand/mark-dark.svg">
  <img src="https://raw.githubusercontent.com/matthiaskoenig/libsbgnpy/libsbgn-wasm-0.2.1/docs/images/brand/mark.svg" alt="libsbgnpy" width="36">
</picture>

Install with `npm install libsbgn-wasm@0.2.1`. The [JavaScript example](https://matthiaskoenig.github.io/libsbgnpy/core/#javascript) runs in Node.js and the browser.

## Check map language after building

The map builder now accepts recognized SBGN classes from other languages. Run `sbgn.check(sbgn.write(doc))` or `sbgn.validate(sbgn.write(doc))` to see every `class.language` error, including the element ID, the map language and the languages that support the class. The builder still rejects unknown class names.
