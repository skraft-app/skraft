//! « Mesurer un angle » (docs/tools/measure-angle.md): click two of a straight edge (a guide,
//! an axis) and a planar face, or a point then one on each side; the angle shows on its arc,
//! with the one left beside it, until the next click or Esc. Nothing of it is saved. An angle
//! typed once there is a direction to start from (an edge, a point and a side) lays a guide
//! line as the arc shown turns: through the angle's vertex, in its plane, from its first side.
//! Shift held keeps the edge or the face under the cursor while a point is aimed at: the angle,
//! and the guide, are then at that point.

use glam::{DQuat, DVec2, DVec3};
use skraft_i18n::t;
use skraft_model::GuideShape;

use super::kit::again::{Made, Replays, keep_made, typed_again};
use super::kit::face::{Face, plane_at};
use super::kit::guides::{add_guide, offset_plane};
use super::kit::protractor::{protractor_ink, protractor_radius};
use super::{Command, Cx, DragClicks, INK, MAGENTA, Preview, TipKind, Tool, ToolInput, ToolKind, translucent};
use crate::draw::{Brush, Drawer, Drawing, Pen};
use crate::guides::visible_line;
use crate::infer::{Curve, InferKind, Inference};
use crate::scene::Hit;
use crate::vcb::{self, Vcb, VcbKind, VcbValue};

/// Directions closer than this are parallel (the sine of their angle).
const PARALLEL: f64 = 1e-9;
/// A direction this close to a plane lies in it (the sine of their angle).
const IN_PLANE: f64 = 1e-6;
/// Points closer than this are one (mm).
const SAME: f64 = 1e-3;
/// An arc's chords (radians).
const STEP: f64 = 0.05;
/// How far a side is drawn, and where the label is written past the arc (in its radii).
const SIDE: f64 = 1.2;
const LABEL: (f64, f64) = (1.05, 1.75);
/// The arc of the angle left, in the other's radii, and how faint it is.
const LEFT_RADIUS: f64 = 0.7;
const LEFT_ALPHA: f32 = 0.5;

// ---- the angle --------------------------------------------------------------------------------

/// An angle read: from the side `u` about `axis` (world, unit vectors).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Reading {
    /// Where its sides meet.
    vertex: DVec3,
    /// Where it is drawn while its vertex is out of sight: on what was clicked first.
    near: DVec3,
    /// The second line's nearest point, when it passes off the vertex.
    off: Option<DVec3>,
    u: DVec3,
    axis: DVec3,
    angle: f64,
    /// The one left: to the flat angle, to the whole turn past it. None where it says nothing
    /// (an edge on a face, nothing to read, two equal ones).
    left: Option<f64>,
}

impl Reading {
    fn new(vertex: DVec3, u: DVec3, axis: DVec3, angle: f64) -> Self {
        use std::f64::consts::{PI, TAU};
        let left = if angle > PI { TAU - angle } else { PI - angle };
        let told = angle > PARALLEL && left > PARALLEL && (left - angle).abs() > 1e-6;
        Reading { vertex, near: vertex, off: None, u, axis, angle, left: told.then_some(left) }
    }

    /// From `u` to `v` (unit), at most a half turn.
    fn between(vertex: DVec3, u: DVec3, v: DVec3) -> Self {
        let n = u.cross(v);
        Self::new(vertex, u, n.try_normalize().unwrap_or_else(|| u.any_orthonormal_vector()), n.length().atan2(u.dot(v)))
    }

    fn parallel(at: DVec3, u: DVec3) -> Self {
        Self::between(at, u, u)
    }

    /// The direction at `a` from its first side.
    fn at(&self, a: f64) -> DVec3 {
        DQuat::from_axis_angle(self.axis, a) * self.u
    }

    /// The guide at `angle` from its first side, turning as it does; none when its sides give
    /// no plane (along one line).
    fn guide(&self, angle: f64) -> Option<GuideShape> {
        (self.angle.sin().abs() > PARALLEL).then(|| GuideShape::Line { origin: self.vertex, dir: self.at(angle) })
    }

    /// Its vertex put at the point `pin` aimed at, if any: its sides the same.
    fn pinned(self, pin: Option<DVec3>) -> Self {
        pin.map_or(self, |p| Reading { vertex: p, near: p, off: None, ..self })
    }

