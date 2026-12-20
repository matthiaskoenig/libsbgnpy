#![doc = include_str!("../README.md")]
#![forbid(unsafe_code)]
mod arc;
mod glyph;
mod style;
mod text;

use libsbgn_core::{Arc, BoundingBox, Document, Glyph, Map};
use resvg::{tiny_skia, usvg};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt::Write;
pub use style::Style;
use style::Styles;

#[derive(Default, Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    Default,
    Publication,
    Dark,
    Light,
    Colorful,
}

/// Render the first map or select a map by ID. The input is never laid out or changed.
/// Padding is in map units. Width is the final output width in pixels and overrides scale.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Renderer {
    pub theme: Theme,
    pub padding: f64,
    pub scale: f64,
    pub width: Option<u32>,
    #[serde(alias = "mapId")]
    pub map_id: Option<String>,
    pub background: Option<String>,
    /// Keys can be "*", "glyph", "arc", SBGN class names or element IDs.
    pub styles: BTreeMap<String, Style>,
}

impl Default for Renderer {
    fn default() -> Self {
        Self {
            theme: Theme::Default,
            padding: 16.,
            scale: 1.,
            width: None,
            map_id: None,
            background: None,
            styles: BTreeMap::new(),
        }
    }
}

impl Renderer {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn theme(mut self, theme: Theme) -> Self {
        self.theme = theme;
        self
    }
    pub fn padding(mut self, padding: f64) -> Self {
        self.padding = padding;
        self
    }
    pub fn scale(mut self, scale: f64) -> Self {
        self.scale = scale;
        self
    }
    pub fn width(mut self, width: u32) -> Self {
        self.width = Some(width);
        self
    }
    pub fn background(mut self, color: impl Into<String>) -> Self {
        self.background = Some(color.into());
        self
    }
    pub fn map_id(mut self, id: impl Into<String>) -> Self {
        self.map_id = Some(id.into());
        self
    }
    pub fn style(mut self, selector: impl Into<String>, style: Style) -> Self {
        self.styles.insert(selector.into(), style);
        self
    }

    pub fn render_svg(&self, doc: &Document) -> Result<String, String> {
        let map = match &self.map_id {
            Some(id) => doc
                .maps
                .iter()
                .find(|m| &m.id == id)
                .ok_or_else(|| format!("Unknown map '{id}'"))?,
            None => doc.maps.first().ok_or("Document contains no maps")?,
        };
        self.render_map(map)
    }

    pub fn render_map(&self, map: &Map) -> Result<String, String> {
        if !self.padding.is_finite()
            || self.padding < 0.
            || !self.scale.is_finite()
            || self.scale <= 0.
            || self.width == Some(0)
        {
            return Err("Expected non-negative padding and positive scale and width".into());
        }
        let styles = Styles::new(map, self.theme, &self.styles)?;
        let bg = self.background.as_deref().unwrap_or(&styles.background);
        if !style::safe_color(bg) {
            return Err("Invalid background color".into());
        }
        let mut scene = Scene {
            styles: &styles,
            body: String::new(),
            bounds: None,
            serial: 0,
        };
        if let Some(b) = &map.bbox {
            scene.include(b, 0.)?;
        }
        let mut compartments: Vec<_> = map
            .glyphs
            .iter()
            .filter(|g| g.kind == "compartment")
            .collect();
        compartments.sort_by(|a, b| {
            a.compartment_order
                .unwrap_or_default()
                .total_cmp(&b.compartment_order.unwrap_or_default())
        });
        for g in compartments {
            scene.glyph(g, 0)?;
        }
        let transparent = matches!(bg, "transparent" | "none");
        // Opaque interiors keep the shaft from showing through hollow arrowheads.
        let paper = if transparent {
            if matches!(self.theme, Theme::Dark) {
                "#111827"
            } else {
                "#ffffff"
            }
        } else {
            bg
        };
        for a in &map.arcs {
            scene.edge(a, None, paper)?;
        }
        for group in &map.arc_groups {
            let circle = group.glyphs.iter().find(|g| g.kind == "interaction");
            for a in &group.arcs {
                scene.edge(a, circle, paper)?;
            }
        }
        for g in map
            .glyphs
            .iter()
            .filter(|g| g.kind != "compartment")
            .chain(map.arc_groups.iter().flat_map(|group| &group.glyphs))
        {
            scene.glyph(g, 0)?;
        }
        for g in map.all_arcs().flat_map(|a| &a.glyphs) {
            scene.glyph(g, 0)?;
        }
        let [left, top, right, bottom] = scene.bounds.unwrap_or([0., 0., 1., 1.]);
        let x = left - self.padding;
        let y = top - self.padding;
        let w = (right - left).max(1.) + 2. * self.padding;
        let h = (bottom - top).max(1.) + 2. * self.padding;
        let px = self.width.map_or((w * self.scale).ceil(), f64::from);
        let py = if self.width.is_some() {
            (h * px / w).round().max(1.)
        } else {
            (h * self.scale).ceil()
        };
        if ![px, py, w, h].iter().all(|n| (1.0..=1.0e9).contains(n)) {
            return Err("Invalid or excessive output dimensions".into());
        }
        let mut svg = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" width="{px}" height="{py}" viewBox="{} {} {} {}" stroke-linejoin="round"><title>{}</title>"#,
            num(x),
            num(y),
            num(w),
            num(h),
            escape(&map.id)
        );
        if !styles.defs.is_empty() {
            write!(svg, "<defs>{}</defs>", styles.defs).unwrap();
        }
        if !transparent {
            write!(
                svg,
                r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{bg}"/>"#,
                num(x),
                num(y),
                num(w),
                num(h)
            )
            .unwrap();
        }
        svg.push_str(&scene.body);
        svg.push_str("</svg>");
        Ok(svg)
    }

    /// Rasterize generated SVG offline using the bundled DejaVu Sans font.
    /// The output is limited to 16,384 pixels per side and 16 megapixels.
    pub fn render_png(&self, doc: &Document) -> Result<Vec<u8>, String> {
        let svg = self.render_svg(doc)?;
        let resolvers = usvg::Resolvers {
            font: &text::Bundled,
            ..Default::default()
        };
        let tree = usvg::Tree::from_str(&svg, &usvg::Options::default(), &resolvers)
            .map_err(|e| e.to_string())?;
        let size = tree.size().to_int_size();
        let (w, h) = (size.width(), size.height());
        if w > 16_384 || h > 16_384 || u64::from(w) * u64::from(h) > 16_777_216 {
            return Err("PNG too large. Reduce width or scale".into());
        }
        let mut pixels = tiny_skia::Pixmap::new(w, h).ok_or("Invalid PNG size")?;
        resvg::render(&tree, tiny_skia::Transform::default(), &mut pixels.as_mut());
        pixels.encode_png().map_err(|e| e.to_string())
    }
}

