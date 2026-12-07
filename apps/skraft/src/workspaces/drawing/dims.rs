//! A drawing's dimensions as drawn (docs/ui/drawing.md#dimensions): from what the model is
//! now, the segments, arrows and text a dimension shows on its sheet — the same for the
//! sheet on screen and for the PDF.

use glam::{DVec2, DVec3};
use skraft_model::kernel::topo::EdgeShape;
use skraft_model::{Anchor, DimKind, Dimension, Document, Found, Frame, Orient, Resolved};

/// Sizes on paper (millimetres): an arrow's length and half width for a text of the default
/// height (they follow the text's), the gap between a point and its extension line, how far an
/// extension line passes the dimension line.
const ARROW_MM: f64 = 2.5;
const ARROW_HALF_MM: f64 = 0.6;
const GAP_MM: f64 = 1.0;
const PAST_MM: f64 = 1.5;

/// A dimension as drawn, in sheet millimetres.
#[derive(Clone, Debug, Default)]
pub struct DimShape {
    pub lines: Vec<[DVec2; 2]>,
    /// Filled triangles, the tip first.
    pub arrows: Vec<[DVec2; 3]>,
    pub text: String,
    /// The text's middle, its baseline's direction (radians, counterclockwise).
    pub text_at: DVec2,
    pub text_angle: f64,
    /// The text's height (paper millimetres).
    pub text_mm: f64,
    /// An anchor not found: drawn where it was, in the orphans' colour.
    pub orphan: bool,
    /// The value measured (model millimetres, or degrees), none for an orphan.
    pub value: Option<f64>,
    /// Where its handle is (docs/ui/drawing.md#handles): a linear one's line middle, a
    /// radius's or a chamfer's text point, an angle's arc middle.
    pub grip: DVec2,
}

impl DimShape {
    /// Its extent on the sheet.
    pub fn bounds(&self) -> (DVec2, DVec2) {
        let pts = self.lines.iter().flatten().chain(self.arrows.iter().flatten()).chain(std::iter::once(&self.text_at));
        pts.fold((DVec2::MAX, DVec2::MIN), |(l, h), p| (l.min(*p), h.max(*p)))
    }
}

/// An arrow with its tip at `tip`, pointing along `dir`, `k` times the default's size.
fn arrow(tip: DVec2, dir: DVec2, k: f64) -> [DVec2; 3] {
    let d = dir.normalize_or_zero();
    let n = d.perp();
    let base = tip - d * ARROW_MM * k;
    [tip, base + n * ARROW_HALF_MM * k, base - n * ARROW_HALF_MM * k]
}

/// An arrow at angle `a` on the arc about `o` of radius `radius`, coming along it from the side
/// of `from` (1: larger angles, -1: smaller), `k` times the default's size: along the chord from
/// its tip back one arrow's length, so that its base sits on the arc — along the tip's tangent, a
/// large arrow on a tight arc would stand off it.
fn arc_arrow(o: DVec2, radius: f64, a: f64, from: f64, k: f64) -> [DVec2; 3] {
    let chord = ARROW_MM * k;
    let delta = 2.0 * (chord / (2.0 * radius)).clamp(0.0, 1.0).asin();
    let tip = o + DVec2::from_angle(a) * radius;
    let back = o + DVec2::from_angle(a + from * delta) * radius;
    arrow(tip, tip - back, k)
}

/// An angle made readable: its text never upside down.
fn readable(a: f64) -> f64 {
    let mut a = a;
    while a > std::f64::consts::FRAC_PI_2 + 1e-9 {
        a -= std::f64::consts::PI;
    }
    while a < -std::f64::consts::FRAC_PI_2 + 1e-9 {
        a += std::f64::consts::PI;
    }
    a
}

/// What a linear dimension measures between, in its view's subject's axes: its two points —
/// a vertex, or the foot of the other point on a straight edge's line (two parallel edges:
/// from the middle of where the first runs beside the second) —, and the edges extended past
/// their ends to a foot (the end, the foot).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LinearEnds {
    pub a: DVec3,
    pub b: DVec3,
    pub extended: Vec<(DVec3, DVec3)>,
}

