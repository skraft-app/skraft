//! Rotate (SketchUp's protractor): click the centre — the axis is the normal of the face under
//! it, else the context's Z; the arrow keys lock it (→ red X, ← green Y, ↑ blue Z, ↓ free) —
//! then a reference direction (0°), then the angle. Inside the protractor, both snap to its
//! 15° graduations, and the radii reach them; past it, to what is inferred (points, and the
//! axes and edges' parallels through the centre), and the radii reach the cursor; the reference point is marked, and
//! where it turns to. The angle can be
//! typed in degrees (`360/7`, `@/2`: half the angle so far). A tap of the copy modifier (Option on macOS, Ctrl elsewhere) toggles
//! copying; right after a copy, `6x` makes a circular array of 6 at the same angle and `/6`
//! spreads 6 copies over it. What turns is picked first (docs/tools/selection.md, [`Picker`]): the
//! selection, else a click, Shift clicks or a rectangle; once turned, the selection is kept and
//! taken again (Esc lets it go), once copied, it is let go and the tool picks again. The box of what turns gives its corners, its faces' centres and
//! four grips per face, a grip going straight to the angle (docs/tools/inferences.md#selection-box).

use super::DragClicks;
use super::box_grips::BoxGrips;
use super::pick::Picker;
use crate::infer::{InferKind, Inference};
use crate::scene::Owner;
use crate::vcb::{self, Vcb, VcbKind, VcbValue};
use glam::{DAffine3, DQuat, DVec2, DVec3};
use skraft_i18n::t;
use skraft_model::{EntityPath, GuidePath, Id};

use super::{
    Command, Cx, INK, Key, LastCopy, Motion, OptionValue, PointMarker, Preview, Tool, ToolInput, ToolKind, ToolOption, guide_color,
};
use crate::draw::{Drawer, Drawing, Pen};

/// The protractor's graduations, which the cursor snaps to inside it (radians).
const SNAP_STEP: f64 = std::f64::consts::PI / 12.0;
/// Radius of the protractor, in pixels.
const PROTRACTOR_PX: f64 = 70.0;
/// Width of the dotted line from a radius's end to the point off the plane, in points.
const LINK_WIDTH: f32 = 1.0;

#[derive(Default)]
pub struct RotateTool {
    picker: Picker,
    /// The selection is taken, as the last input left it (else the tool picks).
    taken: bool,
    state: State,
    copy: bool,
    moving: Vec<Id>,
    /// The parts moved at any depth (« Parts », docs/tools/selection.md).
    moving_paths: Vec<EntityPath>,
    /// The guides moved at any depth (« Parts »).
    moving_guides: Vec<GuidePath>,
    /// Where the protractor would go, and its axis, before the first click.
    cursor: Option<(DVec3, DVec3)>,
    snap: Option<Inference>,
    /// The copy just made, which a typed count turns into an array.
    last: Option<LastCopy>,
    /// The box of what turns.
    grips: BoxGrips,
}

#[derive(Default, Clone, Copy)]
enum State {
    #[default]
    Center,
    Reference {
        center: DVec3,
        axis: DVec3,
        /// The direction to the cursor, and how far it is.
        dir: Option<(DVec3, f64)>,
    },
    Angle {
        center: DVec3,
        axis: DVec3,
        reference: DVec3,
        /// How far from the centre the reference was clicked.
        reference_reach: f64,
        /// The point inferred for the reference, which may lie off the plane.
        reference_aim: Option<DVec3>,
        angle: f64,
        /// How far from the centre the cursor is.
        reach: f64,
    },
}

/// The rotation of `angle` about the line through `center` along `axis` (world).
pub fn rotation_about(center: DVec3, axis: DVec3, angle: f64) -> DAffine3 {
    DAffine3::from_translation(center)
        * DAffine3::from_quat(DQuat::from_axis_angle(axis.normalize(), angle))
        * DAffine3::from_translation(-center)
}

