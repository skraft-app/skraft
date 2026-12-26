//! The tape measure (docs/tools/tape-measure.md): click a point, the length to the point
//! hovered shows on the segment and in the measurements box. It draws a guide of the kind the
//! option "Guide" says: Auto — parallel to a straight edge, concentric to an arc, else a
//! measure ending on a guide point; Line — parallel to a straight edge, tangent to an arc, else
//! through two points (from a vertex too; a length typed: a guide point); Circle — concentric
//! to an arc, else centred on the point clicked.
//! Where curves cross, each gives its guide, and the fallback one more: the other modifier
//! turns them over after the first click.

use super::DragClicks;
use super::kit::again::{Made, Replays, keep_made, typed_again};
use glam::{DVec2, DVec3};
use skraft_i18n::t;
use skraft_model::{GuideShape, Operation};

use super::{ALONG, Command, Cx, INK, Key, OptionChoice, OptionValue, Preview, Tool, ToolInput, ToolKind, ToolOption, alt_key};
use crate::draw::{Drawer, Drawing, Ends, Pen};
use crate::infer::{Curve, EdgeRef, InferKind, Inference};
use crate::vcb::{self, Vcb, VcbKind, VcbValue};

/// The saved choice: the kind of guide drawn (Auto unless set; a "none" saved before reads
/// Auto).
const SHAPE: &str = "guide";
const AUTO: &str = "auto";
const LINE: &str = "line";
const CIRCLE: &str = "circle";

/// Shorter than this is nothing (mm).
const MIN: f64 = 1e-6;
/// The cursor this close to the edge's line (mm) gives no side to offset a typed guide to.
const SIDE: f64 = 1e-3;

/// The kind of guide the tape draws (the option "Guide").
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    /// What the edge clicked gives: a line from a straight edge, a circle from an arc; from
    /// anything else, a measure.
    Auto,
    /// A line: parallel to a straight edge, tangent to an arc, else through two points.
    Line,
    /// A circle: concentric to an arc, else centred on the point clicked.
    Circle,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    /// Waiting for the first click.
    Idle,
    /// Measuring from a point (world): the second click or a length typed lays a guide point.
    Measure { from: DVec3 },
    /// A guide parallel to a straight edge: the point clicked on it and its direction (world,
    /// unit); the plane it is offset in when the cursor points at nothing (and the
    /// perpendicular inferred lies in), see [`offset_plane`]. Tangent to an arc there: the
    /// tangent's direction, in the arc's plane.
    Parallel { at: DVec3, dir: DVec3, plane: Option<(DVec3, DVec3)>, tangent: bool },
    /// A guide concentric to an arc: the point clicked on it, its centre, normal (unit) and
    /// radius (world). A circle centred on the point clicked is one to a circle of radius
    /// zero there.
    Concentric { at: DVec3, center: DVec3, normal: DVec3, radius: f64 },
    /// A guide line through the point clicked and the next one (world).
    Through { from: DVec3 },
}

/// A guide the first click may start, with the curve it refers to (none for the fallback).
type Start = (Option<(EdgeRef, Curve)>, State);

/// A guide laid, for a value typed after it: the step it ended, and the point the cursor gave
/// then (the side an offset goes to, the direction a guide point is measured along).
#[derive(Clone)]
pub(in crate::tools) struct Laid {
    state: State,
    hover: Option<Inference>,
}

pub struct MeasureTool {
    state: State,
    /// The point under the cursor.
    hover: Option<Inference>,
    /// The option "Guide", as last read.
    shape: Shape,
    /// The first click, kept to start over when an option changes in between.
    first: Option<Inference>,
    /// What the first click may start, each with the curve it refers to (see
    /// [`MeasureTool::starts`]); the one `state` is.
    starts: Vec<Start>,
    pick: usize,
    /// The cursor, last hovered (pixels): the point again when the guide changes.
    px: Option<DVec2>,
    /// An option changed in between: start over from the first click at the next input.
    restart: bool,
    /// The guide laid: this tool is then the previous one, taking the value typed after it
    /// (docs/tools/interaction.md#the-previous-tool).
    done: Option<Made<Laid>>,
}