/// The points linear dimension's anchors found as `a` and `b` (none: an orphan, at `a_at`,
/// `b_at`) give, seen in `f`: perpendicular to an edge as the view shows it — as the model has
/// it in an oblique view (docs/ui/drawing.md#dimensions).
pub fn linear_ends(f: &Frame, a: Option<Found>, b: Option<Found>, a_at: DVec3, b_at: DVec3) -> LinearEnds {
    // Where lengths are measured: the sheet's plane, the model's in an oblique view.
    let flat = |v: DVec3| if f.oblique() { v } else { v - f.forward * v.dot(f.forward) };
    let line = |x: Option<Found>| match x {
        Some(Found::Edge(EdgeShape::Line { a, b })) => Some((a, b)),
        _ => None,
    };
    // A point's place along an edge (0 at its start, 1 at its end), the edge's point there.
    let param = |p: DVec3, (e0, e1): (DVec3, DVec3)| {
        let d = flat(e1 - e0);
        let l = d.length_squared();
        if l < 1e-18 { 0.0 } else { flat(p - e0).dot(d) / l }
    };
    let along = |(e0, e1): (DVec3, DVec3), t: f64| e0 + (e1 - e0) * t;
    let mut extended = Vec::new();
    let mut foot = |p: DVec3, l: (DVec3, DVec3)| {
        let t = param(p, l);
        let q = along(l, t);
        if t < -1e-9 {
            extended.push((l.0, q));
        } else if t > 1.0 + 1e-9 {
            extended.push((l.1, q));
        }
        q
    };
    let (pa, pb) = (a.map_or(a_at, |x| x.point()), b.map_or(b_at, |x| x.point()));
    let (a, b) = match (line(a), line(b)) {
        (None, None) => (pa, pb),
        (None, Some(lb)) => (pa, foot(pa, lb)),
        (Some(la), None) => (foot(pb, la), pb),
        (Some(la), Some(lb)) => {
            let (t0, t1) = (param(lb.0, la), param(lb.1, la));
            let (lo, hi) = (t0.min(t1).max(0.0), t0.max(t1).min(1.0));
            let from = along(la, if lo <= hi { (lo + hi) / 2.0 } else { 0.5 });
            (from, foot(from, lb))
        }
    };
    LinearEnds { a, b, extended }
}

/// A direction of the subject's axes as the sheet shows it.
fn on_paper(f: &Frame, v: DVec3) -> DVec2 {
    DVec2::new(v.dot(f.right), v.dot(f.up))
}

/// A linear dimension's line on the sheet between the points `sa` and `sb` (seen in `f`): its
/// direction, and the one its offset and extension lines go along — square to it, or in an
/// oblique view its `across` direction as the sheet shows it (not too slanted on the line).
pub fn linear_axes(f: &Frame, orient: Orient, sa: DVec2, sb: DVec2, across: Option<DVec3>) -> (DVec2, DVec2) {
    let (t, n) = linear_line(f, orient, sa, sb);
    let slanted = across.filter(|_| f.oblique()).map(|v| on_paper(f, v).normalize_or_zero()).filter(|m| m.perp_dot(t).abs() > SLANT);
    (t, slanted.unwrap_or(n))
}

/// How far from the dimension's line an extension line may slant (the sine between them).
const SLANT: f64 = 0.3;

/// A linear dimension's line's direction and the normal to it.
fn linear_line(f: &Frame, orient: Orient, sa: DVec2, sb: DVec2) -> (DVec2, DVec2) {
    match orient {
        Orient::Horizontal => (DVec2::X, DVec2::Y),
        Orient::Vertical => (DVec2::Y, DVec2::X),
        Orient::Aligned => {
            let t = (sb - sa).normalize_or(DVec2::X);
            (t, t.perp())
        }
        Orient::X | Orient::Y | Orient::Z => {
            let t = on_paper(f, orient.axis().unwrap_or(DVec3::X)).normalize_or(DVec2::X);
            (t, t.perp())
        }
    }
}

/// How much a linear dimension's offset changes as its line goes by a vector of the sheet: its
/// part across the line, along its extension lines `n` (`t` its direction).
pub fn offset_per(t: DVec2, n: DVec2) -> DVec2 {
    let k = n.dot(t.perp());
    if k.abs() < 1e-9 { t.perp() } else { t.perp() / k }
}

