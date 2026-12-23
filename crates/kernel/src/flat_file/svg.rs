//! An SVG in millimetres, a group per layer (Inkscape's), strokes alone.

use std::fmt::Write;

use glam::DVec2;

use super::{Contour, FlatDrawing, Vertex, number};

/// The strokes' width (mm).
const STROKE: f64 = 0.1;

pub(super) fn write(d: &FlatDrawing) -> String {
    let n = |x: f64| number(x, 4);
    let (lo, hi) = (d.bounds.0 - STROKE, d.bounds.1 + STROKE);
    let size = hi - lo;
    let mut out = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<!-- Skraft -->\n");
    let _ = writeln!(
        out,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" xmlns:inkscape=\"http://www.inkscape.org/namespaces/inkscape\" version=\"1.1\" \
         width=\"{w}mm\" height=\"{h}mm\" viewBox=\"{x} {y} {w} {h}\">",
        w = n(size.x),
        h = n(size.y),
        x = n(lo.x),
        // Y down.
        y = n(-hi.y),
    );
    for layer in &d.layers {
        let _ = writeln!(
            out,
            " <g id=\"{name}\" inkscape:groupmode=\"layer\" inkscape:label=\"{name}\" fill=\"none\" stroke=\"{colour}\" stroke-width=\"{STROKE}\">",
            name = layer.name,
            colour = layer.ink.1,
        );
        for c in &layer.contours {
            let _ = match c {
                Contour::Circle { centre, radius } => {
                    writeln!(out, "  <circle cx=\"{}\" cy=\"{}\" r=\"{}\"/>", n(centre.x), n(-centre.y), n(*radius))
                }
                Contour::Path(p) => writeln!(out, "  <path d=\"{}\"/>", path(p)),
            };
        }
        out.push_str(" </g>\n");
    }
    out.push_str("</svg>\n");
    out
}

fn path(p: &[Vertex]) -> String {
    let n = |x: f64| number(x, 4);
    let at = |q: DVec2| format!("{} {}", n(q.x), n(-q.y));
    let mut out = String::new();
    for (i, v) in p.iter().enumerate() {
        if i == 0 {
            let _ = write!(out, "M{}", at(v.at));
        }
        let to = p[(i + 1) % p.len()].at;
        if v.bulge == 0.0 {
            // The last side closes the path.
            if i + 1 < p.len() {
                let _ = write!(out, " L{}", at(to));
            }
        } else {
            // Half a turn at most: never the large arc; counter-clockwise, Y down: flag 0.
            let r = n(v.at.distance(to) * (1.0 + v.bulge * v.bulge) / (4.0 * v.bulge.abs()));
            let _ = write!(out, " A{r} {r} 0 0 {} {}", u8::from(v.bulge < 0.0), at(to));
        }
    }
    out + " Z"
}
