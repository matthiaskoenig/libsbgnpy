use libsbgn_core::{read, read_file, read_render, request, validate, write, write_render};
use std::{fs, path::Path};

#[test]
fn round_trip_every_reference_map() {
    let mut count = 0;
    for lang in ["AF", "ER", "PD"] {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/data")
            .join(lang);
        for file in fs::read_dir(dir).unwrap() {
            let path = file.unwrap().path();
            if path.extension().is_none_or(|x| x != "sbgn") {
                continue;
            }
            let document = read_file(&path).unwrap();
            let xml = write(&document).unwrap();
            let issues = validate(&xml);
            assert!(
                !issues.iter().any(|i| i.severity == "error"),
                "{path:?}: {issues:?}"
            );
            assert_eq!(document, read(&xml).unwrap(), "{path:?}");
            count += 1;
        }
    }
    assert_eq!(count, 59);
}

#[test]
fn references_respect_map_scope_and_type() {
    let xml = r#"<sbgn xmlns="http://sbgn.org/libsbgn/0.3">
    <map id="m" language="process description">
      <extension><glyph id="shadow"/></extension>
      <glyph id="a" class="simple chemical" compartmentRef="a"><bbox x="0" y="0" w="2" h="3"/></glyph>
      <arc id="link" class="consumption" source="shadow" target="b"><start x="0" y="0"/><end x="0" y="1"/></arc>
    </map>
    <map id="other" language="process description">
      <glyph id="b" class="process"><bbox x="1" y="0" w="2" h="3"/></glyph>
    </map></sbgn>"#;
    let issues = validate(xml);
    assert_eq!(
        issues.iter().map(|i| i.code.as_str()).collect::<Vec<_>>(),
        [
            "reference.invalid",
            "reference.unresolved",
            "reference.invalid"
        ]
    );
    assert_eq!(issues[1].element_id.as_deref(), Some("link"));
}

#[test]
fn fragments_retain_inherited_namespaces_and_mixed_content() {
    let xml = r#"<sbgn xmlns="http://sbgn.org/libsbgn/0.3" xmlns:x="urn:custom">
      <map id="m" language="activity flow">
        <notes><body xmlns="http://www.w3.org/1999/xhtml">Hi <b>mixed</b> text</body></notes>
        <extension><x:custom x:id="hello"/><plain xmlns="">A&amp;B</plain></extension>
      </map></sbgn>"#;
    let doc = read(xml).unwrap();
    let entries = &doc.maps[0].extensions.as_ref().unwrap().0;
    assert_eq!(entries.len(), 2);
    assert!(entries[0].contains("xmlns:x=\"urn:custom\""));
    assert_eq!(doc, read(&write(&doc).unwrap()).unwrap());
}

#[test]
fn render_round_trip() {
    let doc = read(include_str!(
        "../../../examples/sbgn/neuronal_muscle_signalling_color.sbgn"
    ))
    .unwrap();
    let render = read_render(&doc.maps[0].extensions.as_ref().unwrap().0[0]).unwrap();
    assert_eq!(
        render,
        read_render(&write_render(&render).unwrap()).unwrap()
    );
}

#[test]
fn reject_bad_json_dtd_and_invalid_characters() {
    assert!(
        read("<!DOCTYPE sbgn [<!ENTITY x 'test'>]><sbgn xmlns='http://sbgn.org/libsbgn/0.3'/>")
            .is_err()
    );
    for req in [
        r#"{"op":"write","document":{"map":[]}}"#,
        r#"{"op":"write","document":{"maps":[{"id":"\u0000"}]}}"#,
        r#"{"op":"write","document":{"extensions":["<a/><b/>"]}}"#,
    ] {
        assert!(request(req).contains("\"ok\":false"));
    }
}

