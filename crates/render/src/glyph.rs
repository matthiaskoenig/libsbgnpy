//! SBGN shapes in the supplied map coordinate system.
use crate::{Scene, escape, num, text};
use libsbgn_core::{BoundingBox as Box2, Glyph};
use std::fmt::Write;

fn polygon(points: &[(f64, f64)]) -> String {
    let mut shape = String::from("<polygon points=\"");
    for &(x, y) in points {
        write!(shape, "{},{} ", num(x), num(y)).unwrap();
    }
    shape.push_str("\"/>");
    shape
}

fn outline(kind: &str, b: &Box2, orientation: Option<&str>) -> String {
    let (x, y, w, h) = (b.x, b.y, b.width, b.height);
    let (r, d, u, v) = (x + w, y + h, x + w / 2., y + h / 2.);
    let s = w.min(h);
    let bevel = (s * 0.16).min(14.);
    let rect = |radius| {
        format!(
            r#"<rect x="{}" y="{}" width="{}" height="{}" rx="{}"/>"#,
            num(x),
            num(y),
            num(w),
            num(h),
            num(radius)
        )
    };
    match kind {
        "compartment" => rect((s / 4.).min(28.)),
        "macromolecule" | "entity" => rect((s / 6.).min(9.)),
        "unspecified entity" | "simple chemical" | "source and sink" | "association"
        | "dissociation" | "and" | "or" | "not" | "delay" | "equivalence" | "interaction"
        | "outcome" | "existence" | "location" => format!(
            r#"<ellipse cx="{}" cy="{}" rx="{}" ry="{}"/>"#,
            num(u),
            num(v),
            num(w / 2.),
            num(h / 2.)
        ),
        "state variable" | "variable value" => rect(s / 2.),
        "nucleic acid feature" => {
            let q = (s / 3.).min(16.);
            format!(
                r#"<path d="M{} {} H{} V{} Q{} {} {} {} H{} Q{} {} {} {} Z"/>"#,
                num(x),
                num(y),
                num(r),
                num(d - q),
                num(r),
                num(d),
                num(r - q),
                num(d),
                num(x + q),
                num(x),
                num(d),
                num(x),
                num(d - q)
            )
        }
        "complex" => {
            let t = bevel;
            polygon(&[
                (x + t, y),
                (r - t, y),
                (r, y + t),
                (r, d - t),
                (r - t, d),
                (x + t, d),
                (x, d - t),
                (x, y + t),
            ])
        }
        "phenotype" => {
            let t = (h * 0.38).min(w / 4.);
            polygon(&[
                (x + t, y),
                (r - t, y),
                (r, v),
                (r - t, d),
                (x + t, d),
                (x, v),
            ])
        }
        "perturbation" | "perturbing agent" => {
            let t = (0.38 * h).min(w / 4.);
            polygon(&[(x, y), (r, y), (r - t, v), (r, d), (x, d), (x + t, v)])
        }
        "tag" | "terminal" => {
            let t = 0.36 * s;
            match orientation {
                Some("left") => polygon(&[(x, v), (x + t, y), (r, y), (r, d), (x + t, d)]),
                Some("up") => polygon(&[(x, y + t), (u, y), (r, y + t), (r, d), (x, d)]),
                Some("down") => polygon(&[(x, y), (r, y), (r, d - t), (u, d), (x, d - t)]),
                _ => polygon(&[(x, y), (r - t, y), (r, v), (r - t, d), (x, d)]),
            }
        }
        "annotation" => polygon(&[(x, y), (r - bevel, y), (r, y + bevel), (r, d), (x, d)]),
        // Process nodes, submaps, cardinalities, information units and activities.
        _ => rect(0.),
    }
}

fn label(g: &Glyph) -> String {
    if let Some(state) = &g.state {
        let value = state.value.as_deref().unwrap_or_default();
        return match state.variable.as_deref() {
            Some(variable) if !variable.is_empty() => format!("{value}@{variable}"),
            _ => value.into(),
        };
    }
    match g.kind.as_str() {
        "and" | "or" | "not" => g.kind.to_uppercase(),
        "equivalence" => "≡".into(),
        "delay" => "τ".into(),
        "uncertain process" => "?".into(),
        _ => g.label.as_ref().map(|l| l.text.clone()).unwrap_or_default(),
    }
}

fn text_box(g: &Glyph, kind: &str) -> Box2 {
    let b = &g.bbox;
    let (w, h) = (b.width, b.height);
    let inset = match kind {
        "phenotype" | "perturbation" | "perturbing agent" => 0.18 * w,
        "simple chemical" | "unspecified entity" | "and" | "or" | "not" | "delay" => 0.11 * w,
        "terminal" | "tag" => 0.13 * w,
        _ => (0.06 * w).min(4.),
    };
    let mut area = Box2::new(b.x + inset, b.y, w - 2. * inset, h);
    if kind == "compartment"
        || (kind == "complex"
            && g.glyphs
                .iter()
                .any(|c| !matches!(c.kind.as_str(), "unit of information" | "state variable")))
    {
        area.height = (h * 0.25).clamp(16., 28.).min(h);
    }
    if g.clone_marker.is_some() {
        area.height = area.height.min(h * 0.77);
    }
    area
}

