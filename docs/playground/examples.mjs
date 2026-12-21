export const sample = `<sbgn xmlns="http://sbgn.org/libsbgn/0.3">
  <map id="example" language="process description">
    <glyph id="g1" class="simple chemical">
      <label text="Glucose"/>
      <bbox x="10" y="10" w="40" h="40"/>
    </glyph>
  </map>
</sbgn>`;

export const examples = {
  "Activity flow": `from libsbgnpy import ArcClass, GlyphClass
from libsbgnpy import MapBuilder, MapLanguage

m = MapBuilder("activity", MapLanguage.ACTIVITY_FLOW)
activity = GlyphClass.BIOLOGICAL_ACTIVITY
signal = m.glyph("a", activity, "Signal", x=0, y=0)
response = m.glyph("b", activity, "Response", x=180, y=0)
m.connect(signal, response, ArcClass.POSITIVE_INFLUENCE)

doc = m.build()
glyphs = doc["maps"]["activity"]["glyphs"]
print("Created", len(glyphs), "activities")`,

  "Process description": `from libsbgnpy import MapBuilder, GlyphClass, ArcClass

m = MapBuilder("reaction")
chemical = GlyphClass.SIMPLE_CHEMICAL
a = m.glyph("a", chemical, "Glucose", x=0, y=0)
p = m.process("p", x=140, y=0)
b = m.glyph("b", chemical, "Fructose", x=280, y=0)
m.connect(a, p, ArcClass.CONSUMPTION)
m.connect(p, b, ArcClass.PRODUCTION)

doc = m.build()
for arc in doc["maps"]["reaction"]["arcs"]:
    print(arc["kind"], arc["source"], arc["target"])`,

  "Local rendering": `from libsbgnpy import core, render_sbgn

m = core.MapBuilder("reaction")
m.glyph("a", "simple chemical", "A", x=0, y=0)
m.process("p", x=130, y=0)
m.glyph("b", "simple chemical", "B", x=260, y=0)
m.glyph("e", "macromolecule", "Enzyme", x=130, y=-95)
m.connect("a", "p", "consumption")
m.connect("p", "b", "production")
m.connect("e", "p", "catalysis")

reaction = m.build()
render_sbgn(reaction, "reaction.svg", styles={
    "e": {"fill": "#ffdab8", "stroke": "#be4a20"},
    "b": {"fill": "#c4f2e7"},
})`,

  "Entity relationship": `from libsbgnpy import core

m = core.MapBuilder("binding", "ER")
m.glyph("a", "entity", "Ligand", x=0, y=0)
m.glyph("b", "entity", "Receptor", x=230, y=0)
m.connect("a", "b", "interaction")
doc = m.build()

style = core.write_render({
    "id": "bindingStyle",
    "colors": [{"id": "blue", "value": "#8fcbef"}],
    "gradients": [{"id": "sky", "stops": [
        {"offset": "0%", "color": "#ffffff"},
        {"offset": "100%", "color": "blue"},
    ]}],
    "styles": [{"ids": "a", "graphics": {
        "fill": "sky", "stroke": "#145681",
    }}],
})
assert not core.validate_render(style)
doc["maps"][0]["extensions"] = [style]`,

  "Edit a label": `from libsbgnpy import core

doc = core.read(xml)
glyph = core.get_by_id(doc, "g1")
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
