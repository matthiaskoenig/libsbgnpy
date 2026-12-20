//! XSD IDREF only constrains the lexical form. SBGN also constrains
//! the referenced object's type and which map owns it.
use crate::{Issue, sbgn_namespace};
use roxmltree::{Document, Node};
use std::collections::HashMap;

pub(crate) fn elements<'a>(map: Node<'a, 'a>) -> impl Iterator<Item = Node<'a, 'a>> {
    let mut pending = vec![map];
    std::iter::from_fn(move || {
        let n = pending.pop()?;
        pending.extend(n.children().rev().filter(|child| {
            sbgn_namespace(child.tag_name().namespace())
                && !matches!(child.tag_name().name(), "notes" | "extension")
        }));
        Some(n)
    })
}

pub(crate) fn check(doc: &Document<'_>) -> Vec<Issue> {
    let maps: Vec<_> = doc
        .root_element()
        .children()
        .filter(|n| n.has_tag_name("map") && sbgn_namespace(n.tag_name().namespace()))
        .collect();
    let mut ids = HashMap::new();
    for &map in &maps {
        for node in elements(map) {
            if let Some(id) = node.attribute("id") {
                ids.insert(id.trim(), (map, node));
            }
        }
    }
    let mut issues = vec![];
    for map in maps {
        for node in elements(map) {
            let keys: &[&str] = match node.tag_name().name() {
                "arc" => &["source", "target"],
                "callout" => &["target"],
                "glyph" => &["compartmentRef", "mapRef", "tagRef"],
                _ => continue,
            };
            for &key in keys {
                let Some(id) = node.attribute(key).map(str::trim) else {
                    continue;
                };
                let Some(&(owner, target)) = ids.get(id) else {
                    issues.push(Issue::error(
                        "reference.unresolved",
                        format!("{key} refers to unknown ID '{id}'"),
                        node,
                    ));
                    continue;
                };
                let valid = match key {
                    "mapRef" => {
                        node.attribute("class") == Some("submap") && target.has_tag_name("map")
                    }
                    "tagRef" => {
                        node.attribute("class") == Some("terminal")
                            && target.has_tag_name("glyph")
                            && target.attribute("class") == Some("tag")
                            && node.parent_element().is_some_and(|parent| {
                                parent.attribute("class") == Some("submap")
                                    && parent.attribute("mapRef").is_some_and(|reference| {
                                        Some(reference.trim())
                                            == owner.attribute("id").map(str::trim)
                                    })
                            })
                    }
                    "compartmentRef" => {
                        owner == map
                            && target.has_tag_name("glyph")
                            && target.attribute("class") == Some("compartment")
                    }
                    _ if node.has_tag_name("callout") => {
                        owner == map && (target.has_tag_name("glyph") || target.has_tag_name("arc"))
                    }
                    _ => {
                        owner == map
                            && (target.has_tag_name("glyph") || target.has_tag_name("port"))
                    }
                };
                if !valid {
                    issues.push(Issue::error(
                        "reference.invalid",
                        format!("{key} refers to '{id}' in the wrong map or of the wrong kind"),
                        node,
                    ));
                }
            }
        }
    }
    issues
}