    /// Drawn at `at` while its vertex is out of sight.
    fn near(self, at: DVec3) -> Self {
        Reading { near: at, ..self }
    }

    /// Where it is drawn in the view as it is now: at its vertex, unless that is out of the part
    /// of the view the panels leave.
    fn center(&self, cx: &Cx<'_>) -> DVec3 {
        let (lo, hi) = cx.free_area;
        let seen = cx.camera.project(self.vertex, cx.size).is_some_and(|p| p.cmpge(lo).all() && p.cmple(hi).all());
        if seen { self.vertex } else { self.near }
    }
}

/// `d` or its opposite: the one going the way of `to`.
fn towards(d: DVec3, to: DVec3) -> DVec3 {
    if d.dot(to) < -1e-9 { -d } else { d }
}

/// Between two lines, on the side each was clicked from where they meet; lines that do not
/// meet, between their directions, where the first passes nearest the second: a place the lines
/// give, not the click.
fn of_lines((p, d): (DVec3, DVec3), (q, e): (DVec3, DVec3)) -> Reading {
    let Some((c, c2)) = crate::segment::lines_nearest((p, d), (q, e), PARALLEL) else {
        return Reading::parallel(p, d);
    };
    let off = (c.distance(c2) >= SAME).then_some(c2);
    Reading { off, ..Reading::between(c, towards(d, p - c), towards(e, q - c2)) }
}

/// Between a line and a plane (a point, its unit normal): at most a right angle.
fn of_line_and_plane((p, d): (DVec3, DVec3), (o, n): (DVec3, DVec3)) -> Reading {
    let s = d.dot(n);
    if s.abs() < PARALLEL {
        return Reading::parallel(p, d);
    }
    let c = p + d * ((o - p).dot(n) / s);
    let u = towards(d, p - c);
    let v = (u - n * u.dot(n)).try_normalize().unwrap_or_else(|| n.any_orthonormal_vector());
    Reading { left: None, ..Reading::between(c, u, v) }
}

/// Between two planes, each on the side of where they meet it was clicked.
fn of_planes((p, n): (DVec3, DVec3), (q, m): (DVec3, DVec3)) -> Reading {
    let e = n.cross(m);
    let Some(e) = e.try_normalize().filter(|_| e.length() >= PARALLEL) else {
        return Reading::parallel(p, n.any_orthonormal_vector());
    };
    // In each plane, square to their line; where that meets the line.
    let (a, b) = (n.cross(e), m.cross(e));
    let c = p + a * ((q - p).dot(m) / a.dot(m));
    let c2 = q + b * ((p - q).dot(n) / b.dot(n));
    // The same all along their line: by the cursor, on the second.
    Reading::between(c2, towards(a, p - c), towards(b, q - c2))
}

// ---- what is clicked --------------------------------------------------------------------------

/// An edge or a face aimed at.
#[derive(Clone, Debug)]
enum Aim {
    /// A straight edge, a guide line, an axis as drawn: the point aimed at on it, its
    /// direction (unit).
    Line {
        at: DVec3,
        dir: DVec3,
        curve: Curve,
    },
    Face(Box<FaceAim>),
    /// A side of an angle from a point clicked: that point, the way to the next.
    Side {
        at: DVec3,
        dir: DVec3,
        to: DVec3,
    },
}

#[derive(Clone, Debug)]
struct FaceAim {
    hit: Hit,
    face: Face,
    /// Its normal out of the material (`face`'s is towards the eye).
    out: DVec3,
}

impl FaceAim {
    fn at(cx: &Cx<'_>, hit: &Hit) -> Option<Self> {
        let face = Face::at(cx.scene, hit)?;
        // The mesh's triangles turn outwards, inwards once mirrored.
        let mirrored = cx.scene.inferable_at(hit)?.0.matrix3.determinant() < 0.0;
        let turned: DVec3 = face.triangles().iter().map(|[a, b, c]| (*b - *a).cross(*c - *a)).sum();
        let outwards = (turned.dot(face.normal) < 0.0) == mirrored;
        let out = if outwards { face.normal } else { -face.normal };
        Some(FaceAim { hit: hit.clone(), face, out })
    }

    fn plane(&self) -> (DVec3, DVec3) {
        (self.hit.point, self.face.normal)
    }

    /// Both of one solid.
    fn beside(&self, o: &FaceAim) -> bool {
        self.hit.path == o.hit.path && self.hit.piece == o.hit.piece
    }

