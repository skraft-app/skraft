//! What the copy tools share (docs/tools/copy-array.md), after OpenCutList's Smart Handle
//! (`SmartHandleActionHandler`): picking what to copy, its box in the chosen axes, the measure,
//! the mirror, and drawing boxes and axes. The bounds are the Stretch's too.

use std::cell::RefCell;

use glam::{DAffine3, DMat3, DQuat, DVec2, DVec3};
use skraft_i18n::t;
use skraft_kernel::box_corners;
use skraft_model::{BodyOccurrence, ComponentOccurrence, EntityPath, GuidePath, Id, Part};

use crate::draw::{BoxStyle, Drawer, Ends, Pen};
use crate::tools::{Cx, Key, Moved, OptionChoice, OptionValue, PointShape, ToolInput, ToolOption, WHITE, axis_ink, copy_key};
use crate::vcb::Repeat;

/// Shift with `+` / `−` (OCL's SmartHandle): the count one more or one fewer, never below one,
/// `x` or `/` kept; `None` for any other input.
pub(in crate::tools) fn count_step(input: &ToolInput) -> Option<i64> {
    match input {
        ToolInput::Key { key: Key::More, .. } => Some(1),
        ToolInput::Key { key: Key::Fewer, .. } => Some(-1),
        _ => None,
    }
}

/// `n` stepped by `by`, at least one.
pub(in crate::tools) fn stepped(n: u32, by: i64) -> u32 {
    (n as i64 + by).clamp(1, u32::MAX as i64) as u32
}

/// `r` with its count stepped by `by`.
pub(in crate::tools) fn repeat_stepped(r: Repeat, by: i64) -> Repeat {
    match r {
        Repeat::Times(n) => Repeat::Times(stepped(n, by)),
        Repeat::Divide(n) => Repeat::Divide(stepped(n, by)),
    }
}

/// The axes option (saved): « active » the model's, « context » the active context's (the
/// default, as OCL's handle preset), « entity » the one occurrence's or body's own.
pub(in crate::tools) const AXES: &str = "axes";
pub(in crate::tools) const ACTIVE: &str = "active";
pub(in crate::tools) const CONTEXT: &str = "context";
pub(in crate::tools) const ENTITY: &str = "entity";
/// What a distance measures (saved): « outside » edge to edge (the default), « centered »
/// centre to centre, « inside » between the copies.
pub(in crate::tools) const MEASURE: &str = "measure";
pub(in crate::tools) const OUTSIDE: &str = "outside";
pub(in crate::tools) const CENTERED: &str = "centered";
pub(in crate::tools) const INSIDE: &str = "inside";
/// The copy mirrored (saved; one copy only).
pub(in crate::tools) const MIRROR: &str = "mirror";

/// How far past the box the axes are drawn (pixels).
const AXES_PX: f64 = 50.0;
/// Below this many copies their boxes are drawn.
const MAX_BOXES: usize = 100;
/// How far past the mirrored copy its badge is (pixels; OCL's 40), and its half size.
const BADGE_GAP_PX: f64 = 40.0;
const BADGE_PX: f32 = 11.0;

/// Does `m` only swap and turn over axes (each column one ±1)? Then a box stays a box, exact.
pub(in crate::tools) fn square(m: &DMat3) -> bool {
    m.to_cols_array().iter().all(|x| x.abs() < 1e-9 || (x.abs() - 1.0).abs() < 1e-9)
}

/// A running box.
struct Bounds(DVec3, DVec3);

impl Bounds {
    fn new() -> Self {
        Bounds(DVec3::INFINITY, DVec3::NEG_INFINITY)
    }

    fn add(&mut self, p: DVec3) {
        self.0 = self.0.min(p);
        self.1 = self.1.max(p);
    }

    /// A display mesh's vertices placed by `t`.
    fn add_mesh(&mut self, m: &crate::scene::DefinitionMesh, t: DAffine3) {
        for pm in &m.parts {
            for v in &pm.mesh.positions {
                self.add(t.transform_point3(pm.mesh.origin + DVec3::new(v[0] as f64, v[1] as f64, v[2] as f64)));
            }
        }
    }

    fn get(self) -> Option<(DVec3, DVec3)> {
        (self.0.x <= self.1.x).then_some((self.0, self.1))
    }
}