impl Default for MeasureTool {
    fn default() -> Self {
        MeasureTool {
            state: State::Idle,
            hover: None,
            shape: Shape::Auto,
            first: None,
            starts: Vec::new(),
            pick: 0,
            px: None,
            restart: false,
            done: None,
        }
    }
}

/// The kind of guide (the saved choice, Auto by default).
fn shape_of(cx: &Cx<'_>) -> Shape {
    shape_from(cx.choice(SHAPE).unwrap_or(AUTO))
}

fn shape_value(shape: Shape) -> &'static str {
    match shape {
        Shape::Auto => AUTO,
        Shape::Line => LINE,
        Shape::Circle => CIRCLE,
    }
}

fn shape_from(value: &str) -> Shape {
    match value {
        LINE => Shape::Line,
        CIRCLE => Shape::Circle,
        _ => Shape::Auto,
    }
}

impl MeasureTool {
    /// Takes the kind of guide `shape`.
    fn set_shape(&mut self, shape: Shape) {
        self.shape = shape;
    }

    /// The point the cursor gives at `px`, lines inferred from the first point.
    fn infer(&self, cx: &Cx<'_>, px: DVec2) -> Option<Inference> {
        match self.state {
            State::Idle => cx.infer(px, |_| true, None),
            State::Measure { from } | State::Through { from } => cx.infer_from(px, |_| true, None, from, cx.lock()),
            State::Parallel { at, plane, .. } => cx.infer_from(px, |_| true, plane, at, cx.lock()),
            State::Concentric { at, center, normal, .. } => {
                cx.infer_from(px, |_| true, Some((center, normal)), at, cx.lock()).map(|mut i| {
                    // Anywhere off the arc's plane: the point on the plane under the cursor.
                    if !i.kind.is_feature()
                        && let Some(p) = cx.ray(px).hit_plane(center, normal)
                    {
                        i.point = p;
                    }
                    i
                })
            }
        }
    }

    /// What the first click at `inf` may start, each with the curve it refers to, and the one
    /// it does: a guide from the curve clicked, or one from each curve crossing there (ending
    /// there, at a vertex), then the fallback (a measure, a line through two points, a circle
    /// centred there). At a point, the guide from the edge last hovered when it is one of them
    /// (`Cx::reference`), else the fallback — always in Auto, which measures from a point, and
    /// in Line at a vertex, the line free to the cursor.
    fn starts(&self, cx: &Cx<'_>, inf: &Inference) -> (Vec<Start>, usize) {
        let at = inf.point;
        // On an edge, a guide or an axis as drawn: a guide offset from it.
        let on_edge = match inf.kind {
            InferKind::OnEdge | InferKind::OnGuide => true,
            InferKind::OnLine(l) => l.is_fixed(),
            _ => false,
        };
        let curves: Vec<(EdgeRef, Curve)> =
            if on_edge { inf.edge.zip(inf.curve.clone()).into_iter().collect() } else { inf.crossed.clone() };
        let guides: Vec<((EdgeRef, Curve), State)> =
            curves.into_iter().filter_map(|(e, c)| Some(((e, c), self.guide_from(cx, inf, e)?))).collect();
        let pick = if on_edge && !guides.is_empty() {
            0
        } else if self.shape == Shape::Auto || (self.shape == Shape::Line && inf.kind == InferKind::Endpoint) {
            // Auto measures from a point; Line from a vertex runs free to the cursor, its edges'
            // parallels a tap of the other modifier away.
            guides.len()
        } else {
            cx.reference.and_then(|r| guides.iter().position(|((e, _), _)| same_curve(*e, r))).unwrap_or(guides.len())
        };
        let mut starts: Vec<Start> = guides.into_iter().map(|(e, s)| (Some(e), s)).collect();
        let fallback = match self.shape {
            Shape::Auto => State::Measure { from: at },
            Shape::Line => State::Through { from: at },
            // Centred on the point clicked, in the face clicked, else level.
            Shape::Circle => {
                let normal = inf.hit.as_ref().map_or_else(|| cx.axis(2), |h| h.normal);
                State::Concentric { at, center: at, normal, radius: 0.0 }
            }
        };
        starts.push((None, fallback));
        (starts, pick)
    }

