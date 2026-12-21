---
hide:
  - toc
---

# Browser scratchpad

Choose a map from the [gallery](gallery.md) and select **Open in scratchpad** to work with its SBGN-ML.

Choose **Activity flow** and change `Signal` to `Stimulus`. With **Live** enabled, the preview and SBGN-ML update as you type. The first run downloads Python and the Rust engine.

<div><sbgn-scratchpad></sbgn-scratchpad></div>

## Code completion

Type `m.` after creating a map builder, or type `GlyphClass.` or `ArcClass.` to see the available values. Press **Ctrl+Space** to open suggestions, use the arrow keys to select one and press **Enter** or **Tab** to insert it. **Escape** closes the list.

Try **Edit a label** to find a glyph by ID. To edit an uploaded file, select a glyph in **Preview**, copy its ID and use `core.get_by_id(doc, "your_id")`.

## Inspect a map

The preview shows the first map by default. Pass `map_id` to a render call to display another map. Select a glyph or arc in **Preview** to see its identifier, class and label. Drag the map to pan. Use **+** and **−** to zoom, or hold Ctrl or Command while scrolling over the map. **Fit** restores the full map. With the preview focused, use the arrow keys to pan and Home to fit.

Switch the map theme to **Publication**, **Light**, **Dark** or **Colorful** without running Python again. A new theme or a manual run fits the map to the preview. Live edits keep your zoom and pan while the map bounds stay the same.

Choose **SVG** for a vector image or **PNG** for a raster image. PNG downloads use twice the map resolution unless you specify a width or scale. Both downloads use the selected theme and include the entire map, independent of the current selection and zoom.

Choose **Local rendering** and change the enzyme label or its `fill` color.
The preview shows the document and options from the last successful render call in
the current run, including `render_sbgn`, `rendering.save`, `core.render_svg` and
`core.render_png`. Python paths are inside the browser's virtual file system.
Use the download buttons to keep a copy on your computer.

You can also render directly from Python. In **Activity flow**, append these lines and open **Console** to check the output sizes.

```python
from libsbgnpy import core

svg = core.render_svg(doc, theme="publication")
png = core.render_png(doc, scale=2)
print(len(svg), "SVG characters,", len(png), "PNG bytes")
```

## Explore the examples

- In **Process description**, move the process by changing its `x` coordinate. Inspect the ports and arc endpoints in **SBGN-ML**.
- In **Entity relationship**, change the color of the ligand. The gradient is part of the SBGN-ML file and travels with the map.
- In **Find a validation error**, replace `chemical` with `simple chemical`. The **Findings** tab shows schema and language checks on each run. **Compare checks** shows how to run the separate Schematron rules in Python.
- In **Console**, inspect `print()` output and tracebacks.

Each run starts with a fresh Python namespace. **Reset** restores the selected example. You can switch between examples without losing edits. Choose **Full screen** for a larger workspace and press Escape to return.

Turn off **Live** before pasting code you want to review. Run it with **Run**, **Ctrl+Enter** or **Command+Enter** on macOS. **Stop** terminates the worker, even during a loop.

## Open and save a map

**Open file** adds a local SBGN-ML file to the example list. Each run starts with the original file contents in `xml`. The scratchpad uses the last rendered document, then falls back to `doc` or the current `xml` string. The preview, SBGN-ML, and validation results use the same document. Styling overrides affect only the images. **Save SBGN-ML** downloads the latest successful result. Indentation added for display does not change the download.

The examples process your file locally. Only run code you trust. Python running in the worker can make network requests.

## How it works

[Pyodide](https://pyodide.org/) runs the dictionary API from
`libsbgnpy.core` in a Web Worker. The browser exposes these functions directly
under `libsbgnpy`. They call the same Rust engine as the JavaScript package
through WebAssembly. File paths on your computer and the native Python
extension are unavailable in the browser.

The site serves [Pyodide](https://github.com/pyodide/pyodide)
([MPL 2.0](https://www.mozilla.org/MPL/2.0/)),
[CPython](https://docs.python.org/3.14/license.html) and the
[editor dependencies](playground/runtime/editor-licenses.txt).
