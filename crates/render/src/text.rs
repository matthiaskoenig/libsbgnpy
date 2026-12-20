//! Labels use the same local font metrics on every target, including WASM.
use crate::{escape, num, style::Paint};
use libsbgn_core::BoundingBox;
use resvg::usvg;
use std::fmt::Write;
use std::sync::LazyLock;

static FONT: &[u8] = include_bytes!("../assets/DejaVuSans.ttf");
static FACE: LazyLock<ttf_parser::Face<'static>> =
    LazyLock::new(|| ttf_parser::Face::parse(FONT, 0).expect("bundled DejaVu Sans"));

pub struct Bundled;
impl usvg::FontResolver for Bundled {
    fn select_font(&self, _: &usvg::Font) -> Option<usvg::FontKey> {
        Some(usvg::FontKey(0))
    }
    fn select_fallback(
        &self,
        _: char,
        _: &usvg::Font,
        _: &[usvg::FontKey],
    ) -> Option<usvg::FontKey> {
        None
    }
    fn load(&self, _: usvg::FontKey) -> Option<usvg::FontData> {
        Some(usvg::FontData::new(FONT, 0))
    }
}

fn em(s: &str) -> f64 {
    s.chars()
        .map(|c| {
            FACE.glyph_index(c)
                .and_then(|id| FACE.glyph_hor_advance(id))
                .map_or(0.6, |a| f64::from(a) / f64::from(FACE.units_per_em()))
        })
        .sum()
}

fn lines(text: &str, limit: f64) -> Vec<String> {
    let mut result = Vec::new();
    for row in text.lines() {
        let mut line = String::new();
        let mut length = 0.;
        for word in row.split_whitespace() {
            let size = em(word);
            if !line.is_empty() && length + em(" ") + size > limit {
                result.push(std::mem::take(&mut line));
                length = 0.;
            }
            if !line.is_empty() {
                line.push(' ');
                length += em(" ");
            }
            line.push_str(word);
            length += size;
        }
        result.push(line);
    }
    result
}

pub fn draw(out: &mut String, text: &str, b: &BoundingBox, p: &Paint) {
    if text.trim().is_empty() || b.width <= 0. || b.height <= 0. {
        return;
    }
    // Respect explicit line breaks. Wrap words only if it improves the fitted size.
    let fit = |rows: &[String]| {
        let widest = rows.iter().map(|s| em(s)).fold(0.01, f64::max);
        p.font_size
            .min(b.width / widest)
            .min(b.height / (1.18 * rows.len() as f64))
    };
    let mut rows = lines(text, f64::INFINITY);
    let mut size = fit(&rows);
    if size < p.font_size {
        let wrapped = lines(text, b.width / p.font_size);
        let new_size = fit(&wrapped);
        if new_size > size {
            rows = wrapped;
            size = new_size;
        }
    }
    let h = 1.18 * size;
    let x = b.x
        + match p.text_anchor.as_str() {
            "start" => 0.,
            "end" => b.width,
            _ => b.width / 2.,
        };
    let slack = b.height - h * rows.len() as f64;
    let mut y =
        b.y + match p.vertical_text_anchor.as_str() {
            "top" => 0.,
            "bottom" | "baseline" => slack,
            _ => slack / 2.,
        } + h / 2.
            + 0.34 * size;
    write!(out,r#"<text fill="{}" stroke="none" text-anchor="{}" font-family="{}, sans-serif" font-weight="{}" font-style="{}" font-size="{}">"#,p.font_color,p.text_anchor,p.font_family,p.font_weight,p.font_style,num(size)).unwrap();
    for line in rows {
        write!(
            out,
            r#"<tspan x="{}" y="{}">{}</tspan>"#,
            num(x),
            num(y),
            escape(&line)
        )
        .unwrap();
        y += h;
    }
    out.push_str("</text>");
}