    /// The guide of the kind chosen the curve `edge` gives, through the point clicked at `inf`.
    fn guide_from(&self, cx: &Cx<'_>, inf: &Inference, edge: EdgeRef) -> Option<State> {
        let at = inf.point;
        match (self.shape, edge) {
            (Shape::Auto | Shape::Line, EdgeRef::Straight(dir)) => {
                Some(State::Parallel { at, dir, plane: offset_plane(cx, inf, dir), tangent: false })
            }
            (Shape::Auto | Shape::Circle, EdgeRef::Arc { tangent, radial, center, radius }) if radius > MIN => {
                Some(State::Concentric { at, center, normal: radial.cross(tangent).normalize(), radius })
            }
            // Tangent to the arc: offset along its radius, in its plane.
            (Shape::Line, EdgeRef::Arc { tangent, radial, center, .. }) => {
                Some(State::Parallel { at, dir: tangent, plane: Some((center, radial.cross(tangent).normalize())), tangent: true })
            }
            _ => None,
        }
    }

    /// Starts from the first click `inf`: the guide it gives by default.
    fn begin(&mut self, cx: &Cx<'_>, inf: Inference) {
        (self.starts, self.pick) = self.starts(cx, &inf);
        self.state = self.starts[self.pick].1;
        self.first = Some(inf);
    }

    /// The guide through `p` (world), its offset from the edge (signed: a circle shrunk is
    /// negative), and the segment that offset runs along: for a line, from the point clicked,
    /// square to the edge, to the guide; for a circle, from the point clicked along its radius
    /// (centred on the point clicked, along the radius through the cursor).
    fn guide_through(&self, p: DVec3) -> Option<(GuideShape, f64, (DVec3, DVec3))> {
        guide_through(self.state, p)
    }

    /// The guide at the typed offset `d` towards where the cursor is (a negative one, the
    /// other way).
    fn guide_at(&self, d: f64) -> Result<GuideShape, String> {
        let hovered = self.hover.as_ref().and_then(|h| self.guide_through(h.point));
        match self.state {
            State::Parallel { at, dir, plane, .. } => {
                // No offset: the guide along the edge, through the point clicked.
                if d.abs() < MIN {
                    return Ok(GuideShape::Line { origin: at, dir });
                }
                // The side the cursor is on; none yet: square to the edge in the face clicked.
                let side = hovered
                    .filter(|(_, off, _)| *off > SIDE)
                    .and_then(|(_, _, (foot, p))| (p - foot).try_normalize())
                    .or_else(|| plane.and_then(|(_, n)| n.cross(dir).try_normalize()))
                    .ok_or_else(|| t!("tool.measure.say.no_side"))?;
                Ok(GuideShape::Line { origin: at + side * d, dir })
            }
            State::Concentric { center, normal, radius, .. } => {
                let sign = if hovered.is_some_and(|(_, off, _)| off < -SIDE) { -1.0 } else { 1.0 };
                let r = radius + sign * d;
                if r < MIN {
                    return Err(t!("tool.measure.say.no_radius"));
                }
                Ok(GuideShape::Circle { center, normal, radius: r })
            }
            _ => Err(String::new()),
        }
    }