    /// The angle of the material between two faces of a solid that share a straight edge: more
    /// than a half turn in a hollow.
    fn material(&self, o: &FaceAim) -> Option<Reading> {
        if !self.beside(o) {
            return None;
        }
        let same = |p: DVec3, q: DVec3| p.distance(q) < SAME;
        let (a, b) = *(self.face.sides.iter())
            .find(|(a, b)| o.face.sides.iter().any(|(c, d)| (same(*a, *c) && same(*b, *d)) || (same(*a, *d) && same(*b, *c))))?;
        let (u, v) = (self.face.inwards(a, b)?, o.face.inwards(a, b)?);
        // Turning from the first face into the material.
        let axis = u.cross(-self.out).try_normalize()?;
        let angle = axis.dot(u.cross(v)).atan2(u.dot(v)).rem_euclid(std::f64::consts::TAU);
        // The same all along the edge: by the cursor, on the second face.
        let center = a + (b - a) * crate::segment::nearest_3d(o.hit.point, a, b).0;
        Some(Reading::new(center, u, axis, angle))
    }

    /// The angle between two faces that touch, of two solids or along a part of a side only: on
    /// the line where their planes meet, where both are, as near the cursor (on the second) as can be.
    /// On the sides their normals look to, the ones seen, else on those clicked.
    fn touching(&self, o: &FaceAim) -> Option<Reading> {
        let ((p, n), (q, m)) = (self.plane(), o.plane());
        let e = n.cross(m);
        let e = e.try_normalize().filter(|_| e.length() >= PARALLEL)?;
        let (a, b) = (n.cross(e), m.cross(e));
        let c = p + a * ((q - p).dot(m) / a.dot(m));
        let cursor = (q - c).dot(e);
        let seen = (towards(a, o.out), towards(b, self.out));
        let clicked = (towards(a, p - c), towards(b, q - c));
        [seen, clicked, (-seen.0, seen.1), (seen.0, -seen.1), (-seen.0, -seen.1)].into_iter().find_map(|(a, b)| {
            let (on, other) = (self.face.along(c, e, a), o.face.along(c, e, b));
            let both = on.iter().flat_map(|s| other.iter().map(move |r| (s.0.max(r.0), s.1.min(r.1)))).filter(|(lo, hi)| hi - lo > SAME);
            let t = both.map(|(lo, hi)| cursor.clamp(lo, hi)).min_by(|t, u| (t - cursor).abs().total_cmp(&(u - cursor).abs()))?;
            Some(Reading::between(c + e * t, a, b))
        })
    }
}

impl Aim {
    /// The point aimed at.
    fn point(&self) -> DVec3 {
        match self {
            Aim::Line { at, .. } | Aim::Side { at, .. } => *at,
            Aim::Face(f) => f.hit.point,
        }
    }

    /// The edge, else the planar face, under `px`, `inf` what is inferred there.
    fn under(cx: &Cx<'_>, px: DVec2, inf: Option<&Inference>) -> Option<Aim> {
        if let Some(curve) = cx.straight_at(px) {
            let (origin, dir) = match &curve {
                Curve::Segment(a, b) => (*a, (*b - *a).try_normalize()?),
                Curve::Guide(GuideShape::Line { origin, dir }) => (*origin, dir.normalize()),
                Curve::Axis { origin, dir } => (*origin, *dir),
                _ => return None,
            };
            // The point inferred when it is on it (its middle, a third), else the nearest.
            let on = |p: &DVec3| (*p - origin).cross(dir).length() < SAME;
            let at = inf.map(|i| i.point).filter(on).unwrap_or_else(|| cx.ray(px).closest_on_line(origin, dir));
            return Some(Aim::Line { at, dir, curve });
        }
        Some(Aim::Face(Box::new(FaceAim::at(cx, inf?.hit.as_ref()?)?)))
    }