/// The bounds, in the axes `in_context` places in the context's, of what the occurrences
/// `occs` of the context `context` hold: a part's exact box when it lies square to the axes
/// (read from the document: there before its mesh is), else its display mesh's vertices (its
/// box's corners would swell it); a module's parts as the scene places them.
pub(crate) fn occurrences_bounds(
    cx: &Cx<'_>,
    context: &[Id],
    occs: &[&ComponentOccurrence],
    in_context: DAffine3,
) -> Option<(DVec3, DVec3)> {
    let to_world = cx.doc.transform_of(context).ok()?;
    let mut b = Bounds::new();
    // What stands in a part's stead (a generator open's source) is measured in its place.
    let mut add_part = |def: Id, chain: &[Id], t: DAffine3| {
        let (def, shape) = match cx.scene.stand_in_at(chain) {
            Some(s) => (crate::scene::SOURCE_KEY, Some(s)),
            None => (def, cx.doc.part(def).ok().map(|p| p.shape())),
        };
        let mesh = cx.scene.definition_mesh(def).filter(|m| !square(&t.matrix3) && m.parts.iter().any(|p| !p.mesh.positions.is_empty()));
        if let Some(m) = mesh {
            b.add_mesh(m, t);
        } else if let Some((lo, hi)) = shape.and_then(|s| cx.scene.bounds_of(s).or_else(|| s.vertex_bounds())) {
            box_corners(lo, hi).into_iter().for_each(|c| b.add(t.transform_point3(c)));
        }
    };
    let to_target = in_context.inverse();
    let world_to_target = (to_world * in_context).inverse();
    for o in occs {
        let chain: Vec<Id> = context.iter().copied().chain([o.id]).collect();
        if cx.doc.part(o.component).is_ok() {
            add_part(o.component, &chain, to_target * o.transform);
            continue;
        }
        for (def, places) in cx.scene.placements() {
            // The stand-in's own placement: measured as the part's it stands for.
            for p in places.iter().filter(|p| p.path.starts_with(&chain) && !p.stand_in) {
                add_part(def, &p.path, world_to_target * p.transform);
            }
        }
    }
    b.get()
}

/// The bounds, in the axes `in_part` places in the part's, of its bodies `bodies` (docs/model/bodies.md): a
/// body's exact box when square to the axes, else its mesh's vertices.
pub(crate) fn bodies_bounds(cx: &Cx<'_>, part: &Part, bodies: &[&BodyOccurrence], in_part: DAffine3) -> Option<(DVec3, DVec3)> {
    let to_target = in_part.inverse();
    let mut b = Bounds::new();
    for body in bodies {
        let t = to_target * body.placement;
        let key = cx.recipe.and_then(|r| r.body(body.id)).map(|r| r.key);
        let mesh = key.and_then(|k| cx.scene.definition_mesh(k)).filter(|_| !square(&t.matrix3));
        if let Some(m) = mesh {
            b.add_mesh(m, t);
        } else if let Some((lo, hi)) = cx.scene.bounds_of(part.solid_of(body)).or_else(|| part.solid_of(body).vertex_bounds()) {
            box_corners(lo, hi).into_iter().for_each(|c| b.add(t.transform_point3(c)));
        }
    }
    b.get()
}

/// The axes the copies are laid along (OCL's axes option).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::tools) enum Axes {
    /// The model's.
    Active,
    /// The active context's (in an open part: the part's).
    Context,
    /// The one occurrence's (or body's) own; the context's for several.
    Entity,
}

/// The axes option now (the context's by default, as OCL's copy tools).
pub(in crate::tools) fn axes(cx: &Cx<'_>) -> Axes {
    axes_or(cx, Axes::Context)
}

/// The axes option now, `default` when none is chosen: each tool's own (« Étirer »: the
/// occurrence's, as OCL's stretch).
pub(in crate::tools) fn axes_or(cx: &Cx<'_>, default: Axes) -> Axes {
    match cx.choice(AXES) {
        Some(ACTIVE) => Axes::Active,
        Some(CONTEXT) => Axes::Context,
        Some(ENTITY) => Axes::Entity,
        _ => default,
    }
}

