//! Construction and traversal without depending on XML element names.
use crate::{Arc, BoundingBox, Document, Glyph, Label, Map, Port, language_of, specifications};

impl Document {
    /// Start a single map using the most recent version of PD, ER or AF.
    pub fn new(id: impl Into<String>, language: impl AsRef<str>) -> Result<Self, String> {
        let language = language.as_ref();
        let (_, vocabulary) = specifications()
            .languages
            .iter()
            .find(|(name, v)| {
                name.eq_ignore_ascii_case(language) || v.abbreviation.eq_ignore_ascii_case(language)
            })
            .ok_or_else(|| format!("Unknown SBGN language '{language}'"))?;
        let map = Map {
            id: id.into(),
            version: Some(vocabulary.latest.clone()),
            ..Map::default()
        };
        Ok(Self {
            maps: vec![map],
            ..Self::default()
        })
    }
}

impl Map {
    /// Resolve the version first, falling back to the legacy language.
    pub fn resolved_language(&self) -> Option<&'static str> {
        language_of(self.version.as_deref(), self.language.as_deref())
    }

    /// Iterate over directed arcs, including those in interaction groups.
    pub fn all_arcs(&self) -> impl Iterator<Item = &Arc> {
        self.arcs
            .iter()
            .chain(self.arc_groups.iter().flat_map(|g| g.arcs.iter()))
    }
}

impl Glyph {
    /// Construct a positioned glyph. Unknown classes remain available to validation.
    pub fn new(id: impl Into<String>, kind: impl Into<String>, bbox: BoundingBox) -> Self {
        Self {
            id: id.into(),
            kind: kind.into(),
            bbox,
            ..Self::default()
        }
    }

    /// Set the display text while preserving an existing label's geometry and notes.
    pub fn set_label(&mut self, text: impl Into<String>) {
        self.label.get_or_insert_with(Label::default).text = text.into();
    }
}

impl BoundingBox {
    /// Coordinates specify the top-left corner in map units.
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Self {
        Self {
            x,
            y,
            width,
            height,
            ..Self::default()
        }
    }
}

// Keep mutable and shared lookups in the same traversal order.
macro_rules! lookups {
    ($map:ident, $glyph:ident, $arc:ident, $port:ident, $iter:ident $(, $mut:tt)?) => {
        impl Document {
            /// Look up a map by its XML ID.
            pub fn $map(&$($mut)? self, id: &str) -> Option<&$($mut)? Map> {
                self.maps.$iter().find(|map| map.id == id)
            }
        }

        impl Map {
            /// Find a glyph, including nested glyphs and those on arcs or in groups.
            pub fn $glyph(&$($mut)? self, id: &str) -> Option<&$($mut)? Glyph> {
                fn find<'a>(glyphs: &'a $($mut)? [Glyph], id: &str) -> Option<&'a $($mut)? Glyph> {
                    for glyph in glyphs {
                        if glyph.id == id {
                            return Some(glyph);
                        }
                        if let Some(found) = find(&$($mut)? glyph.glyphs, id) {
                            return Some(found);
                        }
                    }
                    None
                }
                let groups = self.arc_groups.$iter().flat_map(|group| {
                    std::iter::once(&$($mut)? group.glyphs)
                        .chain(group.arcs.$iter().map(|arc| &$($mut)? arc.glyphs))
                });
                std::iter::once(&$($mut)? self.glyphs)
                    .chain(self.arcs.$iter().map(|arc| &$($mut)? arc.glyphs))
                    .chain(groups)
                    .find_map(|glyphs| find(glyphs, id))
            }

            /// Look up an arc by ID, including arcs in interaction groups.
            pub fn $arc(&$($mut)? self, id: &str) -> Option<&$($mut)? Arc> {
                self.arcs.$iter().chain(self.arc_groups.$iter().flat_map(|g| g.arcs.$iter()))
                    .find(|arc| arc.id == id)
            }
        }

        impl Glyph {
            /// Look up a port of this glyph by ID.
            pub fn $port(&$($mut)? self, id: &str) -> Option<&$($mut)? Port> {
                self.ports.$iter().find(|port| port.id == id)
            }
        }

        impl Arc {
            /// Look up a port of this arc by ID.
            pub fn $port(&$($mut)? self, id: &str) -> Option<&$($mut)? Port> {
                self.ports.$iter().find(|port| port.id == id)
            }
        }
    };
}

lookups!(map, glyph, arc, port, iter);
lookups!(map_mut, glyph_mut, arc_mut, port_mut, iter_mut, mut);

impl AsRef<str> for Glyph {
    fn as_ref(&self) -> &str {
        &self.id
    }
}
