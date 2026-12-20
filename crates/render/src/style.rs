//! Map Render rules and per-export overrides, resolved before drawing.
//! Only internally generated fragment references may reach SVG paint attributes.
use crate::Theme;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write;

use libsbgn_core::{Map, RenderInformation, render_from_extension};
use serde::{Deserialize, Serialize};

/// Partial style. Omitted values inherit from less specific selectors.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Style {
    pub fill: Option<String>,
    pub stroke: Option<String>,
    pub stroke_width: Option<f64>,
    pub font_family: Option<String>,
    pub font_size: Option<f64>,
    pub font_color: Option<String>,
    pub font_style: Option<String>,
    pub font_weight: Option<String>,
    pub opacity: Option<f64>,
    pub dash: Option<String>,
    pub fill_rule: Option<String>,
    pub text_anchor: Option<String>,
    pub vertical_text_anchor: Option<String>,
}

#[derive(Clone, Debug)]
pub(crate) struct Paint {
    pub fill: String,
    pub stroke: String,
    pub stroke_width: f64,
    pub font_family: String,
    pub font_size: f64,
    pub font_color: String,
    pub font_style: String,
    pub font_weight: String,
    pub opacity: f64,
    pub dash: String,
    pub fill_rule: String,
    pub text_anchor: String,
    pub vertical_text_anchor: String,
}

impl Paint {
    fn apply(&mut self, style: &Style) {
        macro_rules! copy_fields {
            ($($name:ident),*) => {
                $(if let Some(value) = &style.$name { self.$name.clone_from(value); })*
            };
        }
        copy_fields!(
            fill,
            stroke,
            stroke_width,
            font_family,
            font_size,
            font_color,
            font_style,
            font_weight,
            opacity,
            dash,
            fill_rule,
            text_anchor,
            vertical_text_anchor
        );
    }
}

/// Literal color only. No CSS functions, stylesheets or resource references.
pub fn safe_color(value: &str) -> bool {
    if let Some(hex) = value.strip_prefix('#') {
        matches!(hex.len(), 3 | 4 | 6 | 8) && hex.bytes().all(|b| b.is_ascii_hexdigit())
    } else {
        (1..=32).contains(&value.len()) && value.bytes().all(|b| b.is_ascii_alphabetic())
    }
}

fn color(value: &str, palette: &HashMap<String, String>) -> Result<String, String> {
    if let Some(paint) = palette.get(value) {
        Ok(paint.clone())
    } else if safe_color(value) {
        Ok(value.into())
    } else {
        Err("Expected a color name, hex color or known Render paint ID".into())
    }
}

fn valid_dash(value: &str) -> bool {
    if value == "none" {
        return true;
    }
    let mut positive = false;
    for part in value.split(',') {
        if part.trim().is_empty() {
            return false;
        }
        for number in part.split_ascii_whitespace() {
            let Ok(length) = number.parse::<f64>() else {
                return false;
            };
            if !length.is_finite() || length < 0.0 {
                return false;
            }
            positive |= length > 0.0;
        }
    }
    positive
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b' ' | b'.' | b','))
}

impl Style {
    fn prepare(&mut self, palette: &HashMap<String, String>) -> Result<(), String> {
        for paint in [&mut self.fill, &mut self.stroke, &mut self.font_color]
            .into_iter()
            .flatten()
        {
            *paint = color(paint, palette)?;
        }
        if self.stroke_width.is_some_and(|x| !x.is_finite() || x < 0.0)
            || self.font_size.is_some_and(|x| !x.is_finite() || x <= 0.0)
            || self.opacity.is_some_and(|x| !(0.0..=1.0).contains(&x))
        {
            return Err("Invalid stroke width, font size or opacity".into());
        }
        if self.dash.as_deref().is_some_and(|d| !valid_dash(d)) {
            return Err("Expected non-negative dash lengths or 'none'".into());
        }
        if self.font_family.as_deref().is_some_and(|f| {
            f.trim().is_empty()
                || !f
                    .chars()
                    .all(|c| c.is_alphanumeric() || matches!(c, ' ' | ',' | '-' | '_'))
        }) {
            return Err("Invalid font family".into());
        }
        for (attr, value, options) in [
            ("font-style", &self.font_style, "normal italic oblique"),
            (
                "font-weight",
                &self.font_weight,
                "normal bold lighter bolder 100 200 300 400 500 600 700 800 900",
            ),
            ("fill-rule", &self.fill_rule, "nonzero evenodd"),
            ("text-anchor", &self.text_anchor, "start middle end"),
            (
                "vtext-anchor",
                &self.vertical_text_anchor,
                "top middle bottom baseline",
            ),
        ] {
            if value
                .as_ref()
                .is_some_and(|s| !options.split_whitespace().any(|o| s == o))
            {
                return Err(format!("Invalid {attr}"));
            }
        }
        Ok(())
    }
}

