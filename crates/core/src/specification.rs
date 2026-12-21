//! Version identifiers and language vocabularies shared with both bindings.
use crate::{Issue, sbgn_namespace, schema};
use roxmltree::{Document, Node};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, sync::LazyLock};

#[derive(Debug, Serialize, Deserialize)]
pub struct Catalogue {
    pub versions: BTreeMap<String, Specification>,
    pub languages: BTreeMap<String, Vocabulary>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Specification {
    pub language: String,
    pub level: u32,
    pub version: String,
    pub name: String,
    pub year: Option<u16>,
    pub doi: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Vocabulary {
    pub latest: String,
    pub abbreviation: String,
    pub glyphs: Vec<String>,
    pub arcs: Vec<String>,
    pub deprecated: Vec<String>,
}

pub fn specifications() -> &'static Catalogue {
    static DATA: LazyLock<Catalogue> = LazyLock::new(|| {
        serde_json::from_str(include_str!("specifications.json"))
            .expect("bundled specification catalogue")
    });
    &DATA
}

pub fn language_of(version: Option<&str>, language: Option<&str>) -> Option<&'static str> {
    let data = specifications();
    version
        .and_then(|v| data.versions.get(v))
        .map(|s| s.language.as_str())
        .or_else(|| {
            data.languages
                .get_key_value(language?)
                .map(|(key, _)| key.as_str())
        })
}

pub(crate) fn language(map: Node<'_, '_>) -> Option<&'static str> {
    language_of(map.attribute("version"), map.attribute("language"))
}

pub(crate) fn check(doc: &Document<'_>) -> Vec<Issue> {
    let mut result = vec![];
    let data = specifications();
    for map in doc
        .root_element()
        .children()
        .filter(|n| n.has_tag_name("map") && sbgn_namespace(n.tag_name().namespace()))
    {
        let id = map.attribute("id").unwrap_or("?");
        let version = map.attribute("version");
        let declared = map.attribute("language");
        if version.is_none() && declared.is_none() {
            result.push(Issue::error("language.missing",format!("map '{id}': neither 'version' nor 'language' is set, SBGN-ML 0.3 requires one of them"),map));
        }
        if let (Some(spec), Some(lang)) = (version.and_then(|v| data.versions.get(v)), declared)
            && data.languages.contains_key(lang)
            && spec.language != lang
        {
            result.push(Issue::error(
                "language.mismatch",
                format!(
                    "map '{id}': 'version' is {}, but 'language' is '{lang}'",
                    spec.name
                ),
                map,
            ));
        }
        let Some(lang) = language(map) else { continue };
        let vocab = &data.languages[lang];
        for node in crate::references::elements(map) {
            let tag = node.tag_name().name();
            if !matches!(tag, "glyph" | "arc") {
                continue;
            }
            let Some(kind) = node.attribute("class") else {
                continue;
            };
            let supports = |v: &Vocabulary| {
                let classes = if tag == "glyph" { &v.glyphs } else { &v.arcs };
                classes.iter().any(|k| k == kind)
            };
            let name = node.attribute("id").unwrap_or("?");
            if tag == "glyph" && vocab.deprecated.iter().any(|k| k == kind) {
                result.push(Issue::warning(
                    "class.deprecated",
                    format!("map '{id}': glyph '{name}' has the deprecated class '{kind}'"),
                    node,
                ));
            } else if !supports(vocab) && schema::enumeration(tag, "class").contains(&kind) {
                let supported = data
                    .languages
                    .iter()
                    .filter(|(_, v)| supports(v))
                    .map(|(language, v)| format!("{language} ({})", v.abbreviation))
                    .collect::<Vec<_>>()
                    .join(", ");
                result.push(Issue::error(
                    "class.language",
                    format!(
                        "map '{id}': {tag} '{name}' has the class '{kind}', which is invalid for {lang} ({}). Valid in {supported}.",
                        vocab.abbreviation
                    ),
                    node,
                ));
            }
        }
    }
    result
}
