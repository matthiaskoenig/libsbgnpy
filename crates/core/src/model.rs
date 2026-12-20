//! Typed model and its XML mapping. Attribute and child names are specified once
//! for reading and writing. Open class strings preserve unknown and deprecated values.
use crate::xml::{attribute, attribute_value, compatible, fragment, parse};
use roxmltree::Node;
use serde::{Deserialize, Serialize};

trait Element: Sized {
    fn read(node: Node<'_, '_>) -> Result<Self, String>;
    fn content(&self, out: &mut String, render: bool) -> Result<(), String>;
}

fn missing(n: Node<'_, '_>, field: &str) -> String {
    format!(
        "Missing {field} on <{}> at {}",
        n.tag_name().name(),
        n.document().text_pos_at(n.range().start)
    )
}

// Finite numbers survive the JSON boundary. Reject non-finite coordinates
// here instead of turning them into null in the Python or JavaScript model.
trait Attribute: Sized {
    fn parse(value: &str) -> Option<Self>;
    fn write(&self, out: &mut String, key: &str, render: bool) -> Result<(), String>;
}

impl Attribute for String {
    fn parse(value: &str) -> Option<Self> {
        Some(value.into())
    }
    fn write(&self, out: &mut String, key: &str, render: bool) -> Result<(), String> {
        attribute(out, key, self, render);
        Ok(())
    }
}

impl Attribute for f64 {
    fn parse(value: &str) -> Option<Self> {
        value.trim().parse::<f64>().ok().filter(|v| v.is_finite())
    }
    fn write(&self, out: &mut String, key: &str, render: bool) -> Result<(), String> {
        if !self.is_finite() {
            return Err(format!("Non-finite {key}"));
        }
        attribute(out, key, &self.to_string(), render);
        Ok(())
    }
}

impl Attribute for i64 {
    fn parse(value: &str) -> Option<Self> {
        value.trim().parse().ok()
    }
    fn write(&self, out: &mut String, key: &str, render: bool) -> Result<(), String> {
        attribute(out, key, &self.to_string(), render);
        Ok(())
    }
}

fn attr<T: Attribute>(node: Node<'_, '_>, name: &str) -> Result<Option<T>, String> {
    attribute_value(node, name)
        .map(|s| {
            T::parse(s)
                .ok_or_else(|| format!("Invalid {name}={s:?} on <{}>", node.tag_name().name()))
        })
        .transpose()
}

// Cardinality is expressed by the public Rust field type.
trait Children: Sized {
    fn read_children(parent: Node<'_, '_>, tag: &str) -> Result<Self, String>;
    fn write_children(&self, out: &mut String, tag: &str, render: bool) -> Result<(), String>;
}
impl<T: Element> Children for Option<T> {
    fn read_children(parent: Node<'_, '_>, tag: &str) -> Result<Self, String> {
        let mut nodes = parent.children().filter(|n| n.has_tag_name(tag));
        let result = nodes.next().map(T::read).transpose()?;
        if nodes.next().is_some() {
            return Err(format!("Duplicate <{tag}>"));
        }
        Ok(result)
    }
    fn write_children(&self, out: &mut String, tag: &str, render: bool) -> Result<(), String> {
        if let Some(value) = self {
            value.write_children(out, tag, render)?;
        }
        Ok(())
    }
}
impl<T: Element> Children for Vec<T> {
    fn read_children(parent: Node<'_, '_>, tag: &str) -> Result<Self, String> {
        parent
            .children()
            .filter(|n| n.has_tag_name(tag))
            .map(T::read)
            .collect()
    }
    fn write_children(&self, out: &mut String, tag: &str, render: bool) -> Result<(), String> {
        for item in self {
            item.write_children(out, tag, render)?;
        }
        Ok(())
    }
}
impl<T: Element> Children for T {
    fn read_children(parent: Node<'_, '_>, tag: &str) -> Result<Self, String> {
        Option::<T>::read_children(parent, tag)?.ok_or_else(|| missing(parent, tag))
    }
    fn write_children(&self, out: &mut String, tag: &str, render: bool) -> Result<(), String> {
        out.push('<');
        out.push_str(tag);
        self.content(out, render)?;
        out.push_str("</");
        out.push_str(tag);
        out.push('>');
        Ok(())
    }
}

/// Standalone XML children of a notes or extension element, in document order.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Fragments(pub Vec<String>);

impl Element for Fragments {
    fn read(node: Node<'_, '_>) -> Result<Self, String> {
        Ok(Self(
            node.children()
                .filter(Node::is_element)
                .map(fragment)
                .collect(),
        ))
    }
    fn content(&self, out: &mut String, _: bool) -> Result<(), String> {
        out.push('>');
        for xml in &self.0 {
            let doc = parse(xml)?;
            out.push_str(&fragment(doc.root_element()));
        }
        Ok(())
    }
}