fn coordinate(value: &str) -> Result<f64, String> {
    let (number, scale) = value.strip_suffix('%').map_or((value, 1.0), |v| (v, 100.0));
    number
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .map(|v| v / scale)
        .ok_or_else(|| "Invalid Render gradient coordinate".into())
}

fn palette(info: &RenderInformation, defs: &mut String) -> Result<HashMap<String, String>, String> {
    let mut colors = HashMap::new();
    for c in &info.colors.colors {
        if !safe_color(&c.value) || colors.insert(c.id.clone(), c.value.clone()).is_some() {
            return Err("Invalid or duplicate Render color definition".into());
        }
    }
    for (i, gradient) in info.gradients.gradients.iter().enumerate() {
        let id = format!("sbgn-gradient-{i}");
        let x1 = coordinate(gradient.x1.as_deref().unwrap_or("0%"))?;
        let y1 = coordinate(gradient.y1.as_deref().unwrap_or("0%"))?;
        let x2 = coordinate(gradient.x2.as_deref().unwrap_or("100%"))?;
        let y2 = coordinate(gradient.y2.as_deref().unwrap_or("0%"))?;
        write!(
            defs,
            r#"<linearGradient id="{id}" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}">"#
        )
        .unwrap();
        for stop in &gradient.stops {
            let offset = coordinate(&stop.offset)?.clamp(0.0, 1.0);
            let ink = color(&stop.color, &colors)?;
            if !safe_color(&ink) {
                return Err("A gradient stop requires a solid color".into());
            }
            write!(defs, r#"<stop offset="{offset}" stop-color="{ink}"/>"#).unwrap();
        }
        defs.push_str("</linearGradient>");
        if colors
            .insert(gradient.id.clone(), format!("url(#{id})"))
            .is_some()
        {
            return Err("Duplicate Render paint ID".into());
        }
    }
    Ok(colors)
}

impl Theme {
    fn background(self) -> &'static str {
        match self {
            Self::Dark => "#111827",
            Self::Light => "#f8fafc",
            _ => "#ffffff",
        }
    }

    fn base(self, kind: &str, arc: bool) -> Paint {
        let (stroke, fill, text) = match self {
            Self::Default => ("#263442", "#ffffff", "#182331"),
            Self::Publication => ("#000000", "#ffffff", "#000000"),
            Self::Light => ("#475569", "#ffffff", "#0f172a"),
            Self::Dark => ("#cbd5e1", "#243247", "#f8fafc"),
            Self::Colorful => match kind.trim_end_matches(" multimer") {
                "simple chemical" | "source and sink" => ("#08786f", "#ccf5eb", "#054b49"),
                "macromolecule" | "biological activity" => ("#305daa", "#dcecff", "#102e60"),
                "nucleic acid feature" | "perturbing agent" => ("#8745ad", "#f1e4ff", "#522172"),
                "complex" | "submap" => ("#a06014", "#fff1ce", "#6a3a06"),
                "compartment" => ("#7992a8", "#f4f8fc", "#2d4357"),
                "inhibition" | "negative influence" => ("#bc364b", "#ffe4e8", "#781a2d"),
                "stimulation" | "positive influence" | "catalysis" => {
                    ("#15744f", "#dff9ee", "#115238")
                }
                _ => ("#334155", "#ffffff", "#0f172a"),
            },
        };
        Paint {
            fill: if arc { "none" } else { fill }.into(),
            stroke: stroke.into(),
            stroke_width: if kind == "compartment" { 2.8 } else { 1.6 },
            font_family: "DejaVu Sans".into(),
            font_size: match kind {
                "state variable" | "unit of information" | "cardinality" | "stoichiometry" => 10.0,
                _ => 13.0,
            },
            font_color: text.into(),
            font_weight: "normal".into(),
            font_style: "normal".into(),
            opacity: 1.0,
            dash: "none".into(),
            fill_rule: "nonzero".into(),
            text_anchor: "middle".into(),
            vertical_text_anchor: "middle".into(),
        }
    }
}

/// Selector lists reference shared styles so a long idList doesn't duplicate
/// the graphics for each glyph. Preserve declaration order within each list.
type Selectors = HashMap<String, Vec<usize>>;

fn class_key(kind: &str) -> String {
    kind.to_ascii_lowercase().replace([' ', '-'], "_")
}

fn index(selectors: &mut Selectors, list: &str, position: usize) {
    for selector in list.split_whitespace().chain(std::iter::once(list.trim())) {
        let entries = selectors.entry(class_key(selector)).or_default();
        if entries.last() != Some(&position) {
            entries.push(position);
        }
    }
}

