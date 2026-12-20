//! SBGN arc geometry. Markers use local coordinates with the tip at (0, 0)
//! and the shaft approaching from the left.
use crate::num;
use libsbgn_core::Arc;
use std::fmt::Write;

#[derive(Clone, Copy)]
enum Marker {
    Triangle,
    OpenTriangle,
    DoubleTriangle,
    Required,
    Diamond,
    Circle,
    Bar,
    DoubleBar,
    Harpoon,
}

fn markers(arc: &Arc, circle: Option<&str>) -> (Option<Marker>, Option<Marker>) {
    use Marker::*;
    let target = match arc.kind.as_str() {
        "production" => Triangle,
        "stimulation" | "positive influence" => OpenTriangle,
        "absolute stimulation" => DoubleTriangle,
        "necessary stimulation" => Required,
        "modulation" | "unknown influence" => Diamond,
        "catalysis" => Circle,
        "inhibition" | "negative influence" => Bar,
        "absolute inhibition" => DoubleBar,
        "assignment" => Harpoon,
        // ER §2.2.1.2. A circle joins the arms of a grouped interaction.
        // The harpoons point outwards regardless of XML arc direction.
        "interaction" => {
            return (
                (Some(arc.source.as_str()) != circle).then_some(Harpoon),
                (Some(arc.target.as_str()) != circle).then_some(Harpoon),
            );
        }
        // Consumption, logic and equivalence arcs have plain ends.
        _ => return (None, None),
    };
    (None, Some(target))
}

type Position = (f64, f64);

impl Marker {
    fn length(self) -> f64 {
        match self {
            Self::DoubleTriangle => 28.,
            Self::Required => 21.,
            Self::Harpoon => 18.,
            _ => 14.,
        }
    }

    fn draw(self, svg: &mut String, tip: Position, adjacent: Position, style: &Style, scale: f64) {
        let angle = (tip.1 - adjacent.1).atan2(tip.0 - adjacent.0).to_degrees();
        let fill = match self {
            Self::Triangle | Self::Harpoon => style.stroke,
            _ => style.background,
        };
        write!(
            svg,
            concat!(
                r#"<g transform="translate({} {}) rotate({}) scale({})" "#,
                r#"stroke="{}" stroke-width="{}" stroke-linejoin="round" stroke-dasharray="none" fill="{}">"#,
            ),
            num(tip.0),
            num(tip.1),
            num(angle),
            num(scale),
            style.stroke,
            num(style.width / scale),
            fill
        )
        .unwrap();
        svg.push_str(match self {
            Self::Triangle | Self::OpenTriangle => r#"<path d="M0 0 L-14 -7 L-14 7 Z"/>"#,
            Self::DoubleTriangle => r#"<path d="M0 0 L-14 -7 L-14 7 Z M-14 0 L-28 -7 L-28 7 Z"/>"#,
            Self::Required => r#"<path d="M0 0 L-14 -7 L-14 7 Z M-21 -10 V10"/>"#,
            Self::Diamond => r#"<path d="M0 0 L-7 -7 L-14 0 L-7 7 Z"/>"#,
            Self::Circle => r#"<circle cx="-6" cy="0" r="6"/>"#,
            Self::Bar => r#"<path d="M0 -7 V7"/>"#,
            Self::DoubleBar => r#"<path d="M0 -7 V7 M-4 -7 V7"/>"#,
            Self::Harpoon => r#"<path d="M0 0 L-17 -6 L-13 0 L-17 6 Z"/>"#,
        });
        svg.push_str("</g>");
    }
}

struct Style<'a> {
    stroke: &'a str,
    width: f64,
    background: &'a str,
}

pub(crate) fn draw(
    out: &mut String,
    arc: &Arc,
    stroke: &str,
    width: f64,
    background: &str,
) -> Result<(), String> {
    render(
        out,
        arc,
        Style {
            stroke,
            width,
            background,
        },
        None,
    )
}

pub(crate) fn draw_grouped(
    out: &mut String,
    arc: &Arc,
    stroke: &str,
    width: f64,
    background: &str,
    circle_id: &str,
) -> Result<(), String> {
    render(
        out,
        arc,
        Style {
            stroke,
            width,
            background,
        },
        Some(circle_id),
    )
}