    /// The guide point at the typed length `d` from the point clicked, towards the cursor (a
    /// negative one, the other way).
    fn point_at(&self, from: DVec3, d: f64) -> Result<GuideShape, String> {
        let dir = self.hover.as_ref().and_then(|h| (h.point - from).try_normalize()).ok_or_else(|| t!("tool.measure.say.no_direction"))?;
        Ok(GuideShape::Point { at: from + dir * d })
    }

    /// The commands adding the guide `shape` (world) to the active context, back to the first
    /// click.
    /// A line through two points clicked takes no value: kept for none.
    fn add(&mut self, cx: &Cx<'_>, shape: GuideShape) -> Vec<Command> {
        let through = matches!((self.state, &shape), (State::Through { .. }, GuideShape::Line { .. }));
        let step = (!through).then(|| Laid { state: self.state, hover: self.hover.clone() });
        self.reset();
        let (component, frame) = cx.guide_owner();
        let out = vec![Command::Apply(Operation::AddGuide { component, shape: shape.transformed(&frame.inverse()) })];
        keep_made(out, step, &mut self.done)
    }
}

/// [`MeasureTool::guide_through`] at the step `state`.
fn guide_through(state: State, p: DVec3) -> Option<(GuideShape, f64, (DVec3, DVec3))> {
    match state {
        State::Parallel { at, dir, .. } => {
            let off = (p - at) - dir * (p - at).dot(dir);
            Some((GuideShape::Line { origin: p, dir }, off.length(), (at, at + off)))
        }
        State::Concentric { at, center, normal, radius } => {
            let q = p - normal * (p - center).dot(normal);
            let r = (q - center).length();
            // From the point clicked along its radius, wherever the cursor is around; centred
            // on the point clicked, along the radius through the cursor.
            let a = at - normal * (at - center).dot(normal);
            let out = (a - center).try_normalize().filter(|_| radius > MIN).or_else(|| (q - center).try_normalize()).unwrap_or(DVec3::ZERO);
            Some((GuideShape::Circle { center, normal, radius: r }, r - radius, (center + out * radius, center + out * r)))
        }
        State::Through { from } => {
            let dir = (p - from).try_normalize()?;
            Some((GuideShape::Line { origin: from, dir }, (p - from).length(), (from, p)))
        }
        _ => None,
    }
}

/// The length the measurements box shows at the step `state`, the cursor at `hover`.
fn length_at(state: State, hover: Option<&Inference>) -> f64 {
    let Some(p) = hover.map(|h| h.point) else { return 0.0 };
    match state {
        State::Idle => 0.0,
        State::Measure { from, .. } | State::Through { from } => (p - from).length(),
        _ => guide_through(state, p).map_or(0.0, |(_, off, _)| off.abs()),
    }
}

/// Are `a` and `b` the same curve (seen at different points of it)?
fn same_curve(a: EdgeRef, b: EdgeRef) -> bool {
    match (a, b) {
        (EdgeRef::Straight(a), EdgeRef::Straight(b)) => a.dot(b).abs() > 1.0 - 1e-9,
        (
            EdgeRef::Arc { tangent: t, radial: r, center: c, radius },
            EdgeRef::Arc { tangent: t2, radial: r2, center: c2, radius: radius2 },
        ) => (c - c2).length() < SIDE && (radius - radius2).abs() < SIDE && r.cross(t).dot(r2.cross(t2)).abs() > 1.0 - 1e-9,
        _ => false,
    }
}

/// The plane a guide parallel to the edge `dir` (world, unit) clicked at `inf` is offset in
/// when the cursor points at nothing: the horizontal one through the point clicked (the
/// axes'), unless the edge is upright — then the face clicked, else the upright plane through
/// the edge facing the eye.
fn offset_plane(cx: &Cx<'_>, inf: &Inference, dir: DVec3) -> Option<(DVec3, DVec3)> {
    let up = cx.axis(2);
    if dir.dot(up).abs() < 1.0 - 1e-6 {
        return Some((inf.point, up));
    }
    let facing = || {
        let f = cx.camera.forward();
        (f - dir * f.dot(dir)).try_normalize().map(|n| (inf.point, n))
    };
    inf.hit.as_ref().map(|h| (h.point, h.normal)).or_else(facing)
}

