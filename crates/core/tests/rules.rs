use libsbgn_core::validate_schematron;
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
};

fn fixtures(dir: &str) -> impl Iterator<Item = PathBuf> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(dir);
    fs::read_dir(path)
        .unwrap()
        .map(|f| f.unwrap().path())
        .filter(|p| p.extension().is_some_and(|s| s == "sbgn"))
}

fn codes(path: &Path) -> BTreeSet<String> {
    validate_schematron(&fs::read_to_string(path).unwrap())
        .into_iter()
        .map(|i| i.code)
        .collect()
}

#[test]
fn upstream_examples() {
    for lang in ["AF", "ER", "PD"] {
        let files = fixtures(&format!("schematron/{lang}")).collect::<Vec<_>>();
        assert!(!files.is_empty());
        for path in files {
            let name = path.file_stem().unwrap().to_str().unwrap();
            let (rule, outcome) = name.split_once('-').unwrap();
            let found = codes(&path);
            assert_eq!(
                found.contains(rule),
                outcome.starts_with("fail"),
                "{name} produced {found:?}"
            );
        }
    }
}

#[test]
fn reference_maps() {
    for lang in ["AF", "ER", "PD"] {
        for path in fixtures(lang) {
            let expected = match path.file_name().unwrap().to_str().unwrap() {
                "AF_Reference_Card.sbgn" => "af10111 af10112 af10113",
                "ER_Reference_Card.sbgn" => "er10102 er10104",
                "PD_Reference_Card.sbgn" => {
                    "pd10104 pd10108 pd10111 pd10125 pd10126 pd10127 pd10128 pd10131 pd10132 pd10141 pd10142"
                }
                "annotation.sbgn"
                | "labeledCloneMarker.sbgn"
                | "multimer2.sbgn"
                | "statesType2.sbgn"
                | "utf8_test_case_with_byte_order_mark.sbgn"
                | "utf8_test_case_without_byte_order_mark.sbgn"
                    if lang == "PD" =>
                {
                    "pd10131"
                }
                _ => "",
            };
            assert_eq!(
                codes(&path),
                expected.split_whitespace().map(str::to_owned).collect(),
                "{path:?}"
            );
        }
    }
}

#[test]
fn legacy_diagnostic() {
    let xml = include_str!("../../../tests/data/schematron/PD/pd10101-fail.sbgn");
    let issues = validate_schematron(&format!(
        "\u{feff}{}",
        xml.replace("libsbgn/0.3", "libsbgn/0.2")
    ));
    assert_eq!(issues[0].code, "pd10101");
    assert_eq!(
        issues[0].message,
        "Arc with class consumption must have source reference to glyph of EPN classes"
    );
    assert_eq!(issues[0].element_id.as_deref(), Some("a01"));
}

#[test]
fn independent_maps() {
    let map = r#"<map language="activity flow"><glyph class="biological activity" id="a"/></map>"#;
    let xml = format!(
        r#"<sbgn xmlns="http://sbgn.org/libsbgn/0.3">{map}{map}
        <map><arc class="consumption"/></map>
        <map language="entity relationship"><arc class="interaction" target="a"/></map></sbgn>"#
    );
    let issues = validate_schematron(&xml);
    assert_eq!(
        issues.iter().map(|i| i.code.as_str()).collect::<Vec<_>>(),
        ["00002", "er10103", "er10104"]
    );
}

#[test]
fn distinct_targets_per_process_port() {
    for (target, broken) in [
        (r#"target="a""#, false),
        (r#"target="b""#, true),
        ("", true),
    ] {
        let xml = format!(
            r#"<sbgn xmlns="http://sbgn.org/libsbgn/0.3"><map language="process description">
            <glyph class="process"><port id="p1"/><port id="p2"/></glyph>
            <arc class="production" source="p1" target="b"/>
            <arc class="production" source="p2" target="b"/>
            <arc class="production" source="p2" {target}/>
        </map></sbgn>"#
        );
        assert_eq!(
            validate_schematron(&xml)
                .iter()
                .any(|i| i.code == "pd10133"),
            broken
        );
    }
}

#[test]
fn extension_ids_are_visible_but_foreign_glyphs_are_not() {
    let xml = r#"<sbgn xmlns="http://sbgn.org/libsbgn/0.3" xmlns:x="urn:other">
        <extension><x:glyph id="shared" class="entity"/></extension>
        <map language="activity flow">
            <glyph class="biological activity" id="shared"/>
            <arc class="positive influence" source="shared" target="shared"/>
        </map>
    </sbgn>"#;
    let issues = validate_schematron(xml);
    assert_eq!(issues.len(), 2);
    assert!(
        issues
            .iter()
            .all(|i| i.code == "00001" && i.element_id.as_deref() == Some("shared"))
    );
}
