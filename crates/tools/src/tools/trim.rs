//! Trim (« Rogner », docs/tools/trim.md): parts cut by a plane, one side kept, after
//! OpenCutList's `SmartReshapeSliceActionHandler` in its « cut » mode. The pick, the reference
//! and the plane are the cut plane's ([`CutPlane`]); past them:
//!
//! - **Plane**: a click, or the distance typed, goes on to the side to keep; Shift takes the last
//!   distance again.
//! - **Side**: always one, the side of the plane the cursor is on; the part kept drawn as the
//!   kernel computes it, the parts taken wholly on the other side hidden. A click trims: each
//!   part crossed stays itself, shortened (a generator making one part makes it in the part,
//!   docs/model/generators.md); those left wholly on the other side are erased.

use glam::{DVec2, DVec3};
use skraft_i18n::t;
use skraft_kernel::Bound;
use skraft_model::{EntityPath, Operation, Slice, frame_across};

use super::kit::again::{Made, Replays, keep_made, typed_again};
use super::kit::cut_plane::{CutPlane, CutTool, Measure, Reference, Rest, Stage, THINNEST, cut_tool, opened, rest_planes, rest_reference};
use super::kit::generator::TakenPart;
use super::{Command, Cursor, Cx, OptionValue, Preview, Steps, Tool, ToolInput, ToolKind, ToolOption, alt_key};
use crate::vcb::{Vcb, VcbKind, VcbValue};

#[derive(Clone, Default)]
pub struct TrimTool {
    plane: CutPlane,
    /// Past the plane: choosing the side to keep.
    siding: bool,
    /// The side kept.
    side: Option<Side>,
    /// The last trim's distance, which Shift takes again (OCL's `@@last_cut_distance`).
    last_cut: f64,
    /// The trim done: this tool is then the previous one, taking the distance typed after it
    /// (docs/tools/interaction.md#the-previous-tool), from the tool as it was then.
    done: Option<Made<Box<TrimTool>>>,
}

/// The side of its plane a trim keeps: along the plane's normal (past the plane), or against it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Side {
    Along,
    Against,
}

impl Side {
    /// The side `d` lies on, a distance along the normal.
    fn of(d: f64) -> Side {
        if d > 0.0 { Side::Along } else { Side::Against }
    }

    /// Its direction along the normal.
    fn sign(self) -> f64 {
        match self {
            Side::Along => 1.0,
            Side::Against => -1.0,
        }
    }

    /// The slab of a slicing at one plane this side drops: the other.
    fn dropped(self) -> u32 {
        match self {
            Side::Along => 0,
            Side::Against => 1,
        }
    }
}

/// The side a slice keeps: the slab not dropped.
fn kept_side(s: &Slice) -> Option<Side> {
    match s.dropped[..] {
        [0] => Some(Side::Along),
        [_] => Some(Side::Against),
        _ => None,
    }
}

impl TrimTool {
    /// The plane following the cursor.
    fn placing(&self) -> bool {
        self.plane.stage == Stage::Plane && !self.siding
    }

    /// The side to keep being chosen.
    fn side_step(&self) -> bool {
        self.plane.stage == Stage::Plane && self.siding
    }

    /// The plane's distance under `px`; Shift the last distance again, on the cursor's side.
    fn aim(&mut self, cx: &Cx<'_>, px: DVec2) {
        self.plane.aim_distance(cx, px);
        if self.plane.reference.is_some() && cx.shift_down && self.last_cut.abs() > THINNEST {
            self.plane.distance = self.last_cut.abs() * self.plane.distance.signum();
        }
    }