/// The colour of the axis (of the axes tools draw in) `v` runs along, else ink.
/// The tooltip's lines for the edge the point `inf` lies on (on it, at its middle or a third): its
/// length, and its radius when it is an arc of a circle.
fn edge_tip(cx: &Cx<'_>, inf: &Inference) -> Option<String> {
    if !matches!(inf.kind, InferKind::OnEdge | InferKind::Midpoint | InferKind::Third) {
        return None;
    }
    let format = |v: f64| vcb::format(v, cx.units());
    match (inf.curve.as_ref()?, inf.edge) {
        (Curve::Segment(a, b), _) => Some(t!("tool.measure.tip.length", value = format((*b - *a).length()))),
        (Curve::Arc(points), edge) => {
            // A circle's (its samples all at its radius): the angle each chord spans, exactly;
            // else (an ellipse, a polyline) the polyline's.
            let circle = match edge {
                Some(EdgeRef::Arc { center, radius, .. }) if radius > MIN => {
                    points.iter().all(|p| ((*p - center).length() - radius).abs() < radius * 1e-6).then_some(radius)
                }
                _ => None,
            };
            let chords = points.windows(2).map(|w| (w[1] - w[0]).length());
            let length = match circle {
                Some(r) => chords.map(|c| 2.0 * r * (c / (2.0 * r)).min(1.0).asin()).sum(),
                None => chords.sum::<f64>(),
            };
            let length = t!("tool.measure.tip.length", value = format(length));
            Some(match circle {
                Some(r) => format!("{length}\n{}", t!("tool.measure.tip.radius", value = format(r))),
                None => length,
            })
        }
        _ => None,
    }
}

/// The measure `a`–`b` (or the offset): seen through what lies between — plain where seen,
/// dashed behind faces —, a head at each end over the scene, its length written along it (the
/// value the measurements box takes).
fn measure(d: &mut Drawer<'_>, a: DVec3, b: DVec3, color: [f32; 4]) {
    d.pen(Pen::new(color).x_ray()).line(a, b);
    d.pen(Pen::new(color).over()).arrow_heads(a, b, Ends::Both).length(a, b, color, Some(0));
}

/// A value typed after the guide laid (docs/tools/interaction.md#the-previous-tool): the guide
/// laid again with it from the same step, as if typed then, in its place.
impl Replays for MeasureTool {
    type Step = Laid;
    fn made(&mut self) -> &mut Option<Made<Laid>> {
        &mut self.done
    }
    fn resume(&mut self, step: &Laid) {
        (self.state, self.hover) = (step.state, step.hover.clone());
    }
    fn settle(&mut self) {
        self.reset();
    }
}

impl Tool for MeasureTool {
    fn kind(&self) -> ToolKind {
        ToolKind::Measure
    }

