//! Planar segments and loops as points: what a decision is taken on, what is drawn of a
//! projection. Without the kernel, as the web's interface.

use glam::{DVec2, DVec3};
use solidcore_record::{Loop2, Seg2, Vec2};

use crate::profile::Side;

pub(super) fn v(p: Vec2) -> DVec2 {
    DVec2::new(p.x, p.y)
}

#[cfg(feature = "engine")]
pub(super) fn at(p: DVec2) -> Vec2 {
    Vec2 { x: p.x, y: p.y }
}

/// A straight or circular segment as a profile's side.
pub(crate) fn side(s: &Seg2) -> Option<Side> {
    match *s {
        Seg2::Line { a, b } => Some(Side::Line { a: v(a), b: v(b) }),
        Seg2::Arc { center, radius, start, sweep } => {
            let on = |t: f64| v(center) + DVec2::from_angle(t) * radius;
            Some(Side::Arc { a: on(start), b: on(start + sweep), c: v(center), r: radius, start, sweep })
        }
        _ => None,
    }
}

/// The point of a segment at `t`, 0 its start, 1 its end.
pub(crate) fn point(s: &Seg2, t: f64) -> DVec2 {
    match side(s) {
        Some(s) => s.at(t),
        None => {
            // de Casteljau's, on the points and their weights.
            let mut p = controls(s);
            for n in (1..p.len()).rev() {
                for i in 0..n {
                    p[i] = (p[i].0.lerp(p[i + 1].0, t), p[i].1 + (p[i + 1].1 - p[i].1) * t);
                }
            }
            p[0].0 / p[0].1
        }
    }
}

/// A free segment's control points, each times its weight, and the weight.
fn controls(s: &Seg2) -> Vec<(DVec2, f64)> {
    match *s {
        Seg2::Line { a, b } => vec![(v(a), 1.0), (v(b), 1.0)],
        Seg2::Conic { a, apex, b, w } => vec![(v(a), 1.0), (v(apex) * w, w), (v(b), 1.0)],
        Seg2::Cubic { p0, p1, p2, p3 } => [p0, p1, p2, p3].map(|p| (v(p), 1.0)).to_vec(),
        Seg2::Bezier { n, p } => p[..=usize::from(n)].iter().map(|p| (v(*p), 1.0)).collect(),
        // Read by its angles ([`side`]).
        Seg2::Arc { center, .. } => vec![(v(center), 1.0)],
    }
}

/// How many even spans of a free segment stay about within `sag` of it, by its control points.
fn spans(s: &Seg2, sag: f64) -> u32 {
    let length: f64 = controls(s).windows(2).map(|w| (w[0].0 / w[0].1).distance(w[1].0 / w[1].1)).sum();
    (length / (4.0 * sag)).sqrt().ceil().clamp(8.0, 512.0) as u32
}

/// The points around a closed loop, the first not said again at the end, its curves within `sag`.
pub fn loop_points(l: &Loop2, sag: f64) -> Vec<DVec2> {
    let mut out = Vec::new();
    for s in &l.segs {
        match side(s) {
            Some(s) => out.extend(s.points_within(sag)),
            None => {
                let n = spans(s, sag);
                out.extend((0..=n).map(|k| point(s, f64::from(k) / f64::from(n))));
            }
        }
        out.pop();
    }
    out
}

/// What a closed loop covers, its arcs exactly, its other curves to a hundredth.
pub fn loop_bounds(l: &Loop2) -> (DVec2, DVec2) {
    let of = |s: &Seg2| match side(s) {
        Some(s) => s.bounds(),
        None => {
            let points = loop_points(&Loop2 { segs: vec![*s] }, 0.01);
            points.into_iter().fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |(lo, hi), p| (lo.min(p), hi.max(p)))
        }
    };
    l.segs.iter().map(of).fold((DVec2::INFINITY, DVec2::NEG_INFINITY), |a, b| (a.0.min(b.0), a.1.max(b.1)))
}

/// How high the mesh is over a point, by its triangle there (or the nearest to be).
pub(super) fn on_mesh(mesh: &[[DVec3; 3]], p: DVec2) -> Option<f64> {
    let shares = |[a, b, c]: &[DVec3; 3]| {
        let (u, w, q) = ((*b - *a).truncate(), (*c - *a).truncate(), p - a.truncate());
        let d = u.perp_dot(w);
        let (s, t) = (q.perp_dot(w) / d, u.perp_dot(q) / d);
        ((1.0 - s - t).min(s).min(t), a.z + (b.z - a.z) * s + (c.z - a.z) * t)
    };
    let over = mesh.iter().map(shares).filter(|s| s.0.is_finite()).max_by(|a, b| a.0.total_cmp(&b.0));
    over.map(|s| s.1)
}