    /// The parts the plane crosses.
    fn crossed<'p>(&self, parts: &'p [TakenPart]) -> Vec<&'p TakenPart> {
        let (Some(r), Some(at)) = (&self.plane.reference, self.plane.plane_point()) else { return Vec::new() };
        parts.iter().filter(|p| p.crossed(at, r.normal)).collect()
    }

    /// The operation trimming the parts the plane crosses, the side chosen kept; the parts of
    /// the selection wholly on the other side erased.
    fn operation(&self, cx: &Cx<'_>) -> Option<Operation> {
        let (Some(r), Some(side)) = (&self.plane.reference, self.side) else { return None };
        let parts = self.plane.parts(cx);
        let crossed = self.crossed(&parts);
        if crossed.is_empty() {
            return None;
        }
        let frame = frame_across(r.point, r.normal);
        let dropped = vec![side.dropped()];
        let targets = crossed
            .iter()
            .map(|p| {
                let cuts = vec![Bound::At(self.plane.distance)];
                (p.path.clone(), Slice { frame: p.to_world.inverse() * frame, cuts, dropped: dropped.clone(), reuse: false })
            })
            .collect();
        let removed: Vec<EntityPath> = self.removed(&parts).into_iter().map(|p| p.path.clone()).collect();
        CutPlane::generate(cx, &parts, targets, removed)
    }

    /// The side chosen: the parts taken wholly on the side left, at any depth — erased (OCL's
    /// `_get_removed_part_defs`), hidden by the preview.
    fn removed<'p>(&self, parts: &'p [TakenPart]) -> Vec<&'p TakenPart> {
        let (true, Some(side), Some(r), Some(at)) = (self.side_step(), self.side, &self.plane.reference, self.plane.plane_point()) else {
            return Vec::new();
        };
        let z = at.dot(r.normal);
        parts
            .iter()
            .filter(|p| !p.crossed(at, r.normal))
            .filter(|p| {
                let (a, b) = p.extent(r.normal);
                match side {
                    Side::Along => b <= z + THINNEST,
                    Side::Against => a >= z - THINNEST,
                }
            })
            .collect()
    }

    /// Trims now: the tool starts again, the distance kept for Shift.
    fn commit(&mut self, cx: &Cx<'_>) -> Vec<Command> {
        let Some(op) = self.operation(cx) else { return vec![super::refuse(t!("tool.cut_plane.say.nothing"))] };
        self.last_cut = self.plane.distance;
        // In the generator open: pending, its side step left.
        if matches!(op, Operation::SetGenerator { .. }) {
            self.siding = false;
        }
        let step = Box::new(TrimTool { plane: self.plane.kept(cx), ..self.clone() });
        let out = self.committed(op);
        keep_made(out, Some(step), &mut self.done)
    }

    /// The plane placed: on to the side, one always chosen — at first the one towards the
    /// reference, what the distance measured.
    fn enter_side(&mut self, cx: &Cx<'_>) -> Vec<Command> {
        let parts = self.plane.parts(cx);
        if self.crossed(&parts).is_empty() {
            return vec![super::refuse(t!("tool.cut_plane.say.nothing"))];
        }
        self.siding = true;
        self.side = Some(if self.plane.distance > THINNEST { Side::Against } else { Side::Along });
        vec![]
    }

    /// What the generator open trims now, read into the tool's values: its distance, the side
    /// it keeps; its reference.
    fn read_open(&mut self, cx: &Cx<'_>) -> Option<Reference> {
        let (_, s) = opened(cx)?;
        self.side = kept_side(&s);
        if let [Bound::At(d)] = s.cuts[..] {
            self.plane.distance = d;
        }
        rest_reference(cx)
    }
}

impl CutTool for TrimTool {
    fn plane(&mut self) -> &mut CutPlane {
        &mut self.plane
    }

    fn fresh(&self) -> Self {
        TrimTool { last_cut: self.last_cut, ..TrimTool::default() }
    }

    /// An input at rest in the generator open: a distance typed applied at once; a click on its
    /// plane takes it again, on its source a new reference, elsewhere leaves it.
    fn input_rest(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        let Some(r) = self.read_open(cx) else { return vec![] };
        match self.plane.input_rest(input, cx, r.clone(), true) {
            Rest::Done(out) | Rest::Reference(out) => out,
            Rest::Axis(a) => {
                self.plane.referenced(a);
                vec![]
            }
            Rest::Length(d) => {
                self.plane.distance = d;
                self.plane.reference = Some(r);
                self.plane.stage = Stage::Plane;
                self.siding = true;
                self.commit(cx)
            }
            Rest::Other => vec![],
        }
    }
}