    fn input(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        if let Some(out) = typed_again(self, input, cx) {
            return out;
        }
        self.set_shape(shape_of(cx));
        if std::mem::take(&mut self.restart)
            && self.state != State::Idle
            && let Some(first) = self.first.clone()
        {
            self.begin(cx, first);
        }
        match input {
            ToolInput::Hover { px } => {
                self.px = Some(*px);
                self.hover = self.infer(cx, *px);
            }
            ToolInput::Click { px, .. } => {
                self.hover = self.infer(cx, *px);
                let Some(inf) = self.hover.clone() else { return vec![] };
                match self.state {
                    State::Idle => self.begin(cx, inf),
                    State::Measure { from } => {
                        if (inf.point - from).length() < MIN {
                            return vec![super::refuse(t!("tool.measure.say.no_line"))];
                        }
                        return self.add(cx, GuideShape::Point { at: inf.point });
                    }
                    State::Through { .. } => {
                        let Some((shape, _, _)) = self.guide_through(inf.point) else {
                            return vec![super::refuse(t!("tool.measure.say.no_line"))];
                        };
                        return self.add(cx, shape);
                    }
                    State::Parallel { .. } | State::Concentric { .. } => {
                        let Some((shape, _, _)) = self.guide_through(inf.point) else { return vec![] };
                        // A guide may lie on its edge (a zero offset); a circle needs a radius.
                        if let GuideShape::Circle { radius, .. } = shape
                            && radius < MIN
                        {
                            return vec![super::refuse(t!("tool.measure.say.no_radius"))];
                        }
                        return self.add(cx, shape);
                    }
                }
            }
            ToolInput::Value(VcbValue::Lengths(v)) => {
                let Some(&d) = v.first() else { return vec![] };
                let shape = match self.state {
                    State::Parallel { .. } | State::Concentric { .. } => self.guide_at(d),
                    // From a point: a guide point at that length (a line through two points
                    // would lose it).
                    State::Measure { from } | State::Through { from } => self.point_at(from, d),
                    State::Idle => return vec![],
                };
                return match shape {
                    Ok(shape) => self.add(cx, shape),
                    Err(e) => vec![super::refuse(e)],
                };
            }
            // The other modifier tapped after the first click: the next guide it may start.
            ToolInput::Key { key: Key::Alt, .. } if self.state != State::Idle && self.starts.len() > 1 => {
                self.pick = (self.pick + 1) % self.starts.len();
                self.state = self.starts[self.pick].1;
                self.hover = self.px.and_then(|px| self.infer(cx, px));
            }
            _ => {}
        }
        vec![]
    }

    fn preview(&self, cx: &Cx<'_>) -> Preview {
        let mut drawing = Drawing::default();
        let d = &mut cx.drawer(&mut drawing);
        let inference = self.hover.clone();
        let Some(p) = inference.as_ref().map(|i| i.point) else { return Preview::default() };
        // The curve the guide refers to, in magenta (an axis in its colour): the one picked;
        // before the first click, at a point where several cross, the one it would take.
        // As drawn: an edge (bolder), a guide (its dashes where they are), an axis.
        let reference = match (&self.first, &inference) {
            (Some(_), _) if self.state != State::Idle => self.starts.get(self.pick).and_then(|s| s.0.clone()),
            (_, Some(hover)) if !hover.crossed.is_empty() => {
                let (mut starts, pick) = self.starts(cx, hover);
                starts.swap_remove(pick).0
            }
            _ => None,
        };
        if let Some((_, c)) = reference {
            super::draw_aimed(d, &c, cx);
        }
        match self.state {
            State::Idle => {}
            State::Measure { from } | State::Through { from } => {
                if let (State::Through { .. }, Some((shape, _, _))) = (self.state, self.guide_through(p)) {
                    d.pen(Pen::guide(INK)).guide(&shape);
                }
                // The guide point the second click lays.
                if matches!(self.state, State::Measure { .. }) && (p - from).length() >= MIN {
                    d.pen(Pen::guide(INK)).guide(&GuideShape::Point { at: p });
                }
                let color = inference.as_ref().map_or(INK, |i| super::guide_color(i.kind));
                measure(d, from, p, color);
                d.mark(from);
            }
            State::Parallel { at, .. } | State::Concentric { at, .. } => {
                if let Some((shape, _, (a, b))) = self.guide_through(p) {
                    let valid = !matches!(shape, GuideShape::Circle { radius, .. } if radius < MIN);
                    if valid {
                        d.pen(Pen::guide(INK)).guide(&shape);
                    }
                    // The offset in the colour of the axis it runs along, else ink.
                    let color = cx.ink_along(b - a, ALONG).unwrap_or(INK);
                    measure(d, a, b, color);
                }
                d.mark(at);
            }
        }
        let tip = inference.as_ref().and_then(|i| edge_tip(cx, i));
        Preview { drawing, inference, tip, ..Default::default() }
    }