impl RotateTool {
    /// The centre and axis the cursor gives before the first click: the point inferred, and
    /// the normal of the face under the cursor (else the context's Z), unless an axis is locked.
    fn center_at(&mut self, cx: &Cx<'_>, px: DVec2) -> Option<(DVec3, DVec3, Option<Inference>)> {
        let (ids, deep) = (self.picker.selection(cx), self.picker.deep(cx));
        let inf = self.grips.infer(cx, px, &ids, &deep);
        if let Some((center, normal, _)) = self.grips.turn() {
            return Some((center, normal, None));
        }
        let inf = inf?;
        let axis = match (cx.axis_lock, self.grips.center(), &inf.hit) {
            (Some(k), ..) => cx.axis(k),
            (None, Some((_, normal)), _) => normal,
            (None, None, Some(h)) => h.normal,
            (None, None, None) => cx.axis(2),
        };
        Some((inf.point, axis, Some(inf)))
    }

    /// The direction from `center` to the cursor, in the protractor's plane, and how far the
    /// cursor is. Inside the protractor, the direction snaps to its graduations, counted from
    /// `zero`, and reaches them (the protractor's radius). Past it: towards a point inferred (its
    /// projection on the plane) or along a line through the centre lying in the plane (an axis,
    /// an edge's parallel), else where the cursor's ray meets the plane. While turning, what turns is not inferred on, unless copying: then the original
    /// stays in place.
    fn direction(&self, cx: &Cx<'_>, px: DVec2, center: DVec3, axis: DVec3, zero: DVec3) -> (Option<(DVec3, f64)>, Option<Inference>) {
        let in_plane = |p: DVec3| {
            let d = p - center;
            d - axis * d.dot(axis)
        };
        let hit = cx.ray(px).hit_plane(center, axis).map(in_plane);
        let r = protractor_radius(cx, center);
        if let Some(h) = hit.filter(|h| h.length() < r) {
            let Some(d) = h.try_normalize() else { return (None, None) };
            let v = axis.cross(zero);
            let a = (v.dot(d).atan2(zero.dot(d)) / SNAP_STEP).round() * SNAP_STEP;
            return (Some((zero * a.cos() + v * a.sin(), r)), None);
        }
        let turning = matches!(self.state, State::Angle { .. });
        let keep = |o: &Owner<'_>| {
            self.copy
                || !(turning
                    && (cx.is_moving(o, &self.moving)
                        || cx.is_moving_deep(o, &self.moving_paths)
                        || cx.is_moving_guide(o, &self.moving_guides)))
        };
        let inf = cx.infer_in_plane(px, keep, (center, axis), center).filter(|i| gives_direction(i, center, axis));
        let d = match &inf {
            Some(i) => Some(in_plane(i.point)),
            None => hit,
        };
        let dir = d.and_then(|d| d.try_normalize().map(|n| (n, d.length())));
        (dir, inf.filter(|_| dir.is_some()))
    }

    /// Where the protractor's graduations start before a reference is given: the context's X
    /// laid in its plane (its Y when the axis is X).
    fn zero(cx: &Cx<'_>, axis: DVec3) -> DVec3 {
        [0, 1, 2]
            .into_iter()
            .find_map(|k| {
                let a = cx.axis(k);
                (a - axis * a.dot(axis)).try_normalize().filter(|_| a.dot(axis).abs() < 0.9999)
            })
            .unwrap_or_else(|| axis.any_orthonormal_vector())
    }

    fn finish(&mut self, cx: &Cx<'_>, center: DVec3, axis: DVec3, angle: f64) -> Vec<Command> {
        let world = rotation_about(center, axis, angle);
        let entities = std::mem::take(&mut self.moving);
        let paths = std::mem::take(&mut self.moving_paths);
        let guides = std::mem::take(&mut self.moving_guides);
        let moved = if paths.is_empty() && guides.is_empty() { cx.moved() } else { cx.moved_deep(&paths, &guides) };
        let copy = self.copy;
        self.reset();
        let op = if copy {
            let last = LastCopy::new(moved, entities, Motion::Rotate { center, axis, angle });
            let op = last.op.clone();
            self.last = Some(last);
            op
        } else {
            moved.transform(entities, world)
        };
        // Turned, the selection is kept, taken again: the next click starts another turn; copied,
        // it is let go and the tool picks again (OCL's restart), docs/tools/selection.md.
        if copy { vec![Command::Apply(op), Command::Select(Vec::new())] } else { vec![Command::Apply(op)] }
    }

    fn input_state(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        self.picker.shift_released(cx);
        let picking = matches!(self.state, State::Center) && !self.picker.taken(cx);
        match (input, self.state) {
            (ToolInput::Key { key: Key::Copy, .. }, _) => self.copy = !self.copy,
            (ToolInput::Value(VcbValue::Count(r)), State::Center) => {
                let Some(last) = &mut self.last else { return vec![] };
                return last.retype(*r);
            }
            // Picking (docs/tools/selection.md): what turns becomes the selection.
            _ if picking => {
                self.snap = None;
                self.cursor = None;
                let (out, took) = self.picker.input(input, cx);
                if took {
                    self.last = None;
                }
                return out;
            }
            (ToolInput::Hover { px }, State::Center) => {
                let c = self.center_at(cx, *px);
                self.cursor = c.as_ref().map(|(p, a, _)| (*p, *a));
                self.snap = c.and_then(|(_, _, i)| i);
            }
            (ToolInput::Hover { px }, State::Reference { center, axis, .. }) => {
                let (dir, snap) = self.direction(cx, *px, center, axis, Self::zero(cx, axis));
                self.state = State::Reference { center, axis, dir };
                self.snap = snap;
            }
            (ToolInput::Hover { px }, State::Angle { center, axis, reference, reference_reach, reference_aim, .. }) => {
                // The graduations count from the reference.
                let (dir, snap) = self.direction(cx, *px, center, axis, reference);
                if let Some((d, reach)) = dir {
                    let angle = axis.dot(reference.cross(d)).atan2(reference.dot(d));
                    self.state = State::Angle { center, axis, reference, reference_reach, reference_aim, angle, reach };
                }
                self.snap = snap;
            }
            (ToolInput::Click { px, .. }, State::Center) => {
                self.last = None;
                let Some((center, axis, _)) = self.center_at(cx, *px) else { return vec![] };
                self.moving = self.picker.selection(cx);
                self.moving_paths = self.picker.deep(cx);
                self.moving_guides = self.picker.deep_guides(cx);
                self.state = match self.grips.turn() {
                    Some((_, _, at)) => {
                        let r = at - center;
                        State::Angle {
                            center,
                            axis,
                            reference: r.normalize(),
                            reference_reach: r.length(),
                            reference_aim: None,
                            angle: 0.0,
                            reach: r.length(),
                        }
                    }
                    None => State::Reference { center, axis, dir: None },
                };
                self.grips.clear();
                self.snap = None;
                if matches!(self.state, State::Angle { .. }) {
                    return vec![self.tracked_while_turning()];
                }
            }
            (ToolInput::Click { .. }, State::Reference { center, axis, dir }) => {
                let Some((reference, reach)) = dir else {
                    return vec![super::refuse(t!("tool.rotate.say.too_close"))];
                };
                let reference_aim = self.snap.as_ref().map(|i| i.point);
                self.state = State::Angle { center, axis, reference, reference_reach: reach, reference_aim, angle: 0.0, reach };
                return vec![self.tracked_while_turning()];
            }
            (ToolInput::Click { .. }, State::Angle { center, axis, angle, .. }) => {
                return self.finish(cx, center, axis, angle);
            }
            (ToolInput::Value(VcbValue::Angle(angle)), State::Reference { center, axis, .. } | State::Angle { center, axis, .. }) => {
                return self.finish(cx, center, axis, *angle);
            }
            _ => {}
        }
        vec![]
    }

    /// What becomes of the points tracked as the angle starts: turned, they were taken on what
    /// turns, which leaves them behind — dropped; copied, the original stays — the latest kept,
    /// so that neither the older one nor their middle clutters the view. Resting on a point
    /// during the preview tracks it again.
    fn tracked_while_turning(&self) -> Command {
        if self.copy { Command::KeepLastTracked } else { Command::DropTracked }
    }

    fn color(&self, cx: &Cx<'_>, axis: DVec3) -> [f32; 4] {
        protractor_ink(cx, axis)
    }
}