#[test]
fn edit_a_typed_document_and_validate_geometry() {
    use libsbgn_core::{BoundingBox, Document, Glyph, validate_schema};
    let mut doc = Document::new("activity", "AF").unwrap();
    let map = &mut doc.maps[0];
    assert_eq!(map.resolved_language(), Some("activity flow"));
    map.glyphs.push(Glyph::new(
        "a",
        "biological activity",
        BoundingBox::new(0.0, 1.0, 2.0, 3.0),
    ));
    map.glyph_mut("a")
        .unwrap()
        .set_label("line one\nline two & three");
    let xml = write(&doc).unwrap();
    assert_eq!(read(&xml).unwrap(), doc);
    assert!(validate(&xml).is_empty());
    let bad = xml.replace("w=\"2\"", "w=\"-2\"");
    assert!(validate_schema(&bad).is_empty());
    assert_eq!(validate(&bad)[0].code, "geometry.invalid");
}

#[test]
fn builder_resolves_ids_and_connects_ports() {
    use libsbgn_core::MapBuilder;
    let mut m = MapBuilder::new("arc1", "PD").unwrap();
    m.glyph("a", "simple chemical", "A", 0., 0.).unwrap();
    m.process("p", 140., 0.).unwrap();
    m.glyph("b", "simple chemical", "B", 280., 0.).unwrap();
    m.glyph("e", "macromolecule", "E", 140., -100.).unwrap();
    m.connect("a", "p", "consumption").unwrap();
    m.connect("p", "b", "production").unwrap();
    m.connect_as("enzyme", "e", "p", "catalysis").unwrap();
    let doc = m.build();
    let arcs = &doc.maps[0].arcs;
    assert_eq!(arcs[0].id, "arc2");
    assert_eq!(arcs[0].target, "p.in");
    assert_eq!((arcs[0].start.x, arcs[0].end.x), (20., 116.));
    assert_eq!(arcs[1].source, "p.out");
    assert_eq!((arcs[1].start.x, arcs[1].end.x), (164., 260.));
    assert_eq!(arcs[2].target, "p");
    assert_eq!(arcs[2].end.y, -12.);
    let xml = write(&doc).unwrap();
    assert!(validate(&xml).is_empty());
    assert!(libsbgn_core::validate_schematron(&xml).is_empty());
}

#[test]
fn builder_errors_leave_state_unchanged() {
    use libsbgn_core::MapBuilder;
    assert!(MapBuilder::new("1", "AF").is_err());
    let mut m = MapBuilder::new("map", "PD").unwrap();
    m.glyph("p.out", "macromolecule", "enzyme", 0., 0.).unwrap();
    assert!(m.process("p", 10., 10.).is_err());
    assert!(m.glyph("p", "consumption", "x", 0., 0.).is_err());
    assert!(m.glyph("p", "macromolecule", "x", f64::NAN, 0.).is_err());
    assert!(m.connect("missing", "p", "consumption").is_err());
    m.glyph("p", "macromolecule", "x", 100., 0.).unwrap();
    assert!(m.connect("p.out", "p", "process").is_err());
    assert_eq!(m.build().maps[0].glyphs.len(), 2);
}

#[test]
fn edit_by_id_and_connect_builder_objects() -> Result<(), String> {
    use libsbgn_core::{ArcClass, GlyphClass, MapBuilder, MapLanguage};
    let mut m = MapBuilder::new("reaction", MapLanguage::ProcessDescription)?;
    let a = m.glyph("a", GlyphClass::SimpleChemical, "A", 0., 0.)?;
    let p = m.process("p", 150., 0.)?;
    m.glyph("b", GlyphClass::SimpleChemical, "B", 300., 0.)?;
    let arc = m.connect_as("in", &a, &p, ArcClass::Consumption)?;
    assert_eq!(arc.target, "p.in");
    m.connect(p, "b", ArcClass::Production)?;
    let mut doc = m.build();
    let map = doc.map_mut("reaction").unwrap();
    map.glyph_mut(&a.id).unwrap().set_label("Sugar");
    map.arc_mut("in").unwrap().id = "consume".into();
    let map = doc.map("reaction").unwrap();
    assert!(map.arc("in").is_none());
    assert_eq!(map.arc("consume").unwrap().source, "a");
    assert_eq!(map.glyph("p").unwrap().port("p.in").unwrap().id, "p.in");
    assert!(write(&doc)?.contains("Sugar"));
    Ok(())
}