/// A distance typed after the trim (docs/tools/interaction.md#the-previous-tool): the plane
/// placed again from the same parts and reference, the same side kept, in its place.
impl Replays for TrimTool {
    type Step = Box<TrimTool>;
    fn made(&mut self) -> &mut Option<Made<Box<TrimTool>>> {
        &mut self.done
    }
    fn resume(&mut self, step: &Box<TrimTool>) {
        *self = (**step).clone();
    }
    fn settle(&mut self) {
        let done = self.done.take();
        *self = self.fresh();
        self.done = done;
    }
    /// The side kept as chosen then: the trim at once.
    fn play(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        match input {
            ToolInput::Value(VcbValue::Lengths(l)) => {
                self.plane.distance = l[0];
                self.commit(cx)
            }
            _ => Vec::new(),
        }
    }
}

impl Tool for TrimTool {
    fn kind(&self) -> ToolKind {
        ToolKind::Trim
    }

    fn cursor(&self, cx: &Cx<'_>) -> Option<Cursor> {
        self.plane.cursor(cx, Cursor::Trim)
    }

    fn input(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        if let Some(out) = typed_again(self, input, cx) {
            return out;
        }
        if let Some(out) = self.input_start(input, cx) {
            return out;
        }
        if !self.side_step()
            && let Some(out) = self.plane.input_arrows(input, cx)
        {
            return out;
        }
        match input {
            _ if self.plane.stage == Stage::Reference => self.plane.input_reference(input, cx),
            ToolInput::Hover { px } if self.placing() => {
                self.aim(cx, *px);
                vec![]
            }
            ToolInput::Click { px, .. } if self.placing() => {
                self.aim(cx, *px);
                self.enter_side(cx)
            }
            ToolInput::Value(VcbValue::Lengths(l)) if self.placing() => {
                self.plane.distance = l[0];
                self.enter_side(cx)
            }
            ToolInput::Hover { px } | ToolInput::Click { px, .. } if self.side_step() => {
                let (Some(r), Some(plane)) = (&self.plane.reference, self.plane.plane_point()) else { return vec![] };
                let p = cx.infer(*px, |_| true, None).map(|i| i.point).unwrap_or_else(|| cx.ray(*px).closest_on_line(plane, r.normal));
                let d = (p - plane).dot(r.normal);
                // Always one side: on the plane, the last one stays.
                if d.abs() > THINNEST {
                    self.side = Some(Side::of(d));
                }
                if let ToolInput::Click { .. } = input { self.commit(cx) } else { vec![] }
            }
            _ => vec![],
        }
    }

    fn preview(&self, cx: &Cx<'_>) -> Preview {
        let mut p = Preview::default();
        let Some(parts) = self.plane.preview_start(cx, &mut p) else { return p };
        let rest = self.plane.stage == Stage::Rest;
        // The part kept drawn as the kernel computes it (OCL draws it in wireframe): at rest, the
        // generator open's, pending.
        if rest && let Some((e, s)) = opened(cx) {
            let (lower, upper) = bounds(s.cuts.first().copied().unwrap_or(Bound::Open), kept_side(&s).unwrap_or(Side::Along));
            let source = Some(e.generator);
            p.slab = Some(vec![super::SlabPreview { path: e.source.clone(), source, world: e.source_world, frame: s.frame, lower, upper }]);
        }
        // The side chosen: each part crossed as the slab it keeps, as the operation trims (its
        // frame, its bounds: the slab computed here is the one it takes).
        if let (true, Some(side), Some(r)) = (self.side_step(), self.side, &self.plane.reference) {
            let frame = frame_across(r.point, r.normal);
            let (lower, upper) = bounds(Bound::At(self.plane.distance), side);
            let slabs: Vec<super::SlabPreview> = self
                .crossed(&parts)
                .into_iter()
                .map(|s| super::SlabPreview {
                    path: s.path.clone(),
                    source: cx.generator_edit.map(|e| e.generator),
                    world: s.to_world,
                    frame: s.to_world.inverse() * frame,
                    lower,
                    upper,
                })
                .collect();
            p.slab = (!slabs.is_empty()).then_some(slabs);
            // The parts the trim leaves wholly: gone already (OCL hides them).
            p.hides.extend(self.removed(&parts).into_iter().map(|s| s.path.clone()));
        }
        let draw = &mut cx.drawer(&mut p.drawing);
        // The reference chosen, not drawn once the side is.
        if self.plane.preview_reference(cx, draw, &parts, !self.siding, self.placing(), &mut p.inference) {
            return p;
        }
        let (r, planes) =
            if rest { (rest_reference(cx), rest_planes(cx, &parts)) } else { (self.plane.reference.clone(), vec![self.plane.distance]) };
        let Some(r) = r else { return p };
        let measure = if rest {
            Measure::Fixed
        } else if self.placing() {
            Measure::Live(Some(0))
        } else {
            Measure::None
        };
        // The side kept: chosen, or the generator open's at rest.
        let side = match self.plane.stage {
            Stage::Rest => opened(cx).and_then(|(_, s)| kept_side(&s)),
            _ if self.side_step() => self.side,
            _ => None,
        };
        CutPlane::draw_planes(cx, draw, &parts, &r, &planes, measure, side.map(Side::sign), &[]);
        p
    }