/// A protractor's colour: that of the axis `axis` turns about, else the ink.
pub(super) fn protractor_ink(cx: &Cx<'_>, axis: DVec3) -> [f32; 4] {
    cx.ink_along(axis, 1e-4).unwrap_or(INK)
}

/// The protractor's radius at `center`, in the world.
fn protractor_radius(cx: &Cx<'_>, center: DVec3) -> f64 {
    cx.camera.world_per_pixel(cx.size, center) * PROTRACTOR_PX
}

/// The line from a radius's end `foot` up to the point `aim` it is the projection of, when that
/// point lies off the protractor's plane by more than `tolerance`.
fn off_plane_link(foot: DVec3, aim: Option<DVec3>, tolerance: f64) -> Option<(DVec3, DVec3)> {
    aim.filter(|a| a.distance(foot) > tolerance).map(|a| (foot, a))
}

/// Whether the inference `inf` fixes a direction from `center` in the protractor's plane (axis
/// `axis`): a point, or a line whose projection on the plane passes through the centre. Any
/// other line, a guide circle or an edge would give another angle at each of its points.
fn gives_direction(inf: &Inference, center: DVec3, axis: DVec3) -> bool {
    match inf.kind {
        InferKind::OnLine(_) => inf.line.is_some_and(|(origin, dir)| {
            let d = origin - center;
            (d - axis * d.dot(axis)).cross(dir).length() < 1e-6
        }),
        InferKind::OnGuide | InferKind::OnEdge => false,
        k => k.is_feature(),
    }
}

