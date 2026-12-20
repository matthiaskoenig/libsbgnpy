import {loadPyodide} from "./runtime/pyodide.mjs";
import {createLibSbgn} from "./runtime/index.mjs";

async function start() {
  const base = new URL("./runtime/", import.meta.url);
  const [py, core, source] = await Promise.all([
    loadPyodide({indexURL: base.href}),
    createLibSbgn(),
    fetch(new URL("core.py", base)),
  ]);
  if (!source.ok) throw new Error(`Cannot load libsbgnpy (HTTP ${source.status})`);
  py.registerJsModule("_libsbgn_wasm", {request: core.request});
  const dir = py.runPython("__import__('sysconfig').get_path('purelib')") + "/libsbgnpy";
  py.FS.mkdirTree(dir);
  py.FS.writeFile(dir + "/_native.py", "from _libsbgn_wasm import request");
  py.FS.writeFile(dir + "/core.py", await source.text());
  py.FS.writeFile(dir + "/__init__.py", "from .core import *");
  return {py, core};
}

let runtime;
self.onmessage = async ({data}) => {
  const lines = [];
  let error, xml, findings;
  try {
    const {py: python, core} = runtime ??= await start();
    postMessage({status: "Running…"});
    const capture = {batched: line => lines.push(line)};
    python.setStdout(capture);
    python.setStderr(capture);
    const globals = python.toPy({xml: data.xml});
    try {
      const result = await python.runPythonAsync(data.code, {globals});
      result?.destroy?.();
      xml = python.runPython(globals.has("doc")
        ? "from libsbgnpy import core\ncore.write(doc)" : "xml", {globals});
      if (typeof xml !== "string") {
        xml?.destroy?.();
        throw new TypeError("Expected an SBGN-ML string in xml.");
      }
      findings = core.validate(xml);
    } finally {
      globals.destroy();
    }
  } catch (e) {
    error = e.message || String(e);
  }
  postMessage({output: lines.join("\n"), error, xml: error ? undefined : xml, findings});
};
