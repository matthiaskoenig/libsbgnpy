import assert from "node:assert/strict";
import {test} from "node:test";
import {ArcClass, createLibSbgn, getById, GlyphClass, MapLanguage, SbgnError} from "libsbgn-wasm";

const sbgn = await createLibSbgn();
const model = {maps: [{id: "m", language: "process description", glyphs: [{
  id: "g1", kind: "simple chemical", label: {text: "β & γ"},
  bbox: {x: 2, y: 3, width: 40, height: 40},
}]}]};

test("write, read, edit and validate an SBGN map", () => {
  const xml = sbgn.write(model);
  assert.match(xml, /β &amp; γ/);
  const doc = sbgn.read(xml);
  assert.equal(doc.maps[0].glyphs[0].label.text, "β & γ");
  doc.maps[0].glyphs[0].label.text = "Glucose";
  assert.match(sbgn.write(doc), /Glucose/);
  assert.deepEqual(sbgn.validate(xml).filter(x => x.severity === "error"), []);
  assert.deepEqual(sbgn.check(xml).filter(x => x.severity === "error"), []);
  assert.deepEqual(sbgn.validateSchema(xml), []);
  assert.ok(Array.isArray(sbgn.validateSchematron(xml)));
  assert.match(sbgn.upconvert(xml.replace("/0.3", "/0.2")), /libsbgn\/0\.3/);
  assert.ok(sbgn.specifications().languages["process description"].glyphs.includes("simple chemical"));
});

test("errors preserve diagnostics and allow further requests", () => {
  assert.throws(() => sbgn.read("<bad>"), SbgnError);
  assert.throws(() => sbgn.write({x: NaN}), TypeError);
  assert.equal(JSON.parse(sbgn.request("{")).ok, false);
  const [issue] = sbgn.validate("<sbgn>\n</map>");
  assert.equal(issue.line, 2);
  assert.equal(issue.severity, "error");
  assert.ok(issue.message && issue.code);
});

test("Render extension round trip", () => {
  const render = {id: "style", colors: [{id: "base", value: "#008877"}],
    gradients: [], styles: []};
  const xml = sbgn.writeRender(render);
  assert.deepEqual(sbgn.readRender(xml), render);
  assert.ok(Array.isArray(sbgn.validateRender(xml)));
});

test("map creation, versions and extension discovery", () => {
  const doc = sbgn.newDocument("m", "ER");
  assert.equal(sbgn.mapLanguage(doc.maps[0]), "entity relationship");
  assert.deepEqual(sbgn.validate(sbgn.write(doc)), []);
  assert.equal(sbgn.renderFromExtension(["<other/>"]), null);
  const pd = sbgn.newDocument("m", "PD");
  pd.maps[0].glyphs.push(model.maps[0].glyphs[0]);
  assert.equal(sbgn.validateSchematron(sbgn.write(pd))[0].code, "pd10131");
});

test("build maps in a single native operation", () => {
  const builder = sbgn.mapBuilder("m", "AF")
    .glyph("a", "biological activity", {label: "Signal", x: 0, y: 0})
    .glyph("b", "biological activity", {label: "Response", x: 180, y: 0, width: 80})
    .connect("a", "b", "positive influence");
  const doc = builder.build();
  assert.equal(doc.maps[0].arcs[0].end.x, 140);
  assert.deepEqual(sbgn.validate(sbgn.write(doc)), []);
  assert.throws(() => builder.connect("a", "absent", "negative influence").build(), /Unknown endpoint/);
});

test("render bytes survive WASM reuse, preserve geometry and reject unsafe styles", () => {
  const svg = sbgn.renderSvg(model, {mapId: "m", theme: "publication", styles: {g1: {fill: "#16ac8a"}}});
  assert.match(svg, /data-sbgn-id="g1"/);
  assert.match(svg, /#16ac8a/);
  assert.match(svg, /β &amp;.*γ/);
  const bytes = sbgn.renderPng(model, {width: 312});
  assert.ok(bytes instanceof Uint8Array);
  assert.throws(() => sbgn.renderSvg(model, {styles: {g1: {fill: "url(file:///test)"}}}), SbgnError);
  assert.throws(() => sbgn.renderPng(model, {width: 20000}), /too large/);
  assert.throws(() => sbgn.renderSvg(model, {padding: NaN}), TypeError);
  assert.equal(new DataView(bytes.buffer).getUint32(16), 312);
  assert.deepEqual([...bytes.slice(0, 8)], [137, 80, 78, 71, 13, 10, 26, 10]);
  assert.match(sbgn.renderSvg(model), /<svg/);
});

test("connect objects or IDs and edit by ID before and after building", () => {
  const m = sbgn.mapBuilder("m", MapLanguage.PROCESS_DESCRIPTION);
  const a = m.glyph("a", GlyphClass.SIMPLE_CHEMICAL, {label: "A", x: 0, y: 0});
  const p = m.process("p", {x: 150, y: 0});
  const b = m.glyph("b", GlyphClass.SIMPLE_CHEMICAL, {label: "B", x: 300, y: 0});
  const arc = m.connect(a, p, ArcClass.CONSUMPTION, "in");
  m.connect("p", b, ArcClass.PRODUCTION);
  assert.equal(arc.source, a);
  assert.equal(m.getById("in"), arc);
  const first = m.build();
  a.id = "sugar";
  a.label = "Sugar";
  const doc = sbgn.read(sbgn.write(m.build()));
  assert.equal(getById(first, "a").label.text, "A");
  assert.equal(sbgn.getById(doc, "in").source, "sugar");
  assert.equal(getById(doc, "p.in").id, "p.in");
  assert.equal(getById(doc, "sugar"), doc.maps[0].glyphs[0]);
  getById(doc, "sugar").label.text = "Glucose";
  assert.match(sbgn.write(doc), /Glucose/);
  assert.equal(getById(doc, "missing"), undefined);
  const other = sbgn.mapBuilder("other").process("p", {x: 0, y: 0});
  assert.throws(() => m.connect(a, other, "consumption").build(), /another builder/);
});
