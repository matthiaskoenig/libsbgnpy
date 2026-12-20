# Installation

`libsbgnpy` requires python >= 3.11.5 and is available from [pypi](https://pypi.python.org/pypi/libsbgnpy).

## With uv

[uv](https://docs.astral.sh/uv/) is the recommended way to install the package. In a project it is added as a dependency, which resolves and locks it together with the rest of the environment:

```bash
uv add libsbgnpy
```

Into an existing virtual environment it is installed through the pip interface of uv:

```bash
uv venv
uv pip install libsbgnpy
```

## With pip

```bash
pip install libsbgnpy
```

## Development version

The current state of the `develop` branch is installed directly from GitHub:

```bash
uv add "libsbgnpy @ git+https://github.com/matthiaskoenig/libsbgnpy.git@develop"
```

or, with pip,

```bash
pip install git+https://github.com/matthiaskoenig/libsbgnpy.git@develop
```

To work on the repository itself, with the test and documentation tooling, see [Development](development.md).

## Dependencies

Platform wheels include the Rust engine. A source build, including a Git checkout, requires Rust 1.90 or later with Cargo. The Python compatibility API uses xsdata dataclasses and lxml for wildcard XML and legacy parsing. Since 0.10.0, libsbgnpy draws PNG and SVG images locally with Rust. Rich formats example output. The browser [scratchpad](pyodide.md) runs without a local installation.

## Logging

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