    /// The angle from it to `o`; none when they are one and the same.
    fn to(&self, o: &Aim) -> Option<Reading> {
        Some(match (self, o) {
            (Aim::Face(f), Aim::Face(g)) => {
                if f.beside(g) && f.hit.face == g.hit.face {
                    return None;
                }
                f.material(g).or_else(|| f.touching(g)).unwrap_or_else(|| of_planes(f.plane(), g.plane()))
            }
            (Aim::Face(f), Aim::Line { at, dir, .. } | Aim::Side { at, dir, .. })
            | (Aim::Line { at, dir, .. } | Aim::Side { at, dir, .. }, Aim::Face(f)) => of_line_and_plane((*at, *dir), f.plane()),
            (
                Aim::Line { at: p, dir: d, .. } | Aim::Side { at: p, dir: d, .. },
                Aim::Line { at: q, dir: e, .. } | Aim::Side { at: q, dir: e, .. },
            ) => {
                if d.cross(*e).length() < PARALLEL && (*q - *p).cross(*d).length() < SAME {
                    return None;
                }
                of_lines((*p, *d), (*q, *e))
            }
        })
    }

    fn draw(&self, d: &mut Drawer<'_>, cx: &Cx<'_>) {
        match self {
            Aim::Line { curve, .. } => super::draw_aimed(d, curve, cx),
            Aim::Face(f) => {
                let triangles: Vec<DVec3> = f.face.triangles().iter().flatten().copied().collect();
                // In the scene: what stands before the face hides it.
                d.brush(Brush::new(translucent(MAGENTA, 0.2))).fill_triangles(&triangles);
            }
            Aim::Side { at, to, .. } => {
                d.pen(Pen::dimension(INK)).line(*at, *to);
                d.mark(*at);
            }
        }
    }
}

// ---- the tool ---------------------------------------------------------------------------------

/// Where a guide typed starts: through `at`, from `dir`, in the plane of normal `normal` unless
/// the cursor is on a face holding `dir`. `sided`: `dir` is the way of a side, not an edge's,
/// which goes both ways.
#[derive(Clone, Copy, Debug)]
struct Base {
    at: DVec3,
    dir: DVec3,
    normal: DVec3,
    sided: bool,
}

impl Base {
    /// From `dir` at the point `inf` clicked: in the planar face clicked when it holds it.
    fn new(cx: &Cx<'_>, inf: &Inference, at: DVec3, dir: DVec3, sided: bool) -> Option<Self> {
        let normal = face_holding(cx, inf, dir).or_else(|| offset_plane(cx, inf, dir).map(|(_, n)| n))?;
        // Level, or upright: square to the direction, which may lean.
        let normal = (normal - dir * normal.dot(dir)).try_normalize()?;
        Some(Base { at, dir, normal, sided })
    }

    /// Its direction, an edge's on the side of `p`.
    fn way(&self, p: Option<DVec3>) -> DVec3 {
        match p {
            Some(p) if !self.sided => towards(self.dir, p - self.at),
            _ => self.dir,
        }
    }

    /// The guide at `angle` from it, on the side of `p` in the plane of normal `n`.
    fn guide(&self, angle: f64, n: DVec3, p: Option<DVec3>) -> GuideShape {
        let way = self.way(p);
        let side = if p.is_some_and(|p| n.cross(way).dot(p - self.at) < -SAME) { -1.0 } else { 1.0 };
        GuideShape::Line { origin: self.at, dir: DQuat::from_axis_angle(n, side * angle) * way }
    }
}

/// The normal of the planar face under the cursor at `inf`, when `dir` lies in it.
fn face_holding(cx: &Cx<'_>, inf: &Inference, dir: DVec3) -> Option<DVec3> {
    let (_, n) = plane_at(cx.scene, inf.hit.as_ref()?)?;
    (n.dot(dir).abs() < IN_PLANE).then_some(n)
}

/// What was clicked first, and where a guide typed starts (a face gives none).
#[derive(Clone, Debug)]
struct First {
    aim: Aim,
    base: Option<Base>,
    /// The point aimed at while Shift kept it: the angle's vertex.
    pin: Option<DVec3>,
}

/// What the cursor gives.
#[derive(Clone, Debug, Default)]
struct Hover {
    inference: Option<Inference>,
    aim: Option<Aim>,
    /// The point aimed at while Shift keeps `aim`.
    pin: Option<DVec3>,
    reading: Option<Reading>,
    /// A curved face and nothing else there: no angle to read, said at once.
    curved: bool,
    /// The plane a guide typed would be in (its normal), and the cursor on it.
    normal: Option<DVec3>,
    on_plane: Option<DVec3>,
}

#[derive(Clone, Debug, Default)]
enum State {
    #[default]
    Idle,
    /// A point clicked: a side of the angle next.
    Vertex(DVec3),
    /// The second edge or face next, or the other side.
    Second(Box<First>),
    /// The angle measured, shown until the next click: what was clicked, as it was.
    Shown(Box<First>, Box<Hover>),
}