/// What a distance measures (OCL's `copy_measure_type`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::tools) enum Measure {
    /// From the far edge of the source to the far edge of the last copy.
    Outside,
    /// From centre to centre.
    Centered,
    /// The gap between the source and the first copy… to the last.
    Inside,
}

/// The measure option now, `default` when never set (OCL's presets: edge to edge for the
/// copies, between the parts for Distribute).
pub(in crate::tools) fn measure(cx: &Cx<'_>, default: Measure) -> Measure {
    match cx.choice(MEASURE) {
        Some(OUTSIDE) => Measure::Outside,
        Some(CENTERED) => Measure::Centered,
        Some(INSIDE) => Measure::Inside,
        _ => default,
    }
}

/// What is copied — occurrences of the active context, or bodies of the open part, with the
/// guides selected with them —, in which frame the operation is, and its box in the axes chosen.
#[derive(Clone, Debug)]
pub(in crate::tools) struct Target {
    /// The entities selected (guides too).
    pub entities: Vec<Id>,
    pub moved: Moved,
    /// The axes chosen, to world.
    pub frame: DAffine3,
    /// The box, in `frame`.
    pub lo: DVec3,
    pub hi: DVec3,
    /// What is copied is one part (or body) that is that box exactly: its box is not drawn.
    pub filled: bool,
}

/// Is the solid `s`, placed in the target's axes by `t`, exactly the target's box: a box square
/// to them (its box then read exact, not from its mesh)?
pub(in crate::tools) fn fills(s: &skraft_kernel::Solid, t: DAffine3) -> bool {
    square(&t.matrix3) && s.fills_its_box()
}

impl Target {
    /// The selection `ids`, in the axes `axes`; none without an occurrence (or a body) in it.
    pub fn of(cx: &Cx<'_>, ids: &[Id], axes: Axes) -> Option<Target> {
        let to_world = |in_context: DAffine3| (in_context, cx.context_transform * in_context);
        let (frame, lo, hi, filled) = if cx.machinings_shown() {
            let (_, part, part_to_world) = cx.doc.resolve_container(&cx.open_part_path()?).ok()?;
            let bodies: Vec<&BodyOccurrence> = ids.iter().filter_map(|id| part.child(*id)).collect();
            let in_part = match (axes, &bodies[..]) {
                (_, []) => return None,
                (Axes::Entity, [b]) => b.placement,
                (Axes::Active, _) => part_to_world.inverse(),
                _ => DAffine3::IDENTITY,
            };
            let (lo, hi) = bodies_bounds(cx, &part, &bodies, in_part)?;
            let filled = matches!(&bodies[..], [b] if fills(part.solid_of(b), in_part.inverse() * b.placement));
            (part_to_world * in_part, lo, hi, filled)
        } else {
            if cx.open_part.is_some() {
                return None;
            }
            let a = cx.doc.module(cx.context_def).ok()?;
            let occs: Vec<&ComponentOccurrence> = ids.iter().filter_map(|id| a.occurrence(*id)).collect();
            let in_context = match (axes, &occs[..]) {
                (_, []) => return None,
                (Axes::Entity, [o]) => o.transform,
                (Axes::Active, _) => cx.context_transform.inverse(),
                _ => DAffine3::IDENTITY,
            };
            let (lo, hi) = occurrences_bounds(cx, cx.context, &occs, in_context)?;
            let filled =
                matches!(&occs[..], [o] if cx.placed_shape(cx.context, o).is_some_and(|s| fills(s, in_context.inverse() * o.transform)));
            let (_, frame) = to_world(in_context);
            (frame, lo, hi, filled)
        };
        Some(Target { entities: ids.to_vec(), moved: cx.moved(), frame, lo, hi, filled })
    }