    fn status(&self) -> String {
        if self.done.is_some() {
            return t!("tool.trim.hint.again");
        }
        if let Some(s) = self.plane.status(t!("tool.trim.hint.pick"), t!("tool.trim.hint.reference")) {
            return s;
        }
        if self.plane.stage == Stage::Rest {
            t!("tool.trim.hint.rest")
        } else if self.siding {
            t!("tool.trim.hint.side")
        } else {
            t!("tool.trim.hint.plane", alt_key = alt_key())
        }
    }

    fn vcb(&self) -> Option<Vcb> {
        // Done: the distance it trimmed at.
        let distance = |d: f64| Vcb::new(t!("tool.cut_plane.vcb.distance"), VcbKind::Lengths(vec![d]));
        if let Some(m) = &self.done {
            return Some(distance(m.step.plane.distance));
        }
        (self.placing() || self.plane.stage == Stage::Rest).then(|| distance(self.plane.distance))
    }

    cut_tool!();

    fn restarted(&self) -> Box<dyn Tool> {
        Box::new(self.fresh())
    }

    /// The plane of the trim done, where it went.
    fn working_at(&self, _cx: &Cx<'_>) -> Option<DVec3> {
        self.done.as_ref()?.step.plane.plane_point()
    }

    fn steps(&self) -> Option<Steps> {
        // OCL's: the parts, the reference, the plane, the side. In the generator open: no pick,
        // the source is what it trims; at rest, at the plane
        // (docs/decisions/0078-generators-parts-made-from-a-source.md).
        let before = self.plane.steps_before();
        let (index, text) = match self.plane.step(t!("tool.trim.step.pick")) {
            Some(step) => step,
            None if self.siding => (before + 1, t!("tool.trim.step.side")),
            None => (before, t!("tool.cut_plane.step.plane")),
        };
        Some(Steps { count: before + 2, index, text, names: Vec::new() })
    }

    fn options(&self, cx: &Cx<'_>) -> Vec<ToolOption> {
        let scope_tips =
            [t!("tool.trim.option.scope_tip", alt_key = alt_key()), t!("tool.trim.option.this_tip"), t!("tool.trim.option.all_tip")];
        CutPlane::options(cx, scope_tips)
    }

    fn set_option(&mut self, key: &str, value: &OptionValue) {
        // Another way to the reference: taken again.
        if self.plane.set_option(key, value) {
            (self.siding, self.side) = (false, None);
        }
    }

    fn back(&mut self) {
        if self.plane.picker.back() {
            return;
        }
        // From the side to the plane.
        if self.side_step() {
            self.siding = false;
        } else {
            self.plane.back();
        }
    }

    fn reset(&mut self) {
        self.start_again();
    }
}

/// The bounds of the slab kept, the cut `cut`, on the side `side` of it.
fn bounds(cut: Bound, side: Side) -> (Bound, Bound) {
    match side {
        Side::Along => (cut, Bound::Open),
        Side::Against => (Bound::Open, cut),
    }
}
