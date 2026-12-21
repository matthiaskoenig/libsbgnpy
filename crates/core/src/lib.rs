#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
mod api;
mod builder;
mod edit;
mod model;
mod references;
mod rules;
mod schema;
mod specification;
mod xml;

use roxmltree::{Document as Xml, Node};
use serde::Serialize;

pub use api::request;
pub use builder::{GlyphRef, MapBuilder, Size};
pub use model::*;
use specification::language;
pub use specification::{Catalogue, Specification, Vocabulary, language_of, specifications};
pub use xml::{decode, upconvert};

// The XML model keeps unknown strings for validation. Authoring APIs also
// accept these schema values so editors can complete their names.
macro_rules! vocabulary {
    ($name:ident { $($variant:ident => $value:literal,)* }) => {
        #[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
        pub enum $name { $($variant,)* }

        impl $name {
            /// Return the exact XML attribute value.
            pub const fn as_str(self) -> &'static str {
                match self { $(Self::$variant => $value,)* }
            }
        }

        impl AsRef<str> for $name {
            fn as_ref(&self) -> &str { self.as_str() }
        }

        impl From<$name> for String {
            fn from(value: $name) -> Self { value.as_str().into() }
        }
    };
}

include!("vocabulary.rs");

pub const SBGN_NAMESPACE: &str = "http://sbgn.org/libsbgn/0.3";
pub const RENDER_NAMESPACE: &str = "http://www.sbml.org/sbml/level3/version1/render/version1";
pub(crate) fn sbgn_namespace(ns: Option<&str>) -> bool {
    matches!(
        ns,
        Some(SBGN_NAMESPACE | "http://sbgn.org/libsbgn/0.1" | "http://sbgn.org/libsbgn/0.2")
    )
}

/// One finding. Source coordinates count from one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Issue {
    pub severity: &'static str,
    pub code: String,
    pub message: String,
    pub element_id: Option<String>,
    pub line: u32,
    pub column: u32,
}

impl Issue {
    fn error(code: &str, message: impl Into<String>, node: Node<'_, '_>) -> Self {
        let pos = node.document().text_pos_at(node.range().start);
        Self {
            severity: "error",
            code: code.into(),
            message: message.into(),
            element_id: node.attribute("id").map(String::from),
            line: pos.row,
            column: pos.col,
        }
    }
    fn warning(code: &str, message: impl Into<String>, node: Node<'_, '_>) -> Self {
        Self {
            severity: "warning",
            ..Self::error(code, message, node)
        }
    }
}

fn issues(xml: &str, check: fn(&Xml<'_>) -> Vec<Issue>) -> Vec<Issue> {
    match Xml::parse(xml) {
        Ok(doc) => check(&doc),
        Err(error) => vec![Issue {
            severity: "error",
            code: "xml".into(),
            message: error.to_string(),
            element_id: None,
            line: error.pos().row,
            column: error.pos().col,
        }],
    }
}

/// Check the SBGN-ML schema only.
pub fn validate_schema(xml: &str) -> Vec<Issue> {
    issues(xml, schema::check)
}
/// Check the Render extension schema.
pub fn validate_render(xml: &str) -> Vec<Issue> {
    issues(xml, schema::check_render)
}
/// Apply the basic phase of the bundled libSBGN Schematron for each map.
pub fn validate_schematron(xml: &str) -> Vec<Issue> {
    issues(xml, rules::check)
}

/// Check language declarations and vocabularies only.
pub fn check(xml: &str) -> Vec<Issue> {
    issues(xml, specification::check)
}
/// Check structure, language, geometry and references. Upstream Schematron is a separate opt-in profile.
pub fn validate(xml: &str) -> Vec<Issue> {
    issues(xml, |doc| {
        let mut result = schema::check_with_geometry(doc);
        result.extend(specification::check(doc));
        result.extend(references::check(doc));
        result
    })
}

/// Read a file using the encoding indicated by its XML declaration or BOM.
pub fn read_file(path: impl AsRef<std::path::Path>) -> Result<Document, String> {
    read(&decode(&std::fs::read(path).map_err(|e| e.to_string())?)?)
}
/// Write an SBGN-ML 0.3 file in UTF-8.
pub fn write_file(doc: &Document, path: impl AsRef<std::path::Path>) -> Result<(), String> {
    std::fs::write(path, write(doc)?).map_err(|e| e.to_string())
}
