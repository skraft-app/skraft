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

/// How far apart a ring and a border are not looked at (mm).
const NEAR: f64 = 1e-6;

/// The closed contour through `points`, straight from one to the next.
pub fn polygon(points: &[DVec2]) -> Loop2 {
    let to_next = |i: usize| Seg2::Line { a: at(points[i]), b: at(points[(i + 1) % points.len()]) };
    Loop2 { segs: (0..points.len()).map(to_next).collect() }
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

/// The segments round a closed ring of points.
fn chords(ring: &[DVec2]) -> impl Iterator<Item = (DVec2, DVec2)> + '_ {
    (0..ring.len()).map(|i| (ring[i], ring[(i + 1) % ring.len()]))
}

/// Where the chords of closed rings cross the level `y`, in order.
pub(super) fn across(chords: impl Iterator<Item = (DVec2, DVec2)>, y: f64) -> Vec<f64> {
    let crossed = chords.filter(|(a, b)| (a.y > y) != (b.y > y));
    let mut across: Vec<f64> = crossed.map(|(a, b)| a.x + (b.x - a.x) * (y - a.y) / (b.y - a.y)).collect();
    across.sort_by(f64::total_cmp);
    across
}

/// Do closed rings, crossing the level of `p` at `across`, hold it?
pub(super) fn held(across: &[f64], p: DVec2) -> bool {
    across.iter().filter(|x| **x < p.x).count() % 2 == 1
}

/// The chords of `ring` cut where they cross the closed rings `borders`, in order, each piece with
/// whether it is outside them.
pub fn parted(ring: &[DVec2], borders: &[Vec<DVec2>]) -> Vec<(DVec2, DVec2, bool)> {
    let borders: Vec<(DVec2, DVec2)> = borders.iter().flat_map(|r| chords(r)).collect();
    let mut out = Vec::new();
    // It changes only where a border is crossed: looked for only there.
    let mut outside: Option<bool> = None;
    for (a, b) in chords(ring) {
        let u = b - a;
        let (lo, hi) = (a.min(b) - NEAR, a.max(b) + NEAR);
        let mut cuts = vec![0.0, 1.0];
        for &(p, q) in &borders {
            if p.max(q).cmplt(lo).any() || p.min(q).cmpgt(hi).any() {
                continue;
            }
            let w = q - p;
            let d = u.perp_dot(w);
            if d != 0.0 {
                let (t, k) = ((p - a).perp_dot(w) / d, (p - a).perp_dot(u) / d);
                let on = -1e-9..=1.0 + 1e-9;
                if on.contains(&t) && on.contains(&k) {
                    cuts.push(t.clamp(0.0, 1.0));
                }
            }
        }
        if cuts.len() > 2 {
            outside = None;
        }
        cuts.sort_by(f64::total_cmp);
        for w in cuts.windows(2).filter(|w| w[1] - w[0] > 1e-9) {
            let middle = a + u * f64::midpoint(w[0], w[1]);
            let is = match outside {
                Some(is) => is,
                None => !held(&across(borders.iter().copied(), middle.y), middle),
            };
            out.push((a + u * w[0], a + u * w[1], is));
            outside = (cuts.len() == 2).then_some(is);
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    fn square(lo: f64, hi: f64) -> Vec<DVec2> {
        [(lo, lo), (hi, lo), (hi, hi), (lo, hi)].map(|(x, y)| DVec2::new(x, y)).to_vec()
    }

    fn outside(pieces: &[(DVec2, DVec2, bool)]) -> f64 {
        pieces.iter().filter(|p| p.2).map(|p| p.0.distance(p.1)).sum()
    }

    #[test]
    fn a_ring_is_parted_where_it_leaves_the_borders() {
        let ring = square(5.0, 15.0);
        let pieces = parted(&ring, &[square(0.0, 10.0)]);
        assert_eq!(pieces.len(), 6);
        assert!((outside(&pieces) - 30.0).abs() < 1e-9);
        // In a hole of the borders, it is outside them; within them, or away, whole.
        assert!((outside(&parted(&square(4.0, 6.0), &[square(0.0, 10.0), square(3.0, 7.0)])) - 8.0).abs() < 1e-9);
        assert_eq!(outside(&parted(&square(4.0, 6.0), &[square(0.0, 10.0)])), 0.0);
        assert!((outside(&parted(&square(20.0, 21.0), &[square(0.0, 10.0)])) - 4.0).abs() < 1e-9);
    }
}