macro_rules! element {
    ($(#[$meta:meta])* $name:ident,
        { $($a:ident:$at:ty => $ax:literal),* },
        { $($b:ident:$bt:ty => $bx:literal),* },
        { $($(#[$attr:meta])* $c:ident:$ct:ty => $cx:literal),* $(,)? }) => {
        #[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
        #[serde(deny_unknown_fields)]
        $(#[$meta])*
        pub struct $name {
            $(pub $a:$at,)*
            $(#[serde(skip_serializing_if="Option::is_none")] pub $b:Option<$bt>,)*
            $($(#[$attr])* pub $c:$ct,)*
        }
        impl Element for $name {
            fn read(node: Node<'_, '_>)->Result<Self,String>{
                crate::xml::check_attributes(node, &[$($ax,)* $($bx),*])?;
                let children: &[&str] = &[$($cx),*];
                for child in node.children().filter(Node::is_element) {
                    if !children.contains(&child.tag_name().name()) || !compatible(node,child) {
                        return Err(format!("Unexpected <{}> in <{}>",child.tag_name().name(), node.tag_name().name()))
                    }
                }
                Ok(Self{
                    $($a:attr(node,$ax)?.ok_or_else(||missing(node,$ax))?,)*
                    $($b:attr(node,$bx)?,)*
                    $($c:Children::read_children(node,$cx)?,)*
                })
            }
            fn content(&self,out:&mut String,render:bool)->Result<(),String>{
                $(self.$a.write(out, $ax, render)?;)*
                $(if let Some(value) = &self.$b { value.write(out, $bx, render)?; })*
                out.push('>');
                $(self.$c.write_children(out,$cx,render)?;)*
                Ok(())
            }
        }
    };
}

macro_rules! sbgn_element {
    ($name:ident, $required:tt, $optional:tt, { $($children:tt)* }) => {
        element!($name, $required, $optional, {
            #[serde(skip_serializing_if="Option::is_none")] notes:Option<Fragments> => "notes",
            #[serde(skip_serializing_if="Option::is_none")] extensions:Option<Fragments> => "extension",
            $($children)*
        });
    };
}

sbgn_element!(Document, {}, {}, {
    #[serde(default)] maps: Vec<Map> => "map"
});
sbgn_element!(Map, {id: String => "id"}, {version: String => "version",
    language: String => "language"}, {
    #[serde(skip_serializing_if = "Option::is_none")] bbox: Option<BoundingBox> => "bbox",
    #[serde(default)] glyphs: Vec<Glyph> => "glyph",
    #[serde(default)] arcs: Vec<Arc> => "arc",
    #[serde(default)] arc_groups: Vec<ArcGroup> => "arcgroup"
});
sbgn_element!(BoundingBox, {x: f64 => "x",
    y: f64 => "y",
    width: f64 => "w",
    height: f64 => "h"}, {}, {});
sbgn_element!(Point, {x: f64 => "x",
    y: f64 => "y"}, {}, {});
sbgn_element!(Port, {id: String => "id",
    x: f64 => "x",
    y: f64 => "y"}, {}, {});
sbgn_element!(Label, {text: String => "text"}, {}, {
    #[serde(skip_serializing_if = "Option::is_none")] bbox: Option<BoundingBox> => "bbox"
});
sbgn_element!(Glyph, {id: String => "id",
    kind: String => "class"}, {
    orientation: String => "orientation",
    compartment_ref: String => "compartmentRef",
    compartment_order: f64 => "compartmentOrder",
    map_ref: String => "mapRef",
    tag_ref: String => "tagRef"
}, {
    #[serde(skip_serializing_if = "Option::is_none")] label: Option<Label> => "label",
    #[serde(skip_serializing_if = "Option::is_none")] state: Option<State> => "state",
    #[serde(skip_serializing_if = "Option::is_none")] clone_marker: Option<CloneMarker> => "clone",
    #[serde(skip_serializing_if = "Option::is_none")] callout: Option<Callout> => "callout",
    #[serde(skip_serializing_if = "Option::is_none")] entity: Option<Entity> => "entity",
    bbox: BoundingBox => "bbox",
    #[serde(default)] glyphs: Vec<Glyph> => "glyph",
    #[serde(default)] ports: Vec<Port> => "port"
});
element!(CloneMarker, {}, {}, {
    #[serde(skip_serializing_if = "Option::is_none")] label: Option<Label> => "label"
});
element!(State, {}, {value: String => "value",
    variable: String => "variable"}, {});
element!(Callout, {}, {target: String => "target"}, {point: Point => "point"
});
element!(Entity, {name: String => "name"}, {}, {});
sbgn_element!(ArcGroup, {kind: String => "class"}, {}, {
    #[serde(default)] glyphs: Vec<Glyph> => "glyph",
    #[serde(default)] arcs: Vec<Arc> => "arc"
});
sbgn_element!(Arc, {id: String => "id",
    kind: String => "class",
    source: String => "source",
    target: String => "target"}, {}, {
    #[serde(default)] glyphs: Vec<Glyph> => "glyph",
    #[serde(default)] ports: Vec<Port> => "port",
    start: Start => "start",
    #[serde(default)] waypoints: Vec<Waypoint> => "next",
    end: Waypoint => "end"
});
element!(Start, {x: f64 => "x",
    y: f64 => "y"}, {}, {});
element!(Waypoint, {x: f64 => "x",
    y: f64 => "y"}, {}, {
    #[serde(default)] control_points: Vec<Point> => "point"
});

element!(RenderInformation, {}, {
    id: String => "id",
    name: String => "name",
    program_name: String => "programName",
    program_version: String => "programVersion",
    background_color: String => "backgroundColor"
}, {
    colors: Colors => "listOfColorDefinitions",
    gradients: Gradients => "listOfGradientDefinitions",
    styles: Styles => "listOfStyles"
});
element!(#[serde(transparent)] Colors, {}, {}, {
    colors: Vec<Color> => "colorDefinition"
});
element!(#[serde(transparent)] Gradients, {}, {}, {
    gradients: Vec<LinearGradient> => "linearGradient"
});
element!(#[serde(transparent)] Styles, {}, {}, {
    styles: Vec<Style> => "style"
});
element!(Color, {id: String => "id",
    value: String => "value"}, {}, {});
element!(LinearGradient, {id: String => "id"}, {x1: String => "x1", x2: String => "x2", y1: String => "y1", y2: String => "y2"}, {
    #[serde(default)] stops: Vec<Stop> => "stop"
});
element!(Stop, {offset: String => "offset",
    color: String => "stop-color"}, {}, {});
element!(Style, {}, {ids: String => "idList",
    roles: String => "roleList",
    types: String => "typeList"}, {graphics: Graphics => "g"
});
element!(Graphics, {}, {
    stroke: String => "stroke",
    stroke_width: f64 => "stroke-width",
    fill: String => "fill",
    fill_rule: String => "fill-rule",
    font_family: String => "font-family",
    font_weight: String => "font-weight",
    font_style: String => "font-style",
    text_anchor: String => "text-anchor",
    vertical_text_anchor: String => "vtext-anchor",
    font_size: i64 => "font-size"
}, {});

/// Parse an SBGN-ML document without imposing a vocabulary or validation profile.
pub fn read(xml: &str) -> Result<Document, String> {
    let doc = parse(xml)?;
    let root = doc.root_element();
    if !root.has_tag_name("sbgn") || !crate::sbgn_namespace(root.tag_name().namespace()) {
        return Err("Expected an SBGN-ML sbgn root element".into());
    }
    Document::read(root)
}

/// Read Render information, including the earlier EML namespace.
pub fn read_render(xml: &str) -> Result<RenderInformation, String> {
    let doc = parse(xml)?;
    let root = doc.root_element();
    if !root.has_tag_name("renderInformation") || !crate::xml::is_render(root) {
        return Err("Expected a Render renderInformation root element".into());
    }
    RenderInformation::read(root)
}

/// Find the first Render information entry by expanded name, ignoring unrelated XML.
pub fn render_from_extension(entries: &[String]) -> Result<Option<RenderInformation>, String> {
    for xml in entries {
        let doc = parse(xml)?;
        let root = doc.root_element();
        if root.has_tag_name("renderInformation") && crate::xml::is_render(root) {
            return RenderInformation::read(root).map(Some);
        }
    }
    Ok(None)
}

fn serialize(value: &impl Element, tag: &str, ns: &str, render: bool) -> Result<String, String> {
    let mut out = format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<{tag} xmlns=\"{ns}\"");
    if render {
        attribute(&mut out, "xmlns:render", ns, false);
    }
    value.content(&mut out, render)?;
    out.push_str(&format!("</{tag}>"));
    if out.chars().any(|c| matches!(c, '\0'..='\x08' | '\x0B' | '\x0C' | '\x0E'..='\x1F' | '\u{FFFE}' | '\u{FFFF}')) {
        return Err("Character forbidden in XML 1.0".into())
    }
    Ok(out)
}

pub fn write(doc: &Document) -> Result<String, String> {
    serialize(doc, "sbgn", crate::SBGN_NAMESPACE, false)
}
pub fn write_render(info: &RenderInformation) -> Result<String, String> {
    serialize(info, "renderInformation", crate::RENDER_NAMESPACE, true)
}
