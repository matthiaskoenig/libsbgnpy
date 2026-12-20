use libsbgn_core::{validate_render, validate_schema};

#[test]
fn examples_match_the_python_schema_validator() {
    for xml in [
        include_str!("../../../examples/sbgn/adh.sbgn"),
        include_str!("../../../examples/sbgn/adh_0.3.sbgn"),
    ] {
        assert_eq!(validate_schema(xml).len(), 0);
    }
    let xml = include_str!("../../../examples/sbgn/invalid.sbgn");
    for version in ["0.1", "0.2", "0.3"] {
        let errors = validate_schema(&xml.replace("libsbgn/0.3", &format!("libsbgn/{version}")));
        assert_eq!(
            errors.iter().map(|e| e.line).collect::<Vec<_>>(),
            [11, 13, 22]
        );
        let codes: Vec<_> = errors.iter().map(|e| e.code.as_str()).collect();
        assert_eq!(
            codes,
            [
                "SCHEMAV_CVC_COMPLEX_TYPE_4",
                "SCHEMAV_CVC_ENUMERATION_VALID",
                "SCHEMAV_ELEMENT_CONTENT"
            ]
        );
    }
}

#[test]
fn extension_is_opaque_and_notes_only_accept_xhtml() {
    let xml = r#"<sbgn xmlns="http://sbgn.org/libsbgn/0.3"><notes><p xmlns="http://www.w3.org/1999/xhtml">Hi</p></notes>
        <extension><glyph/><custom xmlns="urn:custom">hello</custom></extension><map id="m"/></sbgn>"#;
    assert!(validate_schema(xml).is_empty());
    assert!(!validate_schema(&xml.replace("http://www.w3.org/1999/xhtml", "urn:other")).is_empty());
}

#[test]
fn attributes_and_content_follow_the_schema() {
    let xml = r#"<sbgn xmlns="http://sbgn.org/libsbgn/0.3"><map id="m" language="process description">
        <glyph class="macromolecule" id="α.1"><label text="König"/>
        <bbox x="-1e-2" y="0" w="2" h="3"/></glyph></map></sbgn>"#;
    assert!(validate_schema(xml).is_empty());
    let duplicate = validate_schema(&xml.replace("α.1", "m"));
    assert_eq!(duplicate.len(), 1);
    assert!(duplicate[0].message.contains("Duplicate ID"));
    for (from, to) in [
        ("α.1", "1a"),
        ("α.1", "g:1"),
        ("-1e-2", "nan"),
        ("process description", "PD"),
        ("<bbox", "<state/><bbox"),
        ("<bbox", "<bbox extra='true'"),
        ("<bbox", "<bbox xmlns='urn:other'"),
        ("</glyph>", "<label text='late'/></glyph>"),
        ("</map>", "bad</map>"),
        ("http://sbgn.org/libsbgn/0.3", "urn:other"),
    ] {
        assert!(
            !validate_schema(&xml.replace(from, to)).is_empty(),
            "{from} -> {to}"
        );
    }
}

#[test]
fn arcs_have_endpoints_and_at_most_two_control_points() {
    let xml = r#"<sbgn xmlns="http://sbgn.org/libsbgn/0.3"><map id="m">
        <arc id="a" class="production" source="m" target="m">
        <start x="0" y="1"/><next x="0" y="2"/>
        <end x="0" y="3"><point x="0" y="1"/><point x="0" y="2"/></end>
        </arc></map></sbgn>"#;
    assert!(validate_schema(xml).is_empty());
    assert!(!validate_schema(&xml.replace("</end>", "<point x='2' y='3'/></end>")).is_empty());
    assert!(!validate_schema(&xml.replace("source=\"m\"", "source='bad id'")).is_empty());
}

#[test]
fn render_accepts_python_and_qualified_attributes_and_checks_types() {
    let xml = r##"<renderInformation xmlns="http://www.sbml.org/sbml/level3/version1/render/version1"
        xmlns:r="http://www.sbml.org/sbml/level3/version1/render/version1">
        <listOfColorDefinitions><colorDefinition id="c" r:value="#ffffff"/></listOfColorDefinitions>
        <listOfGradientDefinitions><linearGradient id="l"><stop offset="0%" stop-color="c"/>
        </linearGradient></listOfGradientDefinitions>
        <listOfStyles><style><g stroke-width="2.5" font-size="12"/></style></listOfStyles>
        </renderInformation>"##;
    assert!(validate_render(xml).is_empty());
    let old = xml
        .replace(
            "http://www.sbml.org/sbml/level3/version1/render/version1",
            "http://projects.eml.org/bcb/sbml/render/level2",
        )
        .replace(
            "<linearGradient",
            "<linearGradient z1='0' spreadMethod='pad'",
        );
    assert!(validate_render(&old).is_empty());
    for (from, to) in [
        ("12", "12.5"),
        ("2.5", "big"),
        ("stop-color", "bad"),
        ("<style>", "<style><g/>"),
        ("r:value", "unknown"),
        ("<linearGradient", "<linearGradient z1='0'"),
    ] {
        assert!(
            !validate_render(&xml.replace(from, to)).is_empty(),
            "{from} -> {to}"
        );
    }
}