    /// The parts `paths` selected at any depth (« Parts », docs/tools/selection.md), in the
    /// axes `axes`: each from its own module, their box in those axes; the guides selected
    /// at any depth with them go along, out of the box.
    pub fn of_deep(cx: &Cx<'_>, paths: &[EntityPath], axes: Axes) -> Option<Target> {
        if cx.open_part.is_some() || paths.is_empty() {
            return None;
        }
        let moved = cx.moved_deep(paths, cx.deep_guides);
        let Moved::Deep { groups, .. } = &moved else { return None };
        let frame = match (axes, paths) {
            (Axes::Entity, [p]) => cx.doc.transform_of(&p.occurrences).ok()? * cx.doc.resolve(p).ok()?.transform,
            (Axes::Active, _) => DAffine3::IDENTITY,
            _ => cx.context_transform,
        };
        let mut b: Option<(DVec3, DVec3)> = None;
        for g in groups.iter().filter(|g| g.part.is_none()) {
            let a = cx.doc.module(cx.doc.context_of(&g.parent).ok()?).ok()?;
            let occs: Vec<&ComponentOccurrence> = g.entities.iter().filter_map(|id| a.occurrence(*id)).collect();
            let in_parent = g.frame.inverse() * frame;
            let Some((lo, hi)) = occurrences_bounds(cx, &g.parent, &occs, in_parent) else { continue };
            b = Some(b.map_or((lo, hi), |(l, h)| (l.min(lo), h.max(hi))));
        }
        let (lo, hi) = b?;
        let filled = match paths {
            [p] => (|| {
                let o = cx.doc.resolve(p).ok()?;
                let to_world = cx.doc.transform_of(&p.occurrences).ok()? * o.transform;
                Some(fills(cx.placed_shape(&p.occurrences, o)?, frame.inverse() * to_world))
            })()
            .unwrap_or(false),
            _ => false,
        };
        Some(Target { entities: Vec::new(), moved, frame, lo, hi, filled })
    }

    pub fn center(&self) -> DVec3 {
        (self.lo + self.hi) * 0.5
    }

    pub fn half(&self) -> DVec3 {
        (self.hi - self.lo) * 0.5
    }

    /// The axis `k` of the frame, in the world (unit).
    pub fn dir(&self, k: usize) -> DVec3 {
        self.frame.matrix3.col(k).normalize()
    }

    /// A point of the frame, in the world.
    pub fn world(&self, p: DVec3) -> DVec3 {
        self.frame.transform_point3(p)
    }

    /// A world point, in the frame.
    pub fn local(&self, p: DVec3) -> DVec3 {
        self.frame.inverse().transform_point3(p)
    }

    /// The world motion moving by `v` in the frame.
    pub fn translation(&self, v: DVec3) -> DAffine3 {
        DAffine3::from_translation(self.frame.transform_vector3(v))
    }

    /// The operation: the copies at the world transforms `placements`, the sources moved by
    /// `moved` (world).
    pub fn operation(&self, moved: DAffine3, placements: &[DAffine3]) -> skraft_model::Operation {
        self.moved.copies(self.entities.clone(), moved, placements)
    }
}

/// How far from the box's centre its surface lies along the unit `u` (in its axes): the half
/// box seen along a line (OCL's `evs`, from the face the line leaves the box by).
pub(in crate::tools) fn half_along(half: DVec3, u: DVec3) -> f64 {
    (0..3).filter(|k| u[*k].abs() > 1e-12).map(|k| half[k] / u[k].abs()).fold(f64::INFINITY, f64::min).min(f64::MAX)
}

/// The least lengths along a way for `f` copies of a box `h` deep along it (half), measured as
/// `measure` says (OCL's `dlmin`, `dmin`): where the cursor stops (from the box's centre), and
/// the least measure typed.
pub(in crate::tools) fn minimums(h: f64, f: f64, measure: Measure) -> (f64, f64) {
    match measure {
        Measure::Outside => (h * (2.0 * f + 1.0), h * (2.0 * f + 2.0)),
        Measure::Centered => (h * 2.0 * f, h * 2.0 * f),
        Measure::Inside => (h * (2.0 * f - 1.0), h * (2.0 * f - 2.0)),
    }
}

/// A measure typed, unsigned, at least `min` (the least measure, [`minimums`]), else why it is
/// refused.
pub(in crate::tools) fn at_least(cx: &Cx<'_>, typed: f64, min: f64) -> Result<f64, String> {
    let typed = typed.abs();
    if typed < min - 1e-9 {
        let f = |v: f64| crate::vcb::format(v, cx.units());
        return Err(t!("tool.handle.say.min_distance", value = f(typed), min = f(min)));
    }
    Ok(typed)
}