/// A guide laid: the step it ended, and the angle typed.
#[derive(Clone)]
pub(in crate::tools) struct Laid {
    state: State,
    hover: Hover,
    angle: f64,
}

#[derive(Default)]
pub struct MeasureAngleTool {
    state: State,
    hover: Hover,
    /// The edge or face Shift keeps, as it was aimed at (where says on which side).
    kept: Option<Aim>,
    /// What Shift kept was clicked: it keeps nothing more until released.
    spent: bool,
    /// The guide laid: this tool is then the previous one, taking the angle typed after it
    /// (docs/tools/interaction.md#the-previous-tool).
    done: Option<Made<Laid>>,
}

impl MeasureAngleTool {
    /// What Shift keeps, from what the cursor last gave: the first edge or face met once it is
    /// down, until it is released or that is clicked.
    fn keep(&mut self, cx: &Cx<'_>) {
        // A side is a point's: Shift holds the line it is inferred on, as everywhere.
        let takes = match &self.state {
            State::Vertex(_) => false,
            State::Second(first) => !matches!(first.aim, Aim::Side { .. }),
            State::Idle | State::Shown(..) => true,
        };
        if !cx.shift_down {
            (self.kept, self.spent) = (None, false);
        } else if self.kept.is_none() && !self.spent && takes {
            self.kept = self.hover.aim.clone();
        }
    }

    /// What the cursor gives at `px`.
    fn hovered(&self, cx: &Cx<'_>, px: DVec2) -> Hover {
        match &self.state {
            State::Idle | State::Shown(..) => {
                let inference = cx.infer(px, |_| true, None);
                if let Some(kept) = &self.kept {
                    return Hover { pin: place(inference.as_ref()), aim: Some(kept.clone()), inference, ..Default::default() };
                }
                let point = inference.as_ref().is_some_and(is_vertex);
                let aim = if point { None } else { Aim::under(cx, px, inference.as_ref()) };
                let curved = !point && aim.is_none() && on_curved(cx, inference.as_ref());
                Hover { inference, aim, curved, ..Default::default() }
            }
            State::Vertex(at) => Hover { inference: cx.infer_from(px, |_| true, None, *at, cx.lock()), ..Default::default() },
            State::Second(first) => second(cx, px, first, self.kept.as_ref()),
        }
    }

    fn click(&mut self, cx: &Cx<'_>, px: DVec2) -> Vec<Command> {
        let hover = self.hovered(cx, px);
        let refused = |say: String| vec![super::refuse(say)];
        match std::mem::take(&mut self.state) {
            State::Idle | State::Shown(..) => match (&hover.aim, &hover.inference) {
                (Some(aim), inf) => {
                    let base = match (aim, inf) {
                        (Aim::Line { at, dir, .. }, Some(inf)) => Base::new(cx, inf, hover.pin.unwrap_or(*at), *dir, false),
                        _ => None,
                    };
                    self.state = State::Second(Box::new(First { aim: aim.clone(), base, pin: hover.pin }));
                }
                (None, Some(inf)) if inf.kind.is_place() => self.state = State::Vertex(inf.point),
                _ => {
                    self.hover = hover;
                    let curved = self.hover.curved;
                    return refused(if curved { t!("tool.measure_angle.say.curved") } else { t!("tool.measure_angle.say.nothing") });
                }
            },
            State::Vertex(at) => {
                let side = hover
                    .inference
                    .as_ref()
                    .and_then(|i| Some((i, (i.point - at).try_normalize().filter(|_| i.point.distance(at) > SAME)?)));
                let Some((inf, dir)) = side else {
                    self.state = State::Vertex(at);
                    return refused(t!("tool.measure_angle.say.too_close"));
                };
                let base = Base::new(cx, inf, at, dir, true);
                self.state = State::Second(Box::new(First { aim: Aim::Side { at, dir, to: inf.point }, base, pin: None }));
            }
            State::Second(first) => {
                if hover.reading.is_none() {
                    let sided = matches!(first.aim, Aim::Side { .. });
                    self.state = State::Second(first);
                    if hover.curved {
                        return refused(t!("tool.measure_angle.say.curved"));
                    }
                    return refused(if sided { t!("tool.measure_angle.say.too_close") } else { t!("tool.measure_angle.say.same") });
                }
                self.state = State::Shown(first, Box::new(hover));
            }
        }
        self.spent |= self.kept.take().is_some();
        self.hover = self.hovered(cx, px);
        vec![]
    }

