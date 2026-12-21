//! Single-map authoring with explicit coordinates and automatic arc geometry.
use std::collections::{HashMap, HashSet};

use serde::Deserialize;

use crate::{
    Arc, BoundingBox, Document, Glyph, Port, Start, Vocabulary, Waypoint, schema, specifications,
};

/// Construct one versioned map. Coordinates are **centers** in SBGN map units.
/// Add endpoints before connecting them. Use the resulting document directly
/// for nested glyphs, arc groups, bends and custom ports.
///
/// ```
/// use libsbgn_core::{MapBuilder, validate_schematron, write};
/// let mut m = MapBuilder::new("conversion", "PD")?;
/// m.glyph("a", "simple chemical", "A", 40., 50.)?;
/// m.process("p", 150., 50.)?;
/// m.glyph("b", "simple chemical", "B", 260., 50.)?;
/// m.connect("a", "p", "consumption")?;
/// m.connect("p", "b", "production")?;
/// let xml = write(&m.build())?;
/// assert!(validate_schematron(&xml).is_empty());
/// # Ok::<(), String>(())
/// ```
pub struct MapBuilder {
    document: Document,
    vocabulary: &'static Vocabulary,
    ids: HashSet<String>,
    glyphs: HashMap<String, usize>,
    next_arc: usize,
}

/// Owned reference to a builder glyph. Keep it across calls to the builder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlyphRef {
    /// ID used to connect this glyph and look it up in the built map.
    pub id: String,
}

impl AsRef<str> for GlyphRef {
    fn as_ref(&self) -> &str {
        &self.id
    }
}

/// Optional dimensions for a builder glyph. Omitted values depend on its class.
#[derive(Clone, Copy, Default, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Size {
    pub width: Option<f64>,
    pub height: Option<f64>,
}

fn is_process(kind: &str) -> bool {
    matches!(
        kind,
        "process" | "omitted process" | "uncertain process" | "association" | "dissociation"
    )
}

fn id_available(ids: &HashSet<String>, id: &str) -> Result<(), String> {
    if !schema::ncname(id) {
        return Err(format!("Invalid XML ID '{id}'"));
    }
    if ids.contains(id) {
        return Err(format!("Duplicate ID '{id}'"));
    }
    Ok(())
}

impl MapBuilder {
    /// Select the latest registered specification for PD, AF or ER.
    pub fn new(id: &str, language: impl AsRef<str>) -> Result<Self, String> {
        let document = Document::new(id, language)?;
        let language = document.maps[0]
            .resolved_language()
            .ok_or("Unknown map language")?;
        let mut ids = HashSet::new();
        id_available(&ids, id)?;
        ids.insert(id.into());
        Ok(Self {
            document,
            vocabulary: &specifications().languages[language],
            ids,
            glyphs: HashMap::new(),
            next_arc: 1,
        })
    }

    /// Add a labeled glyph using the default size for its class.
    pub fn glyph(
        &mut self,
        id: &str,
        kind: impl AsRef<str>,
        label: &str,
        x: f64,
        y: f64,
    ) -> Result<GlyphRef, String> {
        self.place(id, kind, Some(label), [x, y], Size::default())
    }

    /// Add a horizontal PD process with input and output ports.
    pub fn process(&mut self, id: &str, x: f64, y: f64) -> Result<GlyphRef, String> {
        self.place(id, "process", None, [x, y], Size::default())
    }

    /// Add a glyph with an optional label and custom dimensions.
    pub fn place(
        &mut self,
        id: &str,
        kind: impl AsRef<str>,
        label: Option<&str>,
        [x, y]: [f64; 2],
        size: Size,
    ) -> Result<GlyphRef, String> {
        let kind = kind.as_ref();
        if !self.vocabulary.glyphs.iter().any(|g| g == kind) {
            return Err(format!(
                "Unknown {} glyph class '{kind}'",
                self.vocabulary.abbreviation
            ));
        }
        id_available(&self.ids, id)?;
        let (w, h) = match kind {
            k if is_process(k) => (24., 24.),
            "simple chemical" | "source and sink" | "and" | "or" | "not" | "delay"
            | "equivalence" => (40., 40.),
            _ => (96., 48.),
        };
        let w = size.width.unwrap_or(w);
        let h = size.height.unwrap_or(h);
        if w <= 0.
            || h <= 0.
            || [x - w / 2. - 12., x + w / 2. + 12., y - h / 2., y + h / 2.]
                .iter()
                .any(|v| !v.is_finite())
        {
            return Err(format!(
                "Glyph '{id}' needs finite coordinates and positive dimensions"
            ));
        }
        let mut glyph = Glyph::new(id, kind, BoundingBox::new(x - w / 2., y - h / 2., w, h));
        if let Some(text) = label {
            glyph.set_label(text)
        }
        if is_process(kind) || matches!(kind, "and" | "or" | "not" | "delay" | "equivalence") {
            for (suffix, direction) in [("in", -1.), ("out", 1.)] {
                let port = format!("{id}.{suffix}");
                id_available(&self.ids, &port)?;
                glyph.ports.push(Port {
                    id: port,
                    x: x + direction * (w / 2. + 12.),
                    y,
                    ..Port::default()
                });
            }
            self.ids.extend(glyph.ports.iter().map(|p| p.id.clone()));
        }
        let glyphs = &mut self.document.maps[0].glyphs;
        self.ids.insert(id.into());
        self.glyphs.insert(id.into(), glyphs.len());
        glyphs.push(glyph);
        Ok(GlyphRef { id: id.into() })
    }