pub(crate) struct Styles {
    pub background: String,
    pub defs: String,
    theme: Theme,
    types: Selectors,
    roles: Selectors,
    ids: Selectors,
    rules: Vec<Style>,
    overrides: BTreeMap<String, Style>,
}

impl Styles {
    pub fn new(
        map: &Map,
        theme: Theme,
        overrides: &BTreeMap<String, Style>,
    ) -> Result<Self, String> {
        let mut styles = Self {
            background: theme.background().into(),
            defs: String::new(),
            theme,
            types: HashMap::new(),
            roles: HashMap::new(),
            ids: HashMap::new(),
            rules: Vec::new(),
            overrides: overrides.clone(),
        };
        let mut colors = HashMap::new();
        if let Some(ext) = &map.extensions
            && let Some(info) = render_from_extension(&ext.0)?
        {
            colors = palette(&info, &mut styles.defs)?;
            if let Some(bg) = &info.background_color {
                styles.background = color(bg, &colors)?;
            }
            for (position, rule) in info.styles.styles.into_iter().enumerate() {
                let g = rule.graphics;
                let mut style = Style {
                    fill: g.fill,
                    stroke: g.stroke,
                    stroke_width: g.stroke_width,
                    font_size: g.font_size.map(|size| size as f64),
                    font_weight: g.font_weight,
                    font_family: g.font_family,
                    font_style: g.font_style,
                    fill_rule: g.fill_rule,
                    text_anchor: g.text_anchor,
                    vertical_text_anchor: g.vertical_text_anchor,
                    ..Style::default()
                };
                style.prepare(&colors)?;
                styles.rules.push(style);
                if let Some(types) = rule.types {
                    index(&mut styles.types, &types, position);
                }
                if let Some(roles) = rule.roles {
                    index(&mut styles.roles, &roles, position);
                }
                if let Some(ids) = rule.ids {
                    for id in ids.split_whitespace() {
                        styles.ids.entry(id.into()).or_default().push(position);
                    }
                }
            }
        }
        for style in styles.overrides.values_mut() {
            style.prepare(&colors)?;
        }
        Ok(styles)
    }

