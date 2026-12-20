//! Structural validation for the two bundled schemas. Their element names are
//! unique even for local declarations, so each content model can be indexed by
//! local name. This is intentionally limited to the constructs in these XSDs.

use std::{
    collections::{HashMap, HashSet},
    sync::LazyLock,
};

use roxmltree::{Document, Node};

use crate::{Issue, RENDER_NAMESPACE, SBGN_NAMESPACE, sbgn_namespace};

type Declaration = Node<'static, 'static>;
type Schema = HashMap<&'static str, Model>;

static SBGN_XSD: LazyLock<Document<'static>> = LazyLock::new(|| {
    Document::parse(include_str!("../../../src/libsbgnpy/schema/SBGN.xsd")).unwrap()
});
static RENDER_XSD: LazyLock<Document<'static>> = LazyLock::new(|| {
    Document::parse(include_str!("../../../src/libsbgnpy/schema/render.xsd")).unwrap()
});
static SBGN: LazyLock<Schema> = LazyLock::new(|| compile(&SBGN_XSD));
static RENDER: LazyLock<Schema> = LazyLock::new(|| compile(&RENDER_XSD));

const EML: &str = "http://projects.eml.org/bcb/sbml/render/level2";
const CONTENT: &str = "SCHEMAV_ELEMENT_CONTENT";

#[derive(Default)]
struct Model {
    attributes: Vec<Attribute>,
    sequence: Vec<Particle>,
}

struct Attribute {
    name: &'static str,
    required: bool,
    kind: &'static str,
    values: Vec<&'static str>,
}

struct Particle {
    names: Vec<&'static str>,
    min: usize,
    max: usize,
    wildcard: Option<&'static str>,
}

pub(crate) fn enumeration(element: &str, attribute: &str) -> &'static [&'static str] {
    SBGN.get(element)
        .or_else(|| RENDER.get(element))
        .and_then(|model| model.attributes.iter().find(|a| a.name == attribute))
        .map_or(&[], |a| a.values.as_slice())
}

fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap()
}

fn name_of(node: Declaration) -> &'static str {
    node.attribute("name")
        .unwrap_or_else(|| local(node.attribute("ref").unwrap()))
}

fn global(node: Declaration, tag: &str, name: &str) -> Declaration {
    node.document()
        .root_element()
        .children()
        .find(|n| n.has_tag_name(tag) && n.attribute("name") == Some(local(name)))
        .expect("unresolved reference in bundled schema")
}

fn compile(doc: &'static Document<'static>) -> Schema {
    let mut schema = Schema::new();
    for element in doc
        .descendants()
        .filter(|n| n.has_tag_name("element") && n.has_attribute("name"))
    {
        let mut model = Model::default();
        model.read(element);
        assert!(schema.insert(name_of(element), model).is_none());
    }
    schema
}

impl Model {
    fn read(&mut self, node: Declaration) {
        for child in node.children().filter(Node::is_element) {
            match child.tag_name().name() {
                "annotation" => {}
                "complexType" | "complexContent" => self.read(child),
                "extension" => {
                    self.read(global(
                        child,
                        "complexType",
                        child.attribute("base").unwrap(),
                    ));
                    self.read(child);
                }
                "attributeGroup" => self.read(global(child, "attributeGroup", name_of(child))),
                "attribute" => {
                    let name = name_of(child);
                    let definition = if child.has_attribute("ref") {
                        global(child, "attribute", name)
                    } else {
                        child
                    };
                    let kind = definition
                        .attribute("type")
                        .or_else(|| definition.descendants().find_map(|n| n.attribute("base")))
                        .unwrap();
                    self.attributes.push(Attribute {
                        name,
                        required: child.attribute("use") == Some("required"),
                        kind: local(kind),
                        values: definition
                            .descendants()
                            .filter(|n| n.has_tag_name("enumeration"))
                            .map(|n| n.attribute("value").unwrap())
                            .collect(),
                    });
                }
                "sequence" => {
                    for item in child.children().filter(Node::is_element) {
                        if item.has_tag_name("annotation") {
                            continue;
                        }
                        self.sequence.push(Particle::read(item));
                    }
                }
                other => panic!("unsupported bundled schema construct {other}"),
            }
        }
    }
}