    /// Connect glyph IDs with a straight arc and an automatically assigned ID.
    pub fn connect(
        &mut self,
        source: impl AsRef<str>,
        target: impl AsRef<str>,
        kind: impl AsRef<str>,
    ) -> Result<&Arc, String> {
        while self.ids.contains(&format!("arc{}", self.next_arc)) {
            self.next_arc += 1
        }
        self.connect_as(&format!("arc{}", self.next_arc), source, target, kind)
    }

    /// Connect glyph IDs using an explicit arc ID. Flux arcs use process ports,
    /// while modulation targets the process body.
    pub fn connect_as(
        &mut self,
        id: &str,
        source: impl AsRef<str>,
        target: impl AsRef<str>,
        kind: impl AsRef<str>,
    ) -> Result<&Arc, String> {
        let (source, target, kind) = (source.as_ref(), target.as_ref(), kind.as_ref());
        id_available(&self.ids, id)?;
        if !self.vocabulary.arcs.iter().any(|a| a == kind) {
            return Err(format!(
                "Unknown {} arc class '{kind}'",
                self.vocabulary.abbreviation
            ));
        }
        let map = &mut self.document.maps[0];
        let index = |name: &str| {
            self.glyphs
                .get(name)
                .copied()
                .ok_or_else(|| format!("Unknown endpoint '{name}'"))
        };
        let a = &map.glyphs[index(source)?];
        let b = &map.glyphs[index(target)?];
        let a_port = port_for(a, kind, true);
        let b_port = port_for(b, kind, false);
        let (sx, sy) = endpoint(a, a_port, anchor(b, b_port))?;
        let (tx, ty) = endpoint(b, b_port, anchor(a, a_port))?;
        map.arcs.push(Arc {
            id: id.into(),
            kind: kind.into(),
            source: a_port.map_or(&a.id, |p| &p.id).clone(),
            target: b_port.map_or(&b.id, |p| &p.id).clone(),
            start: Start { x: sx, y: sy },
            end: Waypoint {
                x: tx,
                y: ty,
                ..Waypoint::default()
            },
            ..Arc::default()
        });
        self.ids.insert(id.into());
        Ok(map.arcs.last().expect("just inserted"))
    }

    /// Return the owned document with no serialization or cloning.
    pub fn build(self) -> Document {
        self.document
    }
}

fn port_for<'a>(g: &'a Glyph, kind: &str, source: bool) -> Option<&'a Port> {
    if is_process(&g.kind) {
        return match (kind, source) {
            ("production", true) => g.ports.get(1),
            ("consumption", false) => g.ports.first(),
            _ => None,
        };
    }
    if source || kind == "logic arc" {
        g.ports.get(usize::from(source))
    } else {
        None
    }
}

fn anchor(g: &Glyph, port: Option<&Port>) -> (f64, f64) {
    let b = &g.bbox;
    port.map_or((b.x + b.width / 2., b.y + b.height / 2.), |p| (p.x, p.y))
}

fn endpoint(g: &Glyph, port: Option<&Port>, other: (f64, f64)) -> Result<(f64, f64), String> {
    let (x, y) = anchor(g, port);
    if port.is_some() {
        return Ok((x, y));
    }
    let (dx, dy) = (other.0 - x, other.1 - y);
    let u = dx / (g.bbox.width / 2.);
    let v = dy / (g.bbox.height / 2.);
    let scale = match g.kind.as_str() {
        "simple chemical" | "source and sink" | "unspecified entity" => u.hypot(v),
        _ => u.abs().max(v.abs()),
    };
    if scale == 0. || !scale.is_finite() {
        return Err(format!("Cannot determine an arc direction for '{}'", g.id));
    }
    Ok((x + dx / scale, y + dy / scale))
}

// Bindings send a batch, so construction costs one boundary crossing per map.
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub(crate) enum Step {
    Glyph {
        id: String,
        kind: String,
        label: Option<String>,
        x: f64,
        y: f64,
        #[serde(default)]
        size: Size,
    },
    Connect {
        id: Option<String>,
        source: String,
        target: String,
        kind: String,
    },
}

pub(crate) fn build(id: &str, language: &str, steps: Vec<Step>) -> Result<Document, String> {
    let mut m = MapBuilder::new(id, language)?;
    for step in steps {
        match step {
            Step::Glyph {
                id,
                kind,
                label,
                x,
                y,
                size,
            } => {
                m.place(&id, &kind, label.as_deref(), [x, y], size)?;
            }
            Step::Connect {
                id: Some(id),
                source,
                target,
                kind,
            } => {
                m.connect_as(&id, &source, &target, &kind)?;
            }
            Step::Connect {
                id: None,
                source,
                target,
                kind,
            } => {
                m.connect(&source, &target, &kind)?;
            }
        };
    }
    Ok(m.build())
}
