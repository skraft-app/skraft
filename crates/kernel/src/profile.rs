//! Planar profiles: the outline of a [`crate::Primitive::Prism`] (docs/tools/prism.md
//! ) or the half profile of a [`crate::Primitive::Revolution`] (docs/tools/turned-bodies.md), a closed loop of lines and arcs in its XY plane. Each [`Corner`] carries the
//! bulge of the side leaving it, as DXF's LWPOLYLINE: the sides' ends are shared, so the
//! outline cannot open. Here: the sides, the area, the clean-up, the checks the drawing tool
//! makes before the kernel does, the box, the offset, the fillets, and points along it for
//! the previews.
//!
//! A corner may also carry a fillet radius (docs/tools/prism.md#the-shape-kept-while-editing): the
//! outline keeps the sharp corner and [`rounded`] computes the arcs wherever its shape is
//! needed, so a fillet follows every edit and stays tangent. The functions here work on the
//! outline they are given, fillets left alone; call [`rounded`] first for the shape.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use glam::DVec2;
use serde::{Deserialize, Serialize};

/// How close (mm) two points are the same one, and how far off a line or an arc a point
/// still lies on it.
const SAME: f64 = 1e-6;
/// Below this bulge, a side is straight.
const FLAT: f64 = 1e-9;

/// A corner of an outline and the side leaving it: straight (`bulge` 0) or an arc of sweep
/// 4·atan(`bulge`), turning counter-clockwise when positive. `fillet`: the radius rounding the
/// corner, tangent to its sides, straight or bent (0: sharp), applied by [`rounded`]. `id`: the side
/// leaving it, stable while the profile is edited (docs/decisions/0042-body-nodes-operators.md):
/// the faces the side makes are named by it, a fillet's by the corner's ([`SideName`]); 0 for
/// none yet ([`settle_ids`]).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Corner {
    pub p: DVec2,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub bulge: f64,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub fillet: f64,
    #[serde(default, skip_serializing_if = "is_no_id")]
    pub id: u32,
}

fn is_zero(b: &f64) -> bool {
    *b == 0.0
}

fn is_no_id(id: &u32) -> bool {
    *id == 0
}

/// The bit marking, in [`rounded`]'s output, the arc of a fillet: the rest is the id of the
/// corner it rounds. Side ids stay below it.
pub const FILLET: u32 = 1 << 31;

/// What a side of [`rounded`]'s output is, by its corner's id: one of the profile's sides, or
/// the fillet of one of its corners (`id & !FILLET`, the id of the side leaving that corner).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum SideName {
    Side(u32),
    Fillet(u32),
}

impl SideName {
    pub fn of(c: &Corner) -> SideName {
        if c.id & FILLET != 0 { SideName::Fillet(c.id & !FILLET) } else { SideName::Side(c.id) }
    }
}

/// Gives the corners without an id (0, a corner just made) or with one an earlier corner
/// already has (a corner split in two) an id of their own, the next above the largest.
pub fn settle_ids(p: &mut [Corner]) {
    let mut next = p.iter().map(|c| c.id & !FILLET).max().unwrap_or(0) + 1;
    let mut seen = std::collections::HashSet::with_capacity(p.len());
    for c in p.iter_mut() {
        c.id &= !FILLET;
        if c.id == 0 || !seen.insert(c.id) {
            c.id = next;
            seen.insert(next);
            next += 1;
        }
    }
}

impl Corner {
    /// A corner whose side leaving it is straight.
    pub fn new(p: DVec2) -> Corner {
        Corner { p, bulge: 0.0, fillet: 0.0, id: 0 }
    }

    /// A corner whose side leaving it is an arc of `bulge`.
    pub fn arc(p: DVec2, bulge: f64) -> Corner {
        Corner { p, bulge, fillet: 0.0, id: 0 }
    }

    /// A sharp corner rounded by a fillet of radius `r`, its side leaving it straight.
    pub fn filleted(p: DVec2, r: f64) -> Corner {
        Corner { p, bulge: 0.0, fillet: r, id: 0 }
    }

    fn straight(&self) -> bool {
        self.bulge.abs() < FLAT
    }
}

/// The outline of the polygon `points` (all its sides straight).
pub fn polygon(points: &[DVec2]) -> Vec<Corner> {
    points.iter().map(|p| Corner::new(*p)).collect()
}

/// The bulge of an arc of signed sweep `sweep` (radians).
pub fn bulge_of(sweep: f64) -> f64 {
    (sweep / 4.0).tan()
}

/// The bulge of the arc from `a` to `b` through its middle `m` (0: straight, or no chord).
pub fn bulge_through(a: DVec2, m: DVec2, b: DVec2) -> f64 {
    let l = a.distance(b);
    if l < SAME {
        return 0.0;
    }
    // tan(sweep / 4) = 2·sagitta / chord; the middle on the chord's right: turning left.
    -2.0 * (b - a).perp_dot(m - a) / (l * l)
}

/// A side of an outline, from `a` to `b`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Side {
    Line {
        a: DVec2,
        b: DVec2,
    },
    /// About `c`, of radius `r`, from the angle `start` by the signed `sweep` (positive:
    /// counter-clockwise).
    Arc {
        a: DVec2,
        b: DVec2,
        c: DVec2,
        r: f64,
        start: f64,
        sweep: f64,
    },
}

impl Side {
    /// The box around it, an arc's furthest points included.
    pub fn bounds(&self) -> (DVec2, DVec2) {
        let (mut lo, mut hi) = (self.a().min(self.b()), self.a().max(self.b()));
        if let Side::Arc { c, r, .. } = self {
            for k in 0..4 {
                let q = *c + DVec2::from_angle(f64::from(k) * FRAC_PI_2) * *r;
                if self.holds(q, SAME) {
                    lo = lo.min(q);
                    hi = hi.max(q);
                }
            }
        }
        (lo, hi)
    }

    /// The side from `a` to `b` of `bulge`.
    pub fn new(a: DVec2, b: DVec2, bulge: f64) -> Side {
        let l = a.distance(b);
        if bulge.abs() < FLAT || l < SAME {
            return Side::Line { a, b };
        }
        let sweep = 4.0 * bulge.atan();
        let r = l * (1.0 + bulge * bulge) / (4.0 * bulge.abs());
        // From the chord's middle to the centre: on the left of the chord for a positive bulge.
        let u = (b - a) / l;
        let left = DVec2::new(-u.y, u.x);
        let sagitta = bulge.abs() * l / 2.0;
        let c = (a + b) / 2.0 + left * (r - sagitta) * bulge.signum();
        let start = (a - c).to_angle();
        Side::Arc { a, b, c, r, start, sweep }
    }

    pub fn a(&self) -> DVec2 {
        match *self {
            Side::Line { a, .. } | Side::Arc { a, .. } => a,
        }
    }

    pub fn b(&self) -> DVec2 {
        match *self {
            Side::Line { b, .. } | Side::Arc { b, .. } => b,
        }
    }

    /// The point at `t` ∈ [0, 1] along it.
    pub fn at(&self, t: f64) -> DVec2 {
        match *self {
            Side::Line { a, b } => a.lerp(b, t),
            Side::Arc { c, r, start, sweep, .. } => c + DVec2::from_angle(start + sweep * t) * r,
        }
    }

    /// The unit direction it runs in at its start, and at its end.
    pub fn tangents(&self) -> (DVec2, DVec2) {
        match *self {
            Side::Line { a, b } => {
                let u = (b - a).normalize_or_zero();
                (u, u)
            }
            Side::Arc { start, sweep, .. } => {
                let turn = |angle: f64| DVec2::from_angle(angle).perp() * sweep.signum();
                (turn(start), turn(start + sweep))
            }
        }
    }

    /// Its length.
    pub fn length(&self) -> f64 {
        match *self {
            Side::Line { a, b } => a.distance(b),
            Side::Arc { r, sweep, .. } => r * sweep.abs(),
        }
    }

    /// Is `p` on it (within `tol`)?
    pub fn holds(&self, p: DVec2, tol: f64) -> bool {
        match *self {
            Side::Line { a, b } => {
                let d = b - a;
                let l2 = d.length_squared();
                if l2 <= 0.0 {
                    return p.distance(a) <= tol;
                }
                let (l, t) = (l2.sqrt(), (p - a).dot(d) / l2);
                t >= -tol / l && t <= 1.0 + tol / l && (a + d * t.clamp(0.0, 1.0)).distance(p) <= tol
            }
            Side::Arc { c, r, start, sweep, .. } => {
                if (p.distance(c) - r).abs() > tol {
                    return false;
                }
                // The angle from the start, the way it turns, within its sweep.
                let along = ((p - c).to_angle() - start) * sweep.signum();
                let along = along.rem_euclid(TAU);
                let slack = tol / r;
                along <= sweep.abs() + slack || along >= TAU - slack
            }
        }
    }

    /// How far `p` is from it.
    pub fn distance(&self, p: DVec2) -> f64 {
        match *self {
            Side::Line { a, b } => {
                let d = b - a;
                let l2 = d.length_squared();
                let t = if l2 > 0.0 { ((p - a).dot(d) / l2).clamp(0.0, 1.0) } else { 0.0 };
                (a + d * t).distance(p)
            }
            Side::Arc { c, r, .. } if self.holds(c + (p - c).normalize_or_zero() * r, 1e-9) => (p.distance(c) - r).abs(),
            Side::Arc { a, b, .. } => p.distance(a).min(p.distance(b)),
        }
    }

    /// Points along it from `a` to `b`, both included, an arc turning by `step` radians at most
    /// between two.
    pub fn points(&self, step: f64) -> Vec<DVec2> {
        let mut out = Vec::new();
        self.sample(step.max(1e-3), &mut out);
        out.push(self.b());
        out
    }

    /// Points along it from `a` to `b`, both included, an arc's chords within `sag` of it.
    pub fn points_within(&self, sag: f64) -> Vec<DVec2> {
        let mut out = Vec::new();
        self.sample_within(sag, &mut out);
        out.push(self.b());
        out
    }

    /// Points along it, `a` first, `b` not: one for a line, enough for an arc's chords to
    /// stand within `sag` of it (at most 4096).
    fn sample_within(&self, sag: f64, out: &mut Vec<DVec2>) {
        match *self {
            Side::Line { a, .. } => out.push(a),
            Side::Arc { a, r, sweep, .. } => {
                // A chord turning θ stands r·(1 − cos θ/2) off its arc.
                let turn = if sag > 0.0 && r > 0.0 { 2.0 * (1.0 - (sag / r).min(1.0)).acos() } else { 0.0 };
                let n = if turn > 0.0 { (sweep.abs() / turn).ceil().clamp(1.0, 4096.0) as usize } else { 4096 };
                out.push(a);
                out.extend((1..n).map(|k| self.at(k as f64 / n as f64)));
            }
        }
    }

    /// Points along it, `a` first, `b` not: one for a line, enough for an arc to turn by
    /// `step` radians at most between two.
    fn sample(&self, step: f64, out: &mut Vec<DVec2>) {
        match *self {
            Side::Line { a, .. } => out.push(a),
            Side::Arc { a, sweep, .. } => {
                let n = ((sweep.abs() / step).ceil() as usize).clamp(1, 1024);
                // The corner itself first, not as recomputed from the centre.
                out.push(a);
                out.extend((1..n).map(|k| self.at(k as f64 / n as f64)));
            }
        }
    }
}

/// The sides of the outline `p`, the last one closing it.
pub fn sides(p: &[Corner]) -> Vec<Side> {
    let n = p.len();
    (0..n).map(|i| Side::new(p[i].p, p[(i + 1) % n].p, p[i].bulge)).collect()
}

/// The sides `sides` of a closed outline, each run of arcs on one circle (one centre, one
/// radius, one way round: tangent, so one smooth side) made one arc — a disc's two half
/// circles a whole circle: what a prism builds, one face per smooth side.
pub fn merged_arcs(sides: Vec<Side>) -> Vec<Side> {
    let same = |s: &Side, t: &Side| match (s, t) {
        (Side::Arc { c, r, sweep, .. }, Side::Arc { c: c2, r: r2, sweep: sweep2, .. }) => {
            let tol = 1e-9 * (1.0 + r.max(*r2));
            c.distance(*c2) <= tol && (r - r2).abs() <= tol && sweep.signum() == sweep2.signum()
        }
        _ => false,
    };
    let join = |s: &Side, t: &Side| match (*s, *t) {
        (Side::Arc { a, c, r, start, sweep, .. }, Side::Arc { b, sweep: more, .. }) => Side::Arc { a, b, c, r, start, sweep: sweep + more },
        _ => *s,
    };
    let n = sides.len();
    // Start after a break, so a run across the loop's start stays whole; none: all one circle.
    let Some(first) = (0..n).find(|&i| !same(&sides[(i + n - 1) % n], &sides[i])) else {
        return match sides.split_first() {
            Some((s, rest)) => vec![rest.iter().fold(*s, |acc, t| join(&acc, t))],
            None => sides,
        };
    };
    let mut out: Vec<Side> = Vec::with_capacity(n);
    for k in 0..n {
        let s = sides[(first + k) % n];
        match out.last_mut() {
            Some(last) if same(last, &s) => *last = join(last, &s),
            _ => out.push(s),
        }
    }
    out
}

/// Twice the signed area of the outline `p` (positive: counter-clockwise).
pub fn signed_area2(p: &[Corner]) -> f64 {
    let n = p.len();
    (0..n)
        .map(|i| {
            let chord = p[i].p.perp_dot(p[(i + 1) % n].p);
            match Side::new(p[i].p, p[(i + 1) % n].p, p[i].bulge) {
                Side::Line { .. } => chord,
                // The circular segment between the chord and the arc, on its side.
                Side::Arc { r, sweep, .. } => chord + sweep.signum() * r * r * (sweep.abs() - sweep.abs().sin()),
            }
        })
        .sum()
}

/// The same outline run the other way round.
pub fn reversed(p: &[Corner]) -> Vec<Corner> {
    let n = p.len();
    // The side from the k-th corner of the reversed outline is the one into it, turned.
    (0..n)
        .map(|k| Corner {
            p: p[n - 1 - k].p,
            bulge: -p[(2 * n - 2 - k) % n].bulge,
            fillet: p[n - 1 - k].fillet,
            // The side's id goes with the side.
            id: p[(2 * n - 2 - k) % n].id,
        })
        .collect()
}

/// The outline counter-clockwise.
pub fn counter_clockwise(p: &[Corner]) -> Vec<Corner> {
    if signed_area2(p) < 0.0 { reversed(p) } else { p.to_vec() }
}

/// `p` with its sides of no length and its corners lying straight between two straight sides
/// dropped: the outline's true corners.
pub fn cleaned(p: &[Corner]) -> Vec<Corner> {
    let mut out = p.to_vec();
    loop {
        let n = out.len();
        if n < 2 {
            return out;
        }
        // A side of no length: its corner goes, the side before running on to the next one.
        if let Some(i) = (0..n).find(|&i| out[i].p.distance(out[(i + 1) % n].p) <= SAME) {
            out.remove(i);
            continue;
        }
        if n < 3 {
            return out;
        }
        // A corner straight between two straight sides (not folded back).
        let straight = (0..n).find(|&i| {
            let (a, b, c) = (out[(i + n - 1) % n], out[i], out[(i + 1) % n]);
            if !a.straight() || !b.straight() {
                return false;
            }
            let len = a.p.distance(c.p);
            len > SAME
                && ((c.p - a.p).perp_dot(b.p - a.p) / len).abs() <= SAME
                && (b.p - a.p).dot(c.p - a.p) > 0.0
                && (b.p - c.p).dot(a.p - c.p) > 0.0
        });
        match straight {
            Some(i) => {
                out.remove(i);
            }
            None => return out,
        }
    }
}