    /// The guide at the `angle` typed.
    fn lay(&mut self, cx: &Cx<'_>, angle: f64) -> Vec<Command> {
        let (first, hover) = match &self.state {
            State::Second(first) => (first, &self.hover),
            State::Shown(first, hover) => (first, &**hover),
            _ => return vec![],
        };
        let Some(base) = first.base else {
            return vec![super::refuse(t!("tool.measure_angle.say.no_direction"))];
        };
        // As the arc shown turns; without one, from the edge in the plane it is clicked in.
        let shown = hover.reading.as_ref().and_then(|r| r.guide(angle));
        let shape = shown.unwrap_or_else(|| base.guide(angle, hover.normal.unwrap_or(base.normal), hover.on_plane));
        let laid = Laid { state: self.state.clone(), hover: self.hover.clone(), angle };
        self.reset();
        keep_made(vec![Command::Apply(add_guide(cx, shape))], Some(laid), &mut self.done)
    }

    /// What was clicked first.
    fn first(&self) -> Option<&First> {
        match &self.state {
            State::Second(first) | State::Shown(first, _) => Some(first),
            State::Idle | State::Vertex(_) => None,
        }
    }

    /// What is read now: under the cursor, else as measured.
    fn reading(&self) -> Option<&Reading> {
        match &self.state {
            State::Shown(_, h) => h.reading.as_ref(),
            _ => self.hover.reading.as_ref(),
        }
    }
}

/// Is a curved face under the cursor?
fn on_curved(cx: &Cx<'_>, i: Option<&Inference>) -> bool {
    i.and_then(|i| i.hit.as_ref()).is_some_and(|h| plane_at(cx.scene, h).is_none())
}

/// The point inferred, when it is a place by itself.
fn place(i: Option<&Inference>) -> Option<DVec3> {
    i.filter(|i| i.kind.is_place()).map(|i| i.point)
}

/// Is the point inferred taken for itself? An edge's middle or third is that edge.
fn is_vertex(i: &Inference) -> bool {
    i.kind.is_place() && !matches!(i.kind, InferKind::Midpoint | InferKind::Third)
}

/// What the cursor gives at `px`, `first` clicked: the angle to the edge or the face there; from
/// an edge, to a point inferred, and elsewhere to the cursor in the guide's plane; from a side, to
/// the point inferred. The inference is given only when the angle goes to it.
fn second(cx: &Cx<'_>, px: DVec2, first: &First, kept: Option<&Aim>) -> Hover {
    let inference = cx.infer(px, |_| true, None);
    let read = |aim: &Aim, pin: Option<DVec3>| first.aim.to(aim).map(|r| r.pinned(pin.or(first.pin)).near(first.aim.point()));
    if let Some(kept) = kept {
        let pin = place(inference.as_ref());
        let inference = inference.filter(|_| pin.is_some());
        return Hover { reading: read(kept, pin), aim: Some(kept.clone()), pin, inference, ..Default::default() };
    }
    let Some(base) = first.base else {
        let aim = Aim::under(cx, px, inference.as_ref());
        let reading = aim.as_ref().and_then(|a| read(a, None));
        let curved = aim.is_none() && on_curved(cx, inference.as_ref());
        return Hover { aim, reading, curved, ..Default::default() };
    };
    let normal = inference.as_ref().and_then(|i| face_holding(cx, i, base.dir)).unwrap_or(base.normal);
    let flat = |p: DVec3| p - normal * (p - base.at).dot(normal);
    let on_plane = cx.ray(px).hit_plane(base.at, normal);
    let to = |p: DVec3| {
        let v = (p - base.at).try_normalize().filter(|_| p.distance(base.at) > SAME)?;
        Some(Reading::between(base.at, base.way(Some(p)), v))
    };
    if base.sided {
        let inference = cx.infer_from(px, |_| true, Some((base.at, normal)), base.at, cx.lock());
        let p = inference.as_ref().map(|i| i.point);
        return Hover { reading: p.and_then(to), on_plane: p.map(flat), normal: Some(normal), inference, ..Default::default() };
    }
    // A point off the edge: the angle goes to it.
    if let Some(i) = inference.as_ref().filter(|i| is_vertex(i) && (i.point - base.at).cross(base.dir).length() > SAME) {
        let p = i.point;
        return Hover { reading: to(p), on_plane: Some(flat(p)), normal: Some(normal), inference, ..Default::default() };
    }
    // The face the edge lies in measures nothing with it: the cursor on it does.
    let aim = Aim::under(cx, px, inference.as_ref())
        .filter(|a| !matches!(a, Aim::Face(f) if f.face.normal.dot(base.dir).abs() < IN_PLANE && (first.aim.point() - f.face.point).dot(f.face.normal).abs() < SAME));
    if let Some(aim) = aim {
        let reading = read(&aim, None);
        return Hover { aim: Some(aim), reading, normal: Some(normal), on_plane, ..Default::default() };
    }
    if on_curved(cx, inference.as_ref()) {
        return Hover { curved: true, normal: Some(normal), on_plane, ..Default::default() };
    }
    let inference = cx.infer_in_plane(px, |_| true, (base.at, normal), base.at);
    let p = inference.as_ref().map(|i| flat(i.point)).or(on_plane);
    Hover { reading: p.and_then(to), on_plane: p, normal: Some(normal), inference, ..Default::default() }
}

