use libsbgn_core::{Document, MapBuilder};
use libsbgn_render::{Renderer, Style, Theme};
use resvg::tiny_skia::Pixmap;

fn activity() -> Document {
    let mut m = MapBuilder::new("activity", "AF").unwrap();
    m.glyph("a", "biological activity", "α & β", -120., 0.)
        .unwrap();
    m.glyph("b", "biological activity", "Response", 60., 0.)
        .unwrap();
    m.connect("a", "b", "negative influence").unwrap();
    m.build()
}

#[test]
fn svg_and_png_share_visible_geometry() {
    let doc = activity();
    let renderer = Renderer::new().width(640).background("transparent").style(
        "a",
        Style {
            fill: Some("#ff0000".into()),
            ..Default::default()
        },
    );
    let svg = renderer.render_svg(&doc).unwrap();
    let tree = roxmltree::Document::parse(&svg).unwrap();
    let root = tree.root_element();
    assert!(root.attribute("viewBox").unwrap().starts_with('-'));
    assert_eq!(root.attribute("width"), Some("640"));
    assert!(svg.contains("α &amp; β"));
    let image = Pixmap::decode_png(&renderer.render_png(&doc).unwrap()).unwrap();
    assert_eq!(image.width(), 640);
    assert_eq!(image.pixel(0, 0).unwrap().alpha(), 0);
    assert!(
        image
            .pixels()
            .iter()
            .filter(|p| p.red() == 255 && p.green() == 0)
            .count()
            > 500
    );
    assert!(
        image
            .pixels()
            .iter()
            .any(|p| p.alpha() == 255 && p.red() < 128)
    );
}

#[test]
fn label_pixels_are_present_even_without_system_fonts() {
    let mut doc = activity();
    let renderer = Renderer::default();
    let before = renderer.render_png(&doc).unwrap();
    doc.maps[0].glyphs[0].label = None;
    assert_ne!(before, renderer.render_png(&doc).unwrap());
}

#[test]
fn map_selection_theme_and_dimensions() {
    let mut doc = activity();
    doc.maps.extend(Document::new("other", "PD").unwrap().maps);
    let r = Renderer::new()
        .map_id("other")
        .theme(Theme::Dark)
        .padding(10.)
        .scale(2.);
    let svg = r.render_svg(&doc).unwrap();
    assert!(svg.contains("<title>other</title>"));
    assert!(!svg.contains("Response"));
    let png = Pixmap::decode_png(&r.render_png(&doc).unwrap()).unwrap();
    assert_eq!(png.width(), 42);
    assert_eq!(png.pixel(0, 0).unwrap().red(), 17);
    assert!(r.map_id("missing").render_svg(&doc).is_err());
    assert!(Renderer::new().width(1_000_000).render_png(&doc).is_err());
}

#[test]
fn untrusted_metadata_stays_inert() {
    let mut doc = activity();
    let bad = r#"<script>alert(1)</script>" onclick="f()"#;
    doc.maps[0].id = bad.into();
    doc.maps[0].glyphs[0].id = bad.into();
    doc.maps[0].glyphs[0].set_label(bad);
    let svg = Renderer::new().render_svg(&doc).unwrap();
    let tree = roxmltree::Document::parse(&svg).unwrap();
    assert!(
        !tree
            .descendants()
            .any(|n| n.has_tag_name("script") || n.has_attribute("onclick"))
    );
    assert!(
        Renderer::new()
            .background("url(https://example.org)")
            .render_svg(&doc)
            .is_err()
    );
    assert!(Renderer::new().padding(f64::NAN).render_svg(&doc).is_err());
    doc.maps[0].glyphs[0].bbox.x = f64::INFINITY;
    assert!(Renderer::new().render_svg(&doc).is_err());
}

#[test]
fn reaction_matches_reviewed_image() {
    let doc = libsbgn_core::read(include_str!("fixtures/hexokinase.sbgn")).unwrap();
    let png = Renderer::new()
        .theme(Theme::Colorful)
        .width(720)
        .render_png(&doc)
        .unwrap();
    let expected = Pixmap::decode_png(include_bytes!("fixtures/hexokinase.png")).unwrap();
    let actual = Pixmap::decode_png(&png).unwrap();
    assert_eq!(actual.width(), expected.width());
    assert_eq!(actual.height(), expected.height());
    // Tolerate small anti-aliasing differences across CPUs, but catch missing
    // labels, changed outlines or displaced reaction ports.
    let changed = actual
        .data()
        .as_chunks::<4>()
        .0
        .iter()
        .zip(expected.data().as_chunks::<4>().0.iter())
        .filter(|(a, b)| a.iter().zip(*b).any(|(x, y)| x.abs_diff(*y) > 20))
        .count();
    assert!(
        changed < 120,
        "{changed} pixels changed in the hexokinase example"
    );
}