/// Where the lines or circles carrying `x` and `y` cross (a line's both ways, an arc's whole
/// circle).
fn carriers_meet(x: &Side, y: &Side) -> Vec<DVec2> {
    match (*x, *y) {
        (Side::Line { a, b }, Side::Line { a: c, b: d }) => {
            let (u, v) = (b - a, d - c);
            let det = u.perp_dot(v);
            if det.abs() <= 1e-12 * u.length() * v.length() {
                return Vec::new();
            }
            vec![a + u * ((c - a).perp_dot(v) / det)]
        }
        (Side::Line { a, b }, Side::Arc { c, r, .. }) | (Side::Arc { c, r, .. }, Side::Line { a, b }) => line_circle(a, b - a, c, r),
        (Side::Arc { c: c1, r: r1, .. }, Side::Arc { c: c2, r: r2, .. }) => circle_circle(c1, r1, c2, r2),
    }
}

/// Where the carriers of `x` and `y` cross ([`carriers_meet`]), the crossing nearest `near`.
fn carriers_meet_near(x: &Side, y: &Side, near: DVec2) -> Option<DVec2> {
    carriers_meet(x, y).into_iter().min_by(|a, b| a.distance(near).total_cmp(&b.distance(near)))
}

/// The signed sweep about `c` from `from` to `to`, turning the way `way`'s sign says (positive:
/// counter-clockwise), in [0, 2π) that way.
fn sweep_about(c: DVec2, from: DVec2, to: DVec2, way: f64) -> f64 {
    let s = way.signum();
    (((to - c).to_angle() - (from - c).to_angle()) * s).rem_euclid(TAU) * s
}

/// Where the line through `a` along `u` meets the circle about `c` of radius `r`.
fn line_circle(a: DVec2, u: DVec2, c: DVec2, r: f64) -> Vec<DVec2> {
    let l = u.length();
    if l <= 0.0 {
        return Vec::new();
    }
    let u = u / l;
    let foot = a + u * (c - a).dot(u);
    let h2 = r * r - foot.distance_squared(c);
    if h2 < -(SAME * r) {
        return Vec::new();
    }
    let h = h2.max(0.0).sqrt();
    if h <= SAME * 1e-3 { vec![foot] } else { vec![foot - u * h, foot + u * h] }
}

/// Where the circles about `c1` and `c2` meet.
fn circle_circle(c1: DVec2, r1: f64, c2: DVec2, r2: f64) -> Vec<DVec2> {
    let d = c1.distance(c2);
    if d <= SAME || d > r1 + r2 + SAME || d < (r1 - r2).abs() - SAME {
        return Vec::new();
    }
    let x = (d * d + r1 * r1 - r2 * r2) / (2.0 * d);
    let h = (r1 * r1 - x * x).max(0.0).sqrt();
    let u = (c2 - c1) / d;
    let m = c1 + u * x;
    if h <= SAME * 1e-3 { vec![m] } else { vec![m - u.perp() * h, m + u.perp() * h] }
}

/// Do `x` and `y` overlap along one another (two lines along one line, two arcs of one
/// circle), beyond a point?
fn overlap(x: &Side, y: &Side) -> bool {
    match (*x, *y) {
        (Side::Line { a, b }, Side::Line { a: c, b: d }) => {
            let Some(u) = (b - a).try_normalize() else { return false };
            let off = |p: DVec2| (p - a).perp_dot(u).abs();
            if off(c) > SAME || off(d) > SAME {
                return false;
            }
            let along = |p: DVec2| (p - a).dot(u);
            let (s0, s1) = (along(c).min(along(d)), along(c).max(along(d)));
            s1.min(a.distance(b)) - s0.max(0.0) > SAME
        }
        (Side::Arc { c: c1, r: r1, .. }, Side::Arc { c: c2, r: r2, .. }) if c1.distance(c2) <= SAME && (r1 - r2).abs() <= SAME => {
            // The middle of the shorter inside the other.
            let (s, l) = if x.length() <= y.length() { (x, y) } else { (y, x) };
            l.holds(s.at(0.5), SAME) || s.holds(l.at(0.5), SAME)
        }
        _ => false,
    }
}

/// Is `p` a simple outline — two corners at least, an area, no two sides meeting but
/// neighbours at their shared corner, and none folded back there?
pub fn is_simple(p: &[Corner]) -> bool {
    let n = p.len();
    if n < 2 || signed_area2(p).abs() <= SAME * SAME {
        return false;
    }
    if is_folded(p) {
        return false;
    }
    let s = sides(p);
    // The outline's size, for the tolerance of the crossings.
    let tol = SAME * (1.0 + bounds(p).map_or(0.0, |(lo, hi)| (hi - lo).max_element()));
    for i in 0..n {
        for j in i + 1..n {
            let (x, y) = (&s[i], &s[j]);
            if overlap(x, y) {
                return false;
            }
            // The corners they share (neighbours share one, both when there are two sides).
            let mut shared = Vec::new();
            if j == i + 1 {
                shared.push(x.b());
            }
            if i == 0 && j == n - 1 {
                shared.push(x.a());
            }
            let crossing = carriers_meet(x, y)
                .into_iter()
                .any(|q| x.holds(q, tol) && y.holds(q, tol) && shared.iter().all(|c| c.distance(q) > 1e3 * tol));
            if crossing {
                return false;
            }
            // Touching at a corner they do not share.
            if shared.is_empty() && [x.a(), x.b()].iter().any(|q| y.holds(*q, tol))
                || shared.is_empty() && [y.a(), y.b()].iter().any(|q| x.holds(*q, tol))
            {
                return false;
            }
        }
    }
    true
}

/// Does `p` fold back at a corner — leave it the way it was come into, a corner of no angle
/// (an arc tangent there to its neighbour, turning back along it)? Such an outline is not
/// simple: the solid would end in an edge of no thickness.
pub fn is_folded(p: &[Corner]) -> bool {
    let s = sides(p);
    let n = s.len();
    (0..n).any(|k| s[(k + n - 1) % n].tangents().1.dot(s[k].tangents().0) < -1.0 + 1e-9)
}

/// Can the half profile `p` be turned about its Y axis (a revolution's, docs/tools/turned-bodies.md): a simple
/// outline, its fillets made arcs, all on the side of positive X (touching the axis or not)?
pub fn is_turnable(p: &[Corner]) -> bool {
    let r = rounded(p);
    is_simple(&r) && bounds(&r).is_some_and(|(lo, _)| lo.x >= -SAME)
}

/// The box around the outline, its arcs' furthest points included.
pub fn bounds(p: &[Corner]) -> Option<(DVec2, DVec2)> {
    sides(p).iter().map(Side::bounds).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
}

/// Points along the outline, the arcs turning by `step` radians at most between two (the
/// previews), each corner among them, closing back to the first implicitly.
pub fn sample(p: &[Corner], step: f64) -> Vec<DVec2> {
    let mut out = Vec::new();
    for s in sides(p) {
        s.sample(step.max(1e-3), &mut out);
    }
    out
}

/// Points along the outline, each arc's chords within `sag(side)` of it (mm: what a fraction
/// of a pixel covers where it is seen), each corner among them, closing back to the first
/// implicitly: an outline as fine as the view asks (docs/render/display.md#tessellation).
pub fn sample_within(p: &[Corner], sag: impl Fn(&Side) -> f64) -> Vec<DVec2> {
    let mut out = Vec::new();
    for s in sides(p) {
        s.sample_within(sag(&s), &mut out);
    }
    out
}

/// Why an outline has no offset.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OffsetError {
    /// Nothing is left of it (an inward offset past its middle).
    Empty,
    /// The offset outline would cross itself (an inward offset pinching a neck, an outward one
    /// closing a notch), or two of its sides no longer meet.
    Crossed,
}

/// A side of an outline moved by the offset: the line or circle carrying it, and where its
/// ends went.
#[derive(Clone, Copy, Debug)]
struct Moved {
    /// A side running the same way as the original, along the new carrier (an arc's sweep is
    /// the original's, only its sign matters).
    side: Side,
    from: DVec2,
    to: DVec2,
    /// The corner of the original the side leaves: its radius and id go to the corner made.
    src: Corner,
}

/// The simple outline `p` offset by `d` (positive: outward), each corner keeping the radius and
/// id of the one its side leaves (the radius as it is: a fillet is applied after), as SolidCraft's
/// sketch offset (`crates/sketch/src/offset.rs`): each line moved along its outward normal, each
/// arc made the concentric one, the corners where neighbouring sides meet (the nearest
/// crossing to where their ends went). A side the offset turns over (inward, a short side between
/// two converging ones; outward, a notch's bottom) or an arc it shrinks to nothing is taken out
/// and its neighbours meet instead, as Clipper's miter offset does (OpenCutList's): a trapezoid
/// can become a triangle. Counter-clockwise; refused when the result crosses itself or nothing
/// is left.
pub fn offset(p: &[Corner], d: f64) -> Result<Vec<Corner>, OffsetError> {
    let p = cleaned(p);
    if !is_simple(&p) {
        return Err(OffsetError::Crossed);
    }
    let p = counter_clockwise(&p);
    if d == 0.0 {
        return Ok(p);
    }
    offset_sides(&p, &vec![d; p.len()])
}

/// [`offset`], each side of the simple counter-clockwise outline `p` by its own distance (`d`,
/// by the corner it leaves): a side of none stays on its line or circle, carried on or cut back
/// to where its neighbours went (a machining's open sides moved past the part's edge, its walls
/// carried on: docs/model/projection.md#the-tools-trace).
pub fn offset_sides(p: &[Corner], d: &[f64]) -> Result<Vec<Corner>, OffsetError> {
    // Outward is on the right of a counter-clockwise outline.
    let mut moved: Vec<Moved> = Vec::with_capacity(p.len());
    for ((s, &src), &d) in sides(p).into_iter().zip(p).zip(d) {
        match s {
            Side::Line { a, b } => {
                let u = (b - a).normalize();
                let n = DVec2::new(u.y, -u.x) * d;
                moved.push(Moved { side: Side::Line { a: a + n, b: b + n }, from: a + n, to: b + n, src });
            }
            Side::Arc { a, b, c, r, start, sweep } => {
                // Turning left (counter-clockwise), its centre is inside: outward grows it.
                let r2 = r + d * sweep.signum();
                if r2 <= SAME {
                    continue;
                }
                let (from, to) = (c + (a - c).normalize() * r2, c + (b - c).normalize() * r2);
                moved.push(Moved { side: Side::Arc { a: from, b: to, c, r: r2, start, sweep }, from, to, src });
            }
        }
    }
    let gone = || if d.iter().any(|d| *d < 0.0) { OffsetError::Empty } else { OffsetError::Crossed };
    loop {
        let m = moved.len();
        if m < 2 {
            return Err(OffsetError::Empty);
        }
        // Each corner: where the side before meets the side after.
        let mut corners = Vec::with_capacity(m);
        for i in 0..m {
            let (x, y) = (&moved[(i + m - 1) % m], &moved[i]);
            if x.to.distance(y.from) <= SAME {
                corners.push(x.to);
                continue;
            }
            match carriers_meet_near(&x.side, &y.side, (x.to + y.from) / 2.0) {
                Some(q) => corners.push(q),
                // Neighbours made parallel by a side taken out: inward, the outline has
                // collapsed; outward, a notch has closed.
                None => return Err(gone()),
            }
        }
        // How far each side runs from its corner to the next, the way it ran: negative, turned
        // over.
        let run = |i: usize| -> f64 {
            let (a, b) = (corners[i], corners[(i + 1) % m]);
            match moved[i].side {
                Side::Line { a: s, b: e } => (b - a).dot((e - s).normalize()),
                Side::Arc { c, r, sweep, .. } => {
                    let turned = ((b - c).to_angle() - (a - c).to_angle()) * sweep.signum();
                    let turned = turned.rem_euclid(TAU);
                    // Past the original sweep by more than half a turn: it went round backwards.
                    if turned > sweep.abs() + PI { (turned - TAU) * r } else { turned * r }
                }
            }
        };
        match (0..m).filter(|&i| run(i) < -SAME).min_by(|&a, &b| run(a).total_cmp(&run(b))) {
            Some(i) => {
                moved.remove(i);
            }
            None => {
                let out: Vec<Corner> = (0..m)
                    .map(|i| match moved[i].side {
                        Side::Line { .. } => Corner { p: corners[i], bulge: 0.0, ..moved[i].src },
                        Side::Arc { c, sweep, .. } => Corner {
                            p: corners[i],
                            bulge: bulge_of(sweep_about(c, corners[i], corners[(i + 1) % m], sweep)),
                            ..moved[i].src
                        },
                    })
                    .collect();
                let out = cleaned(&out);
                if out.len() < 2 || signed_area2(&out) <= SAME * SAME {
                    return Err(OffsetError::Empty);
                }
                return if is_simple(&out) { Ok(out) } else { Err(OffsetError::Crossed) };
            }
        }
    }
}