/// Single transport for Python and JS. PNG bytes never pass through JSON.
#[doc(hidden)]
pub fn render_bytes(json: &str) -> Result<Vec<u8>, String> {
    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Request {
        document: Document,
        options: Renderer,
        format: String,
    }
    let req: Request = serde_json::from_str(json).map_err(|e| e.to_string())?;
    match req.format.as_str() {
        "svg" => req
            .options
            .render_svg(&req.document)
            .map(String::into_bytes),
        "png" => req.options.render_png(&req.document),
        _ => Err("Unknown image format".into()),
    }
}

struct Scene<'a> {
    styles: &'a Styles,
    body: String,
    bounds: Option<[f64; 4]>,
    serial: usize,
}

impl Scene<'_> {
    fn point(&mut self, x: f64, y: f64) -> Result<(), String> {
        if !x.is_finite() || !y.is_finite() || x.abs() > 1e9 || y.abs() > 1e9 {
            return Err("Invalid map coordinates".into());
        }
        let b = self.bounds.get_or_insert([x, y, x, y]);
        b[0] = b[0].min(x);
        b[1] = b[1].min(y);
        b[2] = b[2].max(x);
        b[3] = b[3].max(y);
        Ok(())
    }
    fn include(&mut self, b: &BoundingBox, pad: f64) -> Result<(), String> {
        if b.width < 0. || b.height < 0. {
            return Err("Negative bounding box size".into());
        }
        self.point(b.x - pad, b.y - pad)?;
        self.point(b.x + b.width + pad, b.y + b.height + pad)
    }
    fn edge(&mut self, a: &Arc, circle: Option<&Glyph>, bg: &str) -> Result<(), String> {
        let p = self.styles.resolve(&a.id, &a.kind, true);
        let margin = 5. * p.stroke_width;
        for (x, y) in [(a.start.x, a.start.y), (a.end.x, a.end.y)] {
            self.point(x - margin, y - margin)?;
            self.point(x + margin, y + margin)?;
        }
        for wp in a.waypoints.iter().chain([&a.end]) {
            self.point(wp.x, wp.y)?;
            for pt in &wp.control_points {
                self.point(pt.x, pt.y)?;
            }
        }
        write!(
            self.body,
            r#"<g data-sbgn-id="{}" data-sbgn-class="{}" opacity="{}" stroke-dasharray="{}">"#,
            escape(&a.id),
            escape(&a.kind),
            p.opacity,
            p.dash
        )
        .unwrap();
        if let Some(g) = circle {
            arc::draw_grouped(&mut self.body, a, &p.stroke, p.stroke_width, bg, &g.id)?;
        } else {
            arc::draw(&mut self.body, a, &p.stroke, p.stroke_width, bg)?;
        }
        self.body.push_str("</g>");
        Ok(())
    }
}

fn num(n: f64) -> String {
    ((n * 1000.).round() / 1000.).to_string()
}

fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            '\0'..='\u{8}' | '\u{b}' | '\u{c}' | '\u{e}'..='\u{1f}' | '\u{fffe}' | '\u{ffff}' => {
                out.push('\u{fffd}')
            }
            _ => out.push(c),
        }
    }
    out
}