/// The direction an oblique view's linear dimension measuring along `u` (subject's axes) takes
/// its extension lines, for the pointer `w` away from its points (on the sheet; its line along
/// `t`): of the subject's axes made square to `u`, the one the sheet shows the nearest the
/// pointer's way, neither end on nor too slanted on the line.
pub fn linear_across(f: &Frame, u: DVec3, t: DVec2, w: DVec2) -> Option<DVec3> {
    let u = u.normalize_or_zero();
    let w = w.normalize_or_zero();
    [DVec3::X, DVec3::Y, DVec3::Z]
        .into_iter()
        .filter_map(|axis| {
            let c = (axis - u * axis.dot(u)).try_normalize()?;
            let m = on_paper(f, c);
            let m = (m.length() > 0.1).then(|| m.normalize())?;
            (m.perp_dot(t).abs() > SLANT).then_some((w.dot(m).abs(), c))
        })
        .max_by(|x, y| x.0.total_cmp(&y.0))
        .map(|(_, c)| c)
}

/// What a linear dimension between points `d3` apart (in the subject's axes) measures, seen in
/// `f`: along the sheet's axes, the subject's, or between them — as the view shows them, their
/// true distance in an oblique view.
pub fn linear_value(f: &Frame, orient: Orient, d3: DVec3) -> f64 {
    match orient {
        Orient::Horizontal => d3.dot(f.right).abs(),
        Orient::Vertical => d3.dot(f.up).abs(),
        Orient::Aligned if f.oblique() => d3.length(),
        Orient::Aligned => DVec2::new(d3.dot(f.right), d3.dot(f.up)).length(),
        Orient::X | Orient::Y | Orient::Z => d3.dot(orient.axis().unwrap_or(DVec3::X)).abs(),
    }
}

/// Along what and how far off a linear dimension between the points `sa` and `sb` (on the
/// sheet; `d3` apart in the subject's axes, seen in `f`) goes for the pointer at `p`. Looking
/// along an axis: past the points' span across → horizontal (or vertical), within it →
/// aligned. Oblique: the subject's axis (or the line through them) the most across the way
/// the pointer is from them — an axis rather than the line when both run alike, none the
/// points do not move along, nor one seen end on.
pub fn linear_place(f: &Frame, sa: DVec2, sb: DVec2, d3: DVec3, p: DVec2) -> (Orient, f64, Option<DVec3>) {
    let mid = (sa + sb) / 2.0;
    let orient = if f.oblique() {
        let w = (p - mid).normalize_or(DVec2::Y);
        let across = |o: Orient| {
            let (t, _) = linear_line(f, o, sa, sb);
            w.perp_dot(t).abs()
        };
        let size = d3.length().max(1e-9);
        let axes = [Orient::X, Orient::Y, Orient::Z].into_iter().filter(|o| {
            let axis = o.axis().unwrap_or(DVec3::X);
            d3.dot(axis).abs() > size * 1e-6 && DVec2::new(axis.dot(f.right), axis.dot(f.up)).length() > 0.1
        });
        let best = axes.map(|o| (across(o), o)).max_by(|a, b| a.0.total_cmp(&b.0));
        match best {
            Some((a, o)) if (sb - sa).length() < 1e-9 || a >= across(Orient::Aligned) - 1e-3 => o,
            _ => Orient::Aligned,
        }
    } else {
        let (lo, hi) = (sa.min(sb), sa.max(sb));
        let out_y = (p.y - hi.y).max(lo.y - p.y);
        let out_x = (p.x - hi.x).max(lo.x - p.x);
        if out_y > 0.0 && out_y >= out_x {
            Orient::Horizontal
        } else if out_x > 0.0 {
            Orient::Vertical
        } else {
            Orient::Aligned
        }
    };
    linear_offset(f, orient, sa, sb, d3, p)
}

/// Where linear dimension `orient` between the points `sa` and `sb` (on the sheet; `d3` apart
/// in the subject's axes, seen in `f`) goes for the pointer at `p`: its line through it, its
/// extension lines along the subject's axes in an oblique view (`linear_across`).
pub fn linear_offset(f: &Frame, orient: Orient, sa: DVec2, sb: DVec2, d3: DVec3, p: DVec2) -> (Orient, f64, Option<DVec3>) {
    let mid = (sa + sb) / 2.0;
    let (t, _) = linear_line(f, orient, sa, sb);
    let across = if f.oblique() { linear_across(f, orient.axis().unwrap_or(d3), t, p - mid) } else { None };
    let (t, n) = linear_axes(f, orient, sa, sb, across);
    (orient, (p - mid).dot(offset_per(t, n)), across)
}