/// The outline `p` as made — its fillets arcs ([`rounded`]) — offset by `d` (positive:
/// outward), given back as corners with radii (docs/tools/prism.md#offsetting-the-profile).
/// Every side and every fillet is moved by [`offset`]: a fillet keeps its centre, its radius
/// growing by `d` on a corner turning outward and shrinking on one turning inward; a sharp
/// corner stays sharp (mitred, as OpenCutList's). The result made is at `d` from the outline
/// made everywhere but at those corners. The radii offset are the ones made (a fillet reduced
/// for room is offset as made). A fillet the offset shrinks to nothing leaves a sharp corner
/// where its neighbours' offsets meet — on the next fillet's arc when that one used up the
/// side between them — its control side then the tangent to that arc. Each corner keeps its
/// side's id. Errors as [`offset`]'s.
pub fn offset_made(p: &[Corner], d: f64) -> Result<Vec<Corner>, OffsetError> {
    let p = counter_clockwise(&cleaned(p));
    if p.iter().all(|c| c.fillet <= SAME) {
        return offset(&p, d);
    }
    let n = p.len();
    // Ids of their own while working (an outline may have none yet): the corner's index + 1.
    let work: Vec<Corner> = p.iter().enumerate().map(|(i, c)| Corner { id: i as u32 + 1, ..*c }).collect();
    let made = offset(&rounded(&work), d)?;
    let s = sides(&made);
    let m = made.len();
    let is_fillet = |k: usize| made[k].id & FILLET != 0;
    let index = |k: usize| (made[k].id & !FILLET) as usize - 1;

    /// The lines and circles the corners are where they meet, and the fillets between.
    enum Item {
        /// A side's carrier, of the corner of `p` the side leaves.
        Carrier { side: Side, of: usize },
        /// A fillet: its radius and the middle of its arc (which of the carriers' meetings).
        Fillet { r: f64, mid: DVec2 },
    }
    let mut items = Vec::with_capacity(m + 2);
    for k in 0..m {
        let Side::Arc { r, .. } = s[k] else {
            items.push(Item::Carrier { side: s[k], of: index(k) });
            continue;
        };
        if !is_fillet(k) {
            items.push(Item::Carrier { side: s[k], of: index(k) });
            continue;
        }
        let (f, (t_a, t_b)) = (index(k), s[k].tangents());
        let (prev, next) = ((k + m - 1) % m, (k + 1) % m);
        // A fillet not running on tangent from a side (from another fillet, the side between
        // them used up; from a side its vanished neighbour's offset meets): the side into its
        // corner is the tangent at its start.
        if is_fillet(prev) || s[prev].tangents().1.dot(t_a) <= 1.0 - TANGENT {
            items.push(Item::Carrier { side: Side::Line { a: s[k].a(), b: s[k].a() + t_a }, of: (f + n - 1) % n });
        }
        items.push(Item::Fillet { r, mid: s[k].at(0.5) });
        // Into a side or a fillet not on tangent (its vanished neighbour's corner between): the
        // side out of its corner is the tangent at its end. On tangent into a fillet, the side
        // between them is that fillet's start's.
        if t_b.dot(s[next].tangents().0) <= 1.0 - TANGENT {
            items.push(Item::Carrier { side: Side::Line { a: s[k].b(), b: s[k].b() + t_b }, of: f });
        }
    }
    let Some(first) = items.iter().position(|it| matches!(it, Item::Carrier { .. })) else {
        return offset(&p, d);
    };
    items.rotate_left(first);
    // Each carrier's corner: where it meets the carrier before, nearest the fillet between.
    let mut corners: Vec<(Corner, Side)> = Vec::with_capacity(n);
    let mut before: Option<Side> = items.iter().rev().find_map(|it| if let Item::Carrier { side, .. } = it { Some(*side) } else { None });
    let mut fillet: Option<(f64, DVec2)> = match items.last() {
        Some(Item::Fillet { r, mid }) => Some((*r, *mid)),
        _ => None,
    };
    for it in &items {
        match *it {
            Item::Fillet { r, mid } => fillet = Some((r, mid)),
            Item::Carrier { side, of } => {
                let (at, r) = match (fillet.take(), before) {
                    (Some((r, mid)), Some(b)) => (carriers_meet_near(&b, &side, mid).ok_or(OffsetError::Crossed)?, r),
                    _ => (side.a(), 0.0),
                };
                corners.push((Corner { p: at, bulge: 0.0, fillet: r, id: p[of].id }, side));
                before = Some(side);
            }
        }
    }
    let k = corners.len();
    let out: Vec<Corner> = (0..k)
        .map(|i| {
            let (c, side) = corners[i];
            let bulge = match side {
                Side::Line { .. } => 0.0,
                Side::Arc { c: o, sweep, .. } => bulge_of(sweep_about(o, c.p, corners[(i + 1) % k].0.p, sweep)),
            };
            Corner { bulge, ..c }
        })
        .collect();
    Ok(cleaned(&out))
}

/// Where the line through `a` along `u` meets the one through `b` along `v` (none: parallel).
fn lines_meet(a: DVec2, u: DVec2, b: DVec2, v: DVec2) -> Option<DVec2> {
    let det = u.perp_dot(v);
    if det.abs() <= 1e-12 * u.length() * v.length() {
        return None;
    }
    Some(a + u * ((b - a).perp_dot(v) / det))
}

/// The outline `p` with some of its straight sides translated, each keeping its direction
/// (docs/tools/prism.md#the-shape-kept-while-editing): `shifts`, the sides (by the index of the
/// corner they leave) and their moves. A corner between a moved side and a straight side left in
/// place slides along the latter; between two moved sides, it is where they meet; next to an
/// arc, it moves with its straight side (the arc's end follows). Fillets and bulges are kept.
/// None when a moved side can no longer meet its neighbour (parallel).
pub fn shift_sides(p: &[Corner], shifts: &[(usize, DVec2)]) -> Option<Vec<Corner>> {
    let n = p.len();
    let along = |s: usize| p[(s + 1) % n].p - p[s].p;
    let shift = |s: usize| shifts.iter().find(|(i, _)| *i == s).map(|(_, v)| *v);
    let mut out = p.to_vec();
    for (k, corner) in out.iter_mut().enumerate() {
        let (into, from) = ((k + n - 1) % n, k);
        corner.p = match (shift(into), shift(from)) {
            (None, None) => continue,
            (Some(vi), Some(vo)) => match lines_meet(p[k].p + vi, along(into), p[k].p + vo, along(from)) {
                Some(q) => q,
                // Two moved sides along one line: they must move alike.
                None if vi.distance(vo) <= SAME => p[k].p + vi,
                None => return None,
            },
            (Some(v), None) | (None, Some(v)) => {
                let (moved, other) = if shift(into).is_some() { (into, from) } else { (from, into) };
                if p[other].straight() { lines_meet(p[k].p + v, along(moved), p[k].p, along(other))? } else { p[k].p + v }
            }
        };
    }
    Some(out)
}

/// The outline `p` with its corner `i` moved to `q`, its straight sides keeping their
/// direction: each is translated through `q` ([`shift_sides`]) — a rectangle stays one, a
/// trapezoid keeps its angles. Next to an arc, the corner simply goes to `q`. When that would
/// move every corner (a triangle: a mere scaling), the corner moves alone, its sides pivoting.
pub fn corner_moved(p: &[Corner], i: usize, q: DVec2) -> Option<Vec<Corner>> {
    let n = p.len();
    let d = q - p[i].p;
    let mut shifts = Vec::with_capacity(2);
    for s in [(i + n - 1) % n, i] {
        if p[s].straight() {
            let normal = (p[(s + 1) % n].p - p[s].p).try_normalize()?.perp();
            shifts.push((s, normal * normal.dot(d)));
        }
    }
    let mut out = shift_sides(p, &shifts)?;
    out[i].p = q;
    if d.length() > SAME && out.iter().zip(p).all(|(a, b)| a.p.distance(b.p) > SAME) {
        out = p.to_vec();
        out[i].p = q;
    }
    Some(out)
}

/// The outline `p` with its side `i` moved by `d` across itself (along its chord's normal,
/// `d`'s component along the side ignored), its neighbours extended or shortened
/// ([`shift_sides`]); a bent side moves whole, its bulge kept.
pub fn side_moved(p: &[Corner], i: usize, d: DVec2) -> Option<Vec<Corner>> {
    let n = p.len();
    let normal = (p[(i + 1) % n].p - p[i].p).try_normalize()?.perp();
    shift_sides(p, &[(i, normal * normal.dot(d))])
}

/// How close to 1 the dot product of two unit tangents makes them one (an arc tangent to its
/// neighbour).
const TANGENT: f64 = 1e-9;

/// The signed angle from `u` to `v`.
fn angle_to(u: DVec2, v: DVec2) -> f64 {
    u.perp_dot(v).atan2(u.dot(v))
}

/// `moved` — `base` with some corners moved, the same corners in the same order — with its arcs
/// fitted again as they lay in `base` (docs/tools/prism.md#the-shape-kept-while-editing), read
/// there, no solver:
/// - a half circle tangent to two parallel straight sides (a rounded end, a slot's end) stays
///   tangent to both: the end that did not move slides along its side to face the other, the
///   radius becoming half the gap;
/// - an arc tangent to a straight neighbour keeps that tangency (at its start if both, unless
///   only its end moved): the one arc from that end, along that side, to its other end;
/// - an arc tangent to nothing keeps its sagitta (the rise over its chord).
///
/// Arcs tangent to arcs may lose it (the sketch's job, later).
pub fn rearced(base: &[Corner], moved: &[Corner]) -> Vec<Corner> {
    let n = base.len();
    let mut out = moved.to_vec();
    if n != moved.len() || n < 2 {
        return out;
    }
    let bs = sides(base);
    let dir = |p: &[Corner], s: usize| (p[(s + 1) % n].p - p[s].p).try_normalize();
    for j in 0..n {
        if base[j].straight() {
            continue;
        }
        let (prev, next) = ((j + n - 1) % n, (j + 1) % n);
        let (t_a, t_b) = bs[j].tangents();
        let tangent_in = n > 2 && base[prev].straight() && bs[prev].tangents().1.dot(t_a) > 1.0 - TANGENT;
        let tangent_out = n > 2 && base[next].straight() && t_b.dot(bs[next].tangents().0) > 1.0 - TANGENT;
        let a_moved = out[j].p.distance(base[j].p) > SAME;
        let b_moved = out[next].p.distance(base[next].p) > SAME;
        if tangent_in && tangent_out && t_a.dot(t_b) < -1.0 + TANGENT {
            // A half circle between parallel sides: the still end faces the moved one.
            if b_moved && !a_moved {
                if let Some(u) = dir(&out, next) {
                    let d = out[next].p - out[j].p;
                    out[j].p += u * u.dot(d);
                }
            } else if let Some(u) = dir(&out, prev) {
                let d = out[j].p - out[next].p;
                out[next].p += u * u.dot(d);
            }
            continue;
        }
        let (a, b) = (out[j].p, out[next].p);
        let chord = b - a;
        if chord.length() <= SAME {
            continue;
        }
        let from_start = tangent_in && (a_moved || !b_moved || !tangent_out);
        out[j].bulge = if from_start {
            // The chord leaves the tangent at half the sweep.
            dir(&out, prev).map_or(out[j].bulge, |t| bulge_of(2.0 * angle_to(t, chord)))
        } else if tangent_out {
            dir(&out, next).map_or(out[j].bulge, |t| bulge_of(2.0 * angle_to(chord, t)))
        } else {
            // The sagitta kept: bulge = 2·sagitta / chord.
            let l0 = base[j].p.distance(base[next].p);
            base[j].bulge * l0 / chord.length()
        };
    }
    out
}

/// The centre and radius of `p` when it is a whole circle (every side an arc of one circle: a
/// cylinder's disc).
pub fn circle(p: &[Corner]) -> Option<(DVec2, f64)> {
    let s = sides(p);
    let Some(Side::Arc { c, r, .. }) = s.first().copied() else { return None };
    s.iter()
        .all(|x| matches!(*x, Side::Arc { c: c2, r: r2, .. } if c2.distance(c) <= SAME * (1.0 + r) && (r2 - r).abs() <= SAME * (1.0 + r)))
        .then_some((c, r))
}

/// The whole circle `p` ([`circle`]) of radius `r` instead, about the same centre.
pub fn with_radius(p: &[Corner], r: f64) -> Option<Vec<Corner>> {
    let (c, r0) = circle(p)?;
    (r > SAME).then(|| p.iter().map(|k| Corner { p: c + (k.p - c) * (r / r0), ..*k }).collect())
}

/// A corner `i` between two straight sides, a true corner: the unit bisector pointing inside
/// its angle, half that angle, and how far along each side a fillet of radius 1 starts.
fn fillet_frame(p: &[Corner], i: usize) -> Option<(DVec2, f64, f64)> {
    let n = p.len();
    if n < 3 {
        return None;
    }
    let before = (i + n - 1) % n;
    if !p[before].straight() || !p[i].straight() {
        return None;
    }
    let u_in = (p[i].p - p[before].p).try_normalize()?;
    let u_out = (p[(i + 1) % n].p - p[i].p).try_normalize()?;
    let turn = angle_to(u_in, u_out);
    if turn.abs() < 1e-9 || turn.abs() > PI - 1e-9 {
        return None;
    }
    let half = (PI - turn.abs()) / 2.0;
    Some(((u_out - u_in).normalize(), half, (turn.abs() / 2.0).tan()))
}

/// A fillet on a corner: where it leaves the side coming in and reaches the side going out,
/// the share of each side it takes (a fraction of the side, from the corner: of its length for
/// a line, of its sweep for an arc), its centre and signed sweep.
#[derive(Clone, Copy, Debug)]
struct Cut {
    from: DVec2,
    to: DVec2,
    take_in: f64,
    take_out: f64,
    centre: DVec2,
    sweep: f64,
}

impl Cut {
    /// The middle of its arc, of radius `r`.
    fn middle(&self, r: f64) -> DVec2 {
        let half = DVec2::from_angle((self.from - self.centre).to_angle() + self.sweep / 2.0);
        self.centre + half * r
    }
}

/// The sides of `p` coming into its corner `i` and leaving it.
fn corner_sides(p: &[Corner], i: usize) -> Option<(Side, Side)> {
    let n = p.len();
    if n < 3 {
        return None;
    }
    let before = (i + n - 1) % n;
    Some((Side::new(p[before].p, p[i].p, p[before].bulge), Side::new(p[i].p, p[(i + 1) % n].p, p[i].bulge)))
}

/// The signed turn at the corner where `a` runs into `b`; none where they are tangent (nothing
/// to round) or where `b` turns back along `a`.
fn corner_turn(a: &Side, b: &Side) -> Option<f64> {
    let turn = angle_to(a.tangents().1, b.tangents().0);
    (turn.abs() >= 1e-9 && turn.abs() <= PI - 1e-9).then_some(turn)
}

/// `angle` brought into (−π, π], a half turn staying positive whatever its rounding.
pub fn wrapped(angle: f64) -> f64 {
    let a = angle.rem_euclid(TAU);
    if a > PI + 1e-12 { a - TAU } else { a }
}

/// The fillet of radius `r` tangent to `a` and `b`, at the corner where `a` runs into `b`
/// (docs/decisions/0076-profiles-as-corners-with-radii.md), whatever share of them it takes;
/// none where they are tangent, or where no such fillet exists (inside an arc smaller than
/// it). Between two lines, the corner's own formula; next to an arc, its centre is where the
/// sides' carriers moved by `r` towards the turn meet (a line moved along its normal, an arc
/// made the concentric one), the meeting nearest the corner whose touching points lie behind
/// it on `a` and ahead of it on `b`.
fn fillet_cut(a: &Side, b: &Side, r: f64) -> Option<Cut> {
    if r <= SAME {
        return None;
    }
    let turn = corner_turn(a, b)?;
    let corner = a.b();
    let (ta, tb) = (a.tangents().1, b.tangents().0);
    if let (Side::Line { .. }, Side::Line { .. }) = (a, b) {
        let t = r * (turn.abs() / 2.0).tan();
        let half = (PI - turn.abs()) / 2.0;
        let centre = corner + (tb - ta).normalize() * (r / half.sin());
        return Some(Cut {
            from: corner - ta * t,
            to: corner + tb * t,
            take_in: t / a.length(),
            take_out: t / b.length(),
            centre,
            sweep: turn,
        });
    }
    let s = turn.signum();
    // The carrier of a side moved by `r` towards the turn: a line (a point, its direction) or
    // a circle (its centre, its radius).
    let carrier = |x: &Side| -> Option<(DVec2, DVec2, f64)> {
        match *x {
            Side::Line { a, b } => {
                let u = (b - a).normalize();
                Some((a + u.perp() * s * r, u, 0.0))
            }
            Side::Arc { c, r: big, sweep, .. } => {
                let moved = big - s * sweep.signum() * r;
                (moved > SAME).then_some((c, DVec2::ZERO, moved))
            }
        }
    };
    let (ca, cb) = (carrier(a)?, carrier(b)?);
    let centres: Vec<DVec2> = match (ca.2 > 0.0, cb.2 > 0.0) {
        (false, false) => lines_meet(ca.0, ca.1, cb.0, cb.1).into_iter().collect(),
        (false, true) => line_circle(ca.0, ca.1, cb.0, cb.2),
        (true, false) => line_circle(cb.0, cb.1, ca.0, ca.2),
        (true, true) => circle_circle(ca.0, ca.2, cb.0, cb.2),
    };
    // Where a fillet about `q` touches the side `x`.
    let foot = |x: &Side, q: DVec2| match *x {
        Side::Line { a, b } => {
            let u = (b - a).normalize();
            a + u * (q - a).dot(u)
        }
        Side::Arc { c, r: big, .. } => c + (q - c).normalize() * big,
    };
    centres
        .into_iter()
        .filter_map(|centre| {
            let (from, to) = (foot(a, centre), foot(b, centre));
            let (take_in, take_out) = (side_share(a, from, true), side_share(b, to, false));
            if take_in < -1e-9 || take_out < -1e-9 {
                return None;
            }
            let sweep = sweep_about(centre, from, to, s);
            Some(Cut { from, to, take_in: take_in.max(0.0), take_out: take_out.max(0.0), centre, sweep })
        })
        .min_by(|x, y| x.centre.distance(corner).total_cmp(&y.centre.distance(corner)))
}