/// The axis of the box (in its axes) the vector `v` from its centre leaves it by (OCL's test of
/// the bottom, left and front planes): its face's axis; X for no vector.
pub(in crate::tools) fn leaving_axis(half: DVec3, v: DVec3) -> usize {
    let ratio = |k: usize| v[k].abs() / half[k].max(1e-9);
    (0..3).fold(0, |best, k| if ratio(k) > ratio(best) + 1e-12 { k } else { best })
}

/// The rotation of `angle` about the line through `center` along `axis` (world).
pub(in crate::tools) fn rotation_about(center: DVec3, axis: DVec3, angle: f64) -> DAffine3 {
    DAffine3::from_translation(center)
        * DAffine3::from_quat(DQuat::from_axis_angle(axis.normalize(), angle))
        * DAffine3::from_translation(-center)
}

/// The world reflection across the plane through `at` normal to the unit `n`.
pub(in crate::tools) fn reflection(at: DVec3, n: DVec3) -> DAffine3 {
    let m = DMat3::IDENTITY - 2.0 * DMat3::from_cols(n * n.x, n * n.y, n * n.z);
    DAffine3::from_translation(at) * DAffine3::from_mat3(m) * DAffine3::from_translation(-at)
}

/// The mirror's badge (OCL's): past the point `at` (world) along the unit `dir`, `reach` (world)
/// then 40 pixels further, on `background`.
pub(in crate::tools) fn mirror_badge(d: &mut Drawer<'_>, at: DVec3, dir: DVec3, reach: f64, background: [f32; 4]) {
    let gap = d.px(at, BADGE_GAP_PX);
    d.grip(at + dir * (reach + gap), BADGE_PX, Some(background), Some(WHITE), PointShape::Mirror);
}

/// A measure line `a`–`b`, dashed, over everything (seen through what lies between); bold
/// while an axis is locked.
pub(in crate::tools) fn draw_measure(cx: &Cx<'_>, d: &mut Drawer<'_>, a: DVec3, b: DVec3, color: [f32; 4]) {
    d.pen(Pen::dimension(color).bold_if(cx.axis_lock.is_some())).line(a, b);
}

/// The box of `target` placed by `to_world`, dotted in ink, in the scene (hidden behind faces: no front
/// drawn over them, OCL's `shell_on_top`); none when what is copied fills it.
pub(in crate::tools) fn draw_box(d: &mut Drawer<'_>, target: &Target, to_world: DAffine3) {
    if !target.filled {
        dotted_box(d, target.lo, target.hi, to_world);
    }
}

/// The box `lo..hi` placed by `to_world`, dotted in ink, in the scene (the copy tools' and the
/// stretch's, docs/tools/copy-array.md « Preview »).
pub(in crate::tools) fn dotted_box(d: &mut Drawer<'_>, lo: DVec3, hi: DVec3, to_world: DAffine3) {
    d.in_frame(to_world, |d| {
        d.pen(Pen::new(crate::tools::INK).dotted()).box_styled(lo, hi, BoxStyle { shell_on_top: false, ..Default::default() });
    });
}

/// The source's box and the copies' at the world transforms `copies` (not too many).
pub(in crate::tools) fn draw_boxes(d: &mut Drawer<'_>, target: &Target, copies: &[DAffine3]) {
    draw_box(d, target, target.frame);
    if copies.len() <= MAX_BOXES {
        for c in copies {
            draw_box(d, target, *c * target.frame);
        }
    }
}

/// The axes of the target through its centre, past its box, in the scene, with arrows at both
/// ends; but those `skip` says (OCL's `_preview_edit_axes`). Bold for a locked one, its heads
/// too.
pub(in crate::tools) fn draw_axes(d: &mut Drawer<'_>, target: &Target, skip: impl Fn(usize) -> bool, locked: Option<usize>) {
    let c = target.world(target.center());
    let pad = d.px(c, AXES_PX);
    for k in (0..3).filter(|k| !skip(*k)) {
        let reach = target.half()[k] + pad;
        let (a, b) = (c - target.dir(k) * reach, c + target.dir(k) * reach);
        let color = axis_ink(k);
        d.pen(Pen::new(color).bold_if(locked == Some(k))).edge(a, b, Ends::Both);
    }
}

