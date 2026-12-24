//! An SVG in the file's unit, a group per layer (Inkscape's): its stroke, its fill.

use std::collections::HashMap;
use std::fmt::Write;

use glam::DVec2;

use super::{ANCHOR, Contour, FlatDrawing, Rgb, Vertex, finer, number};
use crate::LengthUnit;
use crate::xml::escape;

/// The strokes' width (mm).
const STROKE: f64 = 0.1;

/// Lengths as this file writes them.
struct Scale {
    mm: f64,
    decimals: usize,
}

impl Scale {
    fn n(&self, mm: f64) -> String {
        number(mm / self.mm, self.decimals)
    }

    /// A point, Y down.
    fn at(&self, p: DVec2) -> String {
        format!("{} {}", self.n(p.x), self.n(-p.y))
    }
}

pub(super) fn write(d: &FlatDrawing) -> String {
    let s = Scale { mm: d.unit.mm(), decimals: 4 + finer(d.unit) };
    let (lo, hi) = (d.bounds.0 - STROKE, d.bounds.1 + STROKE);
    let size = hi - lo;
    // An SVG has neither metres nor feet: its size is then told in one it has.
    let (named, unit) = match d.unit {
        LengthUnit::Millimeter => (1.0, "mm"),
        LengthUnit::Centimeter | LengthUnit::Meter => (10.0, "cm"),
        LengthUnit::Inch | LengthUnit::Foot => (25.4, "in"),
    };
    let named = |mm: f64| number(mm / named, s.decimals);
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!-- Skraft -->\n");
    let _ = writeln!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:inkscape=\"http://www.inkscape.org/namespaces/inkscape\" version=\"1.1\" \
         width=\"{}{unit}\" height=\"{}{unit}\" viewBox=\"{} {} {} {}\">",
        named(size.x),
        named(size.y),
        s.n(lo.x),
        // Y down.
        s.n(-hi.y),
        s.n(size.x),
        s.n(size.y),
    );
    let mut ids: HashMap<&str, usize> = HashMap::new();
    for layer in &d.layers {
        let name = &layer.name;
        // An id is one group's.
        let seen = ids.entry(name).or_default();
        *seen += 1;
        let id = if *seen == 1 { name.clone() } else { format!("{name}-{seen}") };
        let _ = writeln!(
            out,
            " <g id=\"{id}\" inkscape:groupmode=\"layer\" inkscape:label=\"{name}\" fill=\"{}\" fill-rule=\"evenodd\" stroke=\"{}\" stroke-width=\"{}\">",
            colour(layer.fill),
            colour(layer.stroke),
            s.n(STROKE),
        );
        for area in &layer.areas {
            // Filled, a hole is left out of what is around it: one path.
            if layer.fill.is_some() && area.contours.len() > 1 {
                let d: Vec<String> = area.contours.iter().map(|c| path(&s, c)).collect();
                let _ = writeln!(out, "  <path d=\"{}\"/>", d.join(" "));
                continue;
            }
            for c in &area.contours {
                let _ = match c {
                    Contour::Circle { centre, radius } => {
                        writeln!(out, "  <circle cx=\"{}\" cy=\"{}\" r=\"{}\"/>", s.n(centre.x), s.n(-centre.y), s.n(*radius))
                    }
                    Contour::Path(_) | Contour::Line(_) => writeln!(out, "  <path d=\"{}\"/>", path(&s, c)),
                };
            }
        }
        for t in &layer.texts {
            let turn = if t.turned { format!(" transform=\"rotate(-90 {})\"", s.at(t.at)) } else { String::new() };
            let _ = writeln!(
                out,
                // Capitals are some seven tenths of the font's size.
                "  <text x=\"{}\" y=\"{}\" font-family=\"sans-serif\" font-size=\"{}\" text-anchor=\"middle\" fill=\"{}\" stroke=\"none\"{turn}>{}</text>",
                s.n(t.at.x),
                s.n(t.height / 2.0 - t.at.y),
                s.n(t.height / 0.7),
                colour(layer.stroke),
                escape(&t.text),
            );
        }
        out.push_str(" </g>\n");
    }
    if d.anchored {
        let points = ANCHOR.map(|p| format!("{},{}", s.n(p.x), s.n(-p.y))).join(" ");
        let _ = writeln!(out, " <polygon points=\"{points}\" fill=\"#ff0000\" stroke=\"none\"/>");
    }
    out.push_str("</svg>\n");
    out
}

fn colour(c: Option<Rgb>) -> String {
    c.map_or("none".to_owned(), |[r, g, b]| format!("#{r:02x}{g:02x}{b:02x}"))
}

/// A contour as a path's data.
fn path(s: &Scale, c: &Contour) -> String {
    match c {
        Contour::Path(p) => sides(s, p),
        Contour::Line([a, b]) => format!("M{} L{}", s.at(*a), s.at(*b)),
        Contour::Circle { centre, radius } => {
            let half = |x: f64| Vertex { at: centre + DVec2::X * x, bulge: 1.0 };
            sides(s, &[half(*radius), half(-radius)])
        }
    }
}

fn sides(s: &Scale, p: &[Vertex]) -> String {
    let mut out = String::new();
    for (i, v) in p.iter().enumerate() {
        if i == 0 {
            let _ = write!(out, "M{}", s.at(v.at));
        }
        let to = p[(i + 1) % p.len()].at;
        if v.bulge == 0.0 {
            // The last side closes the path.
            if i + 1 < p.len() {
                let _ = write!(out, " L{}", s.at(to));
            }
        } else {
            // Half a turn at most: never the large arc; counter-clockwise, Y down: flag 0.
            let r = s.n(v.at.distance(to) * (1.0 + v.bulge * v.bulge) / (4.0 * v.bulge.abs()));
            let _ = write!(out, " A{r} {r} 0 0 {} {}", u8::from(v.bulge < 0.0), s.at(to));
        }
    }
    out + " Z"
}
