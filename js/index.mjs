export class SbgnError extends Error {
  constructor(message) {
    super(message);
    this.name = "SbgnError";
  }
}

async function compile(source) {
  if (source instanceof WebAssembly.Module) return source;
  if (source instanceof URL && source.protocol === "file:") {
    const fs = "node:fs/promises";
    source = await (await import(/* @vite-ignore */ fs)).readFile(source);
  } else if (source instanceof URL || typeof source === "string") {
    const response = await fetch(source);
    if (!response.ok) throw new Error(`Cannot load libsbgn WASM (HTTP ${response.status})`);
    source = await response.arrayBuffer();
  }
  return WebAssembly.compile(source);
}

export async function createLibSbgn(source = new URL("./runtime/libsbgn-core.wasm", import.meta.url)) {
  const module = await compile(source);
  if (WebAssembly.Module.imports(module).length) throw new Error("Expected an import-free WASM module");
  const { exports: api } = await WebAssembly.instantiate(module);
  if (!(api.memory instanceof WebAssembly.Memory) ||
      !["sbgn_abi_version", "sbgn_request_limit", "sbgn_alloc", "sbgn_run", "sbgn_render", "sbgn_output", "sbgn_release"]
        .every(name => typeof api[name] === "function") ||
      api.sbgn_abi_version() !== 1) {
    throw new Error("Unsupported libsbgn WASM ABI");
  }

  const encoder = new TextEncoder();
  const decoder = new TextDecoder("utf-8", { fatal: true });
  const limit = api.sbgn_request_limit();
  function encode(payload) {
    const json = JSON.stringify(payload, (_, value) => {
      if (typeof value === "number" && !Number.isFinite(value)) {
        throw new TypeError("SBGN input must contain finite JSON numbers");
      }
      return value;
    });
    if (!json) throw new TypeError("Expected a JSON request");
    return json;
  }
  function run(payload) {
    const response = JSON.parse(request(encode(payload)));
    if (!response.ok) throw new SbgnError(response.error);
    return response.result;
  }

  // Pyodide uses the native JSON interface directly to avoid extra conversions.
  const request = json => call(json, false);
  const renderBytes = json => call(json, true);
  function call(json, binary) {
    if (typeof json !== "string") throw new TypeError("Expected JSON text");
    if (json.length > limit) throw new RangeError("SBGN request too large");
    const bytes = encoder.encode(json);
    if (bytes.length > limit) throw new RangeError("SBGN request too large");
    const pointer = api.sbgn_alloc(bytes.length) >>> 0;
    if (!pointer) throw new RangeError("Cannot allocate SBGN request");
    try {
      new Uint8Array(api.memory.buffer, pointer, bytes.length).set(bytes);
      const length = binary ? api.sbgn_render() : api.sbgn_run();
      if (!length) throw new Error("SBGN request failed");
      // Running the engine may grow memory and detach the input view.
      const output = new Uint8Array(api.memory.buffer, api.sbgn_output() >>> 0, Math.abs(length));
      if (length < 0) throw new SbgnError(decoder.decode(output));
      return binary ? output.slice() : decoder.decode(output);
    } finally {
      api.sbgn_release();
    }
  }

  function mapBuilder(id, language = "PD") {
    const steps = [];
    return {
      glyph(id, kind, {label, x, y, width, height}) {
        steps.push({type: "glyph", id, kind, label, x, y, size: {width, height}});
        return this;
      },
      process(id, {x, y}) {
        return this.glyph(id, "process", {x, y});
      },
      connect(source, target, kind, id) {
        steps.push({type: "connect", source, target, kind, id});
        return this;
      },
      build() {
        return run({op: "build", id, language, steps});
      },
    };
  }

  return Object.freeze({
    mapBuilder,
    request,
    renderBytes,
    renderSvg: (document, options = {}) => decoder.decode(renderBytes(encode({document, options, format: "svg"}))),
    renderPng: (document, options = {}) => renderBytes(encode({document, options, format: "png"})),
    run,
    newDocument: (id, language) => run({op: "new_document", id, language}),
    mapLanguage: ({version, language}) => run({op: "language_of", version, language}),
    renderFromExtension: extensions => run({op: "render_from_extension", extensions}),
    read: xml => run({op: "read", xml}),
    write: document => run({op: "write", document}),
    validate: xml => run({op: "validate", xml}),
    validateSchema: xml => run({op: "validate_schema", xml}),
    validateSchematron: xml => run({op: "validate_schematron", xml}),
    validateRender: xml => run({op: "validate_render", xml}),
    check: xml => run({op: "check", xml}),
    specifications: () => run({op: "specifications"}),
    upconvert: xml => run({op: "upconvert", xml}),
    readRender: xml => run({op: "read_render", xml}),
    writeRender: document => run({op: "write_render", document}),
  });
}