/// The point the reference was given at: the one inferred, which may lie off the protractor's
/// plane, else the end of its radius.
fn reference_point(center: DVec3, reference: DVec3, reach: f64, aim: Option<DVec3>) -> DVec3 {
    aim.unwrap_or(center + reference * reach)
}

/// The protractor at `center`, its graduations starting from `u`, in its plane; over everything.
pub(super) fn protractor(d: &mut Drawer<'_>, cx: &Cx<'_>, center: DVec3, axis: DVec3, u: DVec3, color: [f32; 4]) {
    let r = protractor_radius(cx, center);
    let v = axis.cross(u);
    const N: usize = 48;
    let circle: Vec<DVec3> = (0..N)
        .map(|i| {
            let a = i as f64 / N as f64 * std::f64::consts::TAU;
            center + (u * a.cos() + v * a.sin()) * r
        })
        .collect();
    d.pen(Pen::new(color).over()).curve(&circle, true);
    // Ticks every 15°.
    d.segments((0..24).map(|k| {
        let a = k as f64 * SNAP_STEP;
        let dir = u * a.cos() + v * a.sin();
        let inner = if k % 6 == 0 { 0.8 } else { 0.9 };
        (center + dir * r * inner, center + dir * r)
    }));
}

impl Tool for RotateTool {
    fn kind(&self) -> ToolKind {
        ToolKind::Rotate
    }

    /// Picking; then the system's crosshair (OCL has no rotate cursor).
    fn cursor(&self, cx: &Cx<'_>) -> Option<crate::tools::Cursor> {
        use crate::tools::Cursor;
        Some(if self.picking() {
            self.picker.cursor(cx, Cursor::Rotate)
        } else if self.copying() {
            Cursor::RotateCopy
        } else {
            Cursor::Rotate
        })
    }

