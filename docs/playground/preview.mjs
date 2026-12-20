import {safeSvg} from "./svg.mjs";

export function download(data, type, filename) {
  const link = document.createElement("a");
  link.href = URL.createObjectURL(new Blob([data], {type}));
  link.download = filename;
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 1000);
}

export function preview(panel, image, filename) {
  panel.innerHTML = `
    <div class="sb-camera">
      <button data-out aria-label="Zoom out">−</button>
      <span data-scale></span>
      <button data-in aria-label="Zoom in">+</button>
      <button data-fit>Fit</button>
      <select aria-label="Map theme" data-theme>
        <option value="default">Default</option>
        <option value="publication">Publication</option>
        <option value="light">Light</option>
        <option value="dark">Dark</option>
        <option value="colorful">Colorful</option>
      </select>
      <button data-svg title="Download the full map as SVG">SVG</button>
      <button data-png title="Download the full map as PNG">PNG</button>
    </div>
    <div class="sb-canvas" tabindex="0" aria-label="Map preview. Use plus and minus to zoom, arrow keys to pan and Home to fit."></div>
    <div class="sb-inspector" aria-live="polite"></div>`;
  const get = selector => panel.querySelector(selector);
  const canvas = get(".sb-canvas"), info = get(".sb-inspector");
  const scale = get("[data-scale]"), png = get("[data-png]");
  const theme = get("[data-theme]");
  let svg, original, bounds, zoom, drag, selected, previous;

  function select(group) {
    selected?.removeAttribute("aria-pressed");
    selected = group;
    if (group) {
      group.setAttribute("aria-pressed", "true");
      info.textContent = [group.dataset.sbgnId, group.dataset.sbgnClass,
        group.querySelector("text")?.textContent].filter(Boolean).join(" · ");
    } else {
      info.textContent = "Select a glyph or arc to inspect it. Drag to pan.";
    }
  }

  function fit() {
    zoom = 1;
    scale.textContent = "100%";
    svg.setAttribute("viewBox", bounds);
  }

  function magnify(factor, point) {
    const box = svg.viewBox.baseVal;
    const next = Math.max(.25, Math.min(16, factor * zoom));
    const ratio = zoom / next;
    const cx = point ? point.x - box.x : box.width / 2;
    const cy = point ? point.y - box.y : box.height / 2;
    box.x += cx * (1 - ratio);
    box.y += cy * (1 - ratio);
    box.width *= ratio;
    box.height *= ratio;
    zoom = next;
    scale.textContent = Math.round(100 * zoom) + "%";
  }

  get("[data-in]").onclick = () => magnify(1.25);
  get("[data-out]").onclick = () => magnify(.8);
  get("[data-fit]").onclick = fit;
  get("[data-svg]").onclick = () => download(original, "image/svg+xml", filename() + ".svg");
  png.onclick = () => {
    png.disabled = true;
    image("png", theme.value, ({png: bytes, error}) => {
      png.disabled = false;
      if (bytes instanceof Uint8Array) download(bytes, "image/png", filename() + ".png");
      else info.textContent = error || "Could not render PNG.";
    });
  };
  canvas.addEventListener("wheel", event => {
    if (!svg || !(event.ctrlKey || event.metaKey)) return;
    event.preventDefault();
    const point = new DOMPoint(event.clientX, event.clientY).matrixTransform(svg.getScreenCTM().inverse());
    magnify(Math.exp(-event.deltaY * .005), point);
  }, {passive: false});

  canvas.onpointerdown = event => {
    if (!svg || event.button !== 0 || !event.isPrimary) return;
    const {x, y} = svg.viewBox.baseVal;
    drag = {x, y, startX: event.clientX, startY: event.clientY, id: event.pointerId,
      group: event.target.closest("g[data-sbgn-id]"), units: 1 / svg.getScreenCTM().a};
    canvas.setPointerCapture(event.pointerId);
  };
  canvas.onpointermove = event => {
    if (drag?.id !== event.pointerId) return;
    const dx = event.clientX - drag.startX, dy = event.clientY - drag.startY;
    if (!drag.moved && Math.hypot(dx, dy) < 4) return;
    drag.moved = true;
    svg.viewBox.baseVal.x = drag.x - dx * drag.units;
    svg.viewBox.baseVal.y = drag.y - dy * drag.units;
  };
  canvas.onpointerup = event => {
    if (drag?.id === event.pointerId && !drag.moved) select(drag.group);
  };
  canvas.onlostpointercapture = () => { drag = null; };
  canvas.onkeydown = event => {
    if (!svg) return;
    const box = svg.viewBox.baseVal;
    switch (event.key) {
      case "ArrowLeft": box.x -= box.width / 10; break;
      case "ArrowRight": box.x += box.width / 10; break;
      case "ArrowUp": box.y -= box.height / 10; break;
      case "ArrowDown": box.y += box.height / 10; break;
      case "+": case "=": magnify(1.25); break;
      case "-": magnify(.8); break;
      case "Home": fit(); break;
      case "Enter": case " ": select(event.target.closest("g[data-sbgn-id]")); break;
      default: return;
    }
    event.preventDefault();
  };

  function reset(message = "", forget = false) {
    canvas.removeAttribute("aria-busy");
    if (forget) previous = null;
    else if (svg) {
      previous = {
        bounds, zoom, view: svg.getAttribute("viewBox"), id: selected?.dataset.sbgnId,
      };
    }
    svg = original = selected = drag = null;
    canvas.textContent = message;
    info.textContent = scale.textContent = "";
    for (const control of panel.querySelectorAll("button, select")) control.disabled = true;
  }
  function updating() {
    if (!svg) return reset("Rendering…");
    canvas.setAttribute("aria-busy", "true");
    info.textContent = "Updating preview…";
    for (const control of panel.querySelectorAll("button, select")) control.disabled = true;
  }
  reset();
  theme.onchange = () => {
    reset("Rendering…", true);
    image("svg", theme.value, ({svg, error}) => show(svg, error));
  };

  function show(source, error, requestedTheme) {
    if (svg) reset();
    if (requestedTheme) theme.value = requestedTheme;
    if (!source) {
      reset(error || "No map to preview.");
      theme.disabled = false;
      return;
    }
    try {
      svg = safeSvg(source);
      original = new XMLSerializer().serializeToString(svg);
      bounds = svg.getAttribute("viewBox");
      let match;
      for (const group of svg.querySelectorAll("g[data-sbgn-id]")) {
        if (previous?.id === group.dataset.sbgnId) match = group;
        // Give thin arc strokes a larger pointer target without changing exports.
        for (const path of group.querySelectorAll(':scope > path[fill="none"]')) {
          const target = path.cloneNode(false);
          target.removeAttribute("id");
          target.setAttribute("stroke", "transparent");
          target.setAttribute("stroke-width", "12");
          target.setAttribute("vector-effect", "non-scaling-stroke");
          path.before(target);
        }
        group.setAttribute("tabindex", "0");
        group.setAttribute("role", "button");
        group.setAttribute("aria-label", group.dataset.sbgnId + " " + group.dataset.sbgnClass);
      }
      canvas.replaceChildren(svg);
      if (previous?.bounds === bounds) {
        svg.setAttribute("viewBox", previous.view);
        zoom = previous.zoom;
        scale.textContent = Math.round(100 * zoom) + "%";
      } else fit();
      select(match);
      for (const control of panel.querySelectorAll("button, select")) control.disabled = false;
    } catch (e) {
      reset(e.message, true);
    }
  }
  return {reset, show, updating, theme: () => theme.value};
}
