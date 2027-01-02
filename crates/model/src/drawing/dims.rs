//! A drawing's dimensions as drawn (docs/ui/drawing.md#dimensions): from what the model is
//! now, the segments, arrows and text a dimension shows on its sheet — the same for the
//! sheet on screen and for the PDF.

use crate::kernel::topo::EdgeShape;
use crate::{Anchor, DimArrows, DimKind, DimPlace, Dimension, Document, Entity, Found, Frame, Orient, Resolved};
use glam::{DVec2, DVec3};

/// Sizes on paper (millimetres): an arrow's length and half width for a text of the default
/// height (they follow the text's), the gap between a point and its extension line, how far an
/// extension line passes the dimension line.
const ARROW_MM: f64 = 2.5;
const ARROW_HALF_MM: f64 = 0.6;
const GAP_MM: f64 = 1.0;
const PAST_MM: f64 = 1.5;
/// A text's width per character, in its height (IBM Plex Sans' figures, a little over).
const CHAR_EM: f64 = 0.55;
/// The step from a line of text to the next, in its height: the sheet's and the PDF's.
pub const LINE_STEP_EM: f64 = 1.25;
/// The room left between a text and the arrows beside it, on a text of the default height.
const TEXT_ROOM_MM: f64 = 1.0;

/// A text's width on paper (millimetres), `text_mm` high (a line of it: a dimension's, a text
/// element's): estimated by its characters, the same for the sheet's placing and the PDF.
pub fn text_width(text: &str, text_mm: f64) -> f64 {
    text.chars().count() as f64 * text_mm * CHAR_EM
}

/// A text of a dimension: its middle, its baseline's direction (radians, counterclockwise).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DimText {
    pub text: String,
    pub at: DVec2,
    pub angle: f64,
}

/// A dimension as drawn, in sheet millimetres.
#[derive(Clone, Debug, Default)]
pub struct DimShape {
    pub lines: Vec<[DVec2; 2]>,
    /// Its fine lines, drawn as a view's center lines, their dashes cut: a run's, over what it
    /// measures.
    pub fine: Vec<[DVec2; 2]>,
    /// Filled triangles, the tip first.
    pub arrows: Vec<[DVec2; 3]>,
    pub text: String,
    /// The text's middle, its baseline's direction (radians, counterclockwise).
    pub text_at: DVec2,
    pub text_angle: f64,
    /// The text's height (paper millimetres).
    pub text_mm: f64,
    /// The other texts it writes, as high: a run's other places.
    pub others: Vec<DimText>,
    /// Its texts are on a white ground, hiding the other dimensions' lines under them.
    pub backed: bool,
    /// Its empty circles, a run's origin: their centre, their radius; over its lines.
    pub circles: Vec<(DVec2, f64)>,
    /// An anchor not found: drawn where it was, in the orphans' colour.
    pub orphan: bool,
    /// A point it measures is behind a perspective's eye: not drawn.
    pub unseen: bool,
    /// The parts it measures are moved apart by an exploded view: not drawn either.
    pub apart: bool,
    /// The value measured (model millimetres, or degrees), none for an orphan.
    pub value: Option<f64>,
    /// Where its handle is (docs/ui/drawing.md#handles): a linear one's line middle, a
    /// radius's or a chamfer's text point, an angle's arc middle.
    pub grip: DVec2,
}

impl DimShape {
    /// Is it drawn?
    pub fn drawn(&self) -> bool {
        !self.unseen && !self.apart
    }

    /// Its extent, in its view's axes.
    pub fn bounds(&self) -> (DVec2, DVec2) {
        self.points().fold((DVec2::MAX, DVec2::MIN), |(l, h), p| (l.min(p), h.max(p)))
    }

    /// The ends of what it draws.
    pub fn points(&self) -> impl Iterator<Item = DVec2> + '_ {
        let ends = move |t: DimText| {
            let half = DVec2::from_angle(t.angle) * text_width(&t.text, self.text_mm) / 2.0;
            [t.at - half, t.at + half]
        };
        let drawn = self.lines.iter().chain(&self.fine).flatten().chain(self.arrows.iter().flatten()).copied();
        drawn.chain(self.texts().flat_map(ends))
    }

    /// The corners of the grounds its texts are on, when they have one.
    pub fn grounds(&self) -> impl Iterator<Item = [DVec2; 4]> + '_ {
        self.texts().filter(|_| self.backed).map(|t| {
            let along = DVec2::from_angle(t.angle);
            let (x, y) = (along * text_width(&t.text, self.text_mm) / 2.0, along.perp() * self.text_mm * 0.55);
            [-x - y, x - y, x + y, y - x].map(|d| t.at + d)
        })
    }

    /// All its texts.
    pub fn texts(&self) -> impl Iterator<Item = DimText> + '_ {
        let own = DimText { text: self.text.clone(), at: self.text_at, angle: self.text_angle };
        std::iter::once(own).chain(self.others.iter().cloned())
    }
}

/// An axis' long dash, about; a gap; a dot's length (the same). Under `AXIS_SHORT_MM`, one stroke.
const AXIS_DASH_MM: f64 = 5.0;
const AXIS_GAP_MM: f64 = 0.6;
const AXIS_DOT_MM: f64 = 0.3;
const AXIS_SHORT_MM: f64 = 12.0;