/// How much of `x` lies between the point `t` on it and its end (`at_end`) or its start: a
/// fraction of its length for a line, of its sweep for an arc.
fn side_share(x: &Side, t: DVec2, at_end: bool) -> f64 {
    match *x {
        Side::Line { a, b } => {
            let u = b - a;
            let along = (t - a).dot(u) / u.length_squared();
            if at_end { 1.0 - along } else { along }
        }
        Side::Arc { a, b, c, sweep, .. } => {
            let (from, to) = if at_end { (t, b) } else { (a, t) };
            wrapped(((to - c).to_angle() - (from - c).to_angle()) * sweep.signum()) / sweep.abs()
        }
    }
}

/// The largest `r` in (0, `hi`] for which `ok` holds, `ok` holding for the small ones and not
/// past some radius (a fillet's room, its existence): by halving, as close as a float goes.
fn largest(hi: f64, ok: impl Fn(f64) -> bool) -> Option<f64> {
    if ok(hi) {
        return Some(hi);
    }
    let (mut lo, mut up) = (0.0, hi);
    for _ in 0..64 {
        let mid = (lo + up) / 2.0;
        if ok(mid) { lo = mid } else { up = mid }
    }
    (lo > SAME).then_some(lo)
}

/// Where the middle of a fillet of radius `r` on the corner `i` lies (inside); none for a
/// corner no fillet can round.
pub fn fillet_middle(p: &[Corner], i: usize, r: f64) -> Option<DVec2> {
    let (a, b) = corner_sides(p, i)?;
    Some(fillet_cut(&a, &b, r)?.middle(r))
}

/// The arc of a fillet of radius `r` on the corner `i`, tangent to its sides' carriers, however
/// much of them it takes (a radius asked too big for them, drawn as it would be); none for a
/// corner no fillet of that radius rounds.
pub fn fillet_arc(p: &[Corner], i: usize, r: f64) -> Option<Side> {
    let (a, b) = corner_sides(p, i)?;
    let cut = fillet_cut(&a, &b, r)?;
    Some(Side::new(cut.from, cut.to, bulge_of(cut.sweep)))
}

/// The radius of the fillet on the corner `i` whose middle lies `d` from the corner along its
/// bisector (inside): the corner's formula between two lines, found by halving next to an arc
/// (as large as the corner takes, when `d` is past it).
pub fn fillet_through(p: &[Corner], i: usize, d: f64) -> Option<f64> {
    if let Some((_, half, _)) = fillet_frame(p, i) {
        return Some(d.max(0.0) / (1.0 / half.sin() - 1.0));
    }
    let (a, b) = corner_sides(p, i)?;
    let bisector = fillet_bisector(p, i)?;
    if d <= 0.0 {
        return Some(0.0);
    }
    let reach = |r: f64| fillet_cut(&a, &b, r).map(|c| (c.middle(r) - p[i].p).dot(bisector));
    // A radius whose middle is past `d`, or the largest one the corner takes.
    let mut hi = d;
    while reach(hi).is_some_and(|m| m < d) && hi < 1e12 {
        hi *= 2.0;
    }
    largest(hi, |r| reach(r).is_some_and(|m| m <= d))
}

/// The bisector pointing inside the corner `i` (between the directions its sides run in
/// there), for a corner a fillet can round.
pub fn fillet_bisector(p: &[Corner], i: usize) -> Option<DVec2> {
    let (a, b) = corner_sides(p, i)?;
    corner_turn(&a, &b)?;
    (b.tangents().0 - a.tangents().1).try_normalize()
}

/// What a fillet's grip snaps to ([`fillet_stops`]): where it touches its side there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stop {
    /// A neighbour's fillet, tangent: past it the two share the side, both made smaller.
    Fillet,
    /// The sharp corner at its side's other end: past it, it is made smaller.
    Corner,
    /// A guide crossing one of its sides ([`Mark`]).
    Mark,
}

/// A guide as the profile's plane cuts it, in the profile's frame: a line or a circle lying in
/// it, a point (a guide point on it, or where a guide line or circle pierces it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mark {
    Point(DVec2),
    /// The line through `a` along `u`.
    Line {
        a: DVec2,
        u: DVec2,
    },
    Circle {
        c: DVec2,
        r: f64,
    },
}

/// The radius at which the fillet of the corner `i` runs out of one of its sides, and the
/// point where it then touches it, the end of what is left of that side: tangent to a
/// neighbour's fillet ([`Stop::Fillet`]), that neighbour made as it is without this one, or on
/// the sharp corner at its other end ([`Stop::Corner`]); the side it runs out of first. None
/// where the corner takes no larger fillet before (inside an arc). Past it the fillet is made
/// smaller, or both are where they meet
/// (docs/decisions/0076-profiles-as-corners-with-radii.md): the grip snaps to it.
pub fn fillet_meet(p: &[Corner], i: usize) -> Option<(f64, DVec2, Stop)> {
    let n = p.len();
    let (a, b) = corner_sides(p, i)?;
    let (before, next) = ((i + n - 1) % n, (i + 1) % n);
    let mut alone = p.to_vec();
    alone[i].fillet = 0.0;
    let cuts = fillet_cuts(&alone);
    let (used_in, used_out) = (cuts[before].map(|c| c.1.take_out), cuts[next].map(|c| c.1.take_in));
    let (room_in, room_out) = (1.0 - used_in.unwrap_or(0.0), 1.0 - used_out.unwrap_or(0.0));
    let fits = |r: f64| fillet_cut(&a, &b, r).is_some_and(|c| c.take_in <= room_in && c.take_out <= room_out);
    let mut hi = 1.0;
    while fits(hi) && hi < 1e12 {
        hi *= 2.0;
    }
    let r = largest(hi, fits)?;
    // Stopped by the room on a side, not by the corner's own limit (inside an arc).
    let cut = fillet_cut(&a, &b, r)?;
    let at = |take: f64, room: f64| (take - room).abs() < 1e-6;
    let stop = |used: Option<f64>| if used.is_some() { Stop::Fillet } else { Stop::Corner };
    if at(cut.take_in, room_in) {
        Some((r, cut.from, stop(used_in)))
    } else if at(cut.take_out, room_out) {
        Some((r, cut.to, stop(used_out)))
    } else {
        None
    }
}

/// Where `mark` crosses the line through `a` along `u`.
pub fn mark_line_crossings(a: DVec2, u: DVec2, mark: &Mark) -> Vec<DVec2> {
    match *mark {
        Mark::Point(q) => {
            let Some(u) = u.try_normalize() else { return Vec::new() };
            if (q - a).perp_dot(u).abs() <= SAME * 10.0 { vec![q] } else { Vec::new() }
        }
        Mark::Line { a: b, u: v } => lines_meet(a, u, b, v).into_iter().collect(),
        Mark::Circle { c, r } => line_circle(a, u, c, r),
    }
}

/// Where `mark` crosses the side `x`.
pub fn mark_crossings(x: &Side, mark: &Mark) -> Vec<DVec2> {
    let tol = SAME * 10.0;
    let all = match (*mark, *x) {
        (Mark::Point(q), _) => vec![q],
        (Mark::Line { a, u }, Side::Line { a: c, b: d }) => lines_meet(a, u, c, d - c).into_iter().collect(),
        (Mark::Line { a, u }, Side::Arc { c, r, .. }) => line_circle(a, u, c, r),
        (Mark::Circle { c, r }, Side::Line { a, b }) => line_circle(a, b - a, c, r),
        (Mark::Circle { c, r }, Side::Arc { c: c2, r: r2, .. }) => circle_circle(c, r, c2, r2),
    };
    all.into_iter().filter(|&q| x.holds(q, tol)).collect()
}

/// The radii at which the fillet of the corner `i` touches one of its sides where a mark
/// crosses it, and that point: those it is made with as asked (not stopped before by a
/// neighbour, a sharp corner or the corner's own limit).
pub fn fillet_marks(p: &[Corner], i: usize, marks: &[Mark]) -> Vec<(f64, DVec2)> {
    let Some((a, b)) = corner_sides(p, i) else { return Vec::new() };
    if fillet_bisector(p, i).is_none() {
        return Vec::new();
    }
    let mut out: Vec<(f64, DVec2)> = Vec::new();
    for (side, into) in [(&a, true), (&b, false)] {
        for q in marks.iter().flat_map(|m| mark_crossings(side, m)) {
            let want = side_share(side, q, into);
            if want <= 1e-9 {
                continue;
            }
            let take = |c: &Cut| if into { c.take_in } else { c.take_out };
            let fits = |r: f64| fillet_cut(&a, &b, r).is_some_and(|c| take(&c) <= want);
            let mut hi = 1.0;
            while fits(hi) && hi < 1e12 {
                hi *= 2.0;
            }
            let Some(r) = largest(hi, fits) else { continue };
            let Some(cut) = fillet_cut(&a, &b, r) else { continue };
            if (take(&cut) - want).abs() > 1e-6 {
                continue;
            }
            let mut set = p.to_vec();
            set[i].fillet = r;
            let made = fillet_effective(&set, i).is_some_and(|m| (m - r).abs() <= 1e-9 * r.max(1.0));
            if made && !out.iter().any(|(s, _)| (s - r).abs() <= 1e-9 * r.max(1.0)) {
                out.push((r, if into { cut.from } else { cut.to }));
            }
        }
    }
    out
}

/// The radii the grip of the fillet of the corner `i` snaps to, where it touches its side and
/// why: where it runs out of a side ([`fillet_meet`]), where a mark crosses one
/// ([`fillet_marks`]).
pub fn fillet_stops(p: &[Corner], i: usize, marks: &[Mark]) -> Vec<(f64, DVec2, Stop)> {
    let mut out: Vec<(f64, DVec2, Stop)> = fillet_meet(p, i).into_iter().collect();
    for (r, at) in fillet_marks(p, i, marks) {
        if !out.iter().any(|(s, ..)| (s - r).abs() <= 1e-9 * r.max(1.0)) {
            out.push((r, at, Stop::Mark));
        }
    }
    out
}

/// `p` with a fillet of radius `r` on every corner a fillet can round (0: none), the others
/// (where the sides are tangent: a slot's end) left as they are.
pub fn with_fillets(p: &[Corner], r: f64) -> Vec<Corner> {
    (0..p.len())
        .map(|i| {
            let fillet = if r > SAME && fillet_bisector(p, i).is_some() { r } else { 0.0 };
            Corner { fillet, ..p[i] }
        })
        .collect()
}

/// Per corner of `p`, the fillet it gets and its radius; none for a sharp corner, one without
/// a radius, or one where no fillet exists. A radius no fillet takes (inside an arc smaller
/// than it) is first brought down to the largest one that does. Where the fillets at both ends
/// of a side need more than all of it, both are scaled down to fit
/// (docs/decisions/0076-profiles-as-corners-with-radii.md): each corner may take, of each of
/// its sides, its share scaled by that side's factor, whatever the outline's order, so that no
/// side is overrun; a side used up entirely leaves the two fillets meeting, tangent. Between
/// two lines the share goes with the radius, so the radius takes the smaller factor of its two
/// sides; next to an arc it does not, and the radius is found by halving.
fn fillet_cuts(p: &[Corner]) -> Vec<Option<(f64, Cut)>> {
    let n = p.len();
    let none = vec![None; n];
    if n < 3 || p.iter().all(|c| c.fillet <= SAME) {
        return none;
    }
    let s = sides(p);
    let around = |i: usize| (s[(i + n - 1) % n], s[i]);
    let want: Vec<Option<(f64, Cut)>> = (0..n)
        .map(|i| {
            let (a, b) = around(i);
            let r = largest(p[i].fillet, |r| fillet_cut(&a, &b, r).is_some())?;
            Some((r, fillet_cut(&a, &b, r)?))
        })
        .collect();
    // Per side (from corner `i` to the next): the factor its two fillets' shares take.
    let factor: Vec<f64> = (0..n)
        .map(|i| {
            let need = want[i].map_or(0.0, |w| w.1.take_out) + want[(i + 1) % n].map_or(0.0, |w| w.1.take_in);
            if need > 1.0 { 1.0 / need } else { 1.0 }
        })
        .collect();
    (0..n)
        .map(|i| {
            let (r, cut) = want[i]?;
            let (f_in, f_out) = (factor[(i + n - 1) % n], factor[i]);
            if f_in >= 1.0 && f_out >= 1.0 {
                return Some((r, cut));
            }
            let (a, b) = around(i);
            let r = if matches!((a, b), (Side::Line { .. }, Side::Line { .. })) {
                r * f_in.min(f_out)
            } else {
                let (room_in, room_out) = (cut.take_in * f_in + 1e-12, cut.take_out * f_out + 1e-12);
                largest(r, |r| fillet_cut(&a, &b, r).is_some_and(|c| c.take_in <= room_in && c.take_out <= room_out))?
            };
            Some((r, fillet_cut(&a, &b, r)?))
        })
        .collect()
}

/// The radius the fillet of corner `i` is made with: its own, or less where its sides are too
/// short or an arc too small for it ([`fillet_cuts`]); none for a corner left sharp.
pub fn fillet_effective(p: &[Corner], i: usize) -> Option<f64> {
    fillet_cuts(p).get(i).copied().flatten().map(|(r, _)| r)
}

/// The stretches of its sides each fillet of `p` cuts off, from where it touches them to the
/// corner (the sharp corner an editor shows the radius on).
pub fn fillet_stubs(p: &[Corner]) -> Vec<Side> {
    let n = p.len();
    let mut out = Vec::new();
    for (i, cut) in fillet_cuts(p).into_iter().enumerate() {
        let Some((_, c)) = cut else { continue };
        let before = (i + n - 1) % n;
        let part = |bulge: f64, take: f64| if bulge.abs() < FLAT { 0.0 } else { bulge_of(4.0 * bulge.atan() * take) };
        out.push(Side::new(c.from, p[i].p, part(p[before].bulge, c.take_in)));
        out.push(Side::new(p[i].p, c.to, part(p[i].bulge, c.take_out)));
    }
    out
}

/// The outline `p` with its fillets made arcs: each corner that carries a radius is rounded by
/// an arc tangent to both its sides, straight or bent, of that radius or less where there is
/// not the room for it ([`fillet_cuts`]); a bent side keeps its circle, shortened at the ends
/// a fillet takes. The result carries no radius.
pub fn rounded(p: &[Corner]) -> Vec<Corner> {
    let p = cleaned(p);
    let n = p.len();
    let sharp = |c: &Corner| Corner { fillet: 0.0, ..*c };
    let cut = fillet_cuts(&p);
    if cut.iter().all(Option::is_none) {
        return p.iter().map(sharp).collect();
    }
    let mut out = Vec::with_capacity(2 * n);
    for i in 0..n {
        let (here, next) = (cut[i].map(|c| c.1), cut[(i + 1) % n].map(|c| c.1));
        let start = match here {
            Some(c) => {
                out.push(Corner { id: FILLET | p[i].id, ..Corner::arc(c.from, bulge_of(c.sweep)) });
                c.to
            }
            None => p[i].p,
        };
        let bulge = if p[i].straight() || (here.is_none() && next.is_none()) {
            p[i].bulge
        } else {
            let left = 1.0 - here.map_or(0.0, |c| c.take_out) - next.map_or(0.0, |c| c.take_in);
            bulge_of(4.0 * p[i].bulge.atan() * left.max(0.0))
        };
        out.push(Corner { p: start, bulge, fillet: 0.0, id: p[i].id });
    }
    cleaned(&out)
}