fn render(out: &mut String, arc: &Arc, style: Style, circle: Option<&str>) -> Result<(), String> {
    let start = (arc.start.x, arc.start.y);
    let (source, target) = markers(arc, circle);
    let mut end = (arc.end.x, arc.end.y);
    // A perpendicular bar placed exactly on the target border disappears.
    // Inset the end of the shaft and its bar along the final tangent.
    if matches!(target, Some(Marker::Bar | Marker::DoubleBar)) {
        let prev = arc
            .end
            .control_points
            .last()
            .map(|p| (p.x, p.y))
            .or_else(|| arc.waypoints.last().map(|p| (p.x, p.y)))
            .unwrap_or(start);
        let (dx, dy) = (prev.0 - end.0, prev.1 - end.1);
        let distance = dx.hypot(dy);
        if distance > 0. {
            let t = ((style.width * 3.).max(4.) / distance).min(0.25);
            end = (end.0 + t * dx, end.1 + t * dy);
        }
    }
    let mut d = String::new();
    let mut first = None;
    let mut last = None;
    let mut previous = start;
    let mut length = 0.;
    let mut point = |p: Position, command: &str| -> Result<(), String> {
        if !p.0.is_finite() || !p.1.is_finite() {
            return Err(format!("arc '{}': non-finite coordinate", arc.id));
        }
        // The first and last distinct control polygon edges give the
        // endpoint tangents, even when a handle coincides with the tip.
        if p != previous {
            first.get_or_insert(p);
            last = Some(previous);
            length += (p.0 - previous.0).hypot(p.1 - previous.1);
        }
        previous = p;
        write!(d, "{command}{} {}", num(p.0), num(p.1)).unwrap();
        Ok(())
    };
    point(start, "M")?;
    for (index, segment) in arc.waypoints.iter().chain([&arc.end]).enumerate() {
        let mut command = match segment.control_points.len() {
            0 => " L",
            1 => " Q",
            2 => " C",
            _ => {
                return Err(format!(
                    "arc '{}': a segment can have at most two control points",
                    arc.id
                ));
            }
        };
        for control in &segment.control_points {
            point((control.x, control.y), command)?;
            command = " ";
        }
        let destination = if index == arc.waypoints.len() {
            end
        } else {
            (segment.x, segment.y)
        };
        point(destination, command)?;
    }
    write!(
        out,
        r#"<path d="{d}" fill="none" stroke="{}" stroke-width="{}" stroke-linejoin="round"/>"#,
        style.stroke,
        num(style.width)
    )
    .unwrap();

    let occupied = source.map_or(0., Marker::length) + target.map_or(0., Marker::length);
    if occupied > 0. && length > 0. {
        // Fit a pair of harpoons on short interactions and limit the effect
        // of unusually heavy outlines.
        let scale = (style.width / 1.6)
            .sqrt()
            .clamp(0.6, 2.)
            .min(0.9 * length / occupied);
        if scale >= 0.001 {
            if let (Some(marker), Some(next)) = (source, first) {
                marker.draw(out, start, next, &style, scale);
            }
            if let (Some(marker), Some(prev)) = (target, last) {
                marker.draw(out, end, prev, &style, scale);
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use libsbgn_core::{Point, Waypoint};

    fn sample(kind: &str) -> Arc {
        Arc {
            kind: kind.into(),
            source: "a".into(),
            target: "b".into(),
            end: Waypoint {
                x: 100.,
                ..Default::default()
            },
            ..Default::default()
        }
    }

    fn svg(arc: &Arc) -> String {
        let mut out = String::new();
        draw(&mut out, arc, "#321", 1.6, "#eee").unwrap();
        out
    }

    #[test]
    fn path_keeps_control_points_with_their_destination() {
        let mut arc = sample("interaction");
        let p = |x, y| Point {
            x,
            y,
            ..Default::default()
        };
        arc.waypoints = vec![
            Waypoint {
                x: 20.,
                y: 10.,
                control_points: vec![p(0., 10.)],
            },
            Waypoint {
                x: 50.,
                y: 10.,
                ..Default::default()
            },
        ];
        arc.end.control_points = vec![p(60., 10.), p(100., -10.)];
        let result = svg(&arc);
        assert!(result.contains("M0 0 Q0 10 20 10 L50 10 C60 10 100 -10 100 0"));
        assert!(result.contains("translate(0 0) rotate(-90)"));
        assert!(result.contains("translate(100 0) rotate(90)"));
    }

    #[test]
    fn coincident_points_preserve_tangent() {
        let mut arc = sample("production");
        arc.waypoints = vec![
            Waypoint {
                x: 100.,
                y: 20.,
                ..Default::default()
            },
            arc.end.clone(),
        ];
        arc.end.control_points.push(Point {
            x: 100.,
            ..Default::default()
        });
        assert!(svg(&arc).contains("rotate(-90)"));
        let mut zero = sample("interaction");
        zero.end.x = 0.;
        assert!(!svg(&zero).contains("rotate"));
    }

    #[test]
    fn grouped_interaction_has_one_harpoon() {
        let arc = sample("interaction");
        for (circle, tip) in [("a", "translate(100 0)"), ("b", "translate(0 0)")] {
            let mut out = String::new();
            draw_grouped(&mut out, &arc, "black", 1.6, "white", circle).unwrap();
            assert_eq!(out.matches("translate(").count(), 1);
            assert!(out.contains(tip));
        }
    }

    #[test]
    fn language_markers() {
        for class in ["consumption", "logic arc", "equivalence arc"] {
            assert!(!svg(&sample(class)).contains("rotate("));
        }
        for (af, pd) in [
            ("positive influence", "stimulation"),
            ("negative influence", "inhibition"),
            ("unknown influence", "modulation"),
        ] {
            assert_eq!(svg(&sample(af)), svg(&sample(pd)));
        }
        for (class, shape) in [
            ("production", "fill=\"#321\""),
            ("stimulation", "fill=\"#eee\""),
            ("absolute stimulation", "L-28 -7"),
            ("absolute inhibition", "M-4 -7"),
            ("necessary stimulation", "V10"),
            ("modulation", "L-7 -7"),
            ("catalysis", "<circle"),
            ("inhibition", "M0 -7"),
            ("assignment", "L-13 0"),
        ] {
            assert!(svg(&sample(class)).contains(shape), "{class}");
        }
    }

    #[test]
    fn invalid_geometry_does_not_append_partial_paths() {
        let mut arc = sample("catalysis");
        arc.end.control_points = vec![Point::default(); 3];
        let mut out = String::new();
        assert!(draw(&mut out, &arc, "black", 1.6, "white").is_err());
        arc.end.control_points.clear();
        arc.end.x = f64::NAN;
        assert!(draw(&mut out, &arc, "black", 1.6, "white").is_err());
        assert!(out.is_empty());
    }
}