/// The angle on its arc between its two sides, and the one left, fainter.
fn draw_reading(d: &mut Drawer<'_>, cx: &Cx<'_>, r: &Reading) {
    let center = r.center(cx);
    let radius = protractor_radius(cx, center);
    let label = |d: &mut Drawer<'_>, mid: f64, radius: f64, angle: f64, color: [f32; 4], slot: Option<usize>| {
        let way = r.at(mid) * radius;
        d.label(center + way * LABEL.0, center + way * LABEL.1, vcb::format_angle(angle), color, slot, false);
    };
    if r.angle <= PARALLEL {
        label(d, 0.0, radius, 0.0, INK, Some(0));
        return;
    }
    let color = protractor_ink(cx, r.axis);
    d.pen(Pen::new(color).over()).arc(center, r.axis, r.u * radius, r.angle, STEP);
    for a in [0.0, r.angle] {
        d.pen(Pen::dimension(color)).line(center, center + r.at(a) * radius * SIDE);
    }
    // To the second line, passing off the vertex: fine dots, as Rotate's to a point off its plane.
    if let Some(off) = r.off.filter(|_| center == r.vertex) {
        d.pen(Pen::new(color).width(1.0).dotted().over()).line(center, off);
    }
    // Drawn away from its vertex: fine dots to there, where a guide typed goes through.
    let away = r.vertex - center;
    if let Some((a, b)) = visible_line(cx.camera, cx.size, center, away, (0.0, 1.0)) {
        d.pen(Pen::new(color).width(1.0).dotted().over()).line(a, b);
    }
    label(d, r.angle / 2.0, radius, r.angle, color, Some(0));
    if let Some(left) = r.left {
        let faint = translucent(color, LEFT_ALPHA);
        let inner = radius * LEFT_RADIUS;
        d.pen(Pen::new(faint).over().dashed()).arc(center, r.axis, r.at(r.angle) * inner, left, STEP);
        // Its own side: the first one, run on past the vertex; in a hollow, both are drawn.
        if r.angle < std::f64::consts::PI {
            d.line(center, center - r.u * inner * SIDE);
        }
        label(d, r.angle + left / 2.0, inner, left, faint, None);
    }
}

/// An angle typed after the guide laid: laid again with it, in its place.
impl Replays for MeasureAngleTool {
    type Step = Laid;
    fn made(&mut self) -> &mut Option<Made<Laid>> {
        &mut self.done
    }
    fn resume(&mut self, step: &Laid) {
        (self.state, self.hover) = (step.state.clone(), step.hover.clone());
    }
    fn settle(&mut self) {
        self.reset();
    }
}

impl Tool for MeasureAngleTool {
    fn kind(&self) -> ToolKind {
        ToolKind::MeasureAngle
    }

    fn input(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        if let Some(out) = typed_again(self, input, cx) {
            return out;
        }
        self.keep(cx);
        match input {
            ToolInput::Hover { px } => self.hover = self.hovered(cx, *px),
            ToolInput::Click { px, .. } => return self.click(cx, *px),
            ToolInput::Value(VcbValue::Angle(a)) => return self.lay(cx, *a),
            _ => {}
        }
        vec![]
    }