/// `p` with each arc tangent at both ends — a fillet, however it was drawn — made the radius
/// of the sharp corner where its end tangents meet (docs/tools/prism.md: a fillet is a radius;
/// docs/decisions/0076-profiles-as-corners-with-radii.md). Its neighbours may be straight
/// sides or other such arcs: a chain of tangent arcs (an S, an ogee) becomes a zigzag of
/// corners with radii, the control side between two of them their common tangent. Left as
/// they are: an arc tangent to nothing or to a free arc (a fillet's sides are straight), a half
/// circle or more (a slot's end, a disc). [`rounded`] gives the same outline back.
pub fn recognized(p: &[Corner]) -> Vec<Corner> {
    let p = cleaned(p);
    let n = p.len();
    if n < 3 {
        return p;
    }
    let s = sides(&p);
    // Tangent where side `k` runs into the next one.
    let smooth = |k: usize| s[k].tangents().1.dot(s[(k + 1) % n].tangents().0) > 1.0 - 1e-9;
    // Found all at once, before any is rebuilt: an arc's neighbours change as the others
    // become corners.
    let mut fillet: Vec<Option<(DVec2, f64)>> = (0..n)
        .map(|j| {
            let Side::Arc { a, r, sweep, .. } = s[j] else { return None };
            if sweep.abs() >= PI - 1e-9 || !smooth((j + n - 1) % n) || !smooth(j) {
                return None;
            }
            Some((a + s[j].tangents().0 * r * (sweep.abs() / 2.0).tan(), r))
        })
        .collect();
    // Next to an arc left as it is, an arc is no fillet either.
    while let Some(j) =
        (0..n).find(|&j| fillet[j].is_some() && [(j + n - 1) % n, (j + 1) % n].iter().any(|&k| !p[k].straight() && fillet[k].is_none()))
    {
        fillet[j] = None;
    }
    if fillet.iter().all(Option::is_none) {
        return p;
    }
    let mut out = Vec::with_capacity(n);
    for j in 0..n {
        match fillet[j] {
            // The corner's side: the straight one after the arc, or the common tangent to the
            // next fillet, named by the arc.
            Some((q, r)) => {
                let next = (j + 1) % n;
                let id = if p[next].straight() { p[next].id } else { p[j].id };
                out.push(Corner { id: id & !FILLET, ..Corner::filleted(q, r) });
            }
            // A straight side after a fillet starts at its corner, pushed already.
            None if fillet[(j + n - 1) % n].is_some() => {}
            None => out.push(p[j]),
        }
    }
    out
}

/// The simple polygon `points` (either way round, closing back to the first implicitly) cut
/// into triangles, each counter-clockwise: the face of an outline [`sample`]d, for a preview
/// (docs/model/bodies.md#the-interface-of-bodies). None for a polygon that crosses itself or
/// has no area.
pub fn triangulate(points: &[DVec2]) -> Vec<[DVec2; 3]> {
    triangle_indices(points).into_iter().map(|t| t.map(|i| points[i])).collect()
}

/// [`triangulate`]'s triangles as indices into `points`, each counter-clockwise: a constrained
/// Delaunay triangulation (`spade`, SolidCore's mesher's own), its triangles inside the outline
/// kept. None for fewer than three points, a point not finite, two equal points (the outline
/// touching itself) or sides that cross.
pub fn triangle_indices(points: &[DVec2]) -> Vec<[usize; 3]> {
    ring_triangles(points, &[points.len()])
}

