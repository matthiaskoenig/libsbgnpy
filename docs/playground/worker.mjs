import {loadPyodide} from "./runtime/pyodide.mjs";
import {createLibSbgn} from "./runtime/index.mjs";

async function start() {
  const base = new URL("./runtime/", import.meta.url);
  const [py, core, ...modules] = await Promise.all([
    loadPyodide({indexURL: base.href}),
    createLibSbgn(),
    ...["_lookup.py", "sbgn.py", "core.py", "image.py", "rendering.py"].map(async name => {
      const source = await fetch(new URL(name, base));
      if (!source.ok) throw new Error(`Cannot load ${name} (HTTP ${source.status})`);
      return [name, await source.text()];
    }),
  ]);
  py.registerJsModule("_libsbgn_wasm", {
    request: core.request,
    render(json) {
      const bytes = core.renderBytes(json);
      // Capture the exact map and options at draw time, regardless of the
      // user's variable names. Failed renders never become preview candidates.
      lastRender = JSON.parse(json);
      return bytes;
    },
  });
  const dir = py.runPython("__import__('sysconfig').get_path('purelib')") + "/libsbgnpy";
  py.FS.mkdirTree(dir);
  py.FS.writeFile(dir + "/_native.py", "from _libsbgn_wasm import request, render");
  for (const [name, source] of modules) py.FS.writeFile(dir + "/" + name, source);
  py.FS.writeFile(dir + "/__init__.py", "from .core import *\nfrom .image import render_sbgn, RenderError");
  return {py, core};
}

let runtime, rendered, lastRender;
self.onmessage = async ({data, ports}) => {
  const [reply] = ports;
  if (data.format) {
    try {
      const options = {...rendered.options, theme: data.theme};
      if (data.format === "png") {
        const png = runtime.core.renderPng(rendered.document, {scale: 2, ...options});
        reply.postMessage({png}, [png.buffer]);
      } else {
        reply.postMessage({svg: runtime.core.renderSvg(rendered.document, options)});
      }
    } catch (error) {
      reply.postMessage({error: error.message});
    }
    return;
  }
  rendered = lastRender = undefined;
  const lines = [];
  let error, xml, findings, svg, previewError;
  try {
    const {py: python, core} = runtime ??= await start();
    reply.postMessage({status: "Running…"});
    const capture = {batched: line => lines.push(line)};
    python.setStdout(capture);
    python.setStderr(capture);
    const globals = python.toPy({xml: data.xml});
    try {
      const result = await python.runPythonAsync(data.code, {globals});
      result?.destroy?.();
      xml = lastRender ? core.write(lastRender.document) : python.runPython(globals.has("doc")
        ? "from libsbgnpy import core\ncore.write(doc)" : "xml", {globals});
      if (typeof xml !== "string") {
        xml?.destroy?.();
        throw new TypeError("Expected an SBGN-ML string in xml.");
      }
      findings = core.validate(xml);
      // A malformed map should still have its XML and diagnostics available.
      try {
        rendered = lastRender ?? {document: core.read(xml), options: {}};
        svg = core.renderSvg(rendered.document, {theme: data.theme, ...rendered.options});
      } catch (e) {
        previewError = e.message || String(e);
      }
    } finally {
      globals.destroy();
    }
  } catch (e) {
    error = e.message || String(e);
  }
  reply.postMessage({output: lines.join("\n"), error, xml: error ? undefined : xml,
    findings, svg, previewError, theme: rendered?.options.theme});
};