impl Particle {
    fn read(item: Declaration) -> Self {
        let mut min = item.attribute("minOccurs").unwrap_or("1").parse().unwrap();
        let max = match item.attribute("maxOccurs").unwrap_or("1") {
            "unbounded" => usize::MAX,
            count => count.parse().unwrap(),
        };
        let mut wildcard = None;
        let names = match item.tag_name().name() {
            "choice" => {
                // Both alternatives in the glyph label/state choice are optional.
                item.children()
                    .filter(|n| n.has_tag_name("element"))
                    .map(|n| {
                        if n.attribute("minOccurs") == Some("0") {
                            min = 0;
                        }
                        name_of(n)
                    })
                    .collect()
            }
            "any" => {
                wildcard = Some(item.attribute("namespace").unwrap_or("##any"));
                Vec::new()
            }
            "element" => vec![name_of(item)],
            other => panic!("unsupported bundled schema particle {other}"),
        };
        Self {
            names,
            min,
            max,
            wildcard,
        }
    }

    fn accepts(&self, node: Node<'_, '_>, namespace: Option<&str>) -> bool {
        let tag = node.tag_name();
        match self.wildcard {
            Some("##any") => true,
            Some(ns) => tag.namespace() == Some(ns),
            None => canonical(tag.namespace()) == namespace && self.names.contains(&tag.name()),
        }
    }
}

fn canonical(namespace: Option<&str>) -> Option<&str> {
    match namespace {
        ns if sbgn_namespace(ns) => Some(SBGN_NAMESPACE),
        Some(EML) => Some(RENDER_NAMESPACE),
        ns => ns,
    }
}

// XML 1.0 (fifth edition) NameStartChar and NameChar, excluding ':' for NCName.
fn name_start(c: char) -> bool {
    matches!(c, 'A'..='Z' | 'a'..='z' | '_' | '\u{C0}'..='\u{D6}' | '\u{D8}'..='\u{F6}'
        | '\u{F8}'..='\u{2FF}' | '\u{370}'..='\u{37D}' | '\u{37F}'..='\u{1FFF}'
        | '\u{200C}'..='\u{200D}' | '\u{2070}'..='\u{218F}' | '\u{2C00}'..='\u{2FEF}'
        | '\u{3001}'..='\u{D7FF}' | '\u{F900}'..='\u{FDCF}' | '\u{FDF0}'..='\u{FFFD}'
        | '\u{10000}'..='\u{EFFFF}')
}

pub(crate) fn ncname(value: &str) -> bool {
    let mut chars = value.chars();
    chars.next().is_some_and(name_start) && chars.all(|c| {
        name_start(c) || matches!(c, '-' | '.' | '0'..='9' | '\u{B7}' | '\u{300}'..='\u{36F}' | '\u{203F}'..='\u{2040}')
    })
}

fn trim_xml(s: &str) -> &str {
    s.trim_matches([' ', '\n', '\r', '\t'])
}

#[derive(Default)]
struct Validator<'a> {
    issues: Vec<Issue>,
    ids: HashSet<&'a str>,
    render: bool,
    geometry: bool,
}

