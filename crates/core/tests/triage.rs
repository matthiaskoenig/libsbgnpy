//! Witnesses for docs/schematron-triage.md. Pin current upstream behavior so
//! updating the rule set requires reviewing the corresponding decisions.
use libsbgn_core::{validate, validate_schematron};

fn glyph(id: &str, class: &str, children: &str) -> String {
    format!(
        r#"<glyph id="{id}" class="{class}"><bbox x="0" y="0" w="20" h="20"/>{children}</glyph>"#
    )
}

fn arc(id: &str, class: &str, source: &str, target: &str) -> String {
    format!(
        r#"<arc id="{id}" class="{class}" source="{source}" target="{target}"><start x="0" y="0"/><end x="20" y="20"/></arc>"#
    )
}

fn rules(version: &str, components: &[String]) -> Vec<(String, String)> {
    let xml = format!(
        r#"<sbgn xmlns="http://sbgn.org/libsbgn/0.3"><map id="m" version="http://identifiers.org/combine.specifications/sbgn.{version}">{}</map></sbgn>"#,
        components.concat()
    );
    assert_eq!(validate(&xml), [], "{xml}");
    validate_schematron(&xml)
        .into_iter()
        .map(|i| (i.code, i.element_id.unwrap_or_default()))
        .collect()
}

const PD: &str = "pd.level-1.version-2.1";
const AF: &str = "af.level-1.version-1.2";
const ER: &str = "er.level-1.version-2";

#[test]
fn pd_equivalence_logic_arcs() {
    let actual = rules(
        PD,
        &[
            glyph("a", "macromolecule", ""),
            glyph("b", "macromolecule", ""),
            glyph("generic", "macromolecule", ""),
            glyph(
                "eq",
                "equivalence",
                r#"<port id="in" x="-10" y="10"/><port id="out" x="30" y="10"/>"#,
            ),
            arc("first", "logic arc", "a", "in"),
            arc("second", "logic arc", "b", "in"),
            arc("result", "logic arc", "out", "generic"),
        ],
    );
    assert_eq!(
        actual,
        [
            ("pd10124", "result"),
            ("pd10125", "first"),
            ("pd10125", "second"),
            ("pd10125", "result"),
            ("pd10142", "first"),
            ("pd10142", "second"),
            ("pd10142", "result")
        ]
        .map(|(code, id)| (code.into(), id.into()))
    );
}

#[test]
fn pd_compartment_can_refer_to_tag() {
    assert_eq!(
        rules(
            PD,
            &[
                glyph("c", "compartment", ""),
                glyph("t", "tag", ""),
                arc("link", "equivalence arc", "c", "t")
            ]
        ),
        [("pd10127".into(), "link".into())]
    );
}

#[test]
fn af_annotation_is_a_language_glyph() {
    assert_eq!(
        rules(AF, &[glyph("note", "annotation", "")]),
        [("af10104".into(), "note".into())]
    );
}

#[test]
fn er_influence_can_target_absolute_inhibition() {
    let inhibition = arc("inhibition", "absolute inhibition", "a", "p")
        .replace("<start", r#"<port id="anchor" x="10" y="10"/><start"#);
    assert_eq!(
        rules(
            ER,
            &[
                glyph("a", "entity", ""),
                glyph("b", "entity", ""),
                glyph("p", "phenotype", ""),
                inhibition,
                arc("effect", "stimulation", "b", "anchor")
            ]
        ),
        [("er10107".into(), "effect".into())]
    );
}

#[test]
fn missing_semantic_checks() {
    assert!(rules(PD, &[glyph("p", "phenotype", "")]).is_empty());
    let units = glyph("u1", "unit of information", "") + &glyph("u2", "unit of information", "");
    assert!(rules(AF, &[glyph("a", "biological activity", &units)]).is_empty());
    let state = |id: &str| {
        format!(
            r#"<glyph id="{id}" class="state variable"><state variable="site"/><bbox x="0" y="0" w="10" h="10"/></glyph>"#
        )
    };
    let states = state("s1") + &state("s2");
    assert!(rules(ER, &[glyph("e", "entity", &states)]).is_empty());
}
