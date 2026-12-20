// Treat everything from the Python worker as untrusted. Rebuild only the
// renderer's geometry and text, even when exporting a standalone SVG.
const ns = "http://www.w3.org/2000/svg";
const tags = new Set([
  "svg", "g", "defs", "linearGradient", "stop", "clipPath", "ellipse", "path",
  "circle", "rect", "text", "tspan", "title", "line", "polygon", "polyline",
]);
const attributes = new Set([
  "viewBox", "width", "height", "x", "y", "x1", "x2", "y1", "y2", "cx", "cy",
  "rx", "ry", "r", "dx", "dy", "points", "d", "transform", "opacity", "offset",
  "gradientUnits", "gradientTransform", "fill-rule", "fill-opacity", "stroke-width",
  "stroke-linecap", "stroke-linejoin", "stroke-dasharray", "stroke-opacity",
  "stroke-dashoffset", "stroke-miterlimit", "stop-opacity", "text-anchor", "font-size",
  "font-family", "font-style", "font-weight", "dominant-baseline", "alignment-baseline",
  "textLength", "lengthAdjust", "data-sbgn-id", "data-sbgn-class",
]);
let serial = 0;

export function safeSvg(source) {
  const root = new DOMParser().parseFromString(source, "image/svg+xml").documentElement;
  if (root.localName !== "svg" || root.namespaceURI !== ns) throw new Error("Invalid SVG.");
  const prefix = "sbgn-preview-" + ++serial + "-";

  function copy(node) {
    if (node.nodeType === Node.TEXT_NODE) return document.createTextNode(node.data);
    if (node.namespaceURI !== ns || !tags.has(node.localName)) return null;
    const element = document.createElementNS(ns, node.localName);
    for (const {name, value} of node.attributes) {
      if (attributes.has(name)) {
        element.setAttribute(name, value);
      } else if (name === "id" && /^[\w.-]+$/.test(value)) {
        element.id = prefix + value;
      } else if (["fill", "stroke", "stop-color", "clip-path"].includes(name)) {
        const ref = /^url\(#([\w.-]+)\)$/.exec(value);
        if (ref) element.setAttribute(name, `url(#${prefix}${ref[1]})`);
        else if (/^(?:#[\da-f]{3,8}|[a-z]+|rgba?\([\d.,% ]+\))$/i.test(value)) {
          element.setAttribute(name, value);
        }
      }
    }
    for (const child of node.childNodes) {
      const safe = copy(child);
      if (safe) element.append(safe);
    }
    return element;
  }
  const svg = copy(root);
  if (!(svg.viewBox.baseVal.width > 0 && svg.viewBox.baseVal.height > 0)) {
    throw new Error("No drawable area in this map.");
  }
  return svg;
}