/// The axis whose line through `start` (world) passes nearest the cursor on screen.
pub(in crate::tools) fn nearest_axis_on_screen(cx: &Cx<'_>, target: &Target, start: DVec3, px: DVec2) -> usize {
    let len = cx.camera.world_per_pixel(cx.size, start) * 100.0;
    let Some(s) = cx.camera.project(start, cx.size) else { return 0 };
    let distance = |k: usize| {
        let Some(e) = cx.camera.project(start + target.dir(k) * len, cx.size) else { return f64::INFINITY };
        let d = e - s;
        if d.length() < 1e-9 {
            return f64::INFINITY;
        }
        let n = DVec2::new(-d.y, d.x).normalize();
        (px - s).dot(n).abs()
    };
    (0..3).fold(0, |best, k| if distance(k) < distance(best) { k } else { best })
}

/// The target worked out last, and what from (asked again at each input and preview, costly
/// for many occurrences: their bounds).
#[derive(Default)]
pub(in crate::tools) struct Memo(RefCell<Option<(MemoKey, Option<Target>)>>);

#[derive(Clone, Debug, PartialEq)]
struct MemoKey {
    generation: u64,
    context: Vec<Id>,
    open_part: Option<Id>,
    shown: bool,
    selection: Vec<Id>,
    deep: Vec<EntityPath>,
    deep_guides: Vec<GuidePath>,
    axes: Axes,
}

impl Memo {
    pub fn target(&self, cx: &Cx<'_>) -> Option<Target> {
        let key = MemoKey {
            generation: cx.scene.generation(),
            context: cx.context.to_vec(),
            open_part: cx.open_part,
            shown: cx.machinings_shown(),
            selection: cx.selection.to_vec(),
            deep: cx.deep.to_vec(),
            deep_guides: cx.deep_guides.to_vec(),
            axes: axes(cx),
        };
        if let Some((k, t)) = &*self.0.borrow()
            && *k == key
        {
            return t.clone();
        }
        let t = if key.deep.is_empty() { Target::of(cx, &key.selection, key.axes) } else { Target::of_deep(cx, &key.deep, key.axes) };
        *self.0.borrow_mut() = Some((key, t.clone()));
        t
    }
}

impl Clone for Memo {
    fn clone(&self) -> Self {
        Memo(RefCell::new(self.0.borrow().clone()))
    }
}

/// The options the copy tools share: the measure (`measures`: those offered, the first the
/// default), the axes and, when `mirror`, the mirror.
/// The option « Axes » (`AXES`) of every tool working along axes — the copy tools, « Étirer »,
/// « Retourner », the cut tools: the model's, the context's or each entity's, `now` the one
/// chosen ([`axes_or`]), its tip and its choices' saying what the tool does along them (`tips`:
/// the option's, then the model's, the context's, the entity's).
pub(in crate::tools) fn axes_option(now: Axes, tips: [String; 4]) -> ToolOption {
    let [tip, active, context, entity] = tips;
    let choice = |value: &'static str, label: String, tip: String, icon: &'static str| OptionChoice { value, label, tip, icon: Some(icon) };
    let value = match now {
        Axes::Active => ACTIVE,
        Axes::Context => CONTEXT,
        Axes::Entity => ENTITY,
    };
    ToolOption {
        key: AXES,
        label: t!("tool.handle.option.axes"),
        tip,
        value: OptionValue::Choice(value.into()),
        choices: vec![
            choice(ACTIVE, t!("tool.handle.option.active"), active, "axes_active"),
            choice(CONTEXT, t!("tool.handle.option.context"), context, "axes_context"),
            choice(ENTITY, t!("tool.handle.option.entity"), entity, "axes_entity"),
        ],
        saved: true,
        icon: None,
        swatch: None,
    }
}

