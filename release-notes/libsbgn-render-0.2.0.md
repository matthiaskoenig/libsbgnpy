# libsbgn-render 0.2.0

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/matthiaskoenig/libsbgnpy/libsbgn-render-0.2.0/docs/images/brand/mark-dark.svg">
  <img src="https://raw.githubusercontent.com/matthiaskoenig/libsbgnpy/libsbgn-render-0.2.0/docs/images/brand/mark.svg" alt="libsbgnpy" width="36">
</picture>

Install the matching crates with `cargo add libsbgn-core@0.2.0 libsbgn-render@0.2.0`.

## 🎨 Render edited maps

- The MIT-licensed renderer now accepts the document model from libsbgn-core 0.2.0. Find a glyph by ID, update its label and pass the same document to `Renderer::render_svg` or `Renderer::render_png`.
- The [rendering guide](https://matthiaskoenig.github.io/libsbgnpy/images/) covers themes, colors and image size. The [gallery](https://matthiaskoenig.github.io/libsbgnpy/gallery/) shows the renderer on all three SBGN languages.

## 🔧 Upgrading from 0.1.0

Upgrade both crates together. The rendering API is unchanged. The renderer uses the coordinates in the document and the bundled DejaVu Sans font for PNG output.
