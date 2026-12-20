# API reference

The API reference is generated from the docstrings of the package.

## The SBGN bindings

The python bindings of the SBGN-ML schemas, generated with [xsdata](https://github.com/tefra/xsdata), see [SBGN maps](../maps.md). The classes mirror the schemas, so the SBGN specifications are the reference for what an element means.

| module | description |
| --- | --- |
| [sbgn](sbgn.md) | maps, glyphs, arcs and their classes |
| [render](render.md) | colors, gradients and styles of a map |

## Working with SBGN documents

| module | description |
| --- | --- |
| [core](core.md) | dictionary API shared by Python and Pyodide |
| [io](io.md) | reading and writing of SBGN documents |
| [specification](specification.md) | versions and vocabularies of the SBGN specifications, the checks beyond the schema |
| [validator](validator.md) | validation against the schema and the SBGN specifications |
| [schematron](schematron.md) | validation against the schematron rules of the SBGN languages |
| [rendering](rendering.md) | local SVG and PNG rendering |
| [image](image.md) | save a local PNG or SVG with `render_sbgn` |

## Output of the package

| module | description |
| --- | --- |
| [console](console.md) | shared rich console for scripts and examples |
| [log](log.md) | logging of the package |