pub(in crate::tools) fn options(cx: &Cx<'_>, measures: &[Measure], mirror: bool) -> Vec<ToolOption> {
    let choice = |value: &'static str, label: String, tip: String, icon: Option<&'static str>| OptionChoice { value, label, tip, icon };
    let measure_choice = |m: Measure| match m {
        Measure::Outside => {
            choice(OUTSIDE, t!("tool.handle.option.outside"), t!("tool.handle.option.outside_tip"), Some("copy_measure_outside"))
        }
        Measure::Centered => {
            choice(CENTERED, t!("tool.handle.option.centered"), t!("tool.handle.option.centered_tip"), Some("copy_measure_centered"))
        }
        Measure::Inside => {
            choice(INSIDE, t!("tool.handle.option.inside"), t!("tool.handle.option.inside_tip"), Some("copy_measure_inside"))
        }
    };
    let measure_value = match measure(cx, measures[0]) {
        Measure::Outside => OUTSIDE,
        Measure::Centered => CENTERED,
        Measure::Inside => INSIDE,
    };
    let mut out = vec![
        ToolOption {
            key: MEASURE,
            label: t!("tool.handle.option.measure"),
            tip: t!("tool.handle.option.measure_tip"),
            value: OptionValue::Choice(measure_value.into()),
            choices: measures.iter().map(|m| measure_choice(*m)).collect(),
            saved: true,
            icon: None,
            swatch: None,
        },
        axes_option(
            axes(cx),
            [
                t!("tool.handle.option.axes_tip"),
                t!("tool.handle.option.active_tip"),
                t!("tool.handle.option.context_tip"),
                t!("tool.handle.option.entity_tip"),
            ],
        ),
    ];
    if mirror {
        out.push(ToolOption {
            key: MIRROR,
            label: t!("tool.handle.option.mirror"),
            tip: t!("tool.handle.option.mirror_tip", copy_key = copy_key()),
            value: OptionValue::Toggle(cx.toggle(MIRROR)),
            choices: Vec::new(),
            saved: true,
            icon: Some("mirror"),
            swatch: None,
        });
    }
    out
}

#[cfg(test)]
pub(in crate::tools) mod tests {
    use super::*;

    /// A box 100 × 40 × 20 from the origin, one occurrence of the root, in the world's axes:
    /// the copy tools' tests' target.
    pub(in crate::tools) fn target() -> Target {
        Target {
            entities: vec![Id(1)],
            moved: Moved::Occurrences { context: Id(0), frame: DAffine3::IDENTITY },
            frame: DAffine3::IDENTITY,
            lo: DVec3::ZERO,
            hi: DVec3::new(100.0, 40.0, 20.0),
            filled: false,
        }
    }

    #[test]
    fn rotation_keeps_the_centre() {
        let c = DVec3::new(10.0, 20.0, 0.0);
        let r = rotation_about(c, DVec3::Z, 1.0);
        assert!((r.transform_point3(c) - c).length() < 1e-12);
        let p = r.transform_point3(c + DVec3::X);
        assert!((p - (c + DVec3::new(1f64.cos(), 1f64.sin(), 0.0))).length() < 1e-12);
    }

    #[test]
    fn the_half_box_along_a_line_and_the_face_it_leaves_by() {
        let half = DVec3::new(50.0, 20.0, 10.0);
        assert!((half_along(half, DVec3::X) - 50.0).abs() < 1e-12);
        assert!((half_along(half, -DVec3::Y) - 20.0).abs() < 1e-12);
        let u = DVec3::new(1.0, 1.0, 0.0).normalize();
        assert!((half_along(half, u) - 20.0 * 2f64.sqrt()).abs() < 1e-9);
        assert_eq!(leaving_axis(half, DVec3::new(100.0, 30.0, 0.0)), 0);
        assert_eq!(leaving_axis(half, DVec3::new(10.0, 30.0, 0.0)), 1);
        assert_eq!(leaving_axis(half, DVec3::new(10.0, 3.0, -20.0)), 2);
        assert_eq!(leaving_axis(half, DVec3::ZERO), 0);
    }

    #[test]
    fn a_reflection_mirrors_across_its_plane() {
        let r = reflection(DVec3::new(100.0, 0.0, 0.0), DVec3::X);
        assert!((r.transform_point3(DVec3::new(90.0, 5.0, 7.0)) - DVec3::new(110.0, 5.0, 7.0)).length() < 1e-12);
        assert!(r.matrix3.determinant() < 0.0);
        assert!(skraft_model_rigid(&r));
    }

    fn skraft_model_rigid(t: &DAffine3) -> bool {
        let m = t.matrix3;
        (m.transpose() * m).abs_diff_eq(DMat3::IDENTITY, 1e-12)
    }
}
