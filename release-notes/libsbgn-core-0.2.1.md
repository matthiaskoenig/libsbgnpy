# libsbgn-core 0.2.1

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/matthiaskoenig/libsbgnpy/libsbgn-core-0.2.1/docs/images/brand/mark-dark.svg">
  <img src="https://raw.githubusercontent.com/matthiaskoenig/libsbgnpy/libsbgn-core-0.2.1/docs/images/brand/mark.svg" alt="libsbgnpy" width="36">
</picture>

Install with `cargo add libsbgn-core@0.2.1`. See the [Rust example](https://matthiaskoenig.github.io/libsbgnpy/core/#rust) and [API reference](https://docs.rs/libsbgn-core/0.2.1/).

## Check map language after building

`MapBuilder` accepts recognized SBGN classes across languages. Pass the serialized map to `check` or `validate` to collect all `class.language` errors. Each finding identifies the affected element, the map language and the languages that support its class. The builder still rejects unknown class names.