fn detail(out: &mut String, kind: &str, b: &Box2, stroke: &str) {
    let (x, y, w, h) = (b.x, b.y, b.width, b.height);
    let (r, d, u, v) = (x + w, y + h, x + w / 2., y + h / 2.);
    match kind {
        "source and sink" => write!(out, r#"<path d="M{x} {d} L{r} {y}"/>"#).unwrap(),
        "dissociation" => write!(
            out,
            r#"<ellipse cx="{u}" cy="{v}" rx="{}" ry="{}"/>"#,
            num(w * 0.29),
            num(h * 0.29)
        )
        .unwrap(),
        "omitted process" => {
            for t in [0.31, 0.51] {
                write!(
                    out,
                    r#"<path d="M{} {} l{} {}"/>"#,
                    num(x + t * w),
                    num(y + h * 0.25),
                    num(w * 0.18),
                    num(h * 0.5)
                )
                .unwrap();
            }
        }
        "annotation" => {
            let t = (w.min(h) * 0.16).min(14.);
            write!(
                out,
                r#"<path fill="{stroke}" d="M{} {y} v{t} h{t} Z"/>"#,
                r - t
            )
            .unwrap();
        }
        "existence" => write!(
            out,
            r#"<path fill="{stroke}" d="M{u} {y} A{} {} 0 0 1 {u} {d} Z"/>"#,
            w / 2.,
            h / 2.
        )
        .unwrap(),
        "location" => write!(
            out,
            r#"<path fill="none" d="M{} {} L{} {} M{u} {v} L{} {}"/>"#,
            x + 0.15 * w,
            d - 0.15 * h,
            r - 0.15 * w,
            y + 0.15 * h,
            r - 0.15 * w,
            d - 0.15 * h
        )
        .unwrap(),
        _ => {}
    }
}

impl Scene<'_> {
    pub(super) fn glyph(&mut self, g: &Glyph, depth: usize) -> Result<(), String> {
        if depth > 64 {
            return Err("Glyph nesting exceeds 64 levels".into());
        }
        let mut paint = self.styles.resolve(&g.id, &g.kind, false);
        let b = &g.bbox;
        self.include(b, paint.stroke_width / 2.)?;
        let (x, y, w, h) = (b.x, b.y, b.width, b.height);
        let (cx, cy) = (x + w / 2., y + h / 2.);
        let kind = g
            .entity
            .as_ref()
            .map_or_else(|| g.kind.trim_end_matches(" multimer"), |e| e.name.as_str());
        // ER branch points are deliberately invisible.
        if matches!(kind, "implicit xor" | "influence target") {
            return Ok(());
        }
        if w == 0. || h == 0. {
            return Err(format!("Empty glyph bounds for '{}'", g.id));
        }
        let pen = &paint.stroke;
        let fill = if matches!(kind, "association" | "outcome") {
            pen
        } else {
            &paint.fill
        };
        write!(self.body,r#"<g data-sbgn-id="{}" data-sbgn-class="{}"><g stroke="{pen}" stroke-width="{}" stroke-dasharray="{}" opacity="{}" fill="{fill}" fill-rule="{}">"#,escape(&g.id),escape(&g.kind),paint.stroke_width,paint.dash,paint.opacity,paint.fill_rule).unwrap();
        for port in &g.ports {
            self.point(port.x, port.y)?;
            let (dx, dy) = (port.x - cx, port.y - cy);
            let f = (2. * dx.abs() / w).max(2. * dy.abs() / h);
            if f > 1. {
                write!(
                    self.body,
                    r#"<path d="M{} {} L{} {}"/>"#,
                    num(cx + dx / f),
                    num(cy + dy / f),
                    num(port.x),
                    num(port.y)
                )
                .unwrap();
            }
        }
        if let Some(c) = &g.callout {
            let pt = &c.point;
            self.point(pt.x, pt.y)?;
            write!(
                self.body,
                r#"<path d="M{cx} {cy} L{} {}"/>"#,
                num(pt.x),
                num(pt.y)
            )
            .unwrap();
        }
        let shape = outline(kind, b, g.orientation.as_deref());
        if g.kind.ends_with(" multimer") {
            let t = (w.min(h) * 0.16).min(10.);
            self.point(
                x + w + t + paint.stroke_width / 2.,
                y + h + t + paint.stroke_width / 2.,
            )?;
            write!(
                self.body,
                r#"<g transform="translate({t} {t})">{shape}</g>"#
            )
            .unwrap();
        }
        self.body.push_str(&shape);
        detail(&mut self.body, kind, b, pen);
        if let Some(marker) = &g.clone_marker {
            self.serial += 1;
            let clip = self.serial;
            let height = 0.24 * h;
            let top = y + h - height;
            write!(self.body,r#"<defs><clipPath id="clone{clip}">{shape}</clipPath></defs><rect clip-path="url(#clone{clip})" x="{x}" y="{top}" width="{w}" height="{height}" stroke="none" fill="{pen}"/>"#).unwrap();
            if let Some(l) = &marker.label {
                let mut inverse = paint.clone();
                inverse.font_color = paint.fill.clone();
                let area = Box2::new(x + w * 0.1, top, w * 0.8, height);
                text::draw(
                    &mut self.body,
                    &l.text,
                    l.bbox.as_ref().unwrap_or(&area),
                    &inverse,
                );
            }
        }
        let area = g
            .label
            .as_ref()
            .and_then(|l| l.bbox.as_ref())
            .cloned()
            .unwrap_or_else(|| text_box(g, kind));
        self.include(&area, 0.)?;
        if matches!(
            kind,
            "and" | "or" | "not" | "equivalence" | "delay" | "uncertain process"
        ) {
            paint.font_weight = "bold".into();
        }
        text::draw(&mut self.body, &label(g), &area, &paint);
        self.body.push_str("</g>");
        for child in &g.glyphs {
            self.glyph(child, depth + 1)?;
        }
        self.body.push_str("</g>");
        Ok(())
    }
}