impl<'a> Validator<'a> {
    fn attributes(&mut self, node: Node<'a, '_>, model: &Model) {
        let mut seen = Vec::new();
        for attr in node.attributes() {
            let name = attr.name();
            let kind = node.tag_name().name();
            if attr.namespace() == Some("http://www.w3.org/2001/XMLSchema-instance")
                && matches!(name, "schemaLocation" | "noNamespaceSchemaLocation")
            {
                continue;
            }
            if node.tag_name().namespace() == Some(EML)
                && kind == "linearGradient"
                && attr.namespace().is_none()
                && matches!(name, "z1" | "z2" | "spreadMethod")
            {
                continue;
            }
            // Render fixtures and Python bindings use unqualified attributes,
            // while the global attribute references in render.xsd are qualified.
            let allowed = attr.namespace().is_none()
                || (self.render && canonical(attr.namespace()) == Some(RENDER_NAMESPACE));
            let Some(rule) = model
                .attributes
                .iter()
                .find(|a| a.name == name && allowed && !seen.contains(&name))
            else {
                self.issues.push(Issue::error(
                    "SCHEMAV_CVC_COMPLEX_TYPE_3_2_1",
                    format!("Unexpected attribute '{name}' on <{kind}>"),
                    node,
                ));
                continue;
            };
            seen.push(name);
            let value = if rule.kind == "string" {
                attr.value()
            } else {
                trim_xml(attr.value())
            };
            let valid = match rule.kind {
                "ID" | "IDREF" => ncname(value),
                "integer" => {
                    let digits = value.strip_prefix(['+', '-']).unwrap_or(value);
                    !digits.is_empty() && digits.bytes().all(|c| c.is_ascii_digit())
                }
                "float" => {
                    matches!(value, "INF" | "-INF" | "NaN")
                        || (value.bytes().any(|c| c.is_ascii_digit())
                            && value.parse::<f32>().is_ok())
                }
                "string" | "anyURI" => true,
                other => panic!("unsupported bundled schema type {other}"),
            };
            if self.geometry
                && valid
                && rule.kind == "float"
                && let Ok(number) = value.parse::<f64>()
                && (!number.is_finite()
                    || (kind == "bbox" && matches!(name, "w" | "h") && number < 0.0))
            {
                self.issues.push(Issue::error(
                    "geometry.invalid",
                    format!("Invalid geometry {name}='{value}' on <{kind}>"),
                    node,
                ));
            }
            if !valid {
                self.issues.push(Issue::error(
                    "SCHEMAV_CVC_DATATYPE_VALID_1_2_1",
                    format!("Invalid {} '{value}' for '{name}' on <{kind}>", rule.kind),
                    node,
                ));
            } else if rule.kind == "ID" && !self.ids.insert(value) {
                self.issues.push(Issue::error(
                    "SCHEMAV_CVC_DATATYPE_VALID_1_2_1",
                    format!("Duplicate ID '{value}' on <{kind}>"),
                    node,
                ));
            } else if !rule.values.is_empty() && !rule.values.contains(&value) {
                self.issues.push(Issue::error(
                    "SCHEMAV_CVC_ENUMERATION_VALID",
                    format!("Unknown {kind} {name} '{value}'"),
                    node,
                ));
            }
        }
        for rule in &model.attributes {
            if rule.required && !seen.contains(&rule.name) {
                self.issues.push(Issue::error(
                    "SCHEMAV_CVC_COMPLEX_TYPE_4",
                    format!(
                        "Missing required attribute '{}' on <{}>",
                        rule.name,
                        node.tag_name().name()
                    ),
                    node,
                ));
            }
        }
    }

    fn run(mut self, doc: &'a Document<'_>, root: &str, schema: &Schema, ns: &str) -> Vec<Issue> {
        let first = doc.root_element();
        let namespace = canonical(first.tag_name().namespace());
        if first.tag_name().name() != root || namespace != Some(ns) {
            return vec![Issue::error(
                "SCHEMAV_CVC_ELT_1",
                format!("Expected <{root}> in namespace {ns}"),
                first,
            )];
        }
        let mut pending = vec![first];
        while let Some(node) = pending.pop() {
            let kind = node.tag_name().name();
            let model = &schema[kind];
            self.attributes(node, model);
            if node
                .children()
                .any(|child| child.is_text() && !trim_xml(child.text().unwrap()).is_empty())
            {
                self.issues.push(Issue::error(
                    "SCHEMAV_CVC_COMPLEX_TYPE_2_3",
                    format!("Unexpected text in <{kind}>"),
                    node,
                ));
            }
            let mut children = node.children().filter(Node::is_element).peekable();
            let start = pending.len();
            for particle in &model.sequence {
                let mut count = 0;
                while count < particle.max {
                    let Some(child) = children.next_if(|n| particle.accepts(*n, namespace)) else {
                        break;
                    };
                    if particle.wildcard.is_none() {
                        pending.push(child);
                    }
                    count += 1;
                }
                if count < particle.min {
                    self.issues.push(Issue::error(
                        CONTENT,
                        format!(
                            "Missing required <{}> in <{kind}>",
                            particle.names.join(" or ")
                        ),
                        node,
                    ));
                }
            }
            for child in children {
                self.issues.push(Issue::error(
                    CONTENT,
                    format!(
                        "Unexpected or out-of-order <{}> in <{kind}>",
                        child.tag_name().name()
                    ),
                    child,
                ));
            }
            pending[start..].reverse();
        }
        self.issues
    }
}

pub fn check(doc: &Document<'_>) -> Vec<Issue> {
    Validator::default().run(doc, "sbgn", &SBGN, SBGN_NAMESPACE)
}

pub(crate) fn check_with_geometry(doc: &Document<'_>) -> Vec<Issue> {
    Validator {
        geometry: true,
        ..Validator::default()
    }
    .run(doc, "sbgn", &SBGN, SBGN_NAMESPACE)
}

pub fn check_render(doc: &Document<'_>) -> Vec<Issue> {
    Validator {
        render: true,
        ..Validator::default()
    }
    .run(doc, "renderInformation", &RENDER, RENDER_NAMESPACE)
}
