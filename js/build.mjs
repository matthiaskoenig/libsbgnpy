import {execFileSync} from "node:child_process";
import {copyFileSync, mkdirSync, readFileSync} from "node:fs";
import {resolve} from "node:path";
import {fileURLToPath} from "node:url";
import {createLibSbgn} from "./index.mjs";

const root = fileURLToPath(new URL("../", import.meta.url));
const target = "wasm32-unknown-unknown";
execFileSync("cargo", [
  "build", "--locked", "--quiet", "-p", "libsbgn-wasm", "--release", "--target", target,
], {cwd: root, stdio: "inherit"});

const wasm = resolve(root, process.env.CARGO_TARGET_DIR || "target",
  target, "release", "libsbgn_wasm.wasm");
await createLibSbgn(readFileSync(wasm));
const runtime = resolve(root, "js/runtime");
mkdirSync(runtime, {recursive: true});
copyFileSync(wasm, resolve(runtime, "libsbgn-core.wasm"));
copyFileSync(resolve(root, "LICENSE"), resolve(runtime, "LICENSE"));

// Keep the package standalone, with Python and its dependencies in the docs only.
const docs = resolve(root, "docs/playground/runtime");
mkdirSync(resolve(docs, "runtime"), {recursive: true});
for (const name of ["pyodide.mjs", "pyodide.asm.mjs", "pyodide.asm.wasm",
                    "pyodide-lock.json", "python_stdlib.zip"]) {
  copyFileSync(resolve(root, "js/node_modules/pyodide", name), resolve(docs, name));
}
for (const name of ["_lookup.py", "sbgn.py", "core.py", "image.py", "rendering.py"]) {
  copyFileSync(resolve(root, "src/libsbgnpy", name), resolve(docs, name));
}
for (const name of ["index.mjs", "vocabulary.mjs"]) {
  copyFileSync(resolve(root, "js", name), resolve(docs, name));
}
copyFileSync(wasm, resolve(docs, "runtime/libsbgn-core.wasm"));
copyFileSync(resolve(root, "LICENSE"), resolve(docs, "runtime/LICENSE"));
await import("./bundle.mjs");

for (const dir of [runtime, resolve(docs, "runtime")]) {
  for (const name of ["LICENSE-DejaVu.txt", "THIRD-PARTY.txt"]) {
    copyFileSync(resolve(root, "crates/render/assets", name), resolve(dir, name));
  }
  copyFileSync(resolve(root, "src/libsbgnpy/schema/LICENSE-libsbgn.txt"),
    resolve(dir, "LICENSE-libsbgn.txt"));
}