/// An angle dimension's value (degrees): its arc's sweep `sweep` (radians) as the view shows
/// it; in an oblique view, the angle in the model between the edges' directions `e1` and `e2`
/// its rays show.
fn angle_value(f: &Frame, sweep: f64, e1: DVec3, e2: DVec3) -> f64 {
    if f.oblique() { e1.dot(e2).clamp(-1.0, 1.0).acos() } else { sweep.abs() }.to_degrees()
}

/// A leader from text `at` millimetres of paper off point `q` (on the sheet) to it, its arrow on
/// the point, the text along it, above (`s`'s text height); its handle the text's point.
fn leader(s: &mut DimShape, q: DVec2, at: DVec2, k: f64) {
    let dir = at.normalize_or(DVec2::X);
    let text_at = q + at;
    s.lines.push([text_at, q]);
    s.arrows.push(arrow(q, -dir, k));
    s.grip = text_at;
    s.text_at = text_at + dir.perp() * (s.text_mm * 0.8);
    s.text_angle = readable(dir.y.atan2(dir.x));
}

/// A chamfer's size as written (`len` a length's text): « 5 × 45° » — its longer leg and its
/// angle to that face — when that angle is a whole number of degrees (equal legs on a square
/// corner, a chamfer made by a distance and an angle), else its two legs, « 8 × 5 ».
pub fn chamfer_text(c: &skraft_model::ChamferSize, len: impl Fn(f64) -> String) -> String {
    let angle = c.angle().to_degrees();
    if (angle - angle.round()).abs() < 1e-3 {
        format!("{} × {}°", len(c.legs[1]), skraft_i18n::number(&format!("{}", angle.round())))
    } else {
        format!("{} × {}", len(c.legs[1]), len(c.legs[0]))
    }
}