/// An axis' line: the long and dotted line from `a` to `b`, alike from both ends, a long dash in its middle; a
/// short one in one stroke.
pub fn axis_dashes(a: DVec2, b: DVec2) -> Vec<[DVec2; 2]> {
    let length = a.distance(b);
    if length < AXIS_SHORT_MM {
        return vec![[a, b]];
    }
    let between = 2.0 * AXIS_GAP_MM + AXIS_DOT_MM;
    // An odd count of long dashes, the nearest their length.
    let pairs = (((length + between) / (AXIS_DASH_MM + between) - 1.0) / 2.0).round().max(1.0);
    let count = 2.0 * pairs + 1.0;
    let dash = (length - (count - 1.0) * between) / count;
    let d = (b - a) / length;
    let mut out = Vec::new();
    for i in 0..count as usize {
        let s = i as f64 * (dash + between);
        out.push([a + d * s, a + d * (s + dash)]);
        if i + 1 < count as usize {
            let dot = s + dash + AXIS_GAP_MM;
            out.push([a + d * dot, a + d * (dot + AXIS_DOT_MM)]);
        }
    }
    out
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

/// How a view maps its subject onto the sheet: parallel along its frame, at its scale; or in
/// perspective from its eye, `focal` millimetres of paper per tangent off its axis
/// (docs/ui/drawing.md#dimensions). Its points are homogeneous, so that a direction of the
/// model has a point of the sheet too, where its lines meet (at infinity when parallel).
#[derive(Clone, Copy, Debug)]
pub struct Sight {
    pub frame: Frame,
    at: DVec2,
    scale: f64,
    centre: DVec2,
    lens: Option<(DVec3, f64)>,
}

/// How far in front of the eye a point is seen (model millimetres).
const NEAR: f64 = 1e-3;

impl Sight {
    /// View `r`'s, its subject's box centred at `centre` in its frame.
    pub fn of(r: &Resolved<'_>, centre: DVec2) -> Sight {
        let lens = r.perspective.map(|p| (p.eye, p.to_paper()));
        Sight { frame: r.frame, at: r.at, scale: r.scale, centre, lens }
    }

    /// Along `frame`, at scale 1, the subject's origin at the sheet's.
    pub fn parallel(frame: Frame) -> Sight {
        Sight { frame, at: DVec2::ZERO, scale: 1.0, centre: DVec2::ZERO, lens: None }
    }

    /// From `eye` along `frame`, `focal` millimetres of paper per tangent, its axis at the
    /// sheet's origin.
    #[cfg(test)]
    pub fn perspective(frame: Frame, eye: DVec3, focal: f64) -> Sight {
        Sight { frame, at: DVec2::ZERO, scale: 1.0, centre: DVec2::ZERO, lens: Some((eye, focal)) }
    }

    /// A length on the sheet is not the model's: it looks along none of the subject's axes, or
    /// in perspective; its linear dimensions go along the subject's axes.
    pub fn oblique(&self) -> bool {
        self.lens.is_some() || self.frame.oblique()
    }

    /// Point `p` of the subject, homogeneous on the sheet.
    fn point(&self, p: DVec3) -> DVec3 {
        match self.lens {
            None => (self.at + (self.frame.project(p).truncate() - self.centre) * self.scale).extend(1.0),
            Some((eye, _)) => self.toward(p - eye),
        }
    }

    /// A point of the view's lines (`skraft_tools::hidden_lines::ViewLines`: in its frame, in
    /// model units; in perspective, tangents off its axis) on the sheet.
    pub fn line_point(&self, q: DVec2) -> DVec2 {
        match self.lens {
            None => self.at + (q - self.centre) * self.scale,
            Some((_, focal)) => self.at + q * focal,
        }
    }

    /// Where the lines along `v` (subject's axes) meet on the sheet, homogeneous: at infinity
    /// in parallel, and for a direction across a perspective.
    fn toward(&self, v: DVec3) -> DVec3 {
        let q = self.frame.project(v);
        match self.lens {
            None => (q.truncate() * self.scale).extend(0.0),
            Some((_, focal)) => (self.at * q.z + q.truncate() * focal).extend(q.z),
        }
    }

    /// Point `p` in front of the eye (always, in parallel).
    pub fn seen(&self, p: DVec3) -> bool {
        self.lens.is_none_or(|(eye, _)| (p - eye).dot(self.frame.forward) > NEAR)
    }

    /// Point `p` of the subject on the sheet (one behind the eye is not `seen`).
    pub fn on_sheet(&self, p: DVec3) -> DVec2 {
        let h = self.point(p);
        h.truncate() / h.z.max(NEAR)
    }

    /// How far `p` is from the eye along the view (in parallel, from the frame's origin).
    pub fn depth(&self, p: DVec3) -> f64 {
        self.frame.project(p - self.lens.map_or(DVec3::ZERO, |(eye, _)| eye)).z
    }

    /// Millimetres of paper per millimetre of the model across the view at `p`.
    pub fn per_mm(&self, p: DVec3) -> f64 {
        match self.lens {
            None => self.scale,
            Some((_, focal)) => focal / self.depth(p).max(NEAR),
        }
    }

    /// The view's directions as the sheet shows them about `p`.
    pub fn local(&self, p: DVec3) -> Local {
        let (f, oblique) = (self.frame, self.oblique());
        match self.lens {
            None => Local { frame: f, x: f.right, y: f.up, oblique },
            // The perspective's derivative there, over its scale there.
            Some((_, focal)) => {
                let k = (self.at - self.on_sheet(p)) / focal;
                Local { frame: f, x: f.right + f.forward * k.x, y: f.up + f.forward * k.y, oblique }
            }
        }
    }
}

/// A view's directions as the sheet shows them about a point of its subject, at a scale of 1
/// across the view there: the same everywhere in parallel.
#[derive(Clone, Copy, Debug)]
pub struct Local {
    pub frame: Frame,
    x: DVec3,
    y: DVec3,
    oblique: bool,
}

/// The line of the sheet through the points `a` and `b` (homogeneous), or where the lines `a`
/// and `b` meet.
fn join(a: DVec3, b: DVec3) -> DVec3 {
    a.cross(b)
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
/// `b_at`) give, seen in `s`: perpendicular to an edge as the view shows it — as the model has
/// it in an oblique view (docs/ui/drawing.md#dimensions).
pub fn linear_ends(s: &Sight, a: Option<Found>, b: Option<Found>, a_at: DVec3, b_at: DVec3) -> LinearEnds {
    // Where lengths are measured: the sheet's plane, the model's in an oblique view.
    let f = &s.frame;
    let flat = |v: DVec3| if s.oblique() { v } else { v - f.forward * v.dot(f.forward) };
    let line = |x: Option<Found>| x?.line(f.forward);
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

/// What a dimension along `u` goes to, of the anchors found: a circular edge gives its point the
/// farthest from the other's (an overall dimension's, docs/ui/drawing.md#overall-dimensions).
fn far_sides(u: Option<DVec3>, a: Option<Found>, b: Option<Found>) -> (Option<Found>, Option<Found>) {
    let round = |x: &Option<Found>| matches!(x, Some(Found::Edge(EdgeShape::Circle { .. })));
    let Some(u) = u.filter(|_| round(&a) || round(&b)) else { return (a, b) };
    let to = |x: Option<Found>, dir: DVec3| match x {
        Some(Found::Edge(edge @ EdgeShape::Circle { .. })) => Some(Found::Point(edge.farthest(dir))),
        x => x,
    };
    let span = |(a, b): &(Option<Found>, Option<Found>)| a.zip(*b).map_or(0.0, |(a, b)| (b.point() - a.point()).dot(u).abs());
    let (forth, back) = ((to(a, -u), to(b, u)), (to(a, u), to(b, -u)));
    if span(&forth) >= span(&back) { forth } else { back }
}

/// A direction of the subject's axes as the sheet shows it, where `l` is.
fn on_paper(l: &Local, v: DVec3) -> DVec2 {
    DVec2::new(v.dot(l.x), v.dot(l.y))
}

/// A linear dimension's line on the sheet between the points `sa` and `sb` (seen as `l`, at
/// their middle): its direction, and the one its offset and extension lines go along — square
/// to it, or in an oblique view its `across` direction as the sheet shows it (not too slanted
/// on the line).
pub fn linear_axes(l: &Local, orient: Orient, sa: DVec2, sb: DVec2, across: Option<DVec3>) -> (DVec2, DVec2) {
    let (t, n) = linear_line(l, orient, sa, sb);
    (t, slanted(l, t, across).unwrap_or(n))
}

/// The same between the points `a` and `b` (subject's axes) seen in `s`, as the sheet shows it at
/// their middle: the same everywhere but in perspective.
pub fn linear_axes_at(s: &Sight, orient: Orient, a: DVec3, b: DVec3, across: Option<DVec3>) -> (DVec2, DVec2) {
    linear_axes(&s.local((a + b) / 2.0), orient, s.on_sheet(a), s.on_sheet(b), across)
}

/// An oblique dimension's `across` direction as the sheet shows it, unless too slanted on its
/// line `t`.
fn slanted(l: &Local, t: DVec2, across: Option<DVec3>) -> Option<DVec2> {
    across.filter(|_| l.oblique).map(|v| on_paper(l, v).normalize_or_zero()).filter(|m| m.perp_dot(t).abs() > SLANT)
}

/// How far from the dimension's line an extension line may slant (the sine between them).
const SLANT: f64 = 0.3;

/// A linear dimension's line's direction and the normal to it.
fn linear_line(l: &Local, orient: Orient, sa: DVec2, sb: DVec2) -> (DVec2, DVec2) {
    match orient {
        Orient::Horizontal => (DVec2::X, DVec2::Y),
        Orient::Vertical => (DVec2::Y, DVec2::X),
        Orient::Aligned => {
            let t = (sb - sa).normalize_or(DVec2::X);
            (t, t.perp())
        }
        Orient::X | Orient::Y | Orient::Z => {
            let t = on_paper(l, orient.axis().unwrap_or(DVec3::X)).normalize_or(DVec2::X);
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
/// its extension lines, for the pointer `w` away from its points (on the sheet, seen as `l`;
/// its line along `t`): of the subject's axes made square to `u`, the one the sheet shows the
/// nearest the pointer's way, neither end on nor too slanted on the line.
pub fn linear_across(l: &Local, u: DVec3, t: DVec2, w: DVec2) -> Option<DVec3> {
    let u = u.normalize_or_zero();
    let w = w.normalize_or_zero();
    [DVec3::X, DVec3::Y, DVec3::Z]
        .into_iter()
        .filter_map(|axis| {
            let c = (axis - u * axis.dot(u)).try_normalize()?;
            let m = on_paper(l, c);
            let m = (m.length() > 0.1).then(|| m.normalize())?;
            (m.perp_dot(t).abs() > SLANT).then_some((w.dot(m).abs(), c))
        })
        .max_by(|x, y| x.0.total_cmp(&y.0))
        .map(|(_, c)| c)
}

/// What a linear dimension between points `d3` apart (in the subject's axes) measures, seen as
/// `l`: along the sheet's axes, the subject's, or between them — as the view shows them, their
/// true distance in an oblique view.
pub fn linear_value(l: &Local, orient: Orient, d3: DVec3) -> f64 {
    let f = &l.frame;
    match orient {
        Orient::Horizontal => d3.dot(f.right).abs(),
        Orient::Vertical => d3.dot(f.up).abs(),
        Orient::Aligned if l.oblique => d3.length(),
        Orient::Aligned => DVec2::new(d3.dot(f.right), d3.dot(f.up)).length(),
        Orient::X | Orient::Y | Orient::Z => d3.dot(orient.axis().unwrap_or(DVec3::X)).abs(),
    }
}

/// Along what and how far off a linear dimension between the points `a` and `b` (in the
/// subject's axes, seen in `s`) goes for the pointer at `p` (on the sheet). Looking along an
/// axis: past the points' span across → horizontal (or vertical), within it → aligned.
/// Oblique: the subject's axis (or the line through them) the most across the way the pointer
/// is from them — an axis rather than the line when both run alike, none the points do not
/// move along, nor one seen end on.
pub fn linear_place(s: &Sight, a: DVec3, b: DVec3, p: DVec2) -> (Orient, f64, Option<DVec3>) {
    let (sa, sb, d3) = (s.on_sheet(a), s.on_sheet(b), b - a);
    let f = &s.local((a + b) / 2.0);
    let mid = s.on_sheet((a + b) / 2.0);
    let orient = if f.oblique {
        let w = (p - mid).normalize_or(DVec2::Y);
        let across = |o: Orient| {
            let (t, _) = linear_line(f, o, sa, sb);
            w.perp_dot(t).abs()
        };
        let size = d3.length().max(1e-9);
        let axes = [Orient::X, Orient::Y, Orient::Z].into_iter().filter(|o| {
            let axis = o.axis().unwrap_or(DVec3::X);
            d3.dot(axis).abs() > size * 1e-6 && on_paper(f, axis).length() > 0.1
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
    linear_offset(s, orient, a, b, p)
}

/// Where a run from `from` through `points` (the subject's axes, seen in `s`) goes for the pointer at
/// `p` (on the sheet): along x when `p` is above or below what it measures, else along y — `orient`
/// when it is settled, the only one they do not all share a place on —, and its offset.
pub fn run_place(s: &Sight, from: DVec3, points: &[DVec3], orient: Option<Orient>, p: DVec2) -> (Orient, f64) {
    let o = s.on_sheet(from);
    let (lo, hi) = points.iter().map(|q| s.on_sheet(*q)).fold((o, o), |(lo, hi), q| (lo.min(q), hi.max(q)));
    let out = (p - hi).max(lo - p);
    let orient = orient.unwrap_or(match (hi - lo).cmpgt(DVec2::splat(1e-6)) {
        apart if !apart.y => Orient::Horizontal,
        apart if !apart.x => Orient::Vertical,
        _ if out.y >= out.x => Orient::Horizontal,
        _ => Orient::Vertical,
    });
    (orient, if orient == Orient::Vertical { p.x - o.x } else { p.y - o.y })
}

/// Where linear dimension `orient` between the points `a` and `b` (in the subject's axes, seen
/// in `s`) goes for the pointer at `p` (on the sheet): its line through it, its extension
/// lines along the subject's axes in an oblique view (`linear_across`). Its offset is
/// measured at the points' middle, as the sheet shows it there.
pub fn linear_offset(s: &Sight, orient: Orient, a: DVec3, b: DVec3, p: DVec2) -> (Orient, f64, Option<DVec3>) {
    let (sa, sb) = (s.on_sheet(a), s.on_sheet(b));
    let f = &s.local((a + b) / 2.0);
    let mid = s.on_sheet((a + b) / 2.0);
    let (t, _) = linear_line(f, orient, sa, sb);
    let across = if f.oblique { linear_across(f, orient.axis().unwrap_or(b - a), t, p - mid) } else { None };
    let (t, n) = linear_axes(f, orient, sa, sb, across);
    (orient, linear_offset_at(s, orient, a, b, t, n, p), across)
}

/// Linear dimension `orient`'s offset for its line through `p`: where the line from `p` to
/// where the lines along its direction meet crosses the one from its middle along `n` (its
/// extension lines' way there; `t` its line's).
fn linear_offset_at(s: &Sight, orient: Orient, a: DVec3, b: DVec3, t: DVec2, n: DVec2, p: DVec2) -> f64 {
    let mid = s.on_sheet((a + b) / 2.0);
    let flat = (p - mid).dot(offset_per(t, n));
    let through_p = linear_line_through(s, orient, b - a, t, p);
    let at_mid = join(mid.extend(1.0), n.extend(0.0));
    let q = join(through_p, at_mid);
    if q.z.abs() < 1e-12 {
        return flat;
    }
    (q.truncate() / q.z - mid).dot(offset_per(t, n))
}

/// The direction in the model a linear dimension's line goes along (points `d3` apart): none
/// seen end on, where the sheet's way is taken.
fn linear_dir(s: &Sight, orient: Orient, d3: DVec3) -> Option<DVec3> {
    let f = &s.frame;
    let u = match orient {
        Orient::Horizontal => f.right,
        Orient::Vertical => f.up,
        Orient::Aligned if s.oblique() => d3,
        Orient::Aligned => d3 - f.forward * d3.dot(f.forward),
        Orient::X | Orient::Y | Orient::Z => orient.axis().unwrap_or(DVec3::X),
    };
    u.try_normalize().filter(|u| s.lens.is_some() || u.cross(f.forward).length() > 1e-6)
}

/// An angle dimension's value (degrees): its arc's sweep `sweep` (radians) as the view shows
/// it; in an oblique view, the angle in the model between the edges' directions `e1` and `e2`
/// its rays show.
fn angle_value(oblique: bool, sweep: f64, e1: DVec3, e2: DVec3) -> f64 {
    if oblique { e1.dot(e2).clamp(-1.0, 1.0).acos() } else { sweep.abs() }.to_degrees()
}

/// The text of a radius or a diameter put at `at` from the centre of `arc`, seen face on, kept on
/// a radius that meets the arc: the way of its arrow from the centre, where it is. It stays where
/// it is put when its line through the centre meets the arc, on either side of the centre; else
/// it goes square to the line of the arc's nearest end.
fn on_radius(s: &Sight, arc: &EdgeShape, at: DVec2) -> (DVec2, DVec2) {
    let &EdgeShape::Circle { centre, .. } = arc else { return (at.normalize_or(DVec2::X), at) };
    let c = s.on_sheet(centre);
    let (a, b) = arc.ends();
    let ends = [a, b].map(|p| (s.on_sheet(p) - c).normalize_or(DVec2::X));
    let dir = at.normalize_or(ends[0]);
    let meets = |d: DVec2| arc.covers(centre + s.frame.right * d.x + s.frame.up * d.y);
    if let Some(d) = [dir, -dir].into_iter().find(|d| meets(*d)) {
        return (d, at);
    }
    let end = if at.dot(ends[0]).abs() >= at.dot(ends[1]).abs() { ends[0] } else { ends[1] };
    (end, end * at.dot(end))
}

/// Dimension `dim` as it is to be kept once put or moved: a radius's or a diameter's text where
/// it is drawn, on a radius of its arc, not where the pointer left it.
pub fn settled(doc: &Document, r: &Resolved<'_>, centre: DVec2, mut dim: Dimension) -> Dimension {
    if !matches!(dim.kind, DimKind::Radius { .. }) {
        return dim;
    }
    let grip = shape(doc, r, centre, &dim).grip;
    if let DimKind::Radius { edge, at, .. } = &mut dim.kind
        && let Some(Found::Edge(EdgeShape::Circle { centre: c, .. })) = doc.find(r, edge)
    {
        *at = grip - Sight::of(r, centre).on_sheet(c);
    }
    dim
}

/// A circle's plane is square to the view: it shows as a circle (in perspective too).
pub fn face_on(f: &Frame, circle: &EdgeShape) -> bool {
    matches!(circle, EdgeShape::Circle { normal, .. } if normal.normalize_or_zero().dot(f.forward).abs() > 0.999)
}

/// A circle's plane is along the view: it shows as a line.
pub fn edge_on(f: &Frame, circle: &EdgeShape) -> bool {
    matches!(circle, EdgeShape::Circle { normal, .. } if normal.normalize_or_zero().dot(f.forward).abs() < 0.05)
}

/// A linear dimension's line through `p` (on the sheet; its points `d3` apart, its direction
/// `along` there), homogeneous: towards where the lines along its direction meet.
fn linear_line_through(s: &Sight, orient: Orient, d3: DVec3, along: DVec2, p: DVec2) -> DVec3 {
    let line = linear_dir(s, orient, d3).map(|u| join(p.extend(1.0), s.toward(u)));
    line.filter(|l| l.truncate().length() > 1e-12).unwrap_or_else(|| join(p.extend(1.0), along.extend(0.0)))
}

/// What rise `rise` is measured between as seen in `s`, as a linear dimension's points and its
/// extension lines' direction (the chord's): in the order, and that way, that make its offset go
/// towards the sheet's right or up, whichever it goes the most — whichever way the arc turns.
pub fn rise_ends(s: &Sight, rise: &crate::Rise) -> (DVec3, DVec3, DVec3) {
    let forth = |v: DVec2| if v.x.abs() > v.y.abs() { v.x > 0.0 } else { v.y >= 0.0 };
    let (a, b) = (rise.chord, rise.top);
    let (a, b) = if forth((s.on_sheet(b) - s.on_sheet(a)).perp()) { (a, b) } else { (b, a) };
    let chord = (rise.ends[1] - rise.ends[0]).normalize_or_zero();
    let way = on_paper(&s.local((a + b) / 2.0), chord);
    (a, b, if forth(way) { chord } else { -chord })
}

/// The way the line of rise `rise` goes on the sheet and its offset, for the pointer at `p`.
pub fn rise_place(s: &Sight, rise: &crate::Rise, p: DVec2) -> (Orient, f64) {
    let (a, b, across) = rise_ends(s, rise);
    let (t, n) = linear_axes_at(s, Orient::Aligned, a, b, Some(across));
    let orient = match t.abs() {
        _ if s.oblique() => Orient::Aligned,
        t if t.x < 1e-6 => Orient::Vertical,
        t if t.y < 1e-6 => Orient::Horizontal,
        _ => Orient::Aligned,
    };
    (orient, linear_offset_at(s, Orient::Aligned, a, b, t, n, p))
}

/// Where linear dimension `orient` between the points `a` and `b` (subject's axes, seen in
/// `s`) has its arrows' tips: its line's direction and its extension lines' at the points'
/// middle; its line through the middle moved `offset` along them, towards where the lines along
/// its direction meet; each point's foot on it, along its extension line (towards where the
/// lines along `across` meet) — in parallel, the same directions everywhere.
pub fn linear_feet(s: &Sight, orient: Orient, a: DVec3, b: DVec3, offset: f64, across: Option<DVec3>) -> (DVec2, DVec2) {
    let (sa, sb) = (s.on_sheet(a), s.on_sheet(b));
    let l = s.local((a + b) / 2.0);
    let mid = s.on_sheet((a + b) / 2.0);
    let (along, n) = linear_axes(&l, orient, sa, sb, across);
    let line = linear_line_through(s, orient, b - a, along, mid + n * offset);
    let ext = slanted(&l, along, across).and(across).map_or(n.extend(0.0), |c| s.toward(c));
    let per = offset_per(along, n);
    let foot = |q: DVec2| {
        let h = join(line, join(q.extend(1.0), ext));
        if h.z.abs() > 1e-12 { h.truncate() / h.z } else { q + n * (offset - (q - mid).dot(per)) }
    };
    (foot(sa), foot(sb))
}

/// Extension lines from a little off each point to a little past its foot on the dimension's line.
fn extension_lines(s: &mut DimShape, pairs: [(DVec2, DVec2); 2]) {
    for (p, foot) in pairs {
        let dir = (foot - p).normalize_or_zero();
        if (foot - p).length() > GAP_MM {
            s.lines.push([p + dir * GAP_MM, foot + dir * PAST_MM]);
        }
    }
}

/// Where a linear dimension's arrows and text go: the arrows inside when they fit, the text
/// between them when it fits there, else after them (docs/ui/drawing.md#dimensions); unless
/// the dimension says where.
fn linear_layout(len: f64, text_w: f64, k: f64, dim: &Dimension) -> (bool, DimPlace) {
    let inside = match dim.arrows {
        DimArrows::Inside => true,
        DimArrows::Outside => false,
        DimArrows::Auto => len >= 2.0 * ARROW_MM * k + TEXT_ROOM_MM * k,
    };
    let place = match dim.place {
        DimPlace::Auto if inside && len >= text_w + 2.0 * (ARROW_MM + TEXT_ROOM_MM) * k => DimPlace::Middle,
        DimPlace::Auto if !inside && len >= text_w + 2.0 * TEXT_ROOM_MM * k => DimPlace::Middle,
        DimPlace::Auto => DimPlace::After,
        place => place,
    };
    (inside, place)
}

/// A linear dimension's line from foot `fa` to foot `fb` (`along` when they meet), its arrows
/// and its text (already written in `s`), as [`linear_layout`] places them: arrows outside
/// point in, the line passing them; a text before or after goes on the line extended, in its
/// reading direction.
fn linear_drawn(s: &mut DimShape, fa: DVec2, fb: DVec2, along: DVec2, dim: &Dimension, k: f64) {
    let out = (fb - fa).normalize_or(along);
    let angle = readable(out.y.atan2(out.x));
    let read = DVec2::from_angle(angle);
    // The feet in reading order.
    let (lo, hi) = if (fb - fa).dot(read) >= 0.0 { (fa, fb) } else { (fb, fa) };
    let len = (hi - lo).length();
    let text_w = text_width(&s.text, s.text_mm);
    let (inside, place) = linear_layout(len, text_w, k, dim);
    let arrow_mm = ARROW_MM * k;
    if inside {
        s.arrows.push(arrow(lo, -read, k));
        s.arrows.push(arrow(hi, read, k));
    } else {
        s.arrows.push(arrow(lo, read, k));
        s.arrows.push(arrow(hi, -read, k));
    }
    // How far the line passes each foot: an arrow outside and as much again; a text out there
    // beyond it, the line under it.
    let past = if inside { 0.0 } else { 2.0 * arrow_mm };
    let room = TEXT_ROOM_MM * k + if inside { 0.0 } else { arrow_mm };
    let (mut start, mut end) = (lo - read * past, hi + read * past);
    let normal = read.perp();
    let lift = normal * (s.text_mm * 0.8);
    s.text_at = match place {
        DimPlace::Before => {
            start = lo - read * (room + text_w + TEXT_ROOM_MM * k);
            lo - read * (room + text_w / 2.0) + lift
        }
        DimPlace::After => {
            end = hi + read * (room + text_w + TEXT_ROOM_MM * k);
            hi + read * (room + text_w / 2.0) + lift
        }
        DimPlace::Middle | DimPlace::Auto => (lo + hi) / 2.0 + lift,
    };
    s.text_angle = angle;
    s.lines.push([start, end]);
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

/// A run's origin's circle's radius, and past the end of its extension lines: how far its texts are
/// moved aside there when they are too near, what is left before them; on a text of the default
/// height.
const ORIGIN_MM: f64 = 0.9;
const ASIDE_MM: f64 = 2.0;
const BEFORE_MM: f64 = 0.8;
/// From a value of a run to the next, in the text's height.
const RUN_STEP_EM: f64 = 1.1;

/// What a run takes past its line, its widest value `width`, `k` times the default's size.
pub(super) fn run_room(width: f64, k: f64) -> f64 {
    PAST_MM + (ASIDE_MM + BEFORE_MM) * k + width
}

/// A run's line from `origin` along `t`, `out` the way its texts go: an arrow and a value at each
/// of `places` (how far along the sheet, its text), a circle at its origin; the texts along `out`,
/// aside from each other.
fn run_drawn(s: &mut DimShape, origin: DVec2, t: DVec2, out: DVec2, places: &[(f64, String)], k: f64) {
    let last = |f: fn(f64, f64) -> f64| places.iter().map(|p| p.0).fold(0.0, f);
    let (lo, hi) = (last(f64::min), last(f64::max));
    // An arrow with no room behind it comes from the other side, when there is room there; the line
    // goes on under it.
    let long = ARROW_MM * k;
    let turned = |i: usize| {
        let at = places[i].0;
        let beside = |j: Option<usize>| j.and_then(|j| places.get(j)).map(|p| p.0);
        let (down, up) = (beside(i.checked_sub(1)), beside(Some(i + 1)));
        let (before, after) = if at >= 0.0 { (down, up) } else { (up, down) };
        let before = before.filter(|b| b * at > 0.0).map_or(at.abs() - ORIGIN_MM * k, |b| (at - b).abs());
        before < long && after.is_none_or(|a| (a - at).abs() > 2.0 * long)
    };
    let past = |i: usize| if places.is_empty() || !turned(i) { 0.0 } else { 2.0 * long };
    let (first, end) = (if lo < 0.0 { past(0) } else { 0.0 }, if hi > 0.0 { past(places.len() - 1) } else { 0.0 });
    s.lines.push([origin + t * (lo - first), origin + t * (hi + end)]);
    s.circles.push((origin, ORIGIN_MM * k));
    s.grip = origin + t * (lo + hi) / 2.0;
    let angle = readable(out.y.atan2(out.x));
    let high = s.text_mm * RUN_STEP_EM;
    let wanted: Vec<(f64, f64)> = places.iter().map(|p| (p.0, high)).collect();
    let across = super::machinings::spread(&wanted, 0.0, (f64::NEG_INFINITY, f64::INFINITY));
    let moved = across.iter().zip(places).any(|(x, p)| (x - p.0).abs() > 0.05);
    let aside = if moved { ASIDE_MM * k } else { 0.0 };
    for (i, (x, (at, text))) in across.into_iter().zip(places).enumerate() {
        let foot = origin + t * *at;
        s.arrows.push(arrow(foot, t * if turned(i) { -at.signum() } else { at.signum() }, k));
        let end = foot + out * PAST_MM;
        let start = origin + t * x + out * (PAST_MM + aside);
        if moved {
            s.lines.push([end, start]);
        }
        let middle = start + out * (BEFORE_MM * k + text_width(text, s.text_mm) / 2.0);
        s.others.push(DimText { text: text.clone(), at: middle, angle });
    }
    // The farthest is the one it is told by.
    if let Some(DimText { text, at, angle }) = s.others.pop() {
        (s.text, s.text_at, s.text_angle) = (text, at, angle);
    }
}

/// A note, its text's middle at `text_at`, one line under the other: a line under or over them, on
/// the side of what it tells, and a leader from there to `to` — given where the leader leaves.
fn note_drawn(s: &mut DimShape, text_at: DVec2, on: DVec2, to: impl Fn(DVec2) -> DVec2, k: f64) {
    let lines: Vec<String> = s.text.lines().map(str::to_owned).collect();
    let half = lines.iter().map(|l| text_width(l, s.text_mm)).fold(0.0, f64::max) / 2.0;
    // From the block's middle to its first line's.
    let up = lines.len().saturating_sub(1) as f64 * LINE_STEP_EM * s.text_mm / 2.0;
    let mut placed = lines.into_iter().enumerate().map(|(i, text)| {
        let at = text_at + DVec2::Y * (up - i as f64 * LINE_STEP_EM * s.text_mm);
        DimText { text, at, angle: 0.0 }
    });
    let first = placed.next();
    s.others = placed.collect();
    s.text = first.map_or_else(String::new, |l| l.text);
    s.text_at = text_at + DVec2::Y * up;
    let side = if on.y >= text_at.y { 1.0 } else { -1.0 };
    let y = text_at.y + side * (up + s.text_mm * 0.8);
    s.lines.push([DVec2::new(text_at.x - half, y), DVec2::new(text_at.x + half, y)]);
    let from = DVec2::new(on.x.clamp(text_at.x - half, text_at.x + half), y);
    let tip = to(from);
    s.lines.push([from, tip]);
    s.arrows.push(arrow(tip, tip - from, k));
    s.grip = text_at;
}

/// A chamfer's size as written (`len` a length's text): « 5 × 45° » — its longer leg and its
/// angle to that face — when that angle is a whole number of degrees (equal legs on a square
/// corner, a chamfer made by a distance and an angle), else its two legs, « 8 × 5 ».
pub fn chamfer_text(c: &crate::ChamferSize, len: impl Fn(f64) -> String) -> String {
    let angle = c.angle().to_degrees();
    if (angle - angle.round()).abs() < 1e-3 {
        format!("{} × {}°", len(c.legs[1]), skraft_i18n::number(&format!("{}", angle.round())))
    } else {
        format!("{} × {}", len(c.legs[1]), len(c.legs[0]))
    }
}

/// A radius dimension's value, the diameter's when `diameter`, and its text, marked `R` or `Ø`:
/// `Ø 40 mm`.
fn radius_text(units: &crate::Units, radius: f64, diameter: bool) -> (f64, String) {
    let (value, mark) = if diameter { (2.0 * radius, "Ø") } else { (radius, "R") };
    (value, format!("{mark} {}", units.format(value)))
}

/// The point of a run anchor `a`, found as `x`, is on along `u`: a circle's side it was picked on.
fn run_point(x: Found, a: &Anchor, u: DVec3, placed: impl Fn(&Anchor) -> Option<DVec3>) -> DVec3 {
    let Found::Edge(edge @ EdgeShape::Circle { centre, .. }) = x else { return x.point() };
    let way = placed(a).map_or(0.0, |p| (p - centre).dot(u));
    edge.farthest(if way < 0.0 { -u } else { u })
}

/// Dimension `dim` through view `r` (its subject's box centred at `centre`, in its frame), as
/// the model is now.
pub fn shape(doc: &Document, r: &Resolved<'_>, centre: DVec2, dim: &Dimension) -> DimShape {
    let units = &doc.settings().units;
    let sight = Sight::of(r, centre);
    let on_sheet = |p: DVec3| sight.on_sheet(p);
    // A point it measures behind the eye.
    let mut unseen = false;
    let mut see = |p: DVec3| {
        unseen |= !sight.seen(p);
        sight.on_sheet(p)
    };
    // An anchor found, or where it was picked (an orphan).
    let mut orphan = false;
    let mut find = |a: &Anchor| match doc.find(r, a) {
        Some(found) => Some(found),
        None => {
            orphan = true;
            None
        }
    };
    // Its text's height, and how much larger than the default's its arrows are.
    let text_mm = doc.drawing().dim_text_of(dim);
    let k = text_mm / crate::DIM_TEXT_MM;
    let mut s = DimShape { text_mm, ..DimShape::default() };
    match &dim.kind {
        DimKind::Linear { a, b, orient, offset, across, diameter } => {
            let (found_a, found_b) = far_sides(linear_dir(&sight, *orient, DVec3::ZERO), find(a), find(b));
            let ends = linear_ends(&sight, found_a, found_b, a.at, b.at);
            let (pa3, pb3) = (ends.a, ends.b);
            let (sa, sb) = (see(pa3), see(pb3));
            // An edge extended to the foot past its end.
            for (end, q) in &ends.extended {
                let (e, q) = (see(*end), see(*q));
                let dir = (q - e).normalize_or_zero();
                s.lines.push([e + dir * GAP_MM, q + dir * PAST_MM]);
            }
            let d3 = pb3 - pa3;
            let l = sight.local((pa3 + pb3) / 2.0);
            let (along, _) = linear_axes(&l, *orient, sa, sb, *across);
            let (fa, fb) = linear_feet(&sight, *orient, pa3, pb3, *offset, *across);
            let value = linear_value(&l, *orient, d3);
            extension_lines(&mut s, [(sa, fa), (sb, fb)]);
            s.grip = (fa + fb) / 2.0;
            s.value = Some(value);
            s.text = if *diameter { format!("Ø {}", units.format(value)) } else { units.format(value) };
            linear_drawn(&mut s, fa, fb, along, dim, k);
        }
        DimKind::Radius { edge, diameter, at } if matches!(doc.find(r, edge), Some(Found::Edge(EdgeShape::Line { .. }))) => {
            // A cylinder's straight edge (a round seen across its axis): a leader to it.
            let found = doc.find_cylinder(r, edge);
            let radius = found.map_or(0.0, |(radius, _)| radius);
            let (value, text) = radius_text(units, radius, *diameter);
            leader(&mut s, see(found.map_or(edge.at, |(_, q)| q)), *at, k);
            s.value = found.map(|_| value);
            s.text = text;
            orphan |= found.is_none();
        }
        DimKind::Rise { edge, offset, .. } => {
            let found = doc.find_rise(r, edge);
            let rise = found.unwrap_or(crate::Rise { chord: edge.at, top: edge.at, ends: [edge.at; 2] });
            let (a, b, across) = rise_ends(&sight, &rise);
            let (sa, sb) = (see(a), see(b));
            let (fa, fb) = linear_feet(&sight, Orient::Aligned, a, b, *offset, Some(across));
            let (along, n) = linear_axes_at(&sight, Orient::Aligned, a, b, Some(across));
            // The chord's extension line from the arc's end on the line's side, not across the arc —
            // from its middle when the sheet does not show the extension lines along it.
            let way = n * if *offset < 0.0 { -1.0 } else { 1.0 };
            let ends = rise.ends.map(&mut see);
            let end = if ends[0].dot(way) > ends[1].dot(way) { ends[0] } else { ends[1] };
            let from = |p: DVec2, foot: DVec2, q: DVec3| {
                let on = q == rise.chord && (end - p).normalize_or_zero().perp_dot((foot - p).normalize_or_zero()).abs() < 1e-6;
                (if on { end } else { p }, foot)
            };
            extension_lines(&mut s, [from(sa, fa, a), from(sb, fb, b)]);
            s.grip = (fa + fb) / 2.0;
            s.value = found.map(|x| x.chord.distance(x.top));
            s.text = s.value.map_or_else(|| "?".into(), |v| units.format(v));
            linear_drawn(&mut s, fa, fb, along, dim, k);
            orphan |= found.is_none();
        }
        DimKind::Chamfer { edge, at } => {
            let found = doc.find_chamfer(r, edge);
            leader(&mut s, see(found.map_or(edge.at, |(_, q)| q)), *at, k);
            s.value = found.map(|(c, _)| c.legs[1]);
            s.text = found.map_or_else(|| "?".into(), |(c, _)| chamfer_text(&c, |v| units.format(v)));
            orphan |= found.is_none();
        }
        DimKind::Radius { edge, diameter, at } => {
            let found = find(edge).and_then(|found| match found {
                Found::Edge(circle @ EdgeShape::Circle { .. }) => Some(circle),
                _ => None,
            });
            let circle = found.and_then(|found| match found {
                EdgeShape::Circle { centre, radius, a, b, .. } => Some((centre, radius, a.distance(b) <= radius * 1e-9)),
                _ => None,
            });
            let (c3, radius, whole) = circle.unwrap_or((edge.at, 0.0, true));
            if circle.is_none() {
                orphan = true;
            }
            let c = see(c3);
            let rs = radius * sight.per_mm(c3);
            let arc = if whole { None } else { doc.find_arc(r, edge).filter(|arc| face_on(&sight.frame, arc)) };
            let (dir, at) = arc.map_or_else(|| (at.normalize_or(DVec2::X), *at), |arc| on_radius(&sight, &arc, *at));
            let text_at = c + at;
            s.grip = text_at;
            let rim = c + dir * rs;
            let outside = at.dot(dir) > rs;
            // Not seen face on (an ellipse on the sheet): a leader from the text to the point of
            // the circle seen the nearest its way from the centre.
            let slanted = found.filter(|f| !face_on(&sight.frame, f)).map(|f| {
                let pts = f.points(48);
                let rim = pts
                    .iter()
                    .map(|q| see(*q))
                    .max_by(|x, y| dir.dot((*x - c).normalize_or_zero()).total_cmp(&dir.dot((*y - c).normalize_or_zero())));
                rim.unwrap_or(c)
            });
            if let Some(rim) = slanted {
                s.lines.push([text_at, rim]);
                let way = (text_at - rim).normalize_or(dir);
                s.arrows.push(arrow(rim, -way, k));
            } else if !whole {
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
            let (value, text) = radius_text(units, radius, *diameter);
            s.value = circle.map(|_| value);
            s.text = text;
            // Along its leader when slanted; past the centre, on the side it is on.
            let dir = slanted.map_or(at.normalize_or(dir), |rim| (text_at - rim).normalize_or(dir));
            s.text_at = text_at + dir.perp() * (text_mm * 0.8);
            s.text_angle = readable(dir.y.atan2(dir.x));
        }
        DimKind::Run { from, points, orient, offset, steps } => {
            let f = &sight.frame;
            let (u, t, n) = if *orient == Orient::Vertical { (f.up, DVec2::Y, DVec2::X) } else { (f.right, DVec2::X, DVec2::Y) };
            let origin = find(from).map_or(from.at, |x| x.point());
            // Those still there, in order, each place once.
            // Each one's ends: a straight edge's, else its point alone.
            let found = points.iter().filter_map(|a| {
                let x = doc.find(r, a)?;
                let p = run_point(x, a, u, |a| doc.placed_at(r, a));
                let ends = if let Found::Edge(EdgeShape::Line { a, b }) = x { [a, b] } else { [p, p] };
                Some(((p - origin).dot(u), p, ends, a.entity == Entity::Centre))
            });
            let mut all: Vec<(f64, DVec3, [DVec3; 2], bool)> = found.collect();
            all.sort_by(|a, b| a.0.total_cmp(&b.0));
            let mut places: Vec<(f64, DVec3)> = all.iter().map(|(at, p, ..)| (*at, *p)).collect();
            places.dedup_by(|b, a| (b.0 - a.0).abs() < 1e-6);
            orphan |= places.is_empty();
            let o = see(origin);
            let line = o + n * *offset;
            let out = n * if *offset < 0.0 { -1.0 } else { 1.0 };
            // Each one's place along the line, and how far towards it: its extension line starts from
            // there, from level with the origin when it is behind.
            let feet: Vec<(f64, f64)> = places.iter().map(|(_, p)| see(*p) - o).map(|q| (q.dot(t), q.dot(out).max(0.0))).collect();
            let extend = |s: &mut DimShape, (at, from): (f64, f64)| {
                let way = if from > offset.abs() { -out } else { out };
                if (offset.abs() - from).abs() > GAP_MM {
                    s.lines.push([o + t * at + out * from + way * GAP_MM, line + t * at + way * PAST_MM]);
                }
            };
            // Fine, from there over what it measures to the farthest point there from the line: along
            // the axis of a center, up to a vertex.
            for (i, (place, (along, from))) in places.iter().zip(&feet).enumerate() {
                if *steps && i != 0 && i + 1 != places.len() {
                    continue;
                }
                let near = (from + GAP_MM).min(offset.abs() - PAST_MM);
                let there = all.iter().filter(|x| (x.0 - place.0).abs() < 1e-6);
                // An edge along it is met at its nearest end.
                let far = there
                    .map(|(.., ends, centre)| (ends.iter().map(|q| (see(*q) - o).dot(out)).fold(f64::MIN, f64::max), *centre))
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                let Some((far, centre)) = far.map(|(y, c)| (if c { y } else { y + GAP_MM }, c)).filter(|(y, _)| near - y > 1e-6) else {
                    continue;
                };
                let [a, b] = [near, far].map(|y| o + t * *along + out * y);
                if centre {
                    s.fine.extend(axis_dashes(a, b));
                } else {
                    s.fine.push([a, b]);
                }
            }
            s.backed = true;
            let ends = places.first().zip(places.last()).zip(feet.first().zip(feet.last()));
            match ends {
                Some(((a, b), (first, last))) if *steps => {
                    extend(&mut s, *first);
                    extend(&mut s, *last);
                    let (fa, fb) = (first.0, last.0);
                    let (whole, count) = (b.0 - a.0, places.len() - 1);
                    let step = whole / count.max(1) as f64;
                    let even = count > 1 && places.windows(2).all(|w| (w[1].0 - w[0].0 - step).abs() < 1e-2);
                    s.value = Some(whole);
                    s.text =
                        if even { format!("{count} × {} = {}", units.number(step), units.format(whole)) } else { units.format(whole) };
                    s.grip = line + t * (fa + fb) / 2.0;
                    linear_drawn(&mut s, line + t * fa, line + t * fb, t, dim, k);
                }
                _ => {
                    extend(&mut s, (0.0, 0.0));
                    feet.iter().for_each(|x| extend(&mut s, *x));
                    // A sign only tells the points on one side of the origin from those on the other.
                    let one_way = places.iter().all(|p| p.0 <= 1e-6);
                    let told = |p: &(f64, DVec3)| if one_way { p.0.abs() } else { p.0 };
                    s.value = places.last().map(told);
                    let written: Vec<(f64, String)> = feet.iter().zip(&places).map(|((x, _), p)| (*x, units.number(told(p)))).collect();
                    run_drawn(&mut s, line, t, out, &written, k);
                }
            }
        }
        DimKind::Note { on, at, text } => {
            // Where it points, and the circle around there it stops at.
            let (on3, radius) = match text {
                None => {
                    let found =
                        doc.find_hollow(r, on, super::machinings::axes(&sight.frame), |h| super::machinings::note_text(h, 1, units));
                    s.text = found.as_ref().map_or_else(|| "?".into(), |(h, count, _)| super::machinings::note_text(h, *count, units));
                    s.value = found.as_ref().and_then(|(h, ..)| h.depth);
                    orphan |= found.is_none();
                    let radius = match found.as_ref().map(|(h, ..)| &h.form) {
                        Some(crate::kernel::hollows::Form::Round { radius, .. }) if on.entity != crate::Entity::Vertex => *radius,
                        _ => 0.0,
                    };
                    (found.map_or(on.at, |(.., q)| q), radius)
                }
                Some(text) => {
                    s.text = text.clone();
                    match find(on) {
                        Some(Found::Edge(circle @ EdgeShape::Circle { centre, radius, .. }))
                            if circle.is_whole_circle() && !edge_on(&sight.frame, &circle) =>
                        {
                            (centre, radius)
                        }
                        Some(Found::Edge(line @ EdgeShape::Line { .. })) => {
                            (crate::dimensions::foot(&line, doc.placed_at(r, on).unwrap_or(on.at)), 0.0)
                        }
                        Some(Found::Edge(_)) => (doc.placed_at(r, on).unwrap_or(on.at), 0.0),
                        found => (found.map_or(on.at, |x| x.point()), 0.0),
                    }
                }
            };
            let (q, rim) = (see(on3), radius * sight.per_mm(on3));
            note_drawn(&mut s, q + *at, q, |from| q + (from - q).normalize_or_zero() * rim, k);
        }
        DimKind::Angle { a, b, at } => {
            let mut line = |found: Option<Found>| match found {
                Some(Found::Edge(EdgeShape::Line { a: p, b: q })) => Some((see(p), see(q), (q - p).normalize_or_zero())),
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
            let value = angle_value(sight.oblique(), a2 - a1, e1 * s1, e2 * s2);
            s.value = Some(value);
            s.text = format!("{}°", skraft_i18n::number(&format!("{}", (value * 10.0).round() / 10.0)));
            let mid = (a1 + a2) / 2.0;
            s.grip = o + DVec2::from_angle(mid) * radius;
            s.text_at = o + DVec2::from_angle(mid) * (radius + text_mm);
            s.text_angle = readable(mid + std::f64::consts::FRAC_PI_2);
        }
    }
    s.orphan = orphan;
    s.unseen = unseen;
    s.apart = match &dim.kind {
        DimKind::Linear { a, b, .. } | DimKind::Angle { a, b, .. } => doc.moved_apart(r, a, b),
        DimKind::Run { from, points, .. } => points.iter().any(|p| doc.moved_apart(r, from, p)),
        DimKind::Radius { .. } | DimKind::Rise { .. } | DimKind::Chamfer { .. } | DimKind::Note { .. } => false,
    };
    if orphan && !s.text.ends_with('?') {
        s.text.push_str(" ?");
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::Direction;

    /// A 20 mm cube's corners on the sheet of view `f` (model units).
    fn corner(f: &Frame, p: DVec3) -> DVec2 {
        f.project(p).truncate()
    }

    /// View `f`'s directions on the sheet, parallel.
    fn flat(f: &Frame) -> Local {
        Sight::parallel(*f).local(DVec3::ZERO)
    }

    #[test]
    fn a_long_axis_is_dashed_from_its_middle_a_short_one_whole() {
        assert_eq!(axis_dashes(DVec2::ZERO, DVec2::X * 8.0).len(), 1);
        let long = axis_dashes(DVec2::ZERO, DVec2::X * 60.0);
        assert!((long[0][0].x, long[long.len() - 1][1].x) == (0.0, 60.0), "{long:?}");
        assert!(long.iter().any(|[a, b]| ((a.x + b.x) / 2.0 - 30.0).abs() < 1e-9 && b.x - a.x > 3.0), "a dash in the middle: {long:?}");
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
            let (t, n) = linear_line(&flat(&f), want, sa, sb);
            assert!(t.perp_dot((sb - sa).normalize()).abs() < 1e-9, "its line along the edge");
            for side in [1.0, -1.0] {
                let p = (sa + sb) / 2.0 + n * 10.0 * side;
                let (orient, offset, across) = linear_place(&Sight::parallel(f), o, b, p);
                assert_eq!(orient, want);
                // Its extension lines along another axis, its line through the pointer.
                let v = across.unwrap();
                assert!(v.dot(end).abs() < 1e-9 && v.abs().max_element() > 1.0 - 1e-9, "{v}");
                let (t, n) = linear_axes(&flat(&f), orient, sa, sb, across);
                let line = (sa + sb) / 2.0 + n * offset;
                assert!((p - line).perp_dot(t).abs() < 1e-9);
            }
            assert!((linear_value(&flat(&f), want, b - o) - 20.0).abs() < 1e-9);
            assert!((linear_value(&flat(&f), Orient::Aligned, b - o) - 20.0).abs() < 1e-9, "true length");
        }
        // A face's diagonal: along each of its axes by the pointer, or its true length.
        let (a, b) = (DVec3::ZERO, DVec3::new(20.0, 0.0, 20.0));
        let (sa, sb) = (corner(&f, a), corner(&f, b));
        let mid = (sa + sb) / 2.0;
        let pulled = |o: Orient| mid + linear_line(&flat(&f), o, sa, sb).1 * 15.0;
        assert_eq!(linear_place(&Sight::parallel(f), a, b, pulled(Orient::X)).0, Orient::X);
        assert_eq!(linear_place(&Sight::parallel(f), a, b, pulled(Orient::Z)).0, Orient::Z);
        assert_eq!(linear_place(&Sight::parallel(f), a, b, pulled(Orient::Aligned)).0, Orient::Aligned);
        assert!((linear_value(&flat(&f), Orient::Aligned, b - a) - 20.0 * 2f64.sqrt()).abs() < 1e-9);
        assert!((linear_value(&flat(&f), Orient::Z, b - a) - 20.0).abs() < 1e-9);
        // Never along an axis the points do not move along: pulled across y, aligned.
        assert_ne!(linear_place(&Sight::parallel(f), a, b, pulled(Orient::Y)).0, Orient::Y);
    }

    #[test]
    fn an_oblique_dimensions_extension_lines_follow_the_axis_the_pointer_goes_along() {
        // The cube's top front edge (along x), pulled up the sheet: along z; down-right: along y.
        let f = Frame::of(Direction::Iso);
        let (a, b) = (DVec3::new(0.0, 0.0, 20.0), DVec3::new(20.0, 0.0, 20.0));
        let (sa, sb) = (corner(&f, a), corner(&f, b));
        let mid = (sa + sb) / 2.0;
        let up = linear_place(&Sight::parallel(f), a, b, mid + DVec2::new(0.0, 10.0));
        assert_eq!(up.0, Orient::X);
        assert!(up.2.unwrap().cross(DVec3::Z).length() < 1e-9, "{:?}", up.2);
        let y = on_paper(&flat(&f), DVec3::Y).normalize();
        let side = linear_place(&Sight::parallel(f), a, b, mid - y * 10.0);
        assert!(side.2.unwrap().cross(DVec3::Y).length() < 1e-9, "{:?}", side.2);
        // Each point's foot on its line, along z from the point.
        let (t, n) = linear_axes(&flat(&f), up.0, sa, sb, up.2);
        let per = offset_per(t, n);
        for q in [sa, sb] {
            let foot = q + n * (up.1 - (q - mid).dot(per));
            assert!((foot - q).perp_dot(on_paper(&flat(&f), DVec3::Z)).abs() < 1e-9);
            assert!((foot - (mid + n * up.1)).perp_dot(t).abs() < 1e-9);
        }
    }

    #[test]
    fn in_parallel_the_feet_are_those_of_the_sheets_directions() {
        // The construction through where lines meet gives the parallel one's feet.
        let s = Sight::parallel(Frame::of(Direction::Iso));
        let (a, b) = (DVec3::new(0.0, 0.0, 20.0), DVec3::new(20.0, 0.0, 20.0));
        let (sa, sb) = (s.on_sheet(a), s.on_sheet(b));
        let mid = (sa + sb) / 2.0;
        let (orient, offset, across) = linear_place(&s, a, b, mid + DVec2::new(0.0, 10.0));
        let (t, n) = linear_axes(&s.local(DVec3::ZERO), orient, sa, sb, across);
        let per = offset_per(t, n);
        let (fa, fb) = linear_feet(&s, orient, a, b, offset, across);
        for (q, foot) in [(sa, fa), (sb, fb)] {
            assert!(foot.distance(q + n * (offset - (q - mid).dot(per))) < 1e-9);
        }
    }

    /// A perspective looking at the origin from (60, -100, 50), 50 mm of paper per tangent.
    fn perspective() -> Sight {
        let eye = DVec3::new(60.0, -100.0, 50.0);
        Sight::perspective(Frame::looking(-eye, DVec3::Z), eye, 50.0)
    }

    #[test]
    fn a_perspective_maps_as_its_lines_do() {
        let s = perspective();
        assert!(s.oblique() && s.seen(DVec3::ZERO) && !s.seen(DVec3::new(120.0, -200.0, 100.0)));
        // Its axis at the frame's middle; a point at a tangent off it, 50 mm per tangent.
        assert!(s.on_sheet(DVec3::ZERO).length() < 1e-9);
        let (eye, f) = (DVec3::new(60.0, -100.0, 50.0), s.frame);
        let d = (DVec3::ZERO - eye).length();
        assert!((s.on_sheet(eye + f.forward * d + f.right * d * 0.2).x - 10.0).abs() < 1e-9);
        // Its local directions: the derivative there, over the scale there.
        let p = DVec3::new(20.0, 10.0, 5.0);
        let l = s.local(p);
        for v in [DVec3::X, DVec3::Y, DVec3::Z] {
            let h = 1e-5;
            let num = (s.on_sheet(p + v * h) - s.on_sheet(p - v * h)) / (2.0 * h) / s.per_mm(p);
            assert!(num.distance(on_paper(&l, v)) < 1e-6, "{v}: {num} {}", on_paper(&l, v));
        }
    }

    #[test]
    fn a_perspective_dimension_goes_along_the_models_axis_as_it_vanishes() {
        // A 20 mm cube's top front edge, along x, pulled up the sheet.
        let s = perspective();
        let (a, b) = (DVec3::new(0.0, 0.0, 20.0), DVec3::new(20.0, 0.0, 20.0));
        let mid = s.on_sheet((a + b) / 2.0);
        let p = mid + DVec2::new(0.0, 6.0);
        let (orient, offset, across) = linear_place(&s, a, b, p);
        assert_eq!(orient, Orient::X);
        assert!(across.unwrap().cross(DVec3::Z).length() < 1e-9, "{across:?}");
        assert!((linear_value(&s.local((a + b) / 2.0), orient, b - a) - 20.0).abs() < 1e-9);
        let (fa, fb) = linear_feet(&s, orient, a, b, offset, across);
        // Its line through the pointer, towards where the lines along x meet…
        let vx = s.toward(DVec3::X);
        let vx = vx.truncate() / vx.z;
        assert!((fb - fa).normalize().perp_dot((vx - fa).normalize()).abs() < 1e-9);
        assert!((p - fa).normalize().perp_dot((fb - fa).normalize()).abs() < 1e-9, "through the pointer");
        // …each extension line along z from its point: the image of a line along z.
        for (q, foot) in [(a, fa), (b, fb)] {
            let (sq, up) = (s.on_sheet(q), s.on_sheet(q + DVec3::Z * 10.0));
            assert!((foot - sq).normalize().perp_dot((up - sq).normalize()).abs() < 1e-9);
        }
    }

    #[test]
    fn a_view_along_an_axis_keeps_the_sheets_directions() {
        let f = Frame::of(Direction::Front);
        let (a, b) = (DVec3::ZERO, DVec3::new(20.0, 5.0, 10.0));
        let (orient, offset, across) = linear_place(&Sight::parallel(f), a, b, DVec2::new(10.0, 30.0));
        assert_eq!((orient, across), (Orient::Horizontal, None));
        assert!((offset - 25.0).abs() < 1e-9);
        assert_eq!(linear_place(&Sight::parallel(f), a, b, DVec2::new(40.0, 5.0)).0, Orient::Vertical);
        assert_eq!(linear_place(&Sight::parallel(f), a, b, DVec2::new(8.0, 3.0)).0, Orient::Aligned);
        // As the view shows them: the depth left out.
        assert!((linear_value(&flat(&f), Orient::Aligned, b - a) - 500f64.sqrt()).abs() < 1e-9);
    }

    #[test]
    fn an_iso_view_measures_angles_in_the_model() {
        // Two edges of a cube's corner: 90° in the model, 120° on the sheet.
        let sweep = 120f64.to_radians();
        assert!((angle_value(Frame::of(Direction::Iso).oblique(), sweep, DVec3::X, DVec3::Y) - 90.0).abs() < 1e-9);
        assert!((angle_value(Frame::of(Direction::Top).oblique(), sweep, DVec3::X, DVec3::Y) - 120.0).abs() < 1e-9);
    }

    #[test]
    fn a_point_to_an_edge_measures_to_its_line() {
        let edge = |a: DVec3, b: DVec3| Some(Found::Edge(EdgeShape::Line { a, b }));
        let (iso, front) = (Sight::parallel(Frame::of(Direction::Iso)), Sight::parallel(Frame::of(Direction::Front)));
        // The foot past the edge's start: the edge extended to it.
        let p = Some(Found::Point(DVec3::new(0.0, 0.0, 20.0)));
        let e = edge(DVec3::new(10.0, 0.0, 0.0), DVec3::new(30.0, 0.0, 0.0));
        let ends = linear_ends(&iso, p, e, DVec3::ZERO, DVec3::ZERO);
        assert!(ends.b.distance(DVec3::ZERO) < 1e-9);
        assert_eq!(ends.extended, vec![(DVec3::new(10.0, 0.0, 0.0), ends.b)]);
        assert!((linear_value(&iso.local(DVec3::ZERO), Orient::Aligned, ends.b - ends.a) - 20.0).abs() < 1e-9);
        // Either way round.
        let back = linear_ends(&iso, e, p, DVec3::ZERO, DVec3::ZERO);
        assert_eq!((back.a, back.b), (ends.b, ends.a));
        // A point in depth: across the edge as the face view shows it; in the model, oblique.
        let deep = Some(Found::Point(DVec3::new(15.0, 5.0, 20.0)));
        let ends = linear_ends(&front, deep, e, DVec3::ZERO, DVec3::ZERO);
        assert!(ends.extended.is_empty());
        assert!((linear_value(&front.local(DVec3::ZERO), Orient::Aligned, ends.b - ends.a) - 20.0).abs() < 1e-9);
        let ends = linear_ends(&iso, deep, e, DVec3::ZERO, DVec3::ZERO);
        assert!((linear_value(&iso.local(DVec3::ZERO), Orient::Aligned, ends.b - ends.a) - 425f64.sqrt()).abs() < 1e-9);
    }

    #[test]
    fn two_parallel_edges_measure_where_they_run_beside_each_other() {
        let edge = |a: DVec3, b: DVec3| Some(Found::Edge(EdgeShape::Line { a, b }));
        let f = Sight::parallel(Frame::of(Direction::Front));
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

    /// A vertical dimension `len` mm long from the origin up, its text `text`, laid out.
    fn vertical(len: f64, text: &str, place: DimPlace, arrows: DimArrows) -> DimShape {
        let anchor = Anchor { path: Vec::new(), part: crate::Id(1), entity: crate::Entity::Vertex, names: Vec::new(), at: DVec3::ZERO };
        let kind = DimKind::Linear { a: anchor.clone(), b: anchor, orient: Orient::Vertical, offset: 0.0, across: None, diameter: false };
        let dim = Dimension { place, arrows, ..Dimension::new(crate::Id(2), kind) };
        let mut s = DimShape { text: text.into(), text_mm: crate::DIM_TEXT_MM, ..DimShape::default() };
        // Picked top first: the reading order goes up all the same.
        linear_drawn(&mut s, DVec2::new(0.0, len), DVec2::ZERO, DVec2::Y, &dim, 1.0);
        s
    }

    #[test]
    fn a_long_dimension_has_its_text_between_its_arrows() {
        let s = vertical(40.0, "~ 185", DimPlace::Auto, DimArrows::Auto);
        assert!((s.text_at.y - 20.0).abs() < 1e-9 && s.text_at.x < 0.0, "{:?}", s.text_at);
        // Inside: the bottom arrow points down at its foot, the line between the feet.
        assert!(s.arrows[0][1].y > 0.0);
        assert_eq!(s.lines, vec![[DVec2::ZERO, DVec2::new(0.0, 40.0)]]);
    }

    #[test]
    fn a_short_dimension_turns_its_arrows_out_and_writes_after_them() {
        // 185 mm at 1:50: 3.7 mm of paper, less than its two arrows.
        let s = vertical(3.7, "~ 185", DimPlace::Auto, DimArrows::Auto);
        // Outside: the bottom arrow below its foot, pointing up.
        let [tip, a, _] = s.arrows[0];
        assert_eq!(tip, DVec2::ZERO);
        assert!(a.y < 0.0);
        // The text past the top arrow, in reading order (up), the line under it.
        let w = text_width("~ 185", crate::DIM_TEXT_MM);
        assert!(s.text_at.y - w / 2.0 > 3.7 + ARROW_MM, "{:?}", s.text_at);
        let [lo, hi] = s.lines[0];
        assert!(lo.y < -ARROW_MM && hi.y > s.text_at.y + w / 2.0);
    }

    #[test]
    fn arrows_inside_with_no_room_for_the_text_write_it_after() {
        let s = vertical(8.0, "~ 185", DimPlace::Auto, DimArrows::Auto);
        assert!(s.arrows[0][1].y > 0.0, "the arrows fit inside");
        assert!(s.text_at.y > 8.0);
    }

    #[test]
    fn a_dimension_says_where_its_text_and_arrows_go() {
        let s = vertical(40.0, "~ 185", DimPlace::Before, DimArrows::Outside);
        assert!(s.text_at.y < -ARROW_MM);
        assert!(s.arrows[0][1].y < 0.0);
        let s = vertical(3.7, "~ 185", DimPlace::Middle, DimArrows::Inside);
        assert!((s.text_at.y - 1.85).abs() < 1e-9);
        assert!(s.arrows[0][1].y > 0.0);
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
        let text = |legs, corner| chamfer_text(&crate::ChamferSize { legs, corner }, len);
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