    fn status(&self, _: &Cx<'_>) -> String {
        if self.done.is_some() {
            return t!("tool.measure.hint.again");
        }
        let hint = match self.state {
            State::Idle => match self.shape {
                Shape::Auto => t!("tool.measure.hint.first"),
                Shape::Line => t!("tool.measure.hint.first_line"),
                Shape::Circle => t!("tool.measure.hint.first_circle"),
            },
            State::Measure { .. } => t!("tool.measure.hint.point"),
            State::Through { .. } => t!("tool.measure.hint.through"),
            State::Concentric { radius, .. } if radius < MIN => t!("tool.measure.hint.centered"),
            State::Concentric { .. } => t!("tool.measure.hint.concentric"),
            State::Parallel { tangent: true, .. } => t!("tool.measure.hint.tangent"),
            State::Parallel { .. } => t!("tool.measure.hint.parallel"),
        };
        if self.state != State::Idle && self.starts.len() > 1 {
            format!("{hint} · {}", t!("tool.measure.hint.other", alt_key = alt_key()))
        } else {
            hint
        }
    }

    fn vcb(&self) -> Option<Vcb> {
        // Done: what the guide laid took, as it ended (`again`).
        let (state, hover) = match &self.done {
            Some(m) => (m.step.state, m.step.hover.as_ref()),
            None => (self.state, self.hover.as_ref()),
        };
        let label = match state {
            State::Idle => return None,
            State::Measure { .. } | State::Through { .. } => t!("tool.measure.vcb.length"),
            State::Concentric { radius, .. } if radius < MIN => t!("tool.measure.vcb.radius"),
            State::Parallel { .. } | State::Concentric { .. } => t!("tool.measure.vcb.offset"),
        };
        Some(Vcb::new(label, VcbKind::Lengths(vec![length_at(state, hover)])))
    }

    /// A drag measures (or offsets a guide) from the press to the release.
    fn drag_clicks(&self) -> DragClicks {
        if self.state == State::Idle { DragClicks::PressAndRelease } else { DragClicks::Release }
    }

    fn cursor(&self, _cx: &Cx<'_>) -> Option<super::Cursor> {
        Some(super::Cursor::Measure)
    }

    fn busy(&self) -> bool {
        self.state != State::Idle
    }

    fn options(&self, cx: &Cx<'_>) -> Vec<ToolOption> {
        let choice = |value, label, tip| OptionChoice { value, label, tip, icon: None };
        vec![ToolOption {
            key: SHAPE,
            label: t!("tool.measure.option.shape"),
            tip: t!("tool.measure.option.shape_tip"),
            value: OptionValue::Choice(shape_value(shape_of(cx)).into()),
            choices: vec![
                choice(AUTO, t!("tool.measure.option.auto"), t!("tool.measure.option.auto_tip")),
                choice(LINE, t!("tool.measure.option.line"), t!("tool.measure.option.line_tip")),
                choice(CIRCLE, t!("tool.measure.option.circle"), t!("tool.measure.option.circle_tip")),
            ],
            saved: true,
            icon: None,
            swatch: None,
        }]
    }

    fn set_option(&mut self, key: &str, value: &OptionValue) {
        match (key, value) {
            (SHAPE, OptionValue::Choice(v)) => self.set_shape(shape_from(v)),
            _ => return,
        }
        // Changed in between: what the first click starts again, at the next input (the
        // editor hovers again at once).
        self.restart = true;
    }

    fn leave(&mut self) {
        self.hover = None;
    }

    fn reset(&mut self) {
        self.state = State::Idle;
        self.first = None;
        self.starts.clear();
        self.pick = 0;
    }
}
