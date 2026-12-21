import {syntaxTree} from "@codemirror/language";
import {ArcClass, GlyphClass, MapLanguage} from "./vocabulary.mjs";

const enums = {ArcClass, GlyphClass, MapLanguage};
const methods = {
  glyph: "(id, kind, label, x=…, y=…)",
  process: "(id, x=…, y=…)",
  connect: "(source, target, kind, id=…)",
  build: "()",
};
const core = [
  ...Object.keys(enums).map(label => ({label, type: "enum"})),
  ...["GLYPH_CLASSES", "ARC_CLASSES"].map(label => ({label, type: "constant"})),
  {label: "MapBuilder", type: "class", detail: "(id, language='PD')"},
  ...["read", "write", "get_by_id", "new_document", "map_language", "specifications",
    "validate", "validate_schema", "validate_schematron", "check", "upconvert",
    "read_render", "write_render", "render_from_extension", "validate_render",
    "render_svg", "render_png"].map(label => ({label, type: "function"})),
];

function members(name, code) {
  if (name === "core") return core;
  if (Object.hasOwn(enums, name)) {
    return Object.keys(enums[name]).map(label => ({label, type: "constant"}));
  }
  const assignment = new RegExp(`^\\s*${name}\\s*=\\s*(?:\\w+\\.)?(MapBuilder|glyph|process|connect)\\s*\\(`, "m");
  const kind = code.match(assignment)?.[1];
  if (!kind) return null;
  if (kind === "MapBuilder") {
    return Object.entries(methods).map(([label, detail]) => ({label, detail, type: "method"}));
  }
  const fields = kind === "connect" ? ["source", "target"] : ["label", "x", "y", "width", "height"];
  return ["id", "kind", ...fields].map(label => ({label, type: "property"}));
}

// Complete the code being typed, even when it cannot yet run in the worker.
export function sbgnCompletion(context) {
  const {state, pos} = context;
  const line = state.sliceDoc(state.doc.lineAt(pos).from, pos);
  const token = syntaxTree(state).resolveInner(pos, -1).name;
  if (token === "Comment") return null;
  const importing = line.match(/^\s*from libsbgnpy import (?:\w+,\s*)*(\w*)$/);
  if (importing) {
    return {from: pos - importing[1].length, options: [
      ...core, {label: "core", type: "namespace"}, {label: "rendering", type: "namespace"},
      {label: "render_sbgn", type: "function"},
    ]};
  }
  const quoted = line.match(/\b(glyph|connect|get_by_id|MapBuilder)\(([^()]*)["']([^"']*)$/);
  if (quoted) {
    const [, call, before, prefix] = quoted;
    const argument = before.split(",").length - 1;
    let values;
    if (call === "glyph" && argument === 1) values = Object.values(GlyphClass);
    else if (call === "connect" && argument === 2) values = Object.values(ArcClass);
    else if (call === "MapBuilder" && argument === 1) values = ["PD", "AF", "ER"];
    else if ((call === "connect" && argument < 2) || (call === "get_by_id" && argument === 1)) {
      const code = state.sliceDoc(0, state.doc.lineAt(pos).from);
      values = [...new Set(Array.from(code.matchAll(/\.(?:glyph|process)\(\s*["']([^"']+)["']/g), m => m[1]))];
    }
    if (values?.length) return {from: pos - prefix.length, options: values.map(label => ({label, type: "text"}))};
  }
  if (token === "String") return null;
  const match = line.match(/\b([a-zA-Z_]\w*)\.(\w*)$/);
  if (!match) return null;
  const options = members(match[1], state.sliceDoc(0, pos));
  return options && {from: pos - match[2].length, options, validFor: /^\w*$/};
}
