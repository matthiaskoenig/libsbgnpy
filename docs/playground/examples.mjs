export const sample = `<sbgn xmlns="http://sbgn.org/libsbgn/0.3">
  <map id="example" language="process description">
    <glyph id="g1" class="simple chemical">
      <label text="Glucose"/>
      <bbox x="10" y="10" w="40" h="40"/>
    </glyph>
  </map>
</sbgn>`;

export const examples = {
  "Activity flow": `from libsbgnpy import core

m = core.MapBuilder("activity", "AF")
m.glyph("a", "biological activity", "Signal", x=0, y=0)
m.glyph("b", "biological activity", "Response", x=180, y=0)
m.connect("a", "b", "positive influence")

doc = m.build()
print("Created", len(doc["maps"][0]["glyphs"]), "activities")`,

  "Process description": `from libsbgnpy import core

m = core.MapBuilder("reaction", "PD")
m.glyph("a", "simple chemical", "Glucose", x=0, y=0)
m.glyph("b", "simple chemical", "Fructose", x=280, y=0)
m.process("p", x=140, y=0)
m.connect("a", "p", "consumption")
m.connect("p", "b", "production")

doc = m.build()
for arc in doc["maps"][0]["arcs"]:
    print(arc["kind"], arc["source"], arc["target"])`,

  "Edit a label": `from libsbgnpy import core

doc = core.read(xml)
glyph = doc["maps"][0]["glyphs"][0]
print("Original label", glyph["label"]["text"])
glyph["label"]["text"] = "Fructose"`,

  "Find a validation error": `from libsbgnpy import core

doc = core.read(xml)
# Restore "simple chemical" to fix the glyph class.
doc["maps"][0]["glyphs"][0]["kind"] = "chemical"`,

  "Compare checks": `from libsbgnpy import core

for check in [core.validate_schema, core.validate_schematron]:
    issues = check(xml)
    print(check.__name__, len(issues), "findings")
    for issue in issues:
        print(issue["code"], issue["message"])`,
};

export const uploaded = `from libsbgnpy import core

# Inspect the original XML. Assign to doc to save edits.
for m in core.read(xml)["maps"]:
    print(m["id"], core.map_language(m))
    print(len(m["glyphs"]), "glyphs,", len(m["arcs"]), "arcs")

# doc = core.read(xml)
# doc["maps"][0]["id"] = "edited"`;
