# Installation

Choose a binding for the same SBGN-ML engine. All three support creating maps, reading and writing XML, validation and local rendering. See the [language examples](core.md) or try the [browser scratchpad](pyodide.md) without installing anything.

| Language | Install | Example |
| --- | --- | --- |
| Python | `uv add libsbgnpy` | [Build a map](core.md#python) |
| Rust | `cargo add libsbgn-core libsbgn-render` | [Use the typed model](core.md#rust) |
| JavaScript or TypeScript | `npm install libsbgn-wasm` | [Load WebAssembly](core.md#javascript) |

The [language examples](core.md) use the ID lookups, builder objects and enums in libsbgnpy 0.11.0, libsbgn-core 0.2.0 and libsbgn-wasm 0.2.0. You can also try them in the [Python scratchpad](pyodide.md).

## JavaScript and TypeScript

The [libsbgn-wasm](https://www.npmjs.com/package/libsbgn-wasm) package includes the WebAssembly engine, bundled font and TypeScript declarations. You can use it in Node.js or a browser without installing Rust.

```sh
npm install libsbgn-wasm
```

## Python

libsbgnpy 0.11.1 supports Python 3.12 through 3.15. For Python 3.11.5 or later in the 3.11 series, use [libsbgnpy 0.10.0](https://pypi.org/project/libsbgnpy/0.10.0/).

### With uv

[uv](https://docs.astral.sh/uv/) is the recommended way to install the package. In a project it is added as a dependency, which resolves and locks it together with the rest of the environment:

```bash
uv add libsbgnpy
```

Into an existing virtual environment it is installed through the pip interface of uv:

```bash
uv venv
uv pip install libsbgnpy
```

### With pip

```bash
pip install libsbgnpy
```

### Development version

The current state of the `develop` branch is installed directly from GitHub:

```bash
uv add "libsbgnpy @ git+https://github.com/matthiaskoenig/libsbgnpy.git@develop"
```

or, with pip,

```bash
pip install git+https://github.com/matthiaskoenig/libsbgnpy.git@develop
```

### Dependencies

Platform wheels include the Rust engine. A source build, including a Git checkout, requires Rust 1.90 or later with Cargo. The Python compatibility API uses xsdata dataclasses and lxml for wildcard XML and legacy parsing. Since 0.10.0, libsbgnpy draws PNG and SVG images locally with Rust. Rich formats example output. The browser [scratchpad](pyodide.md) runs without a local installation.

### Logging

`libsbgnpy` does not configure logging. It logs to loggers below the `libsbgnpy` logger and leaves handlers, levels and formatting to the application, so the messages of the package stay under your control:

```python
import logging

logging.basicConfig(level=logging.INFO)
logging.getLogger("libsbgnpy").setLevel(logging.WARNING)
```

For scripts and interactive work the rich output of the package can be turned on explicitly:

```python
from libsbgnpy import log

log.enable_rich_logging()
```
