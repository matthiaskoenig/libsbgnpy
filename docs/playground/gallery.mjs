const assets = new URL("./runtime/gallery/", import.meta.url);
const languages = {PD: "Process Description", AF: "Activity Flow", ER: "Entity Relationship"};

async function readAsset(name, signal) {
  const response = await fetch(new URL(name, assets), {signal});
  if (!response.ok) throw new Error("Cannot load the map gallery.");
  return response;
}

export async function galleryExample(key, signal) {
  const maps = await (await readAsset("maps.json", signal)).json();
  const map = maps.find(item => item.key === key);
  if (!map || !Number.isInteger(map.index) || map.index < 0) throw new Error("Unknown gallery map.");
  const xml = await (await readAsset(map.source + ".sbgn", signal)).text();
  const code = `from libsbgnpy import core

doc = core.read(xml)
m = doc["maps"][${map.index}]
print(m["id"], core.map_language(m))

# Edit the map above and inspect the live preview.
svg = core.render_svg(doc, map_id=m["id"], theme="colorful")`;
  return {name: map.file, xml, code};
}

function count(n, label) {
  return `${n} ${label}${n === 1 ? "" : "s"}`;
}

class Gallery extends HTMLElement {
  disconnectedCallback() {
    this.request.abort();
  }

  async connectedCallback() {
    this.request = new AbortController();
    const {signal} = this.request;
    this.innerHTML = `
      <div class="gallery-tools">
        <div role="group" aria-label="SBGN language"></div>
        <input type="search" aria-label="Search maps" placeholder="Search maps">
      </div>
      <div role="status">Loading maps...</div>
      <div class="gallery-grid"></div>
      <dialog aria-labelledby="gallery-title">
        <header><strong id="gallery-title"></strong><button type="button" aria-label="Close">×</button></header>
        <a target="_blank" rel="noopener" title="Open full-size SVG"><img alt=""></a>
        <small></small>
        <footer>
          <a class="md-button md-button--primary">Open in scratchpad</a>
          <a download>SVG</a><a download>PNG</a><a download>SBGN-ML</a>
        </footer>
      </dialog>`;
    const get = selector => this.querySelector(selector);
    const status = get("[role=status]");
    let maps;
    try {
      maps = await (await readAsset("maps.json", signal)).json();
    } catch (error) {
      if (!signal.aborted) status.textContent = error.message;
      return;
    }
    const grid = get(".gallery-grid"), search = get("input"), group = get("[role=group]");
    const dialog = get("dialog");
    get("dialog button").onclick = () => dialog.close();
    dialog.onclick = event => {
      if (event.target === dialog) dialog.close();
    };
    const show = map => {
      get("strong").textContent = map.title;
      get("dialog img").alt = map.title;
      get("dialog img").src = get("dialog > a").href = new URL(map.key + ".svg", assets);
      get("small").textContent = `${languages[map.language]} · ${map.file} · ${map.id}`;
      get("footer a").href = new URL("../pyodide/?map=" + encodeURIComponent(map.key), location.href);
      const files = [map.key + ".svg", map.key + ".png", map.source + ".sbgn"];
      dialog.querySelectorAll("[download]").forEach((link, index) => {
        link.href = new URL(files[index], assets);
        link.download = files[index];
      });
      dialog.showModal();
    };
    const cards = maps.map(map => {
      const card = document.createElement("button");
      card.type = "button";
      card.innerHTML = `<img loading="lazy" alt=""><b></b><span><abbr></abbr></span>`;
      card.querySelector("img").src = new URL(map.key + ".svg", assets);
      card.querySelector("b").textContent = map.title;
      const tag = card.querySelector("abbr");
      tag.title = languages[map.language];
      tag.textContent = map.language;
      tag.after(` · ${count(map.glyphs, "glyph")} · ${count(map.arcs, "arc")}`);
      card.onclick = () => show(map);
      grid.append(card);
      return card;
    });
    let language = "";
    const filter = () => {
      const query = search.value.toLowerCase().trim();
      let total = 0;
      maps.forEach((map, i) => {
        const text = [map.title, map.file, map.id, map.language, languages[map.language]].join(" ");
        cards[i].hidden = !!(language && language !== map.language) || !text.toLowerCase().includes(query);
        if (!cards[i].hidden) total++;
      });
      for (const button of group.children) button.setAttribute("aria-pressed", button.value === language);
      status.textContent = total ? count(total, "map") : "No matching maps. Try another language or search term.";
    };
    for (const [value, name] of Object.entries({"": "All", ...languages})) {
      const button = document.createElement("button");
      button.type = "button";
      button.value = value;
      button.textContent = name;
      button.onclick = () => { language = value; filter(); };
      group.append(button);
    }
    search.oninput = filter;
    filter();
  }
}

customElements.define("sbgn-gallery", Gallery);
