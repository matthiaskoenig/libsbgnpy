import {preview, download} from "./preview.mjs";
import {galleryExample} from "./gallery.mjs";
import {Execution} from "./execution.mjs";
import {examples, sample, uploaded} from "./examples.mjs";

function showFindings(panel, findings) {
  panel.replaceChildren();
  if (!findings.length) panel.textContent = "No schema or language findings.";
  for (const issue of findings) {
    const row = document.createElement("div");
    row.className = "sb-issue";
    const title = document.createElement("strong");
    title.textContent = [issue.severity, issue.code, issue.element_id].filter(Boolean).join(" · ");
    row.append(title, document.createTextNode(issue.message));
    panel.append(row);
  }
}

class Scratchpad extends HTMLElement {
  disconnectedCallback() {
    this.events.abort();
    this.execution?.stop();
    this.editor?.destroy();
    this.classList.remove("sb-expanded");
  }

  async connectedCallback() {
    this.events = new AbortController();
    const {signal} = this.events;
    this.innerHTML = `
      <div class="sb-tools">
        <select aria-label="Example" disabled></select>
        <input type="file" accept=".sbgn,.xml,application/xml,text/xml" hidden>
        <button data-open disabled>Open file</button>
        <button data-reset disabled>Reset</button>
        <button data-screen aria-pressed="false">Full screen</button>
      </div>
      <div class="sb-workspace">
        <div class="sb-source">
          <div class="sb-bar">
            <strong>Python</strong>
            <span class="sb-hint">Ctrl+Space to complete</span>
            <label><input data-live type="checkbox" checked disabled> Live</label>
            <button data-stop disabled>Stop</button>
            <button data-run title="Ctrl / ⌘ + Enter" disabled>Run</button>
          </div>
          <div class="sb-editor"></div>
        </div>
        <div class="sb-results">
          <div class="sb-bar">
            <button data-tab="preview" aria-pressed="true">Preview</button>
            <button data-tab="xml" aria-pressed="false">SBGN-ML</button>
            <button data-tab="findings" aria-pressed="false">Findings <span></span></button>
            <button data-tab="console" aria-pressed="false">Console</button>
          </div>
          <div data-panel="preview"></div>
          <pre tabindex="0" data-panel="xml" hidden aria-label="Generated SBGN-ML"></pre>
          <div tabindex="0" data-panel="findings" hidden></div>
          <pre tabindex="0" data-panel="console" aria-label="Python output" hidden></pre>
        </div>
      </div>
      <div class="sb-tools sb-status">
        <span role="status">Loading editor…</span>
        <button data-save disabled>Save SBGN-ML</button>
      </div>`;
    const get = selector => this.querySelector(selector);
    const select = get(".sb-tools select"), reset = get("[data-reset]"), open = get("[data-open]");
    const run = get("[data-run]"), stop = get("[data-stop]"), file = get("[type=file]");
    const live = get("[data-live]"), save = get("[data-save]"), screen = get("[data-screen]");
    const status = get("[role=status]"), count = get("[data-tab=findings] span");
    const xml = get("[data-panel=xml]"), findings = get("[data-panel=findings]");
    const output = get("[data-panel=console]");
    let selectedTab = "preview";
    const switchTo = (key, remember = true) => {
      if (remember) selectedTab = key;
      for (const tab of this.querySelectorAll("[data-tab]")) {
        tab.setAttribute("aria-pressed", String(tab.dataset.tab === key));
        get(`[data-panel=${tab.dataset.tab}]`).hidden = tab.dataset.tab !== key;
      }
    };
    for (const tab of this.querySelectorAll("[data-tab]")) tab.onclick = () => switchTo(tab.dataset.tab);

    const fullScreen = expanded => {
      this.classList.toggle("sb-expanded", expanded);
      screen.textContent = expanded ? "Exit full screen" : "Full screen";
      screen.setAttribute("aria-pressed", String(expanded));
    };
    screen.onclick = () => fullScreen(!this.classList.contains("sb-expanded"));
    document.addEventListener("keydown", event => {
      if (event.key === "Escape") fullScreen(false);
    }, {signal});

    let tools, result, input, selected = Object.keys(examples)[0];
    const filename = () => selected === "upload"
      ? input.name.replace(/\.(sbgn|xml)$/i, "") + "-edited" : "map";
    const map = preview(get("[data-panel=preview]"), (format, theme, done) => this.execution.image(format, theme, done), filename);
    const drafts = new Map(Object.entries(examples));
    const invalidate = (message, updating = false) => {
      result = undefined;
      if (updating) map.updating();
      else map.reset(message);
      save.disabled = true;
      status.textContent = message;
      count.textContent = xml.textContent = findings.textContent = output.textContent = "";
    };
    const update = data => {
      stop.disabled = this.execution.active === null && !this.execution.pending;
      if (data.superseded) return;
      if (data.status) {
        status.textContent = data.status;
        return;
      }
      output.textContent = [data.output, data.error].filter(Boolean).join("\n") || "No console output.";
      if (data.error) {
        map.reset("Fix the error in Console to update the preview.");
        switchTo("console", false);
        status.textContent = "Failed";
        return;
      }
      switchTo(selectedTab);
      result = data.xml;
      map.show(data.svg, data.previewError, data.theme);
      tools.showXML(xml, result);
      showFindings(findings, data.findings);
      const n = data.findings.length;
      count.textContent = n;
      count.classList.toggle("sb-alert", n > 0);
      save.disabled = false;
      status.textContent = n ? `Done · ${n} finding${n === 1 ? "" : "s"}` : "Done · No findings";
    };
    this.execution = new Execution(() => ({
      code: this.editor.text(), theme: map.theme(), xml: selected === "upload" ? input.xml : sample,
    }), update);

    const change = (manual = false, delay = 0) => {
      if (manual) map.reset("", true);
      if (manual || live.checked) {
        invalidate("Queued…", delay > 0);
        this.execution.schedule(delay);
        stop.disabled = false;
      } else {
        this.execution.invalidate();
        invalidate("Ready to run");
        stop.disabled = this.execution.active === null;
      }
    };
    const load = () => {
      map.reset("", true);
      this.editor.load(drafts.get(selected));
      switchTo(selected === "Find a validation error" ? "findings"
        : selected === "Compare checks" ? "console" : "preview");
      change();
    };
    try {
      tools = await import("./runtime/editor.mjs");
      if (signal.aborted) return;
      this.editor = tools.editor(get(".sb-editor"), () => change(true), () => change(false, 300));
    } catch (error) {
      switchTo("console");
      status.textContent = "Cannot load editor";
      output.textContent = error.message;
      return;
    }
    for (const key of drafts.keys()) select.add(new Option(key, key));
    const openDocument = source => {
      select.querySelector('[value="upload"]')?.remove();
      select.add(new Option(source.name, "upload"));
      input = source;
      drafts.set("upload", source.code);
      selected = select.value = "upload";
    };
    const key = new URL(location.href).searchParams.get("map");
    let galleryError;
    if (key) {
      try {
        openDocument(await galleryExample(key, signal));
      } catch (error) {
        galleryError = error;
      }
      if (signal.aborted) return;
    }
    for (const control of [run, select, reset, open, live]) control.disabled = false;
    select.onchange = () => {
      drafts.set(selected, this.editor.text());
      selected = select.value;
      load();
    };
    run.onclick = () => change(true);
    live.onchange = () => {
      if (live.checked || !stop.disabled) change();
    };
    stop.onclick = () => {
      this.execution.stop();
      invalidate("Stopped");
      stop.disabled = true;
    };
    reset.onclick = () => {
      drafts.set(selected, selected === "upload" ? input.code : examples[selected]);
      load();
    };
    open.onclick = () => file.click();
    file.onchange = async () => {
      const [source] = file.files;
      if (!source) return;
      file.value = "";
      try {
        const text = await source.text();
        if (signal.aborted) return;
        drafts.set(selected, this.editor.text());
        openDocument({name: source.name, xml: text, code: uploaded});
        load();
      } catch (error) {
        status.textContent = error.message;
      }
    };
    save.onclick = () => download(result, "application/xml", filename() + ".sbgn");
    if (galleryError) {
      this.editor.load(drafts.get(selected));
      status.textContent = galleryError.message;
    } else load();
  }
}

customElements.define("sbgn-scratchpad", Scratchpad);