    /// SBGN has no separate objectRole attribute. Match Render roleList
    /// against its class, accepting underscore-separated multi-word roles.
    pub fn resolve(&self, id: &str, kind: &str, is_arc: bool) -> Paint {
        let mut paint = self.theme.base(kind, is_arc);
        let element = if is_arc { "arc" } else { "glyph" };
        let class = class_key(kind);
        for (selectors, key) in [
            (&self.types, "*"),
            (&self.types, element),
            (&self.types, &class),
            (&self.roles, &class),
            (&self.ids, id),
        ] {
            if let Some(indices) = selectors.get(key) {
                for &index in indices {
                    paint.apply(&self.rules[index]);
                }
            }
        }
        for key in ["*", element, kind, id, &format!("#{id}")] {
            if let Some(style) = self.overrides.get(key) {
                paint.apply(style);
            }
        }
        paint
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use libsbgn_core::Fragments;
    use serde_json::json;

    fn render_map(rules: &str) -> Map {
        Map {
            extensions: Some(Fragments(vec![format!(
                r##"
                <renderInformation xmlns="http://www.sbml.org/sbml/level3/version1/render/version1" backgroundColor="paper">
                    <listOfColorDefinitions><colorDefinition id="paper" value="#fafafa"/></listOfColorDefinitions>
                    <listOfGradientDefinitions/>
                    <listOfStyles>{rules}</listOfStyles>
                </renderInformation>"##
            )])),
            ..Map::default()
        }
    }

    #[test]
    fn theme_defaults_and_transparent_background() {
        for name in ["default", "publication", "light", "dark", "colorful"] {
            let styles = Styles::new(
                &Map::default(),
                serde_json::from_value(serde_json::json!(name)).unwrap(),
                &BTreeMap::new(),
            )
            .unwrap();
            let chemical = styles.resolve("c", "simple chemical", false);
            let protein = styles.resolve("p", "macromolecule", false);
            assert_ne!(chemical.font_color, chemical.fill);
            assert_ne!(chemical.stroke, styles.background);
            assert_eq!(chemical.fill != protein.fill, name == "colorful");
            assert_eq!(chemical.font_family, "DejaVu Sans");
        }
        let mut map = render_map("");
        let xml = &mut map.extensions.as_mut().unwrap().0[0];
        *xml = xml.replace(
            "backgroundColor=\"paper\"",
            "backgroundColor=\"transparent\"",
        );
        let styles = Styles::new(&map, Theme::Default, &BTreeMap::new()).unwrap();
        assert_eq!(styles.background, "transparent");
        assert!(serde_json::from_value::<Theme>(serde_json::json!("unknown")).is_err());
    }

    #[test]
    fn legacy_gradients_and_color_references() {
        let map = Map {
            extensions: Some(Fragments(vec![
                r##"
                <renderInformation xmlns="http://projects.eml.org/bcb/sbml/render/level2">
                    <listOfColorDefinitions>
                        <colorDefinition id="orange" value="#fa9e2fff"/>
                    </listOfColorDefinitions>
                    <listOfGradientDefinitions>
                        <linearGradient id="warm" x2="100%">
                            <stop offset="0%" stop-color="#ffffff"/>
                            <stop offset="100%" stop-color="orange"/>
                        </linearGradient>
                    </listOfGradientDefinitions>
                    <listOfStyles>
                        <style idList="glyph0"><g fill="#ffffccff" stroke-width="5"/></style>
                        <style idList="glyph8"><g fill="warm" stroke="orange"/></style>
                    </listOfStyles>
                </renderInformation>"##
                    .into(),
            ])),
            ..Map::default()
        };
        let styles = Styles::new(&map, Theme::Default, &BTreeMap::new()).unwrap();
        let compartment = styles.resolve("glyph0", "compartment", false);
        assert_eq!(compartment.fill, "#ffffccff");
        assert_eq!(compartment.stroke_width, 5.);
        let node = styles.resolve("glyph8", "macromolecule", false);
        assert_eq!(node.fill, "url(#sbgn-gradient-0)");
        assert_eq!(node.stroke, "#fa9e2fff");
        let defs = format!("<defs>{}</defs>", styles.defs);
        let root = roxmltree::Document::parse(&defs).unwrap();
        let orange = root
            .descendants()
            .find(|n| n.attribute("id") == Some("sbgn-gradient-0"))
            .unwrap();
        assert_eq!(orange.attribute("x2"), Some("1"));
        assert_eq!(
            orange.last_element_child().unwrap().attribute("stop-color"),
            Some("#fa9e2fff")
        );
    }

    #[test]
    fn resolve_by_specificity_then_override_selected_properties() {
        let map = render_map(
            r#"
            <style idList="a b"><g fill="red" stroke="paper"/></style>
            <style roleList="simple_chemical"><g fill="blue" font-style="italic"/></style>
            <style typeList="GLYPH"><g fill="green" font-size="16"/></style>
            <style typeList="ARC"><g stroke-width="3"/></style>"#,
        );
        let overrides = serde_json::from_value(json!({
            "*":{"font_color":"black"},
            "glyph":{"opacity":0.8},
            "simple chemical":{"dash":"4, 2"},
            "#b":{"fill":"purple", "text_anchor":"end"}
        }))
        .unwrap();
        let styles = Styles::new(&map, Theme::Dark, &overrides).unwrap();
        assert_eq!(styles.background, "#fafafa");
        let a = styles.resolve("a", "simple chemical", false);
        assert_eq!(a.fill, "red");
        assert_eq!(a.stroke, "#fafafa");
        assert_eq!(a.font_size, 16.);
        assert_eq!(a.font_style, "italic");
        assert_eq!(a.font_color, "black");
        assert_eq!(a.opacity, 0.8);
        assert_eq!(a.dash, "4, 2");
        assert_eq!(styles.resolve("b", "simple chemical", false).fill, "purple");
        assert_eq!(styles.resolve("c", "simple chemical", false).fill, "blue");
        assert_eq!(styles.resolve("d", "complex", false).fill, "green");
        assert_eq!(styles.resolve("e", "production", true).stroke_width, 3.);
    }

    #[test]
    fn rejects_markup_and_external_resources() {
        for field in [
            "fill",
            "stroke",
            "font_color",
            "font_family",
            "dash",
            "fill_rule",
            "font_style",
            "font_weight",
            "text_anchor",
            "vertical_text_anchor",
        ] {
            for attack in [
                "url(https://example.org/a.svg#x)",
                "red;stroke:black",
                "x\" onload=\"bad()",
            ] {
                let overrides = serde_json::from_value(json!({"*":{(field): attack}})).unwrap();
                assert!(Styles::new(&Map::default(), Theme::Default, &overrides).is_err());
            }
        }
        let map =
            render_map(r#"<style idList="a"><g fill="url(https://example.org/a.svg#x)"/></style>"#);
        assert!(Styles::new(&map, Theme::Default, &BTreeMap::new()).is_err());
        assert!(coordinate(r#"0" onload="bad()"#).is_err());
        assert!(coordinate("NaN").is_err());
    }
}
