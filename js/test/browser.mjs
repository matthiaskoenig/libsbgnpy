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
  const editor = pad.locator(".cm-content"), examples = pad.getByRole("combobox");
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
  await pad.locator("[data-tab=console]").click();
  assert.match(await panel("console").innerText(), /Created 2 activities/);
  await examples.selectOption("Process description");
  await finished(/consumption/);
  assert.match(await panel("xml").textContent(), /production/);
  assert.equal((await panel("xml").textContent()).match(/<port /g)?.length, 2);
  await examples.selectOption("Find a validation error");
  await finished(/error.*chemical/is, "findings");
  await examples.selectOption("Compare checks");
  await finished(/validate_schematron/, "console");
  await examples.selectOption("Edit a label");
  await finished(/Fructose/);
  await editor.fill('xml = xml.replace("Glucose", "Sorbitol")');
  await finished(/Sorbitol/);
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
  await panel("console").filter({hasText: "local"}).waitFor();
  await finished(/local activity flow/, "console");
  await examples.selectOption("Edit a label");
  await finished(/Sorbitol/);
  await pad.locator("[data-live]").uncheck();
  await editor.fill("raise ValueError('bad input')");
  assert.ok(await save.isDisabled());
  await pad.locator("[data-run]").click();
  await status.filter({hasText: "Failed"}).waitFor();
  assert.match(await panel("console").innerText(), /ValueError: bad input/);
  await editor.fill("print('recovered')");
  await editor.press("Control+Enter");
  await finished(/Glucose/);
  assert.ok(await panel("xml").isVisible());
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
  assert.deepEqual(errors, []);
} finally {
  await browser.close();
}