    fn preview(&self, cx: &Cx<'_>) -> Preview {
        let mut drawing = Drawing::default();
        let d = &mut cx.drawer(&mut drawing);
        if let State::Vertex(at) = &self.state {
            if let Some(i) = &self.hover.inference {
                d.pen(Pen::dimension(super::guide_color(i.kind))).line(*at, i.point);
            }
            d.mark(*at);
        }
        let clicked: Vec<&Aim> = match &self.state {
            State::Idle | State::Vertex(_) => vec![],
            State::Second(first) => vec![&first.aim],
            State::Shown(first, h) => [Some(&first.aim), h.aim.as_ref()].into_iter().flatten().collect(),
        };
        // What is under the cursor, once: not over itself clicked.
        let hovered = self.hover.aim.as_ref().filter(|a| clicked.iter().all(|c| c.to(a).is_some()));
        for a in clicked.iter().copied().chain(hovered) {
            a.draw(d, cx);
        }
        // The point aimed at, and what goes through it: fine dots to the line kept.
        for (pin, aim) in [(self.hover.pin, self.hover.aim.as_ref()), (self.first().and_then(|f| f.pin), self.first().map(|f| &f.aim))] {
            let Some(pin) = pin else { continue };
            if let Some(Aim::Line { at, dir, .. }) = aim {
                let foot = *at + *dir * (pin - *at).dot(*dir);
                if foot.distance(pin) > SAME {
                    d.pen(Pen::new(MAGENTA).width(1.0).dotted().over()).line(pin, foot);
                }
            }
            d.mark(pin);
        }
        if let Some(r) = self.reading() {
            draw_reading(d, cx, r);
        }
        // On a face, or off any point while Shift keeps something, the point says nothing.
        let says = self.hover.pin.is_some() || (self.kept.is_none() && !matches!(self.hover.aim, Some(Aim::Face(_))));
        let inference = self.hover.inference.clone().filter(|_| says && !self.hover.curved);
        let mut preview = Preview { drawing, inference, ..Default::default() };
        if self.hover.curved {
            (preview.tip, preview.tip_kind) = (Some(t!("tool.measure_angle.say.curved")), TipKind::Error);
        }
        preview
    }

    fn status(&self, _: &Cx<'_>) -> String {
        if self.done.is_some() {
            return t!("tool.measure_angle.hint.again");
        }
        if self.kept.is_some() {
            return t!("tool.measure_angle.hint.kept");
        }
        let keep = |hint: String| format!("{hint} · {}", t!("tool.measure_angle.hint.keep"));
        match &self.state {
            State::Idle => keep(t!("tool.measure_angle.hint.first")),
            State::Vertex(_) => t!("tool.measure_angle.hint.side"),
            State::Second(first) if matches!(first.aim, Aim::Side { .. }) => t!("tool.measure_angle.hint.other_side"),
            State::Second(first) if first.base.is_none() => keep(t!("tool.measure_angle.hint.second_face")),
            State::Second(_) => keep(t!("tool.measure_angle.hint.second")),
            State::Shown(..) => t!("tool.measure_angle.hint.shown"),
        }
    }

    fn vcb(&self) -> Option<Vcb> {
        let angle = match (&self.done, &self.state) {
            (Some(m), _) => m.step.angle,
            (None, State::Idle | State::Vertex(_)) => return None,
            _ => self.reading().map_or(0.0, |r| r.angle),
        };
        Some(Vcb::new(t!("tool.measure_angle.vcb.angle"), VcbKind::Angle(angle)))
    }

    /// A drag measures from what it is pressed on to where it is released.
    fn drag_clicks(&self) -> DragClicks {
        if matches!(self.state, State::Idle | State::Shown(..)) { DragClicks::PressAndRelease } else { DragClicks::Release }
    }

    fn cursor(&self, _: &Cx<'_>) -> Option<super::Cursor> {
        Some(if self.hover.curved { super::Cursor::Refused } else { super::Cursor::MeasureAngle })
    }

    fn busy(&self) -> bool {
        !matches!(self.state, State::Idle)
    }

    fn leave(&mut self) {
        self.hover = Hover::default();
    }

    fn reset(&mut self) {
        self.state = State::Idle;
        self.hover = Hover::default();
        self.spent |= self.kept.take().is_some();
    }
}