/// Dimension `dim` through view `r` (its subject's box centred at `centre`, in its frame), as
/// the model is now.
pub fn shape(doc: &Document, r: &Resolved<'_>, centre: DVec2, dim: &Dimension) -> DimShape {
    let units = &doc.settings().units;
    let f = &r.frame;
    let on_sheet = |p: DVec3| r.at + (f.project(p).truncate() - centre) * r.scale;
    // An anchor found, or where it was picked (an orphan).
    let mut orphan = false;
    let mut find = |a: &Anchor| match doc.find(r.subject, a) {
        Some(found) => Some(found),
        None => {
            orphan = true;
            None
        }
    };
    // Its text's height, and how much larger than the default's its arrows are.
    let text_mm = doc.drawing().dim_text_of(dim);
    let k = text_mm / skraft_model::DIM_TEXT_MM;
    let mut s = DimShape { text_mm, ..DimShape::default() };
    match &dim.kind {
        DimKind::Linear { a, b, orient, offset, across } => {
            let ends = linear_ends(f, find(a), find(b), a.at, b.at);
            let (pa3, pb3) = (ends.a, ends.b);
            let (sa, sb) = (on_sheet(pa3), on_sheet(pb3));
            // An edge extended to the foot past its end.
            for (end, q) in &ends.extended {
                let (e, q) = (on_sheet(*end), on_sheet(*q));
                let dir = (q - e).normalize_or_zero();
                s.lines.push([e + dir * GAP_MM, q + dir * PAST_MM]);
            }
            let d3 = pb3 - pa3;
            let mid = (sa + sb) / 2.0;
            // The line's direction; each point's foot: along the extension lines onto the line through `mid` moved
            // `offset` along them.
            let (along, n) = linear_axes(f, *orient, sa, sb, *across);
            let per = offset_per(along, n);
            let foot = |q: DVec2| q + n * (*offset - (q - mid).dot(per));
            let (fa, fb) = (foot(sa), foot(sb));
            let value = linear_value(f, *orient, d3);
            // Extension lines from a little off each point to a little past the line.
            for (p, foot) in [(sa, fa), (sb, fb)] {
                let dir = (foot - p).normalize_or_zero();
                if (foot - p).length() > GAP_MM {
                    s.lines.push([p + dir * GAP_MM, foot + dir * PAST_MM]);
                }
            }
            s.lines.push([fa, fb]);
            s.grip = (fa + fb) / 2.0;
            let out = (fb - fa).normalize_or(along);
            s.arrows.push(arrow(fa, -out, k));
            s.arrows.push(arrow(fb, out, k));
            let angle = readable(out.y.atan2(out.x));
            let normal = DVec2::from_angle(angle).perp();
            s.text_at = (fa + fb) / 2.0 + normal * (text_mm * 0.8);
            s.text_angle = angle;
            s.value = Some(value);
            s.text = units.format(value);
        }
        DimKind::Radius { edge, diameter, at } if matches!(doc.find(r.subject, edge), Some(Found::Edge(EdgeShape::Line { .. }))) => {
            // A cylinder's straight edge (a round seen across its axis): a leader to it.
            let found = doc.find_cylinder(r.subject, edge);
            let radius = found.map_or(0.0, |(radius, _)| radius);
            let value = if *diameter { 2.0 * radius } else { radius };
            let mark = if *diameter { "Ø" } else { "R" };
            leader(&mut s, on_sheet(found.map_or(edge.at, |(_, q)| q)), *at, k);
            s.value = found.map(|_| value);
            s.text = format!("{mark} {}", units.format(value));
            orphan |= found.is_none();
        }
        DimKind::Chamfer { edge, at } => {
            let found = doc.find_chamfer(r.subject, edge);
            leader(&mut s, on_sheet(found.map_or(edge.at, |(_, q)| q)), *at, k);
            s.value = found.map(|(c, _)| c.legs[1]);
            s.text = found.map_or_else(|| "?".into(), |(c, _)| chamfer_text(&c, |v| units.format(v)));
            orphan |= found.is_none();
        }
        DimKind::Radius { edge, diameter, at } => {
            let circle = find(edge).and_then(|found| match found {
                Found::Edge(EdgeShape::Circle { centre, radius, a, b, .. }) => Some((centre, radius, a.distance(b) <= radius * 1e-9)),
                _ => None,
            });
            let (c3, radius, whole) = circle.unwrap_or((edge.at, 0.0, true));
            if circle.is_none() {
                orphan = true;
            }
            let c = on_sheet(c3);
            let rs = radius * r.scale;
            let dir = at.normalize_or(DVec2::X);
            let text_at = c + *at;
            s.grip = text_at;
            let rim = c + dir * rs;
            let outside = at.length() > rs;
            if !whole {
                // An arc: a leader from the text, its arrow on the arc along its radius; its
                // centre, far off for a flat arc, left out.
                s.lines.push([text_at, rim]);
                s.arrows.push(arrow(rim, if outside { -dir } else { dir }, k));
            } else if *diameter {
                let back = c - dir * rs;
                let end = if outside { text_at } else { rim };
                s.lines.push([back, end]);
                s.arrows.push(arrow(rim, dir, k));
                s.arrows.push(arrow(back, -dir, k));
            } else {
                let end = if outside { text_at } else { rim };
                s.lines.push([c, end]);
                s.arrows.push(arrow(rim, dir, k));
            }
            let value = if *diameter { 2.0 * radius } else { radius };
            s.value = circle.map(|_| value);
            let mark = if *diameter { "Ø" } else { "R" };
            s.text = format!("{mark} {}", units.format(value));
            s.text_at = text_at + dir.perp() * (text_mm * 0.8);
            s.text_angle = readable(dir.y.atan2(dir.x));
        }
        DimKind::Angle { a, b, at } => {
            let line = |found: Option<Found>| match found {
                Some(Found::Edge(EdgeShape::Line { a: p, b: q })) => Some((on_sheet(p), on_sheet(q), (q - p).normalize_or_zero())),
                _ => None,
            };
            let (fa, fb) = (find(a), find(b));
            let (la, lb) = (line(fa), line(fb));
            let (Some((p1, q1, e1)), Some((p2, q2, e2))) = (la, lb) else {
                s.text = "?".into();
                let p = on_sheet(a.at);
                s.text_at = p + *at;
                s.grip = s.text_at;
                s.orphan = true;
                return s;
            };
            // Where the lines meet (or the first's start when parallel).
            let (d1, d2) = ((q1 - p1).normalize_or(DVec2::X), (q2 - p2).normalize_or(DVec2::Y));
            let den = d1.perp_dot(d2);
            let o = if den.abs() < 1e-9 { p1 } else { p1 + d1 * ((p2 - p1).perp_dot(d2) / den) };
            // Each ray towards the side the arc is on.
            let want = at.normalize_or(DVec2::X);
            let (s1, s2) = (if d1.dot(want) >= 0.0 { 1.0 } else { -1.0 }, if d2.dot(want) >= 0.0 { 1.0 } else { -1.0 });
            let (r1, r2) = (d1 * s1, d2 * s2);
            let (a1, mut a2) = (r1.y.atan2(r1.x), r2.y.atan2(r2.x));
            // The short way from the first to the second.
            while a2 - a1 > std::f64::consts::PI {
                a2 -= std::f64::consts::TAU;
            }
            while a2 - a1 < -std::f64::consts::PI {
                a2 += std::f64::consts::TAU;
            }
            let radius = at.length().max(ARROW_MM * k * 2.0);
            let n = 32;
            let pts: Vec<DVec2> = (0..=n).map(|i| o + DVec2::from_angle(a1 + (a2 - a1) * i as f64 / n as f64) * radius).collect();
            for w in pts.windows(2) {
                s.lines.push([w[0], w[1]]);
            }
            let turn = (a2 - a1).signum();
            s.arrows.push(arc_arrow(o, radius, a1, turn, k));
            s.arrows.push(arc_arrow(o, radius, a2, -turn, k));
            // The extension of each edge out to the arc.
            for (p, q, ray) in [(p1, q1, r1), (p2, q2, r2)] {
                let far = if (p - o).dot(ray) > (q - o).dot(ray) { p } else { q };
                if (far - o).length() < radius {
                    s.lines.push([far + ray * GAP_MM, o + ray * (radius + PAST_MM)]);
                }
            }
            let value = angle_value(f, a2 - a1, e1 * s1, e2 * s2);
            s.value = Some(value);
            s.text = format!("{}°", skraft_i18n::number(&format!("{}", (value * 10.0).round() / 10.0)));
            let mid = (a1 + a2) / 2.0;
            s.grip = o + DVec2::from_angle(mid) * radius;
            s.text_at = o + DVec2::from_angle(mid) * (radius + text_mm);
            s.text_angle = readable(mid + std::f64::consts::FRAC_PI_2);
        }
    }
    s.orphan = orphan;
    if orphan && !s.text.ends_with('?') {
        s.text.push_str(" ?");
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    use skraft_model::Direction;

    /// A 20 mm cube's corners on the sheet of view `f` (model units).
    fn corner(f: &Frame, p: DVec3) -> DVec2 {
        f.project(p).truncate()
    }

    #[test]
    fn an_iso_view_measures_along_the_models_axes() {
        // Issue #30: a 20 mm cube in iso showed ≈ 16.3 on each of its edges.
        let f = Frame::of(Direction::Iso);
        assert!(f.oblique() && !Frame::of(Direction::Front).oblique());
        let o = DVec3::ZERO;
        for (end, want) in [(DVec3::X, Orient::X), (DVec3::Y, Orient::Y), (DVec3::Z, Orient::Z)] {
            let b = end * 20.0;
            let (sa, sb) = (corner(&f, o), corner(&f, b));
            // The pointer pulled away across the edge, on either side.
            let (t, n) = linear_line(&f, want, sa, sb);
            assert!(t.perp_dot((sb - sa).normalize()).abs() < 1e-9, "its line along the edge");
            for side in [1.0, -1.0] {
                let p = (sa + sb) / 2.0 + n * 10.0 * side;
                let (orient, offset, across) = linear_place(&f, sa, sb, b - o, p);
                assert_eq!(orient, want);
                // Its extension lines along another axis, its line through the pointer.
                let v = across.unwrap();
                assert!(v.dot(end).abs() < 1e-9 && v.abs().max_element() > 1.0 - 1e-9, "{v}");
                let (t, n) = linear_axes(&f, orient, sa, sb, across);
                let line = (sa + sb) / 2.0 + n * offset;
                assert!((p - line).perp_dot(t).abs() < 1e-9);
            }
            assert!((linear_value(&f, want, b - o) - 20.0).abs() < 1e-9);
            assert!((linear_value(&f, Orient::Aligned, b - o) - 20.0).abs() < 1e-9, "true length");
        }
        // A face's diagonal: along each of its axes by the pointer, or its true length.
        let (a, b) = (DVec3::ZERO, DVec3::new(20.0, 0.0, 20.0));
        let (sa, sb) = (corner(&f, a), corner(&f, b));
        let mid = (sa + sb) / 2.0;
        let pulled = |o: Orient| mid + linear_line(&f, o, sa, sb).1 * 15.0;
        assert_eq!(linear_place(&f, sa, sb, b - a, pulled(Orient::X)).0, Orient::X);
        assert_eq!(linear_place(&f, sa, sb, b - a, pulled(Orient::Z)).0, Orient::Z);
        assert_eq!(linear_place(&f, sa, sb, b - a, pulled(Orient::Aligned)).0, Orient::Aligned);
        assert!((linear_value(&f, Orient::Aligned, b - a) - 20.0 * 2f64.sqrt()).abs() < 1e-9);
        assert!((linear_value(&f, Orient::Z, b - a) - 20.0).abs() < 1e-9);
        // Never along an axis the points do not move along: pulled across y, aligned.
        assert_ne!(linear_place(&f, sa, sb, b - a, pulled(Orient::Y)).0, Orient::Y);
    }

    #[test]
    fn an_oblique_dimensions_extension_lines_follow_the_axis_the_pointer_goes_along() {
        // The cube's top front edge (along x), pulled up the sheet: along z; down-right: along y.
        let f = Frame::of(Direction::Iso);
        let (a, b) = (DVec3::new(0.0, 0.0, 20.0), DVec3::new(20.0, 0.0, 20.0));
        let (sa, sb) = (corner(&f, a), corner(&f, b));
        let mid = (sa + sb) / 2.0;
        let up = linear_place(&f, sa, sb, b - a, mid + DVec2::new(0.0, 10.0));
        assert_eq!(up.0, Orient::X);
        assert!(up.2.unwrap().cross(DVec3::Z).length() < 1e-9, "{:?}", up.2);
        let y = on_paper(&f, DVec3::Y).normalize();
        let side = linear_place(&f, sa, sb, b - a, mid - y * 10.0);
        assert!(side.2.unwrap().cross(DVec3::Y).length() < 1e-9, "{:?}", side.2);
        // Each point's foot on its line, along z from the point.
        let (t, n) = linear_axes(&f, up.0, sa, sb, up.2);
        let per = offset_per(t, n);
        for q in [sa, sb] {
            let foot = q + n * (up.1 - (q - mid).dot(per));
            assert!((foot - q).perp_dot(on_paper(&f, DVec3::Z)).abs() < 1e-9);
            assert!((foot - (mid + n * up.1)).perp_dot(t).abs() < 1e-9);
        }
    }

    #[test]
    fn a_view_along_an_axis_keeps_the_sheets_directions() {
        let f = Frame::of(Direction::Front);
        let (a, b) = (DVec3::ZERO, DVec3::new(20.0, 5.0, 10.0));
        let (sa, sb) = (corner(&f, a), corner(&f, b));
        let (orient, offset, across) = linear_place(&f, sa, sb, b - a, DVec2::new(10.0, 30.0));
        assert_eq!((orient, across), (Orient::Horizontal, None));
        assert!((offset - 25.0).abs() < 1e-9);
        assert_eq!(linear_place(&f, sa, sb, b - a, DVec2::new(40.0, 5.0)).0, Orient::Vertical);
        assert_eq!(linear_place(&f, sa, sb, b - a, DVec2::new(8.0, 3.0)).0, Orient::Aligned);
        // As the view shows them: the depth left out.
        assert!((linear_value(&f, Orient::Aligned, b - a) - 500f64.sqrt()).abs() < 1e-9);
    }

    #[test]
    fn an_iso_view_measures_angles_in_the_model() {
        // Two edges of a cube's corner: 90° in the model, 120° on the sheet.
        let f = Frame::of(Direction::Iso);
        let sweep = 120f64.to_radians();
        assert!((angle_value(&f, sweep, DVec3::X, DVec3::Y) - 90.0).abs() < 1e-9);
        assert!((angle_value(&Frame::of(Direction::Top), sweep, DVec3::X, DVec3::Y) - 120.0).abs() < 1e-9);
    }

    #[test]
    fn a_point_to_an_edge_measures_to_its_line() {
        let edge = |a: DVec3, b: DVec3| Some(Found::Edge(EdgeShape::Line { a, b }));
        let (iso, front) = (Frame::of(Direction::Iso), Frame::of(Direction::Front));
        // The foot past the edge's start: the edge extended to it.
        let p = Some(Found::Point(DVec3::new(0.0, 0.0, 20.0)));
        let e = edge(DVec3::new(10.0, 0.0, 0.0), DVec3::new(30.0, 0.0, 0.0));
        let ends = linear_ends(&iso, p, e, DVec3::ZERO, DVec3::ZERO);
        assert!(ends.b.distance(DVec3::ZERO) < 1e-9);
        assert_eq!(ends.extended, vec![(DVec3::new(10.0, 0.0, 0.0), ends.b)]);
        assert!((linear_value(&iso, Orient::Aligned, ends.b - ends.a) - 20.0).abs() < 1e-9);
        // Either way round.
        let back = linear_ends(&iso, e, p, DVec3::ZERO, DVec3::ZERO);
        assert_eq!((back.a, back.b), (ends.b, ends.a));
        // A point in depth: across the edge as the face view shows it; in the model, oblique.
        let deep = Some(Found::Point(DVec3::new(15.0, 5.0, 20.0)));
        let ends = linear_ends(&front, deep, e, DVec3::ZERO, DVec3::ZERO);
        assert!(ends.extended.is_empty());
        assert!((linear_value(&front, Orient::Aligned, ends.b - ends.a) - 20.0).abs() < 1e-9);
        let ends = linear_ends(&iso, deep, e, DVec3::ZERO, DVec3::ZERO);
        assert!((linear_value(&iso, Orient::Aligned, ends.b - ends.a) - 425f64.sqrt()).abs() < 1e-9);
    }

    #[test]
    fn two_parallel_edges_measure_where_they_run_beside_each_other() {
        let edge = |a: DVec3, b: DVec3| Some(Found::Edge(EdgeShape::Line { a, b }));
        let f = Frame::of(Direction::Front);
        let la = edge(DVec3::ZERO, DVec3::new(20.0, 0.0, 0.0));
        let lb = edge(DVec3::new(40.0, 0.0, 10.0), DVec3::new(10.0, 0.0, 10.0));
        let ends = linear_ends(&f, la, lb, DVec3::ZERO, DVec3::ZERO);
        assert!(ends.a.distance(DVec3::new(15.0, 0.0, 0.0)) < 1e-9, "{}", ends.a);
        assert!(ends.b.distance(DVec3::new(15.0, 0.0, 10.0)) < 1e-9, "{}", ends.b);
        assert!(ends.extended.is_empty());
        // Not side by side: from the first's middle, the second extended.
        let far = edge(DVec3::new(30.0, 0.0, 10.0), DVec3::new(50.0, 0.0, 10.0));
        let ends = linear_ends(&f, la, far, DVec3::ZERO, DVec3::ZERO);
        assert!(ends.a.distance(DVec3::new(10.0, 0.0, 0.0)) < 1e-9);
        assert_eq!(ends.extended.len(), 1);
    }

    #[test]
    fn readable_angles_are_never_upside_down() {
        assert!((readable(std::f64::consts::PI) - 0.0).abs() < 1e-9);
        assert!((readable(-std::f64::consts::FRAC_PI_2) - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
        assert!((readable(0.3) - 0.3).abs() < 1e-12);
    }

    #[test]
    fn an_arrow_points_at_its_tip() {
        let [tip, a, b] = arrow(DVec2::ZERO, DVec2::X, 1.0);
        assert_eq!(tip, DVec2::ZERO);
        assert!(a.x < 0.0 && b.x < 0.0 && (a.y + b.y).abs() < 1e-12);
    }

    #[test]
    fn a_chamfer_reads_by_its_angle_when_it_is_whole_else_by_its_legs() {
        let len = |v: f64| format!("{}", (v * 100.0).round() / 100.0);
        let square = std::f64::consts::FRAC_PI_2;
        let text = |legs, corner| chamfer_text(&skraft_model::ChamferSize { legs, corner }, len);
        assert_eq!(text([4.0, 4.0], square), "4 × 45°");
        // A distance and an angle: 4 along the face, 30° to it.
        assert_eq!(text([4.0 * 30f64.to_radians().tan(), 4.0], square), "4 × 30°");
        // Two distances: 7 and 4.
        assert_eq!(text([4.0, 7.0], square), "7 × 4");
        // Equal on a corner of 100°: 40° to each face.
        assert_eq!(text([5.0, 5.0], 100f64.to_radians()), "5 × 40°");
    }

    #[test]
    fn an_arc_arrow_has_its_base_on_the_arc() {
        // A large arrow on a tight arc: its tip and its base's middle both on it.
        let (o, radius) = (DVec2::new(10.0, 5.0), 4.0);
        let [tip, a, b] = arc_arrow(o, radius, 0.3, 1.0, 2.0);
        assert!((tip.distance(o) - radius).abs() < 1e-9);
        assert!((((a + b) / 2.0).distance(o) - radius).abs() < 1e-9);
        // Coming from larger angles: its base on that side of its tip.
        assert!((((a + b) / 2.0) - o).to_angle() > 0.3);
    }
}
