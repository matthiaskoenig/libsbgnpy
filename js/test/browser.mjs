import assert from "node:assert/strict";
import {readFile} from "node:fs/promises";
import {chromium} from "playwright-core";

// Use the built site to exercise the editor bundle, worker and relative URLs.
const url = process.env.SCRATCHPAD_URL || "http://127.0.0.1:8000/pyodide/";
const browser = await chromium.launch({executablePath: process.env.CHROMIUM});
try {
  const page = await browser.newPage();
  const errors = [];
  page.on("pageerror", e => errors.push(e.message));
  await page.route("**/*", route => new URL(route.request().url()).origin === new URL(url).origin
    ? route.continue() : route.abort());
  const pad = page.locator("sbgn-scratchpad");
  const editor = pad.locator(".cm-content"), examples = pad.getByRole("combobox", {name: "Example"});
  const status = pad.getByRole("status"), stop = pad.locator("[data-stop]");
  const save = pad.locator("[data-save]");
  const panel = key => pad.locator(`[data-panel=${key}]`);
  const finished = async (pattern, key = "xml") => {
    await status.filter({hasText: /Done|Failed/}).waitFor();
    assert.match(await status.innerText(), /^Done/, await panel("console").textContent());
    assert.match(await panel(key).textContent(), pattern);
    assert.ok(await save.isEnabled());
    assert.equal(await pad.locator("[data-panel]:visible").count(), 1);
  };

  await page.goto(url);
  await finished(/positive influence/);
  const preview = panel("preview"), svg = preview.locator("svg");
  const canvas = preview.locator(".sb-canvas");
  assert.ok(await preview.isVisible());
  assert.equal(await svg.count(), 1, await canvas.textContent());
  const view = () => svg.getAttribute("viewBox");
  const initial = await view();
  await preview.locator('[data-sbgn-id="a"]').click();
  assert.match(await preview.locator(".sb-inspector").textContent(), /a · biological activity/);
  await preview.locator("[data-in]").click();
  const zoomed = await view();
  assert.notEqual(zoomed, initial);
  const {x, y} = await canvas.boundingBox();
  await page.mouse.move(x + 50, y + 50);
  await page.mouse.down();
  await page.mouse.move(x + 85, y + 70, {steps: 3});
  await page.mouse.up();
  assert.notEqual(await view(), zoomed);
  await preview.locator("[data-fit]").click();
  assert.equal(await view(), initial);
  const theme = preview.getByRole("combobox", {name: "Map theme"});
  await preview.locator("[data-in]").click();
  await theme.selectOption("dark");
  await svg.waitFor();
  assert.equal(await preview.locator("[data-scale]").textContent(), "100%");
  assert.equal(await svg.locator(":scope > rect").first().getAttribute("fill"), "#111827");
  const image = async format => {
    const download = page.waitForEvent("download");
    await preview.locator(`[data-${format}]`).click();
    const file = await download;
    assert.equal(file.suggestedFilename(), "map." + format);
    const bytes = await readFile(await file.path());
    await file.delete();
    return bytes;
  };
  const exported = (await image("svg")).toString();
  assert.match(exported, /Signal/);
  assert.match(exported, /#111827/);
  const raster = await image("png");
  assert.equal(raster.subarray(0, 8).toString("hex"), "89504e470d0a1a0a");
  assert.equal(raster.readUInt32BE(16), 2 * Number(await svg.getAttribute("width")));

  // Python can post arbitrary worker messages. Only allow static SVG geometry.
  const safe = await page.evaluate(async () => {
    const {safeSvg} = await import(new URL("../playground/svg.mjs", location.href));
    const map = safeSvg(`<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 20 20" onload="bad()">
      <script>bad()</script><foreignObject/><image href="https://invalid.example"/>
      <g style="display:none"><path d="M1 1L2 2" fill="url(https://invalid.example)"/></g>
      <text>&lt;label&gt;</text>
    </svg>`);
    return new XMLSerializer().serializeToString(map);
  });
  assert.doesNotMatch(safe, /bad|foreignObject|style=|invalid.example/);
  assert.match(safe, /&lt;label&gt;/);
  await theme.selectOption("default");
  await svg.waitFor();
  await pad.locator("[data-tab=console]").click();
  assert.match(await panel("console").innerText(), /Created 2 activities/);
  await editor.fill(`from libsbgnpy import core
from js import postMessage
postMessage("ignored")
doc = core.read(xml)
assert core.render_svg(doc).startswith("<svg")
assert core.render_png(doc, scale=2)[1:4] == b"PNG"
print("Local rendering works")`);
  await finished(/Local rendering works/, "console");
  await examples.selectOption("Local rendering");
  await finished(/Enzyme/);
  assert.ok(await preview.isVisible());
  const enzyme = svg.locator('[data-sbgn-id="e"] > g').first();
  assert.equal(await enzyme.getAttribute("fill"), "#ffdab8");
  const source = await editor.innerText();
  await editor.fill(source.replace("Enzyme", "Kinase").replace("#ffdab8", "#80efcb"));
  // Keep the map visible during a live edit, with stale downloads disabled.
  assert.match(await svg.textContent(), /Enzyme/);
  assert.ok(await preview.locator("[data-svg]").isDisabled());
  await finished(/Kinase/);
  assert.match(await svg.textContent(), /Kinase/);
  assert.equal(await enzyme.getAttribute("fill"), "#80efcb");
  await editor.fill(`from libsbgnpy import core, rendering
from pathlib import Path
picture = core.read(xml)
rendering.save(picture, "map.png", width=360, theme="colorful")
assert Path("map.png").read_bytes()[1:4] == b"PNG"`);
  await finished(/Glucose/);
  assert.equal(await svg.getAttribute("width"), "360");
  assert.equal(await theme.inputValue(), "colorful");
  await theme.selectOption("default");
  await svg.waitFor();
  await examples.selectOption("Process description");
  await finished(/consumption/);
  assert.match(await panel("xml").textContent(), /production/);
  assert.equal((await panel("xml").textContent()).match(/<port /g)?.length, 2);
  await examples.selectOption("Entity relationship");
  await finished(/bindingStyle/);
  assert.equal(await svg.locator("linearGradient stop").count(), 2);
  assert.match(await svg.locator('[data-sbgn-id="a"] > g').first().getAttribute("fill"), /^url\(#sbgn-preview-/);
  await examples.selectOption("Find a validation error");
  await finished(/error.*chemical/is, "findings");
  await editor.fill(`from libsbgnpy import ARC_CLASSES, GLYPH_CLASSES, ArcClass, GlyphClass, MapBuilder, MapLanguage
af = MapLanguage.ACTIVITY_FLOW
assert GlyphClass.BIOLOGICAL_ACTIVITY in GLYPH_CLASSES[af]
assert ArcClass.POSITIVE_INFLUENCE in ARC_CLASSES[af]
m = MapBuilder("m", "PD")
a = m.glyph("a", GlyphClass.BIOLOGICAL_ACTIVITY, x=0, y=0)
b = m.glyph("b", "phenotype", x=150, y=0)
m.connect(a, b, ArcClass.POSITIVE_INFLUENCE)
doc = m.build()`);
  await finished(/class\.language.*biological activity.*class\.language.*positive influence/is, "findings");
  assert.match(await panel("xml").textContent(), /positive influence/);
  await examples.selectOption("Compare checks");
  await finished(/validate_schematron/, "console");
  await examples.selectOption("Edit a label");
  await finished(/Fructose/);
  await editor.fill('xml = "<broken"');
  await finished(/error/i, "findings");
  assert.ok(await preview.locator("[data-svg]").isDisabled());
  assert.equal(await svg.count(), 0);
  await editor.fill('xml = xml.replace("Glucose", "Sorbitol")');
  await finished(/Sorbitol/);
  assert.match(await svg.textContent(), /Sorbitol/);
  await pad.locator("[data-tab=xml]").click();
  assert.ok(await panel("xml").isVisible());
  const download = page.waitForEvent("download");
  await save.click();
  const file = await download;
  assert.match(await readFile(await file.path(), "utf8"), /Sorbitol/);
  await file.delete();
  await pad.locator("[type=file]").setInputFiles({
    name: "test.sbgn", mimeType: "application/xml",
    buffer: Buffer.from('<sbgn xmlns="http://sbgn.org/libsbgn/0.3"><map id="local" language="activity flow"/></sbgn>'),
  });
  await status.filter({hasText: /Done/}).waitFor();
  await pad.locator("[data-tab=console]").click();
  await panel("console").filter({hasText: "local"}).waitFor();
  await finished(/local activity flow/, "console");
  await examples.selectOption("Edit a label");
  await finished(/Sorbitol/);
  await pad.locator("[data-live]").uncheck();
  // Exercise actual keyboard completion while live execution is off.
  const suggestions = pad.locator(".cm-tooltip-autocomplete");
  await editor.fill("from libsbgnpy import ArcClass");
  await editor.press("Control+End");
  await editor.press("Enter");
  await editor.pressSequentially("ArcClass.");
  await suggestions.getByRole("option", {name: "CONSUMPTION"}).waitFor({timeout: 5000});
  await editor.press("Escape");
  for (const [prefix, expected] of [
    ["from libsbgnpy import GlyphClass\nGlyphClass.SIMPLE_CHEM", "SIMPLE_CHEMICAL"],
    ['m = core.MapBuilder("reaction")\nm.con', "connect"],
    ['m.glyph("substrate", "simple chemical", x=0, y=0)\nm.connect("sub', "substrate"],
    ["core.get_by", "get_by_id"],
    ["from libsbgnpy import MapBui", "MapBuilder"],
    ["from libsbgnpy import GLYPH_CL", "GLYPH_CLASSES"],
  ]) {
    await editor.fill(prefix);
    await editor.press("Control+End");
    await editor.press("Control+Space");
    await suggestions.getByRole("option", {name: new RegExp(expected)}).first().waitFor({timeout: 5000});
    await editor.press("Tab");
    assert.ok((await editor.innerText()).endsWith(expected), await editor.innerText());
  }
  await editor.fill("raise ValueError('bad input')");
  assert.ok(await save.isDisabled());
  assert.ok(await preview.locator("[data-png]").isDisabled());
  await pad.locator("[data-run]").click();
  await status.filter({hasText: "Failed"}).waitFor();
  assert.match(await panel("console").innerText(), /ValueError: bad input/);
  await editor.fill("print('recovered')");
  await editor.press("Control+Enter");
  await finished(/Glucose/);
  assert.ok(await preview.isVisible());
  await editor.fill("while True: pass");
  await editor.press("Control+Enter");
  await status.filter({hasText: "Running"}).waitFor();
  await stop.click();
  assert.equal(await status.innerText(), "Stopped");
  await pad.locator("[data-reset]").click();
  await pad.locator("[data-live]").check();
  await finished(/Fructose/);
  await pad.locator("[data-screen]").click();
  assert.equal(Math.round((await pad.boundingBox()).width), page.viewportSize().width);
  await page.keyboard.press("Escape");
  assert.equal(await pad.locator("[data-screen]").getAttribute("aria-pressed"), "false");
  await page.setViewportSize({width: 360, height: 800});
  assert.ok(await pad.evaluate(el => el.scrollWidth <= el.clientWidth));
  await page.goto(new URL("../", url).href);
  await finished(/positive influence/);
  assert.ok(await svg.isVisible());
  await page.goto(new URL("../gallery/", url).href);
  const gallery = page.locator("sbgn-gallery");
  const cards = gallery.locator(".gallery-grid button:visible");
  await cards.first().waitFor();
  assert.ok(await gallery.evaluate(el => el.scrollWidth <= el.clientWidth));
  assert.equal(await cards.count(), 61);
  const search = gallery.getByRole("searchbox");
  await gallery.getByRole("button", {name: "Activity Flow", exact: true}).click();
  assert.equal(await cards.count(), 11);
  await search.fill("glycolysis");
  assert.match(await gallery.getByRole("status").innerText(), /No matching maps/);
  await gallery.getByRole("button", {name: "All", exact: true}).click();
  assert.equal(await cards.count(), 1);
  await cards.first().click();
  const dialog = gallery.getByRole("dialog");
  assert.ok(await dialog.isVisible());
  assert.ok(await dialog.evaluate(el => el.scrollHeight <= el.clientHeight));
  await page.keyboard.press("Escape");
  await page.setViewportSize({width: 1280, height: 900});
  await search.fill("MAPK cascade submaps");
  assert.equal(await cards.count(), 2);
  await cards.last().click();
  await dialog.locator("img").evaluate(img => img.decode());
  assert.ok(await dialog.evaluate(el => el.scrollHeight <= el.clientHeight));
  for (const link of await dialog.locator("[download]").all()) {
    const pending = page.waitForEvent("download");
    await link.click();
    const asset = await pending;
    assert.equal(await asset.suggestedFilename(), await link.getAttribute("download"));
    assert.ok((await readFile(await asset.path())).length > 100);
  }
  await dialog.getByText("Open in scratchpad").click();
  await finished(/map2/, "console");
  assert.ok(await svg.isVisible());
  await pad.locator("[data-reset]").click();
  await finished(/map2/, "console");
  assert.deepEqual(errors, []);
} finally {
  await browser.close();
}