    fn input(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        let out = self.input_state(input, cx);
        self.taken = self.picker.taken(cx);
        out
    }
    fn preview(&self, cx: &Cx<'_>) -> Preview {
        // A radius from the centre, a dimension's line (in the scene, translucent where hidden).
        let radius = |d: &mut Drawer<'_>, center: DVec3, to: DVec3, color: [f32; 4]| {
            d.pen(Pen::dimension(color)).line(center, to);
        };
        // From a radius's end to the point off the plane it was projected from: fine dots, over
        // everything, as that point is often behind what turns.
        let link = |d: &mut Drawer<'_>, foot: DVec3, aim: Option<DVec3>, color: [f32; 4]| {
            let tolerance = cx.camera.world_per_pixel(cx.size, foot);
            if let Some((a, b)) = off_plane_link(foot, aim, tolerance) {
                d.pen(Pen::new(color).width(LINK_WIDTH).dotted().over()).line(a, b);
            }
        };
        let aim = self.snap.as_ref().map(|i| i.point);
        let mut drawing = Drawing::default();
        let d = &mut cx.drawer(&mut drawing);
        match self.state {
            State::Center if self.picking() => {
                let mut p = Preview::default();
                self.picker.preview(&mut p);
                p
            }
            State::Center => {
                self.grips.draw(d, cx);
                // On a grip, the box draws the protractor from it.
                if let Some((c, a)) = self.cursor.filter(|_| self.grips.turn().is_none()) {
                    protractor(d, cx, c, a, Self::zero(cx, a), self.color(cx, a));
                }
                Preview { drawing, inference: self.snap.clone(), tip: self.grips.tip(), ..Default::default() }
            }
            // The radii from the centre. The one to the cursor is drawn last.
            State::Reference { center, axis, dir } => {
                protractor(d, cx, center, axis, Self::zero(cx, axis), self.color(cx, axis));
                let color = self.snap.as_ref().map_or(INK, |i| guide_color(i.kind));
                if let Some((dir, reach)) = dir {
                    radius(d, center, center + dir * reach, color);
                    link(d, center + dir * reach, aim, color);
                }
                Preview { drawing, inference: self.snap.clone(), ..Default::default() }
            }
            State::Angle { center, axis, reference, reference_reach, reference_aim, angle, reach } => {
                protractor(d, cx, center, axis, reference, self.color(cx, axis));
                let r = protractor_radius(cx, center) * 1.4;
                let now = DQuat::from_axis_angle(axis, angle) * reference;
                let color = self.snap.as_ref().map_or(INK, |i| guide_color(i.kind));
                radius(d, center, center + reference * reference_reach, INK);
                radius(d, center, center + now * reach, color);
                link(d, center + reference * reference_reach, reference_aim, INK);
                link(d, center + now * reach, aim, color);
                // The reference point, and where it goes with what turns: the radius to the
                // cursor may be longer or shorter than the reference's.
                let turn = rotation_about(center, axis, angle);
                let ink = self.color(cx, axis);
                let from = reference_point(center, reference, reference_reach, reference_aim);
                d.marker(from, PointMarker::Point(ink));
                d.marker(turn.transform_point3(from), PointMarker::Point(ink));
                // The angle, between the two radii, just past the protractor; not turned yet:
                // only while the angle is typed.
                let mid = DQuat::from_axis_angle(axis, angle / 2.0) * reference;
                let (a, b) = (center + mid * r * 0.6, center + mid * r * 1.1);
                d.label(a, b, vcb::format_angle(angle), color, Some(0), angle.abs() <= 1e-9).mark(center);
                Preview { drawing, ghost: Some(rotation_about(center, axis, angle)), inference: self.snap.clone(), ..Default::default() }
            }
        }
    }

    fn status(&self) -> String {
        let hint = match self.state {
            State::Center if self.last.is_some() && !self.picker.busy() => return t!("tool.rotate.hint.array"),
            State::Center if self.picking() => self.picker.status(t!("tool.rotate.hint.pick"), t!("tool.rotate.hint.gather")),
            State::Center => t!("tool.rotate.hint.center", copy_key = super::copy_key()),
            State::Reference { .. } => return t!("tool.rotate.hint.reference"),
            State::Angle { .. } => t!("tool.rotate.hint.angle"),
        };
        super::with_copying(hint, self.copy)
    }

    fn vcb(&self) -> Option<Vcb> {
        match self.state {
            State::Center => self.last.as_ref().map(|_| Vcb::new(t!("tool.rotate.vcb.copies"), VcbKind::Count)),
            State::Reference { .. } => Some(Vcb::new(t!("tool.rotate.vcb.angle"), VcbKind::Angle(0.0))),
            State::Angle { angle, .. } => Some(Vcb::new(t!("tool.rotate.vcb.angle"), VcbKind::Angle(angle))),
        }
    }

    fn copying(&self) -> bool {
        self.copy
    }

    fn options(&self, _: &Cx<'_>) -> Vec<ToolOption> {
        vec![ToolOption {
            key: "copy",
            label: t!("tool.rotate.option.copy"),
            tip: t!("tool.rotate.option.copy_tip", copy_key = super::copy_key()),
            value: OptionValue::Toggle(self.copy),
            choices: Vec::new(),
            saved: false,
            icon: None,
            swatch: None,
        }]
    }

    fn set_option(&mut self, key: &str, value: &OptionValue) {
        if let ("copy", OptionValue::Toggle(on)) = (key, value) {
            self.copy = *on;
        }
    }

    /// Picking, a drag draws a selection rectangle; then, it places the centre at the press,
    /// the reference at the release.
    fn drag_clicks(&self) -> DragClicks {
        match self.state {
            State::Center if self.picking() => DragClicks::No,
            State::Center => DragClicks::PressAndRelease,
            _ => DragClicks::Release,
        }
    }

    fn busy(&self) -> bool {
        !matches!(self.state, State::Center) || self.picker.busy()
    }

    fn picks_first(&self) -> bool {
        true
    }

    /// Picking what it turns (docs/tools/selection.md).
    fn picking(&self) -> bool {
        matches!(self.state, State::Center) && !self.taken
    }

    fn picks_parts(&self) -> bool {
        true
    }

    fn leave(&mut self) {
        self.picker.leave();
    }

    fn back(&mut self) {
        if !self.picker.back() {
            self.reset();
        }
    }

    fn reset(&mut self) {
        self.picker = Picker::default();
        self.state = State::Center;
        self.copy = false;
        self.last = None;
        self.moving.clear();
        self.moving_paths.clear();
        self.moving_guides.clear();
        self.snap = None;
        self.grips = BoxGrips::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_only_for_a_point_off_the_plane() {
        let foot = DVec3::new(10.0, 0.0, 0.0);
        let aim = foot + DVec3::Z * 5.0;
        assert_eq!(off_plane_link(foot, Some(aim), 0.1), Some((foot, aim)));
        assert_eq!(off_plane_link(foot, Some(foot + DVec3::Z * 0.05), 0.1), None);
        assert_eq!(off_plane_link(foot, None, 0.1), None);
    }

    #[test]
    fn rotation_keeps_the_centre() {
        let c = DVec3::new(10.0, 20.0, 0.0);
        let r = rotation_about(c, DVec3::Z, 1.0);
        assert!((r.transform_point3(c) - c).length() < 1e-12);
        let p = r.transform_point3(c + DVec3::X);
        assert!((p - (c + DVec3::new(1f64.cos(), 1f64.sin(), 0.0))).length() < 1e-12);
    }
}