/// [`triangle_indices`] of a face with holes: `points`, its rings end to end, each as long as
/// `rings` says; what an odd number of them go round is inside.
pub fn ring_triangles(points: &[DVec2], rings: &[usize]) -> Vec<[usize; 3]> {
    use spade::{ConstrainedDelaunayTriangulation, Point2, Triangulation};
    let n = points.len();
    if rings.iter().sum::<usize>() != n || rings.iter().any(|r| *r < 3) || points.iter().any(|p| !p.is_finite()) {
        return Vec::new();
    }
    // A coordinate as tiny as 1e-47 (a point on an axis, computed) is refused by `spade`: rounded
    // to 0, as SolidCore's mesher does.
    let vertices: Vec<Point2<f64>> = points.iter().map(|p| spade::mitigate_underflow(Point2::new(p.x, p.y))).collect();
    let mut sides: Vec<[usize; 2]> = Vec::with_capacity(n);
    for &len in rings {
        let from = sides.len();
        sides.extend((0..len).map(|i| [from + i, from + (i + 1) % len]));
    }
    let mut crossed = false;
    let Ok(cdt) = ConstrainedDelaunayTriangulation::<Point2<f64>>::try_bulk_load_cdt(vertices, sides, |_| crossed = true) else {
        return Vec::new();
    };
    // A point dropped as another's double shifts the indices: the outline touches itself.
    if crossed || cdt.num_vertices() != n || cdt.num_constraints() != n {
        return Vec::new();
    }
    // Inside or out, by the sides crossed from the hull: a flood over the faces, each step
    // across a side switching it.
    let mut inside: Vec<Option<bool>> = vec![None; cdt.num_all_faces()];
    let mut stack = Vec::new();
    for edge in cdt.convex_hull() {
        let face = edge.rev().face();
        if let Some(face) = face.as_inner() {
            let state = edge.is_constraint_edge();
            if inside[face.fix().index()].is_none() {
                inside[face.fix().index()] = Some(state);
                stack.push(face.fix());
            }
        }
    }
    while let Some(fixed) = stack.pop() {
        let face = cdt.face(fixed);
        let state = inside[fixed.index()].unwrap_or(false);
        for edge in face.adjacent_edges() {
            if let Some(next) = edge.rev().face().as_inner()
                && inside[next.fix().index()].is_none()
            {
                inside[next.fix().index()] = Some(state != edge.is_constraint_edge());
                stack.push(next.fix());
            }
        }
    }
    cdt.inner_faces().filter(|f| inside[f.fix().index()] == Some(true)).map(|f| f.vertices().map(|v| v.fix().index())).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(x: f64, y: f64) -> DVec2 {
        DVec2::new(x, y)
    }

    #[test]
    fn triangulate_covers_the_outline() {
        let area = |ts: &[[DVec2; 3]]| ts.iter().map(|[a, b, c]| (*b - *a).perp_dot(*c - *a) / 2.0).sum::<f64>();
        let l = [v(0.0, 0.0), v(20.0, 0.0), v(20.0, 5.0), v(5.0, 5.0), v(5.0, 20.0), v(0.0, 20.0)];
        let ts = triangulate(&l);
        assert!((area(&ts) - 175.0).abs() < 1e-6, "an L, counter-clockwise: {}", area(&ts));
        let back: Vec<DVec2> = l.iter().rev().copied().collect();
        assert!((area(&triangulate(&back)) - 175.0).abs() < 1e-6, "clockwise, its triangles turned");
        assert!(triangulate(&[v(0.0, 0.0), v(10.0, 0.0)]).is_empty());
    }

    /// A comb (many notches), points along a side (kept, as a facet split's), a sliver: filled
    /// exactly; an outline that crosses or touches itself, or has no area: nothing.
    #[test]
    fn ring_triangles_leave_the_holes() {
        let square = |a: f64, b: f64| [v(a, a), v(b, a), v(b, b), v(a, b)];
        // A plate, its hole, a stud standing in the hole.
        let points = [square(0.0, 10.0), square(2.0, 8.0), square(4.0, 6.0)].concat();
        let covered: f64 = ring_triangles(&points, &[4, 4, 4])
            .iter()
            .map(|t| {
                let [a, b, c] = t.map(|i| points[i]);
                (b - a).perp_dot(c - a) / 2.0
            })
            .sum();
        assert!((covered - (100.0 - 36.0 + 4.0)).abs() < 1e-9, "{covered}");
        assert!(ring_triangles(&points, &[4, 4]).is_empty(), "points of no ring");
        let crossing = [square(0.0, 10.0), square(5.0, 15.0)].concat();
        assert!(ring_triangles(&crossing, &[4, 4]).is_empty(), "rings that cross");
    }

    #[test]
    fn triangulate_fills_only_simple_outlines() {
        let area = |ts: &[[DVec2; 3]]| ts.iter().map(|[a, b, c]| (*b - *a).perp_dot(*c - *a) / 2.0).sum::<f64>();
        let mut comb = vec![v(0.0, 0.0), v(100.0, 0.0)];
        for k in (0..10).rev() {
            let x = 10.0 * k as f64;
            comb.extend([v(x + 10.0, 50.0), v(x + 5.0, 50.0), v(x + 5.0, 10.0), v(x, 10.0)]);
        }
        let ts = triangulate(&comb);
        assert!((area(&ts) - (100.0 * 10.0 + 10.0 * 5.0 * 40.0)).abs() < 1e-6, "{}", area(&ts));
        assert!(ts.iter().all(|[a, b, c]| (*b - *a).perp_dot(*c - *a) > 0.0), "counter-clockwise");
        let split = [v(0.0, 0.0), v(5.0, 0.0), v(10.0, 0.0), v(10.0, 10.0), v(10.0, 20.0), v(0.0, 20.0)];
        assert!((area(&triangulate(&split)) - 200.0).abs() < 1e-9);
        let sliver = [v(0.0, 0.0), v(1000.0, 0.0), v(1000.0, 1e-3)];
        assert!((area(&triangulate(&sliver)) - 0.5).abs() < 1e-9);
        let bow = [v(0.0, 0.0), v(10.0, 10.0), v(10.0, 0.0), v(0.0, 10.0)];
        assert!(triangulate(&bow).is_empty(), "crossing");
        let touching = [v(0.0, 0.0), v(10.0, 0.0), v(5.0, 5.0), v(10.0, 10.0), v(0.0, 10.0), v(5.0, 5.0)];
        assert!(triangulate(&touching).is_empty(), "touching at a point");
        assert!(triangulate(&[v(0.0, 0.0), v(5.0, 0.0), v(10.0, 0.0)]).is_empty(), "no area");
        assert!(triangulate(&[v(0.0, 0.0), v(f64::NAN, 0.0), v(0.0, 1.0)]).is_empty());
        let tiny = [v(0.0, 0.0), v(10.0, -8.758115402030107e-47), v(10.0, 10.0), v(0.0, 10.0)];
        assert!((area(&triangulate(&tiny)) - 100.0).abs() < 1e-9, "a coordinate next to 0 (a panel's, met)");
    }

    fn poly(ps: &[(f64, f64)]) -> Vec<Corner> {
        polygon(&ps.iter().map(|&(x, y)| v(x, y)).collect::<Vec<_>>())
    }

    fn fillet(p: &[Corner], r: f64) -> Vec<Corner> {
        rounded(&with_fillets(p, r))
    }

    fn same(a: &[Corner], b: &[Corner]) -> bool {
        let n = a.len();
        n == b.len()
            && (0..n).any(|k| (0..n).all(|i| a[(i + k) % n].p.distance(b[i].p) < 1e-9 && (a[(i + k) % n].bulge - b[i].bulge).abs() < 1e-9))
    }

    #[test]
    fn simple_or_not() {
        let square = poly(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]);
        assert!(is_simple(&square));
        assert!(is_simple(&reversed(&square)));
        assert!(signed_area2(&square) > 0.0 && signed_area2(&reversed(&square)) < 0.0);
        assert!(!is_simple(&poly(&[(0.0, 0.0), (10.0, 10.0), (10.0, 0.0), (0.0, 10.0)])), "a bow tie");
        assert!(is_simple(&poly(&[(0.0, 0.0), (20.0, 0.0), (20.0, 5.0), (5.0, 5.0), (5.0, 20.0), (0.0, 20.0)])), "an L");
        assert!(!is_simple(&poly(&[(0.0, 0.0), (20.0, 0.0), (20.0, 10.0), (10.0, 0.0), (0.0, 10.0)])), "a corner on a side");
        assert!(!is_simple(&poly(&[(0.0, 0.0), (10.0, 0.0), (20.0, 0.0)])), "flat");
    }

    #[test]
    fn folded_corners() {
        // A 500 square, its bottom side hollowed to a half circle (sagitta 250): tangent to its
        // neighbours at both ends, the outline turns back there.
        let half = |h: f64| {
            let mut p = poly(&[(0.0, 0.0), (500.0, 0.0), (500.0, 500.0), (0.0, 500.0)]);
            p[0].bulge = bulge_through(v(0.0, 0.0), v(250.0, h), v(500.0, 0.0));
            p
        };
        assert!(is_folded(&half(250.0)) && !is_simple(&half(250.0)), "a half circle");
        assert!(!is_folded(&half(249.0)) && is_simple(&half(249.0)), "just short of it");
        assert!(!is_folded(&half(260.0)) && !is_simple(&half(260.0)), "past it: crossing");
        assert!(!is_folded(&poly(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)])));
    }

    #[test]
    fn arcs_area_box_and_crossings() {
        // A disc of radius 5 as two half circles.
        let disc = [Corner::arc(v(-5.0, 0.0), -1.0), Corner::arc(v(5.0, 0.0), -1.0)];
        // Clockwise as given (each half turning right).
        assert!((signed_area2(&disc) + 2.0 * PI * 25.0).abs() < 1e-9, "{}", signed_area2(&disc));
        assert!(is_simple(&disc));
        let (lo, hi) = bounds(&disc).unwrap();
        assert!(lo.distance(v(-5.0, -5.0)) < 1e-9 && hi.distance(v(5.0, 5.0)) < 1e-9, "{lo} {hi}");
        // A square with its top bulging out (a half circle): area 100 + π·25/2.
        let tomb = [Corner::new(v(0.0, 0.0)), Corner::new(v(10.0, 0.0)), Corner::arc(v(10.0, 10.0), 1.0), Corner::new(v(0.0, 10.0))];
        assert!((signed_area2(&tomb) / 2.0 - (100.0 + PI * 12.5)).abs() < 1e-9);
        assert!(is_simple(&tomb));
        assert!((bounds(&tomb).unwrap().1.y - 15.0).abs() < 1e-9);
        // The same top bulging in so far that it crosses the bottom.
        let crossed = [Corner::new(v(0.0, 0.0)), Corner::new(v(10.0, 0.0)), Corner::arc(v(10.0, 2.0), -1.0), Corner::new(v(0.0, 2.0))];
        assert!(!is_simple(&crossed));
        // Reversed, the same outline.
        let back = reversed(&tomb);
        assert!((signed_area2(&back) + signed_area2(&tomb)).abs() < 1e-9);
        assert!(same(&reversed(&back), &tomb));
    }

    #[test]
    fn bulge_through_its_middle() {
        // A half circle from (0,0) to (10,0) through (5,-5): turning left (its middle on the right).
        assert!((bulge_through(v(0.0, 0.0), v(5.0, -5.0), v(10.0, 0.0)) - 1.0).abs() < 1e-12);
        assert!((bulge_through(v(0.0, 0.0), v(5.0, 5.0), v(10.0, 0.0)) + 1.0).abs() < 1e-12);
        let s = Side::new(v(0.0, 0.0), v(10.0, 0.0), 0.3);
        assert!((bulge_through(v(0.0, 0.0), s.at(0.5), v(10.0, 0.0)) - 0.3).abs() < 1e-12);
        assert_eq!(bulge_through(v(0.0, 0.0), v(5.0, 0.0), v(10.0, 0.0)), 0.0);
        let pts = s.points(0.1);
        assert!(pts.len() > 3 && pts[0] == v(0.0, 0.0) && pts[pts.len() - 1] == v(10.0, 0.0));
    }

    #[test]
    fn cleaned_drops_repeats_and_straight_corners() {
        let p = poly(&[(0.0, 0.0), (0.0, 0.0), (5.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0), (0.0, 0.0)]);
        assert!(same(&cleaned(&p), &poly(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)])));
        let spike = poly(&[(0.0, 0.0), (10.0, 0.0), (5.0, 0.0), (5.0, 5.0)]);
        assert_eq!(cleaned(&spike).len(), 4);
        assert!(!is_simple(&cleaned(&spike)));
        // A corner between an arc and a line stays.
        let tomb = [Corner::new(v(0.0, 0.0)), Corner::new(v(10.0, 0.0)), Corner::arc(v(10.0, 10.0), 1.0), Corner::new(v(0.0, 10.0))];
        assert_eq!(cleaned(&tomb).len(), 4);
    }

    #[test]
    fn offset_keeps_each_corner_s_radius_and_id() {
        let mut p = poly(&[(0.0, 0.0), (20.0, 0.0), (20.0, 10.0), (0.0, 10.0)]);
        settle_ids(&mut p);
        p[2].fillet = 3.0;
        for d in [2.0, -2.0] {
            let o = offset(&p, d).unwrap();
            assert_eq!(o.len(), 4);
            let far = o.iter().max_by(|a, b| (a.p.x + a.p.y).total_cmp(&(b.p.x + b.p.y))).unwrap();
            assert_eq!((far.fillet, far.id), (3.0, p[2].id), "{o:?}");
            assert_eq!(o.iter().filter(|c| c.fillet > 0.0).count(), 1);
        }
    }

    #[test]
    fn offset_moves_the_sides_with_sharp_corners() {
        let square = poly(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]);
        assert!(same(&offset(&square, 2.0).unwrap(), &poly(&[(-2.0, -2.0), (12.0, -2.0), (12.0, 12.0), (-2.0, 12.0)])));
        assert!(same(&offset(&reversed(&square), -2.0).unwrap(), &poly(&[(2.0, 2.0), (8.0, 2.0), (8.0, 8.0), (2.0, 8.0)])));
        let l = poly(&[(0.0, 0.0), (20.0, 0.0), (20.0, 5.0), (5.0, 5.0), (5.0, 20.0), (0.0, 20.0)]);
        assert!(offset(&l, 1.0).unwrap().iter().any(|c| c.p.distance(v(6.0, 6.0)) < 1e-9));
        assert_eq!(offset(&square, -5.0), Err(OffsetError::Empty));
        assert_eq!(offset(&square, -6.0), Err(OffsetError::Empty));
    }

    #[test]
    fn offset_takes_out_the_sides_it_turns_over() {
        // A tall trapezoid whose short top side vanishes inward (at 1.62): a triangle.
        let t = poly(&[(0.0, 0.0), (20.0, 0.0), (11.0, 18.0), (9.0, 18.0)]);
        assert_eq!(offset(&t, -1.0).unwrap().len(), 4);
        let o = offset(&t, -3.0).unwrap();
        assert_eq!(o.len(), 3, "{o:?}");
        assert!(signed_area2(&o) > 0.0);
        let u = poly(&[(0.0, 0.0), (30.0, 0.0), (30.0, 20.0), (20.0, 20.0), (20.0, 10.0), (10.0, 10.0), (10.0, 20.0), (0.0, 20.0)]);
        assert!(offset(&u, 2.0).is_ok());
        assert_eq!(offset(&u, 6.0), Err(OffsetError::Crossed));
        let h = poly(&[
            (0.0, 0.0),
            (10.0, 0.0),
            (10.0, 4.0),
            (20.0, 4.0),
            (20.0, 0.0),
            (30.0, 0.0),
            (30.0, 10.0),
            (20.0, 10.0),
            (20.0, 6.0),
            (10.0, 6.0),
            (10.0, 10.0),
            (0.0, 10.0),
        ]);
        assert!(offset(&h, -0.5).is_ok());
        assert!(offset(&h, -1.5).is_err());
    }

    #[test]
    fn offset_makes_arcs_concentric() {
        // A square with its top a half circle out (radius 5 about (5, 10)): outward by 1, the
        // arc's radius is 6, its ends where the moved sides meet it.
        let tomb = [Corner::new(v(0.0, 0.0)), Corner::new(v(10.0, 0.0)), Corner::arc(v(10.0, 10.0), 1.0), Corner::new(v(0.0, 10.0))];
        let o = offset(&tomb, 1.0).unwrap();
        assert!(
            same(
                &o,
                &[Corner::new(v(-1.0, -1.0)), Corner::new(v(11.0, -1.0)), Corner::arc(v(11.0, 10.0), 1.0), Corner::new(v(-1.0, 10.0))]
            ),
            "{o:?}"
        );
        // Inward by 1: radius 4.
        let i = offset(&tomb, -1.0).unwrap();
        assert!(
            same(&i, &[Corner::new(v(1.0, 1.0)), Corner::new(v(9.0, 1.0)), Corner::arc(v(9.0, 10.0), 1.0), Corner::new(v(1.0, 10.0))]),
            "{i:?}"
        );
        // A disc: its radius moves.
        let disc = [Corner::arc(v(-5.0, 0.0), 1.0), Corner::arc(v(5.0, 0.0), 1.0)];
        let o = offset(&disc, 2.0).unwrap();
        assert!((bounds(&o).unwrap().1 - v(7.0, 7.0)).length() < 1e-9, "{o:?}");
        assert_eq!(offset(&disc, -5.0), Err(OffsetError::Empty));
        // A notch rounded inward (an arc turning right): outward it shrinks.
        let notch = [
            Corner::new(v(0.0, 0.0)),
            Corner::new(v(20.0, 0.0)),
            Corner::new(v(20.0, 10.0)),
            Corner::arc(v(15.0, 10.0), -1.0),
            Corner::new(v(5.0, 10.0)),
            Corner::new(v(0.0, 10.0)),
        ];
        assert!(is_simple(&notch));
        let o = offset(&notch, 1.0).unwrap();
        // The arc now of radius 4 about (10, 10), meeting the top moved to y = 11 at 10 ± √15.
        assert!(o.iter().any(|c| c.p.distance(v(10.0 + 15f64.sqrt(), 11.0)) < 1e-9 && c.bulge < -1.0), "{o:?}");
        assert!(is_simple(&o));
    }

    /// `o` made is at `d` from `p` made: each of its points as far as that from `p`'s outline,
    /// but past the sharp corners (mitred), where it is farther, nearest the corner.
    fn made_at(p: &[Corner], o: &[Corner], d: f64) {
        let (from, to) = (sides(&rounded(p)), sides(&rounded(o)));
        let m = from.len();
        let sharp: Vec<DVec2> =
            (0..m).filter(|&k| from[k].tangents().1.dot(from[(k + 1) % m].tangents().0) < 1.0 - 1e-9).map(|k| from[k].b()).collect();
        for q in to.iter().flat_map(|s| s.points(0.02)) {
            let near = from.iter().map(|s| s.distance(q)).fold(f64::INFINITY, f64::min);
            let corner = sharp.iter().map(|c| c.distance(q)).fold(f64::INFINITY, f64::min);
            assert!((near - d.abs()).abs() < 1e-6 || (near > d.abs() && corner - near < 1e-6), "{q} at {near}, not {d}: {o:?}");
        }
    }

    /// A doucine (ogee): two fillets of 20 using up the side between them, on a convex and a
    /// concave corner.
    fn doucine() -> Vec<Corner> {
        let mut p = poly(&[(0.0, -40.0), (100.0, -40.0), (100.0, 40.0), (60.0, 40.0), (60.0, 80.0), (0.0, 80.0)]);
        settle_ids(&mut p);
        p[2].fillet = 20.0;
        p[3].fillet = 20.0;
        p
    }

    #[test]
    fn offset_made_moves_the_fillets_by_the_offset() {
        let p = doucine();
        for d in [10.0, -10.0, 15.0] {
            let o = offset_made(&p, d).unwrap();
            made_at(&p, &o, d);
            // Same corners and ids: the convex fillet grows by d, the concave one shrinks.
            assert_eq!(o.iter().map(|c| c.id).collect::<Vec<_>>(), p.iter().map(|c| c.id).collect::<Vec<_>>());
            assert!((o[2].fillet - (20.0 + d)).abs() < 1e-9 && (o[3].fillet - (20.0 - d)).abs() < 1e-9, "{o:?}");
        }
        // A rectangle's fillet: past its radius inward, the corner is sharp.
        let mut r = poly(&[(0.0, 0.0), (20.0, 0.0), (20.0, 10.0), (0.0, 10.0)]);
        r[2].fillet = 3.0;
        let o = offset_made(&r, -4.0).unwrap();
        assert!(same(&o, &poly(&[(4.0, 4.0), (16.0, 4.0), (16.0, 6.0), (4.0, 6.0)])) && o.iter().all(|c| c.fillet == 0.0), "{o:?}");
    }

    #[test]
    fn offset_made_puts_a_vanished_fillet_s_corner_on_its_neighbour() {
        // Outward by 25, the concave fillet vanishes: its corner lies on the convex one's arc
        // (radius 45 about (80, 20)), where the upper side moved meets it.
        let p = doucine();
        let o = offset_made(&p, 25.0).unwrap();
        made_at(&p, &o, 25.0);
        let q = v(85.0, 20.0 + 2000f64.sqrt());
        let sharp = o.iter().find(|c| c.id == p[3].id).unwrap();
        assert!(sharp.p.distance(q) < 1e-9 && sharp.fillet == 0.0, "{o:?}");
        assert!((o.iter().find(|c| c.id == p[2].id).unwrap().fillet - 45.0).abs() < 1e-9);
        // Inward by 25, the convex one does.
        made_at(&p, &offset_made(&p, -25.0).unwrap(), -25.0);
        // Fillets reduced for room (40 and 10 asked on a side of 40: 32 and 8) are offset as
        // made; inward by 10 the small one vanishes next to the big one.
        let mut r = poly(&[(0.0, 0.0), (200.0, 0.0), (200.0, 40.0), (0.0, 40.0)]);
        r[1].fillet = 10.0;
        r[2].fillet = 40.0;
        for d in [10.0, -10.0, 20.0] {
            made_at(&r, &offset_made(&r, d).unwrap(), d);
        }
        // Three fillets in a row, the two sides between them used up: outward by 25, the middle
        // (concave) one vanishes, its corner where its two neighbours' arcs meet.
        let mut z = poly(&[(0.0, 100.0), (0.0, 0.0), (80.0, 0.0), (80.0, 40.0), (120.0, 40.0), (120.0, 100.0)]);
        settle_ids(&mut z);
        let z = with_fillets(&z, 20.0);
        for d in [25.0, 10.0, -10.0] {
            let o = offset_made(&z, d).unwrap();
            made_at(&z, &o, d);
            assert_eq!(o.len(), 6, "{o:?}");
        }
        assert!((offset_made(&r, 10.0).unwrap()[2].fillet - 42.0).abs() < 1e-9);
    }

    #[test]
    fn offset_made_keeps_a_fillet_next_to_a_bent_side() {
        // A shelf: a free arc on top, fillets on both its ends, a rebate with a concave fillet.
        let mut p = vec![
            Corner::new(v(40.0, 0.0)),
            Corner::filleted(v(300.0, 0.0), 15.0),
            Corner { fillet: 25.0, ..Corner::arc(v(300.0, 100.0), 0.12) },
            Corner::filleted(v(0.0, 100.0), 12.0),
            Corner::new(v(0.0, 40.0)),
            Corner::filleted(v(40.0, 40.0), 10.0),
        ];
        settle_ids(&mut p);
        for d in [10.0, -10.0, 30.0, -20.0] {
            let o = offset_made(&p, d).unwrap();
            made_at(&p, &o, d);
            assert!(o.iter().filter(|c| c.bulge != 0.0).count() == 1, "{o:?}");
        }
        // Clockwise, the same.
        made_at(&p, &offset_made(&reversed(&p), 10.0).unwrap(), 10.0);
        // No fillet: the outline's offset.
        let square = poly(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]);
        assert_eq!(offset_made(&square, 2.0), offset(&square, 2.0));
    }

    #[test]
    fn fillet_rounds_the_straight_corners() {
        let square = poly(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]);
        let f = fillet(&square, 2.0);
        assert_eq!(f.len(), 8);
        assert!(is_simple(&f));
        // Area: the square less four corners of (4 − π)·r².
        assert!((signed_area2(&f) / 2.0 - (100.0 - 4.0 * (4.0 - PI))).abs() < 1e-9, "{}", signed_area2(&f) / 2.0);
        assert!(f.iter().any(|c| c.p.distance(v(2.0, 0.0)) < 1e-9 && c.straight()));
        assert!(f.iter().any(|c| c.p.distance(v(8.0, 0.0)) < 1e-9 && (c.bulge - bulge_of(FRAC_PI_2)).abs() < 1e-12));
        // Radius 5: the sides used up, four quarter circles — a disc.
        let d = fillet(&square, 5.0);
        assert_eq!(d.len(), 4, "{d:?}");
        assert!((signed_area2(&d) / 2.0 - PI * 25.0).abs() < 1e-9);
        // Too big: every corner reduced to what its sides hold, the disc again.
        let f = fillet(&square, 6.0);
        assert_eq!(f.len(), 4, "{f:?}");
        assert!((signed_area2(&f) / 2.0 - PI * 25.0).abs() < 1e-9);
        // Clockwise: the fillets turn right.
        let f = fillet(&reversed(&square), 2.0);
        assert!(f.iter().all(|c| c.bulge <= 0.0) && is_simple(&f));
        // A concave corner is rounded too.
        let l = poly(&[(0.0, 0.0), (20.0, 0.0), (20.0, 5.0), (5.0, 5.0), (5.0, 20.0), (0.0, 20.0)]);
        let f = fillet(&l, 1.0);
        assert_eq!(f.len(), 12);
        assert!(f.iter().any(|c| c.bulge < 0.0), "the inner corner turns right");
    }

    /// A moulding with an ogee on top: two fillets of opposite turns on a zigzag, a little too
    /// big for the side between them, every other side long enough.
    fn ogee() -> Vec<Corner> {
        let mut p = poly(&[(0.0, 0.0), (96.0, 0.0), (96.0, 14.0), (64.0, 14.0), (44.0, 38.0), (0.0, 38.0)]);
        for (i, c) in p.iter_mut().enumerate() {
            c.id = i as u32 + 1;
        }
        p[2].fillet = 3.0;
        p[3].fillet = 34.0;
        p[4].fillet = 34.0;
        p
    }

    #[test]
    fn fillets_too_big_are_reduced_and_meet_tangent() {
        let p = ogee();
        let r3 = fillet_effective(&p, 3).unwrap();
        let r4 = fillet_effective(&p, 4).unwrap();
        assert!(r3 < 34.0 && (r3 - r4).abs() < 1e-9, "both reduced alike: {r3} {r4}");
        assert!((fillet_effective(&p, 2).unwrap() - 3.0).abs() < 1e-9, "a fillet with room keeps its radius");
        let r = rounded(&p);
        assert!(is_simple(&r));
        // The side between them used up: the two arcs follow each other, tangent.
        let names: Vec<SideName> = r.iter().map(SideName::of).collect();
        assert!(!names.contains(&SideName::Side(4)), "{names:?}");
        let k = names.iter().position(|n| *n == SideName::Fillet(4)).unwrap();
        assert_eq!(names[(k + 1) % r.len()], SideName::Fillet(5));
        let s = sides(&r);
        let (t_end, t_start) = (s[k].tangents().1, s[(k + 1) % r.len()].tangents().0);
        assert!(t_end.dot(t_start) > 1.0 - 1e-12, "{t_end} {t_start}");
        // Turning opposite ways: an S.
        assert!(r[k].bulge * r[(k + 1) % r.len()].bulge < 0.0);
        // The radius asked comes back when the side grows.
        let mut long = p.clone();
        long[4].p = v(24.0, 62.0);
        long[5].p = v(0.0, 62.0);
        assert!((fillet_effective(&long, 3).unwrap() - 34.0).abs() < 1e-9);
    }

    /// `p` rounded, recognised and rounded again: the same outline, its arcs all fillets.
    fn round_trip(p: &[Corner]) -> Vec<Corner> {
        let r = rounded(p);
        let back = recognized(&r);
        assert!(same(&rounded(&back), &r), "{back:?}");
        back
    }

    #[test]
    fn chains_of_tangent_arcs_are_recognized_as_corners() {
        // The ogee: two arcs meeting tangent, turning opposite ways, back to the zigzag.
        let p = ogee();
        let back = round_trip(&p);
        assert_eq!(back.len(), 6, "{back:?}");
        assert!(back.iter().all(|c| c.straight()));
        for i in [2, 3, 4] {
            let k = back.iter().position(|c| c.p.distance(p[i].p) < 1e-9).unwrap_or_else(|| panic!("corner {i}: {back:?}"));
            assert!((back[k].fillet - fillet_effective(&p, i).unwrap()).abs() < 1e-9);
        }
        // Three fillets meeting in a row.
        let mut zig = poly(&[(0.0, 0.0), (60.0, 0.0), (60.0, 10.0), (40.0, 10.0), (30.0, 25.0), (15.0, 18.0), (0.0, 30.0)]);
        for i in [3, 4, 5] {
            zig[i].fillet = 40.0;
        }
        let r = rounded(&zig);
        let back = round_trip(&zig);
        assert_eq!(back.iter().filter(|c| c.fillet > 0.0).count(), r.iter().filter(|c| !c.straight()).count());
        assert!(back.iter().all(|c| c.straight()));
        // An arc tangent to a free arc stays an arc, the free one too.
        let r = rounded(&ogee());
        let k = r.iter().position(|c| SideName::of(c) == SideName::Fillet(5)).unwrap();
        let Side::Arc { c, sweep, .. } = sides(&r)[k] else { panic!() };
        let mut freed = r.clone();
        let next = (k + 1) % r.len();
        freed[next].p = c + DVec2::from_angle(sweep * 0.5).rotate(r[k].p - c);
        freed[k].bulge = bulge_of(sweep * 0.5);
        let back = recognized(&freed);
        assert_eq!(back.iter().filter(|c| !c.straight()).count(), 2, "{back:?}");
        assert!(back.iter().any(|c| c.fillet > 0.0), "the fillet between two lines still is one");
        // A whole round-cornered square: a square with four radii.
        let disc = rounded(&with_fillets(&poly(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]), 5.0));
        assert_eq!(disc.len(), 4);
        let back = recognized(&disc);
        assert_eq!(back.len(), 4);
        assert!(back.iter().all(|c| (c.fillet - 5.0).abs() < 1e-9), "{back:?}");
    }

    #[test]
    fn a_fillet_meets_its_neighbours() {
        let square = poly(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]);
        // No fillet around: the sharp corners, 10 along both sides.
        let (r, at, stop) = fillet_meet(&square, 2).unwrap();
        assert!((r - 10.0).abs() < 1e-9 && stop == Stop::Corner, "{r} {stop:?}");
        assert!(at.distance(v(10.0, 0.0)) < 1e-9 || at.distance(v(0.0, 10.0)) < 1e-9, "{at}");
        // R3 on the corner before: met at 7, the other side ending at a sharp corner further.
        let mut p = square.clone();
        p[1].fillet = 3.0;
        assert!((fillet_meet(&p, 2).unwrap().0 - 7.0).abs() < 1e-9);
        // Where they touch: the end of the R3 fillet, 3 up the side from (10, 0).
        assert!(fillet_meet(&p, 2).unwrap().1.distance(v(10.0, 3.0)) < 1e-9);
        assert_eq!(fillet_meet(&p, 2).unwrap().2, Stop::Fillet);
        // Its own radius does not count, nor whether it already pushes the neighbour.
        p[2].fillet = 9.0;
        assert!((fillet_meet(&p, 2).unwrap().0 - 7.0).abs() < 1e-9);
        // Set there, neither is made smaller: the side used up, the two tangent.
        p[2].fillet = 7.0;
        assert!((fillet_effective(&p, 1).unwrap() - 3.0).abs() < 1e-9 && (fillet_effective(&p, 2).unwrap() - 7.0).abs() < 1e-9);
        assert_eq!(rounded(&p).len(), 5);
        // A side to a sharp corner runs out first: stopped there, on that corner.
        let mut thin = poly(&[(0.0, 0.0), (30.0, 0.0), (30.0, 4.0), (0.0, 4.0)]);
        thin[0].fillet = 2.0;
        let (r, at, stop) = fillet_meet(&thin, 1).unwrap();
        assert!((r - 4.0).abs() < 1e-9 && stop == Stop::Corner && at.distance(v(30.0, 4.0)) < 1e-9, "{r} {at} {stop:?}");
        thin[1].fillet = r;
        assert!((fillet_effective(&thin, 1).unwrap() - 4.0).abs() < 1e-9, "made as asked");
        // The neighbour as it is made (25 asked, 20 made on its short side), not as asked.
        let mut wide = poly(&[(0.0, 0.0), (30.0, 0.0), (30.0, 20.0), (0.0, 20.0)]);
        wide[3].fillet = 25.0;
        assert!((fillet_meet(&wide, 2).unwrap().0 - 10.0).abs() < 1e-9);
        // Next to a bent side: met where the arc is used up, both made as asked.
        let mut bent = square.clone();
        bent[1].bulge = 0.2;
        bent[1].fillet = 2.0;
        let (m, touch, _) = fillet_meet(&bent, 2).unwrap();
        bent[2].fillet = m;
        assert!((fillet_effective(&bent, 1).unwrap() - 2.0).abs() < 1e-9);
        let arcs: Vec<Side> = sides(&rounded(&bent)).into_iter().filter(|s| matches!(s, Side::Arc { .. })).collect();
        assert!(arcs.iter().any(|s| s.a().distance(touch) < 1e-6 || s.b().distance(touch) < 1e-6), "{touch}");
        assert!((fillet_effective(&bent, 2).unwrap() - m).abs() < 1e-6 * m, "{m}");
        bent[2].fillet = m * 1.01;
        assert!(fillet_effective(&bent, 1).unwrap() < 2.0 - 1e-6, "past it, the neighbour is pushed");
    }

    #[test]
    fn a_fillet_touches_the_guides_crossing_its_sides() {
        let square = poly(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]);
        let radii = |p: &[Corner], marks: &[Mark]| -> Vec<f64> {
            let mut r: Vec<f64> = fillet_marks(p, 2, marks).into_iter().map(|(r, _)| r).collect();
            r.sort_by(f64::total_cmp);
            r
        };
        let near = |a: &[f64], b: &[f64]| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-9);
        // A line across each side, a circle about the corner crossing both, a point on a side:
        // at right angles the radius is how far along the side it lies.
        let marks = [
            Mark::Line { a: v(6.0, -5.0), u: v(0.0, 1.0) },
            Mark::Line { a: v(0.0, 7.0), u: v(1.0, 0.0) },
            Mark::Circle { c: v(10.0, 10.0), r: 5.0 },
            Mark::Point(v(10.0, 2.0)),
            Mark::Point(v(5.0, 5.0)),
        ];
        let got = radii(&square, &marks);
        assert!(near(&got, &[3.0, 4.0, 5.0, 8.0]), "{got:?}");
        let (r, at) = fillet_marks(&square, 2, &marks[..1])[0];
        assert!((r - 4.0).abs() < 1e-9 && at.distance(v(6.0, 10.0)) < 1e-9, "{r} {at}");
        // Past what a neighbour's R3 leaves of the side (7), it would be made smaller: not offered.
        let mut p = square.clone();
        p[1].fillet = 3.0;
        let got = radii(&p, &marks);
        assert!(near(&got, &[3.0, 4.0, 5.0]), "{got:?}");
        // All the stops together: the neighbour met at 7, the marks.
        let stops = fillet_stops(&p, 2, &marks);
        assert!(stops.iter().any(|s| (s.0 - 7.0).abs() < 1e-9 && s.2 == Stop::Fillet), "{stops:?}");
        assert_eq!(stops.iter().filter(|s| s.2 == Stop::Mark).count(), 3);
        // Next to an arc: the fillet's end on the bent side where the guide crosses it.
        let mut bent = square.clone();
        bent[1].bulge = 0.2;
        let cross = Mark::Line { a: v(0.0, 6.0), u: v(1.0, 0.0) };
        let (r, at) = fillet_marks(&bent, 2, &[cross])[0];
        assert!((at.y - 6.0).abs() < 1e-6, "{at}");
        bent[2].fillet = r;
        let arcs = sides(&rounded(&bent));
        assert!(arcs.iter().any(|s| s.a().distance(at) < 1e-6 || s.b().distance(at) < 1e-6), "{at}");
    }

    #[test]
    fn a_reduction_does_not_depend_on_where_the_outline_starts() {
        let mut p = poly(&[(0.0, 0.0), (30.0, 0.0), (30.0, 4.0), (0.0, 4.0)]);
        p[1].fillet = 5.0;
        p[2].fillet = 1.0;
        let area = signed_area2(&rounded(&p));
        for k in 1..p.len() {
            let mut q = p.clone();
            q.rotate_left(k);
            assert!((signed_area2(&rounded(&q)) - area).abs() < 1e-9, "start {k}");
            assert!((fillet_effective(&q, (1 + p.len() - k) % p.len()).unwrap() - fillet_effective(&p, 1).unwrap()).abs() < 1e-9);
        }
        // The short side (4) shared: 5 and 1 asked, both scaled by 4/6.
        assert!((fillet_effective(&p, 1).unwrap() - 5.0 * 4.0 / 6.0).abs() < 1e-9);
        assert!((fillet_effective(&p, 2).unwrap() - 4.0 / 6.0).abs() < 1e-9);
    }

    #[test]
    fn fillets_are_radii_on_the_corners() {
        let square = poly(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]);
        // One corner rounded, the others sharp.
        let mut one = square.clone();
        one[2].fillet = 3.0;
        let r = rounded(&one);
        assert_eq!(r.len(), 5);
        assert!(r.iter().all(|c| c.fillet == 0.0));
        assert!(r.iter().any(|c| c.p.distance(v(10.0, 7.0)) < 1e-9 && (c.bulge - bulge_of(FRAC_PI_2)).abs() < 1e-12));
        // Moving the sharp corner moves the fillet with it, still tangent, still radius 3.
        let mut wider = one.clone();
        wider[1].p.x = 20.0;
        wider[2].p.x = 20.0;
        let r = rounded(&wider);
        assert!(r.iter().any(|c| c.p.distance(v(20.0, 7.0)) < 1e-9 && !c.straight()));
        // Too short a side: the radius reduced to what it holds (2), the one asked kept for
        // when there is room again.
        let mut narrow = one.clone();
        narrow[2].p.y = 2.0;
        narrow[3].p.y = 2.0;
        assert_eq!(rounded(&narrow).len(), 4, "the short side used up");
        assert!((fillet_effective(&narrow, 2).unwrap() - 2.0).abs() < 1e-9);
        assert_eq!(narrow[2].fillet, 3.0);
        assert!((fillet_effective(&one, 2).unwrap() - 3.0).abs() < 1e-9);
        assert_eq!(fillet_effective(&one, 0), None);
        // A radius next to an arc is not applied.
        let tomb = [
            Corner::new(v(0.0, 0.0)),
            Corner::filleted(v(10.0, 0.0), 2.0),
            Corner::arc(v(10.0, 10.0), 1.0),
            Corner::filleted(v(0.0, 10.0), 2.0),
        ];
        let r = rounded(&tomb);
        assert_eq!(r.iter().filter(|c| !c.straight()).count(), 2, "{r:?}");
        // Reversed, each corner keeps its radius.
        let back = reversed(&one);
        assert_eq!(back.iter().find(|c| c.p == v(10.0, 10.0)).unwrap().fillet, 3.0);
        assert!((signed_area2(&rounded(&back)) + signed_area2(&rounded(&one))).abs() < 1e-9);
        // with_fillets skips the corners where the sides are tangent (the half circle's).
        let w = with_fillets(
            &[Corner::new(v(0.0, 0.0)), Corner::new(v(10.0, 0.0)), Corner::arc(v(10.0, 10.0), 1.0), Corner::new(v(0.0, 10.0))],
            2.0,
        );
        assert_eq!(w.iter().map(|c| c.fillet).collect::<Vec<_>>(), vec![2.0, 2.0, 0.0, 0.0]);
    }

    /// The sides of `rounded(p)`, checked: simple, each fillet tangent to its neighbours.
    fn fillets_tangent(p: &[Corner]) -> Vec<Side> {
        let r = rounded(p);
        let s = sides(&r);
        let n = s.len();
        for k in 0..n {
            if r[k].id & FILLET == 0 {
                continue;
            }
            // A fillet that uses its side up ends on the next corner, sharp.
            let sharp = |q: DVec2| p.iter().any(|c| c.p.distance(q) < 1e-6);
            let (before, after) = (s[(k + n - 1) % n], s[(k + 1) % n]);
            assert!(sharp(s[k].a()) || before.tangents().1.dot(s[k].tangents().0) > 1.0 - 1e-9, "{k} in {r:?}");
            assert!(sharp(s[k].b()) || s[k].tangents().1.dot(after.tangents().0) > 1.0 - 1e-9, "{k} in {r:?}");
        }
        assert!(is_simple(&r), "{r:?}");
        s
    }

    fn arc_of(s: &[Side], k: usize) -> (DVec2, f64) {
        match s[k] {
            Side::Arc { c, r, .. } => (c, r),
            Side::Line { .. } => panic!("side {k} straight"),
        }
    }

    #[test]
    fn a_fillet_rounds_a_corner_next_to_a_bent_side() {
        // A square whose top bulges out, then in: the corner between the right side and the
        // top rounded R2, tangent to both, the top keeping its circle.
        for bulge in [0.2, -0.2] {
            let mut p = poly(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]);
            settle_ids(&mut p);
            p[2].bulge = bulge;
            p[2].fillet = 2.0;
            let top = arc_of(&sides(&p), 2);
            let s = fillets_tangent(&p);
            assert_eq!(s.len(), 5);
            let k = rounded(&p).iter().position(|c| c.id & FILLET != 0).unwrap();
            assert!((arc_of(&s, k).1 - 2.0).abs() < 1e-9);
            let (c, r) = arc_of(&s, k + 1);
            assert!(c.distance(top.0) < 1e-9 && (r - top.1).abs() < 1e-9);
            assert!((fillet_effective(&p, 2).unwrap() - 2.0).abs() < 1e-9);
            // Its grip: the middle lies on the arc made, and gives the radius back.
            let m = fillet_middle(&p, 2, 2.0).unwrap();
            assert!(s[k].at(0.5).distance(m) < 1e-9);
            let d = (m - p[2].p).dot(fillet_bisector(&p, 2).unwrap());
            assert!((fillet_through(&p, 2, d).unwrap() - 2.0).abs() < 1e-6);
        }
    }

    #[test]
    fn a_fillet_between_two_bent_sides_is_tangent_to_both() {
        let mut p = poly(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]);
        p[1].bulge = 0.15;
        p[2].bulge = -0.1;
        p[2].fillet = 1.5;
        let s = fillets_tangent(&p);
        assert_eq!(s.iter().filter(|x| matches!(x, Side::Arc { .. })).count(), 3);
        assert!((fillet_effective(&p, 2).unwrap() - 1.5).abs() < 1e-9);
    }

    #[test]
    fn a_fillet_too_big_for_a_bent_side_is_reduced() {
        // Inside an arc bulging out (R 6.25), no fillet of R 20: the largest the room leaves.
        let mut p = poly(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]);
        p[2].bulge = 0.5;
        p[2].fillet = 20.0;
        let r = fillet_effective(&p, 2).unwrap();
        assert!(r < 6.25 && r > 1.0, "{r}");
        fillets_tangent(&p);
        // Two fillets sharing a short bent side: both reduced, the side used up, whatever the
        // outline's start.
        let mut q = poly(&[(0.0, 0.0), (30.0, 0.0), (30.0, 4.0), (0.0, 4.0)]);
        q[1].bulge = 0.1;
        q[1].fillet = 10.0;
        q[2].fillet = 10.0;
        let s = fillets_tangent(&q);
        assert_eq!(s.len(), 5, "{s:?}");
        let (r1, r2) = (fillet_effective(&q, 1).unwrap(), fillet_effective(&q, 2).unwrap());
        assert!(r1 < 10.0 && r2 < 10.0);
        for k in 1..4 {
            let mut turned = q.clone();
            turned.rotate_left(k);
            assert!((fillet_effective(&turned, (1 + 4 - k) % 4).unwrap() - r1).abs() < 1e-9);
            fillets_tangent(&turned);
        }
    }

    #[test]
    fn tangent_arcs_are_recognized_as_fillets() {
        let square = poly(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]);
        let f = fillet(&square, 2.0);
        let back = recognized(&f);
        assert!(same(&back.iter().map(|c| Corner { fillet: 0.0, ..*c }).collect::<Vec<_>>(), &square), "{back:?}");
        assert!(back.iter().all(|c| (c.fillet - 2.0).abs() < 1e-9));
        assert!(same(&rounded(&back), &f));
        // Clockwise and concave, the same.
        let l = poly(&[(0.0, 0.0), (20.0, 0.0), (20.0, 5.0), (5.0, 5.0), (5.0, 20.0), (0.0, 20.0)]);
        let f = fillet(&reversed(&l), 1.0);
        let back = recognized(&f);
        assert_eq!(back.len(), 6);
        assert!(same(&rounded(&back), &f));
        // A half circle between parallel sides, an arc not tangent, a disc: left as they are.
        let tomb = [Corner::new(v(0.0, 0.0)), Corner::new(v(10.0, 0.0)), Corner::arc(v(10.0, 10.0), 1.0), Corner::new(v(0.0, 10.0))];
        assert!(same(&recognized(&tomb), &tomb));
        let bent = [Corner::new(v(0.0, 0.0)), Corner::new(v(10.0, 0.0)), Corner::arc(v(10.0, 10.0), 0.2), Corner::new(v(0.0, 10.0))];
        assert!(same(&recognized(&bent), &bent));
        let disc = [Corner::arc(v(-5.0, 0.0), 1.0), Corner::arc(v(5.0, 0.0), 1.0)];
        assert!(same(&recognized(&disc), &disc));
    }

    #[test]
    fn a_fillet_is_saved_only_when_there_is_one() {
        let c = serde_json::to_string(&Corner::new(v(1.0, 2.0))).unwrap();
        assert!(!c.contains("fillet"), "{c}");
        let f: Corner = serde_json::from_str(&serde_json::to_string(&Corner::filleted(v(1.0, 2.0), 3.0)).unwrap()).unwrap();
        assert_eq!(f, Corner::filleted(v(1.0, 2.0), 3.0));
    }

    #[test]
    fn sides_keep_their_direction() {
        let rect = poly(&[(0.0, 0.0), (600.0, 0.0), (600.0, 300.0), (0.0, 300.0)]);
        // The far corner moved: a rectangle still, 700 × 350.
        let r = corner_moved(&rect, 2, v(700.0, 350.0)).unwrap();
        assert!(same(&r, &poly(&[(0.0, 0.0), (700.0, 0.0), (700.0, 350.0), (0.0, 350.0)])), "{r:?}");
        // The top side moved up 50 (its along part ignored): 600 × 350.
        let r = side_moved(&rect, 2, v(80.0, 50.0)).unwrap();
        assert!(same(&r, &poly(&[(0.0, 0.0), (600.0, 0.0), (600.0, 350.0), (0.0, 350.0)])), "{r:?}");
        // A trapezoid keeps its angles: its top right corner moved right, the slanted side
        // translated, the top extended, the bottom right corner sliding along the bottom.
        let trap = poly(&[(0.0, 0.0), (100.0, 0.0), (80.0, 50.0), (20.0, 50.0)]);
        let t = corner_moved(&trap, 2, v(90.0, 50.0)).unwrap();
        assert!(same(&t, &poly(&[(0.0, 0.0), (110.0, 0.0), (90.0, 50.0), (20.0, 50.0)])), "{t:?}");
        // A triangle: keeping its sides' directions would scale it, every corner moving; the
        // corner moves alone instead.
        let tri = poly(&[(0.0, 0.0), (100.0, 0.0), (0.0, 100.0)]);
        let t = corner_moved(&tri, 1, v(110.0, 10.0)).unwrap();
        assert!(same(&t, &poly(&[(0.0, 0.0), (110.0, 10.0), (0.0, 100.0)])), "{t:?}");
        // Along its base, one corner stays: the directions are kept, the hypotenuse translated.
        let t = corner_moved(&tri, 1, v(120.0, 0.0)).unwrap();
        assert!(same(&t, &poly(&[(0.0, 0.0), (120.0, 0.0), (0.0, 120.0)])), "{t:?}");
        // Fillets are carried along.
        let mut round = rect.clone();
        round[2].fillet = 20.0;
        assert_eq!(corner_moved(&round, 2, v(700.0, 350.0)).unwrap()[2].fillet, 20.0);
        // Next to an arc: the arc's end follows the straight side.
        let tomb = [Corner::new(v(0.0, 0.0)), Corner::new(v(10.0, 0.0)), Corner::arc(v(10.0, 10.0), 1.0), Corner::new(v(0.0, 10.0))];
        let t = side_moved(&tomb, 1, v(5.0, 0.0)).unwrap();
        assert!(t[1].p.distance(v(15.0, 0.0)) < 1e-9 && t[2].p.distance(v(15.0, 10.0)) < 1e-9, "{t:?}");
        assert_eq!(t[2].bulge, 1.0);
    }

    #[test]
    fn arcs_fitted_again_as_they_lay() {
        // A tomb: a half circle on top, tangent to both upright sides.
        let tomb = [Corner::new(v(0.0, 0.0)), Corner::new(v(10.0, 0.0)), Corner::arc(v(10.0, 10.0), 1.0), Corner::new(v(0.0, 10.0))];
        // The right side moved out by 4: the half circle grows to radius 7, still tangent.
        let t = rearced(&tomb, &side_moved(&tomb, 1, v(4.0, 0.0)).unwrap());
        assert!(t[2].p.distance(v(14.0, 10.0)) < 1e-9 && t[3].p.distance(v(0.0, 10.0)) < 1e-9, "{t:?}");
        assert!((t[2].bulge - 1.0).abs() < 1e-12);
        // Its top right corner moved up alone (free): the other end follows up its side.
        let mut m = tomb.to_vec();
        m[2].p = v(10.0, 15.0);
        let t = rearced(&tomb, &m);
        assert!(t[3].p.distance(v(0.0, 15.0)) < 1e-9 && (t[2].bulge - 1.0).abs() < 1e-12, "{t:?}");
        assert!(is_simple(&t));

        // An arc tangent to the side before it only (an arc tangent, drawn): that side moved
        // across, the arc still leaves it tangent.
        let hook = [Corner::new(v(0.0, 0.0)), Corner::new(v(10.0, 0.0)), Corner::arc(v(10.0, 10.0), 0.3), Corner::new(v(0.0, 20.0))];
        let base_t = sides(&hook)[2].tangents().0;
        assert!(base_t.dot(v(0.0, 1.0)) < 1.0 - 1e-6, "not tangent to the right side");
        let hook = {
            // Make it tangent to the right side (going up) at (10, 10), ending at (0, 20).
            let mut h = hook.to_vec();
            h[2].bulge = bulge_of(2.0 * angle_to(v(0.0, 1.0), v(-10.0, 10.0)));
            h
        };
        assert!((sides(&hook)[2].tangents().0.dot(v(0.0, 1.0)) - 1.0).abs() < 1e-12);
        let t = rearced(&hook, &side_moved(&hook, 1, v(5.0, 0.0)).unwrap());
        assert!(t[2].p.distance(v(15.0, 10.0)) < 1e-9);
        assert!((sides(&t)[2].tangents().0.dot(v(0.0, 1.0)) - 1.0).abs() < 1e-9, "still tangent: {t:?}");
        assert!(sides(&t)[2].b().distance(v(0.0, 20.0)) < 1e-9);

        // A bent rail (tangent to nothing): its sagitta kept when the chord grows.
        let rail = [Corner::new(v(0.0, 0.0)), Corner::new(v(100.0, 0.0)), Corner::arc(v(100.0, 50.0), 0.2), Corner::new(v(0.0, 50.0))];
        let sag = |p: &[Corner]| sides(p)[2].at(0.5).distance((p[2].p + p[3].p) / 2.0);
        let t = rearced(&rail, &side_moved(&rail, 1, v(50.0, 0.0)).unwrap());
        assert!((sag(&t) - sag(&rail)).abs() < 1e-9, "{} {}", sag(&t), sag(&rail));

        // Nothing moved: nothing changes.
        assert!(same(&rearced(&rail, &rail), &rail));
    }

    #[test]
    fn a_whole_circle_has_a_radius() {
        let disc = [Corner::arc(v(5.0, 0.0), 1.0), Corner::arc(v(-5.0, 0.0), 1.0)];
        let (c, r) = circle(&disc).unwrap();
        assert!(c.length() < 1e-9 && (r - 5.0).abs() < 1e-9);
        let big = with_radius(&disc, 8.0).unwrap();
        assert!((circle(&big).unwrap().1 - 8.0).abs() < 1e-9);
        let tomb = [Corner::new(v(0.0, 0.0)), Corner::new(v(10.0, 0.0)), Corner::arc(v(10.0, 10.0), 1.0), Corner::new(v(0.0, 10.0))];
        assert!(circle(&tomb).is_none());
        // Half circles of two circles: not one.
        assert!(circle(&[Corner::arc(v(5.0, 0.0), 1.0), Corner::arc(v(-5.0, 0.0), 0.5)]).is_none());
    }

    #[test]
    fn a_fillet_by_its_middle() {
        let square = poly(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]);
        // A right angle: the middle of an R2 fillet is 2(√2 − 1) in along the bisector.
        let m = fillet_middle(&square, 2, 2.0).unwrap();
        let d = 2.0 * (2f64.sqrt() - 1.0);
        assert!(m.distance(v(10.0, 10.0) - v(1.0, 1.0).normalize() * d) < 1e-12, "{m}");
        assert!((fillet_through(&square, 2, d).unwrap() - 2.0).abs() < 1e-12);
        // It lies on the arc rounded() makes.
        let mut one = square.clone();
        one[2].fillet = 2.0;
        let arc = sides(&rounded(&one)).into_iter().find(|s| matches!(s, Side::Arc { .. })).unwrap();
        assert!(arc.at(0.5).distance(m) < 1e-9);
        // Not a corner a fillet rounds: where an arc runs on tangent.
        let tomb = [Corner::new(v(0.0, 0.0)), Corner::new(v(10.0, 0.0)), Corner::arc(v(10.0, 10.0), 1.0), Corner::new(v(0.0, 10.0))];
        assert!(fillet_middle(&tomb, 2, 1.0).is_none() && fillet_middle(&tomb, 1, 1.0).is_some());
    }

    #[test]
    fn side_ids_are_settled_and_follow_their_sides() {
        let mut p = polygon(&[v(0.0, 0.0), v(10.0, 0.0), v(10.0, 10.0), v(0.0, 10.0)]);
        settle_ids(&mut p);
        assert_eq!(p.iter().map(|c| c.id).collect::<Vec<_>>(), vec![1, 2, 3, 4]);
        // A corner inserted (id 0) and one split from another (its id twice): the next free ids.
        p.insert(1, Corner::new(v(5.0, 0.0)));
        p.insert(3, p[2]);
        settle_ids(&mut p);
        assert_eq!(p.iter().map(|c| c.id).collect::<Vec<_>>(), vec![1, 5, 2, 6, 3, 4]);
        // Reversed, each side keeps its id: the side 1 → 5 is now 5 → 1, leaving the corner at (5, 0).
        let p = polygon(&[v(0.0, 0.0), v(10.0, 0.0), v(10.0, 10.0)])
            .into_iter()
            .zip([7, 8, 9])
            .map(|(c, id)| Corner { id, ..c })
            .collect::<Vec<_>>();
        let r = reversed(&p);
        let side = |q: &[Corner], a: DVec2| q.iter().find(|c| c.p == a).unwrap().id;
        assert_eq!(side(&r, v(10.0, 0.0)), 7, "the side (0, 0) → (10, 0), run backwards");
        assert_eq!(side(&r, v(0.0, 0.0)), 9);
    }

    #[test]
    fn a_fillet_arc_is_named_by_the_corner_it_rounds() {
        let mut p = polygon(&[v(0.0, 0.0), v(10.0, 0.0), v(10.0, 10.0), v(0.0, 10.0)]);
        p[1].fillet = 2.0;
        settle_ids(&mut p);
        let names: Vec<SideName> = rounded(&p).iter().map(SideName::of).collect();
        assert_eq!(names, vec![SideName::Side(1), SideName::Fillet(2), SideName::Side(2), SideName::Side(3), SideName::Side(4)]);
        // Recognised back, the filleted corner takes the id of its side after the arc.
        let back = recognized(&rounded(&p));
        assert_eq!(
            back.iter().map(|c| (c.id, (c.fillet * 1e6).round() / 1e6)).collect::<Vec<_>>(),
            vec![(1, 0.0), (2, 2.0), (3, 0.0), (4, 0.0)]
        );
    }
}
