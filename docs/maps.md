# Create and edit maps

Start with `MapBuilder` to place glyphs and draw connecting arcs. Try this example in the [browser scratchpad](pyodide.md) or with [libsbgnpy 0.11.0 or later](installation.md). For an existing file, skip to [finding elements by ID](#find-and-edit-elements).

## Build a reaction

```python
from libsbgnpy import ArcClass, GlyphClass, MapBuilder, core

m = MapBuilder("reaction")
chemical = GlyphClass.SIMPLE_CHEMICAL
substrate = m.glyph("s", chemical, "Glucose", x=40, y=50)
process = m.process("p", x=160, y=50)
product = m.glyph("b", chemical, "Product", x=280, y=50)

m.connect(substrate, process, ArcClass.CONSUMPTION)
output = m.connect(process, "b", ArcClass.PRODUCTION, id="out")
product.label = "Fructose"
doc = m.build()
print(core.validate(core.write(doc)))
```

An empty list means the checks found no problems. To try a change, set `product.x = 320` and call `m.build()` again. The builder recomputes the arc endpoints and leaves previous documents unchanged.

- **Choose a language.** The default is Process Description. For Activity Flow or Entity Relationship, pass `MapLanguage.ACTIVITY_FLOW` or `MapLanguage.ENTITY_RELATIONSHIP` as the second argument. The builder selects the latest registered version.
- **Place glyphs.** Coordinates mark the center. Set `width` and `height` to override the class defaults. A horizontal process has input and output ports. Place substrates on the left and products on the right.
- **Connect endpoints.** Use returned glyphs, IDs or a mix. Create both endpoints first. An object connection follows changes to the glyph ID before building. A string refers to that exact ID.
- **Edit before building.** Keep the returned object or use `m["b"]` or `m[2]` to retrieve it. Give an arc an explicit ID to look it up before building. Rust assigns omitted arc IDs during the build.

## Choose classes for a map language

Use `GLYPH_CLASSES` and `ARC_CLASSES` to look up the available enum values for each `MapLanguage`. These dictionaries are also available in the [browser scratchpad](pyodide.md).

```python
from libsbgnpy import ARC_CLASSES, GLYPH_CLASSES, ArcClass, GlyphClass, MapLanguage

af = MapLanguage.ACTIVITY_FLOW
assert GlyphClass.BIOLOGICAL_ACTIVITY in GLYPH_CLASSES[af]
assert ArcClass.POSITIVE_INFLUENCE in ARC_CLASSES[af]
print(sorted(g.value for g in GLYPH_CLASSES[af]))
```

The builder accepts recognized SBGN classes so you can inspect the whole map even when a class belongs to another language. Run `core.check(core.write(doc))` or `core.validate(core.write(doc))` to see all mismatches. Each `class.language` error identifies the element and lists the languages that support its class. The scratchpad shows these errors in **Findings**. A misspelled or unknown class still raises `ValueError` at build time.

## Find and edit elements

The document contains maps, glyphs, arcs and ports in their original order. Use a string ID to select a direct child or an integer to select by position. Both forms return the same object.

```python
reaction = doc["maps"]["reaction"]
assert reaction is doc["maps"][0]
reaction["glyphs"]["s"]["label"]["text"] = "D-glucose"
print(reaction["arcs"]["out"]["target"])
print(reaction["glyphs"]["p"]["ports"]["p.in"])
```

If you do not know the parent, search the whole document or a single map. The search includes nested glyphs, arc groups and ports. It returns `None` if no element matches. Direct indexing by an unknown ID raises `KeyError`.

```python
glyph = core.get_by_id(doc, "b")
if glyph is not None:
    glyph["label"] = {"text": "D-fructose"}
xml = core.write(doc)
print(core.validate(xml))
```

Edits to a built document change that document only. Use the builder to move or rename connected objects before building. If you change IDs in a finished document, update references and validate it before saving. See [Render](images.md) for image export.

## Python dataclasses

For explicit bounding boxes, curved arcs, annotations and extensions, you can also use the schema classes below. The file readers return these classes. Use `sbgn.map["adh_map"].glyph["glyph1"]` for direct access or `sbgn.get_by_id("glyph1")` to search the tree. See [Reading and writing](io.md) for a file example.

### The document

An SBGN-ML document is an `Sbgn` object holding one or more `Map` objects. A map declares the specification it follows, an optional bounding box, and holds the glyphs and arcs it is drawn from:

```python
from libsbgnpy import LATEST_MAP_VERSIONS, Bbox, Map, MapLanguage, Sbgn

map = Map(
    id="ethanol_map",
    version=LATEST_MAP_VERSIONS[MapLanguage.PROCESS_DESCRIPTION],
    language=MapLanguage.PROCESS_DESCRIPTION,
    bbox=Bbox(x=0, y=0, w=363, h=253),
)
sbgn = Sbgn(map=[map])
```

The language of the map decides which vocabulary of glyphs and arcs applies:

| language | what it describes |
| --- | --- |
| `MapLanguage.PROCESS_DESCRIPTION` | what is converted into what |
| `MapLanguage.ENTITY_RELATIONSHIP` | which entity influences which other entity |
| `MapLanguage.ACTIVITY_FLOW` | the flow of activity between the entities |

Use `LATEST_MAP_VERSIONS` to choose a version by language. SBGN-ML 0.3 prefers `version` and also accepts the older `language` attribute. Set both for tools that only understand `language`. [Resolve the language](specifications.md#the-version-of-a-map) with `map_language`.

Use keyword arguments such as `Map(id="ethanol_map")`. Each collection starts empty. Add elements with `append` or pass a list to the constructor.

### Glyphs

A `Glyph` is a node of the map. It carries its class, an id which the arcs refer to, an optional `Label` and the `Bbox` it is drawn in:

```python
from libsbgnpy import Bbox, Glyph, GlyphClass, Label

map.glyph.append(
    Glyph(
        id="ethanol",
        class_value=GlyphClass.SIMPLE_CHEMICAL,
        label=Label(text="Ethanol"),
        bbox=Bbox(x=40, y=120, w=60, h=60),
    )
)
```

The class of a glyph is the shape it is drawn as, `GlyphClass` has all classes of the three languages, e.g., `SIMPLE_CHEMICAL`, `MACROMOLECULE`, `COMPLEX`, `PROCESS`, `COMPARTMENT`, `BIOLOGICAL_ACTIVITY` or `PHENOTYPE`. Only some of them belong to the language of a map, see [Glyphs and arcs of every language](specifications.md#glyphs-and-arcs-of-every-language). The attribute is called `class_value`, since `class` is a python keyword.

!!! note "Coordinates"

    A bounding box is given in the coordinate system of the map: `x` and `y` are the top left corner, `w` and `h` the width and the height. There is no unit, the numbers are pixels of the drawing, and `y` grows downwards.

Glyphs are nested: a compartment or a complex holds the glyphs inside it in its own `glyph` list, and the auxiliary units of an entity, e.g., a state variable or a unit of information, are glyphs as well:

```python
complex = Glyph(
    id="complex1",
    class_value=GlyphClass.COMPLEX,
    bbox=Bbox(x=20, y=20, w=200, h=120),
)
complex.glyph.append(
    Glyph(
        id="subunit1",
        class_value=GlyphClass.MACROMOLECULE,
        label=Label(text="ADH1"),
        bbox=Bbox(x=40, y=40, w=80, h=40),
    )
)
```

A `Glyph.Clone` marks an entity which is drawn more than once in the same map, so that a reader knows the two circles are the same molecule:

```python
Glyph(
    id="nad",
    class_value=GlyphClass.SIMPLE_CHEMICAL,
    label=Label(text="NAD+"),
    bbox=Bbox(x=40, y=190, w=60, h=60),
    clone=Glyph.Clone(),
)
```

### Ports and arcs

An `Arc` connects a source with a target, both given as the id of a glyph or of a port. Its class states what the connection means, and `Arc.Start` and `Arc.End` are the points it is drawn between:

```python
from libsbgnpy import Arc, ArcClass

map.arc.append(
    Arc(
        id="a01",
        class_value=ArcClass.CONSUMPTION,
        source="ethanol",
        target="pn1.1",
        start=Arc.Start(x=98, y=160),
        end=Arc.End(x=136, y=180),
    )
)
```

A process glyph is not connected directly: it carries `Port` objects, one for each side, and the arcs attach to those. This is what makes the direction of a reaction unambiguous:

```python
from libsbgnpy import GlyphOrientation, Port

Glyph(
    id="pn1",
    class_value=GlyphClass.PROCESS,
    orientation=GlyphOrientation.HORIZONTAL,
    bbox=Bbox(x=148, y=168, w=24, h=24),
    port=[
        Port(id="pn1.1", x=136, y=180),
        Port(id="pn1.2", x=184, y=180),
    ],
)
```

`ArcClass` covers the arcs of the three languages, e.g., `CONSUMPTION` and `PRODUCTION` for the substrates and products of a process, `CATALYSIS`, `INHIBITION`, `STIMULATION` and `MODULATION` for the influences on it, and `LOGIC_ARC` for the input of a logical operator.

### Labels

A `Label` is the text drawn on a glyph. The text is unicode, so greek letters, primes and the characters which have to be escaped in XML are written as they are:

```python
Glyph(
    id="glyph1",
    class_value=GlyphClass.MACROMOLECULE,
    label=Label(text="α/β hydrolase"),
    bbox=Bbox(x=5, y=70, w=160, h=60),
)
```

The serializer escapes what has to be escaped, see [Reading and writing](io.md), and the round trip returns the text unchanged. Line breaks in a label are allowed, they are drawn as line breaks.

### Notes and extensions

Every element of a map, from the document down to a single port, inherits from `Sbgnbase` and can therefore carry `notes` with a human readable description and an `extension` with additional machine readable content, see [Notes and extensions](extensions.md).

## Examples

The runnable examples are in [`examples/`](https://github.com/matthiaskoenig/libsbgnpy/tree/develop/examples):

| example | what it shows |
| --- | --- |
| [`write.py`](https://github.com/matthiaskoenig/libsbgnpy/blob/develop/examples/write.py) | create SBGN documents from scratch |
| [`clone_marker.py`](https://github.com/matthiaskoenig/libsbgnpy/blob/develop/examples/clone_marker.py) | mark glyphs which occur more than once |
| [`labels.py`](https://github.com/matthiaskoenig/libsbgnpy/blob/develop/examples/labels.py) | special characters in labels |
