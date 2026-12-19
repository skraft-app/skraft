//! The cut plane: what the tools cutting parts by a plane share (docs/tools/slice.md), after
//! OpenCutList's `SmartReshapeSliceActionHandler` — the parts picked, the reference plane, a plane
//! parallel to it at a distance, the generator open read again, and their drawings. Each tool
//! keeps its own steps past the plane, its texts and what it makes.
//!
//! - **Pick** as the copy tools ([`Picker`]): the selection, else a click on a part.
//! - **Reference**: a face anywhere in the model (« face », its plane), or a plane through three
//!   points (« points »: each clicked, an arrow locking the next on an axis through the last);
//!   the arrows take instead the end of the selection's box along an axis (→ red, ← green, ↑ blue,
//!   in the axes chosen), ↓ going back to the plane picked.
//! - **Plane**: parallel to the reference at the cursor's distance, or the distance typed.

use glam::{DVec2, DVec3};
use skraft_i18n::t;
use skraft_kernel::Bound;
use skraft_model::{EntityPath, GeneratorKind, Operation, Slice};

use crate::draw::{Brush, Drawer, Ends, Pen};
use crate::tools::kit::face::{Face, plane_at};
use crate::tools::kit::generator::{TakenPart, picked, picked_paths, taken_parts};
use crate::tools::kit::handle::{Axes, Target, dotted_box, draw_measure};
use crate::tools::kit::pick::Picker;
use crate::tools::{Command, Cursor, Cx, Key, OptionChoice, OptionValue, Preview, Tool, ToolInput, ToolOption, axis_ink};

/// How the reference is taken (saved): a face, or three points.
const REFERENCE: &str = "slice_reference";
const FACE: &str = "face";
const POINTS: &str = "points";

/// How far past the selection a plane is drawn (pixels; OCL's `PX_INFLATE_VALUE`).
const PLANE_PX: f64 = 50.0;
/// The planes' fill opacity: crossing parts, or not (OCL's 0.3, 0.1).
const FILL: f32 = 0.3;
const FILL_IDLE: f32 = 0.1;
/// The reference's colour (OCL's magenta), and the kept side's arrow length (pixels).
const MAGENTA: [f32; 4] = [1.0, 0.0, 1.0, 1.0];
const ARROW_PX: f64 = 75.0;
/// How far the kept side's arrow stands off the fixed planes' measure, in the plane (pixels).
const ARROW_OFF_PX: f64 = 24.0;
/// The radius of the dots on a measure of fixed planes (the kit's « Round dot »).
const DOT: f32 = 3.0;
/// How far a reference's outline comes towards the eye (pixels).
const EYE_PX: f64 = 2.0;
/// The reference's sides' width (OCL's 2 px; 3 locked, [`crate::draw::BOLD`]).
const SIDE: f32 = 2.0;
/// Thinner than this, a piece is none (mm).
pub(in crate::tools) const THINNEST: f64 = 1e-3;

/// What the reference plane is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::tools) enum Kind {
    Face,
    Points,
    /// The end of the selection's box along the axis `k` nearest the cursor.
    Axis(usize),
}

/// A reference plane (world): a point of it, its unit normal, what it is, and its outline.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::tools) struct Reference {
    pub point: DVec3,
    pub normal: DVec3,
    pub kind: Kind,
    pub outline: Vec<(DVec3, DVec3)>,
}

/// Where the cut plane is: the steps it shares, a tool adding its own past [`Stage::Plane`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::tools) enum Stage {
    /// The generator open, at rest: its planes shown as they cut (docs/decisions/0078).
    Rest,
    Reference,
    /// The plane placed from the reference (or, by the tool, the planes past it).
    Plane,
}

/// What a plane does to a part taken.
impl TakenPart {
    /// Does the plane through `p` normal to `n` cross it?
    pub fn crossed(&self, p: DVec3, n: DVec3) -> bool {
        let (a, b) = self.extent(n);
        let z = p.dot(n);
        a < z - THINNEST && b > z + THINNEST
    }
}

/// The extent of `parts` along the unit world direction `dir`.
pub(in crate::tools) fn span(parts: &[TakenPart], dir: DVec3) -> (f64, f64) {
    parts.iter().map(|s| s.extent(dir)).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), (x, y)| (a.min(x), b.max(y)))
}

/// The measure drawn with the planes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::tools) enum Measure {
    /// The planes fixed (spread, or the generator open at rest): across the whole selection, a
    /// dot at its ends and at each plane, each piece's length between.
    Fixed,
    /// One plane following the cursor: from the reference to it, its length the measurements
    /// box's field `field` when given.
    Live(Option<usize>),
    None,
}

#[derive(Clone)]
pub(in crate::tools) struct CutPlane {
    pub picker: Picker,
    pub stage: Stage,
    /// The reference under the cursor (a face, or the plane of the points so far).
    pub hover: Option<Reference>,
    /// The points placed (« points »), the one under the cursor (the point inferred, `raw`,
    /// projected on the axis locked), the axis the next is locked on.
    pub points: Vec<DVec3>,
    pub point: Option<DVec3>,
    pub raw: Option<DVec3>,
    pub lock: Option<usize>,
    /// The point inferred under the cursor, marked as the inferences are.
    pub snap: Option<crate::infer::Inference>,
    /// The plane picked (a face or three points), which ↓ goes back to from an axis.
    pub picked: Option<Reference>,
    pub reference: Option<Reference>,
    /// The plane's distance from the reference, along its normal.
    pub distance: f64,
    /// Where the cursor last was (the arrows' axis reference reads its end from it).
    pub last_px: Option<DVec2>,
    /// The selection taken: past the pick step.
    pub aimed: bool,
    /// The options as last seen (the status bar has no view of them).
    pub by_points: bool,
    /// Started in a generator open: read from the editor ([`Cx::generator_edit`]), never kept
    /// here — an option changed leaves it open.
    pub editing: bool,
    /// The parts it cut, kept with its step for a value typed after it: the selection taken is
    /// let go once it cuts (docs/tools/interaction.md#the-previous-tool).
    pub kept: Option<Vec<EntityPath>>,
}

impl Default for CutPlane {
    fn default() -> Self {
        CutPlane {
            picker: Picker::default(),
            stage: Stage::Reference,
            hover: None,
            points: Vec::new(),
            point: None,
            raw: None,
            lock: None,
            snap: None,
            picked: None,
            reference: None,
            distance: 0.0,
            last_px: None,
            aimed: false,
            by_points: false,
            editing: false,
            kept: None,
        }
    }
}

/// The axes option now (the part's own by default, as OCL's slice).
fn axes(cx: &Cx<'_>) -> Axes {
    crate::tools::kit::handle::axes_or(cx, Axes::Entity)
}

pub(in crate::tools) fn by_points(cx: &Cx<'_>) -> bool {
    cx.choice(REFERENCE) == Some(POINTS)
}

impl CutPlane {
    /// Still picking the parts (none taken, or not aimed at yet), out of a generator open.
    pub fn picking(&self, cx: &Cx<'_>) -> bool {
        self.kept.is_none() && crate::tools::kit::generator::picking(&self.picker, cx)
    }

    /// An input while picking: to the picker.
    pub fn pick(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        let out = self.picker.input(input, cx).0;
        self.aimed = self.picker.taken(cx) && self.picker.aims();
        self.by_points = by_points(cx);
        out
    }

    /// An input past the pick: the options read, the cursor kept for the arrows.
    pub fn enter(&mut self, input: &ToolInput, cx: &Cx<'_>) {
        self.aimed = true;
        self.by_points = by_points(cx);
        if let Some(px) = input_px(input) {
            self.last_px = Some(px);
        }
    }

    /// The options and the selection read as the tool starts; in a generator open, at rest.
    pub fn started(&mut self, cx: &Cx<'_>) {
        self.by_points = by_points(cx);
        self.aimed = self.picker.taken(cx) && self.picker.aims();
        if cx.generator_edit.is_some() {
            (self.editing, self.aimed) = (true, true);
            self.at_rest();
        }
    }

    /// The parts the tool cuts: those the selection holds, at any depth.
    pub fn parts(&self, cx: &Cx<'_>) -> Vec<TakenPart> {
        match &self.kept {
            Some(paths) => taken_parts(cx, paths.clone()),
            None => picked(&self.picker, cx),
        }
    }

    /// This plane as it cuts now, its parts kept: the step a value typed after it plays again.
    pub fn kept(&self, cx: &Cx<'_>) -> CutPlane {
        let kept = self.kept.clone().unwrap_or_else(|| picked_paths(&self.picker, cx));
        CutPlane { kept: Some(kept), ..self.clone() }
    }

    /// The selection's box in the axes chosen (the arrows' ends).
    fn target(&self, cx: &Cx<'_>) -> Option<Target> {
        if let Some(e) = cx.generator_edit {
            return Target::of_deep(cx, std::slice::from_ref(&e.source), axes(cx));
        }
        let deep = self.picker.deep(cx);
        if deep.is_empty() { Target::of(cx, &self.picker.selection(cx), axes(cx)) } else { Target::of_deep(cx, &deep, axes(cx)) }
    }

    /// The end of the selection's box along its axis `k` nearest the cursor at `px`: its
    /// normal pointing into the box (OCL's axis reference).
    pub fn axis_reference(&self, cx: &Cx<'_>, k: usize, px: DVec2) -> Option<Reference> {
        let t = self.target(cx)?;
        let dir = t.dir(k);
        let c = t.world(t.center());
        let near = cx.ray(px).closest_on_line(c, dir);
        let along = (near - c).dot(dir);
        let (normal, end) = if along < 0.0 { (dir, -t.half()[k]) } else { (-dir, t.half()[k]) };
        let point = c + dir * end;
        // Its outline: the box's face at that end.
        let (i, j) = ((k + 1) % 3, (k + 2) % 3);
        let mut lo = t.lo;
        lo[k] = if along < 0.0 { t.lo[k] } else { t.hi[k] };
        let (ei, ej) = (DVec3::AXES[i] * (t.hi[i] - t.lo[i]), DVec3::AXES[j] * (t.hi[j] - t.lo[j]));
        let corners = [lo, lo + ei, lo + ei + ej, lo + ej].map(|p| t.world(p));
        let outline = (0..4).map(|n| (corners[n], corners[(n + 1) % 4])).collect();
        Some(Reference { point, normal, kind: Kind::Axis(k), outline })
    }

    /// The face under `px` as a reference: its plane, its sides.
    fn face_reference(cx: &Cx<'_>, px: DVec2) -> Option<Reference> {
        let hit = cx.pick(px)?;
        let (point, normal) = plane_at(cx.scene, &hit)?;
        let outline = Face::at(cx.scene, &hit).map(|f| f.sides).unwrap_or_default();
        Some(Reference { point, normal, kind: Kind::Face, outline })
    }

    /// The point under `px` (« points »): inferred, else on the ground; on the axis locked
    /// through the last point.
    fn aim_point(&mut self, cx: &Cx<'_>, px: DVec2) {
        let inf = cx.infer(px, |_| true, None);
        self.snap = inf.clone();
        let mut p = inf.map(|i| i.point).or_else(|| {
            let (o, n) = cx.ground();
            cx.ray(px).hit_plane(o, n)
        });
        self.raw = p;
        if let (Some(k), Some(last)) = (self.lock, self.points.last()) {
            p = Some(cx.ray(px).closest_on_line(*last, cx.axis(k)));
        }
        self.point = p;
        self.hover = match (&self.points[..], p) {
            ([a, b], Some(c)) => plane_of(*a, *b, c),
            _ => None,
        };
    }

    /// The plane's distance under `px`: the point inferred (else the cursor's line) projected on
    /// the reference's normal; a plane through points turned to the cursor's side.
    pub fn aim_distance(&mut self, cx: &Cx<'_>, px: DVec2) {
        if let Some(Kind::Axis(k)) = self.reference.as_ref().map(|r| r.kind) {
            self.reference = self.axis_reference(cx, k, px);
        }
        let Some(r) = self.reference.as_mut() else { return };
        let inf = cx.infer(px, |_| true, None);
        let p = inf.as_ref().map(|i| i.point).unwrap_or_else(|| cx.ray(px).closest_on_line(r.point, r.normal));
        self.snap = inf;
        let mut d = (p - r.point).dot(r.normal);
        if r.kind == Kind::Points && d < 0.0 {
            r.normal = -r.normal;
            d = -d;
        }
        self.distance = d;
    }

    /// The plane through the reference at the distance now: a point of it.
    pub fn plane_point(&self) -> Option<DVec3> {
        self.reference.as_ref().map(|r| r.point + r.normal * self.distance)
    }

    /// The reference validated: on to the plane.
    pub fn referenced(&mut self, r: Reference) {
        self.reference = Some(r);
        self.distance = 0.0;
        self.stage = Stage::Plane;
    }

    /// An input at the reference step: a face, or the points one by one.
    pub fn input_reference(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        match input {
            ToolInput::Hover { px } if by_points(cx) => self.aim_point(cx, *px),
            ToolInput::Hover { px } => self.hover = Self::face_reference(cx, *px),
            ToolInput::Click { px, .. } if by_points(cx) => {
                self.aim_point(cx, *px);
                if self.points.len() == 3 {
                    let r = plane_of(self.points[0], self.points[1], self.points[2]);
                    if let Some(r) = r {
                        self.picked = Some(r.clone());
                        self.referenced(r);
                    }
                    return vec![];
                }
                let Some(p) = self.point else { return vec![] };
                let ok = match &self.points[..] {
                    [] => true,
                    [a] => (p - *a).length() > THINNEST,
                    [a, b] => plane_of(*a, *b, p).is_some(),
                    _ => false,
                };
                if !ok {
                    return vec![crate::tools::refuse(t!("tool.cut_plane.say.bad_point"))];
                }
                self.points.push(p);
                self.lock = None;
                // The third point validates the plane at once (OCL's).
                if let [a, b, c] = self.points[..]
                    && let Some(r) = plane_of(a, b, c)
                {
                    self.picked = Some(r.clone());
                    self.referenced(r);
                }
            }
            ToolInput::Click { px, .. } => match Self::face_reference(cx, *px) {
                Some(r) => {
                    self.picked = Some(r.clone());
                    self.referenced(r);
                }
                // In the generator open: off its source, left (as a node is).
                None if cx.generator_edit.is_some() => return vec![Command::LeaveGenerator(Some(*px))],
                None => return vec![crate::tools::refuse(t!("tool.cut_plane.say.no_face"))],
            },
            _ => {}
        }
        vec![]
    }

    /// The arrows, at the reference or the plane: the next point locked on an axis through the
    /// last; else the end of the selection along an axis, ↓ the plane picked again. `None` when
    /// the input is not theirs.
    pub fn input_arrows(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Option<Vec<Command>> {
        let ToolInput::Key { key, .. } = input else { return None };
        let k = match key {
            Key::Right => Some(0),
            Key::Left => Some(1),
            Key::Up => Some(2),
            _ => None,
        };
        if self.stage == Stage::Reference && by_points(cx) && !self.points.is_empty() && self.points.len() < 3 {
            // Locking the next point on an axis through the last.
            match (key, k) {
                (Key::Down, _) => self.lock = None,
                (_, Some(k)) => self.lock = if self.lock == Some(k) { None } else { Some(k) },
                _ => {}
            }
            return Some(vec![]);
        }
        if let Some(k) = k {
            let px = self.last_px.unwrap_or_default();
            if let Some(r) = self.axis_reference(cx, k, px) {
                self.referenced(r);
            }
            return Some(vec![]);
        }
        if *key == Key::Down && self.stage == Stage::Plane {
            match (&self.reference, &self.picked) {
                (Some(r), Some(p)) if matches!(r.kind, Kind::Axis(_)) => {
                    let p = p.clone();
                    self.referenced(p);
                }
                _ => {
                    self.stage = Stage::Reference;
                    self.reference = None;
                }
            }
            return Some(vec![]);
        }
        None
    }

    /// The operation of the `targets` a tool made, with the parts it erases: in the generator
    /// open, its one generator set; else the parts generated, the others taken kept.
    pub fn generate(cx: &Cx<'_>, parts: &[TakenPart], targets: Vec<(EntityPath, Slice)>, removed: Vec<EntityPath>) -> Option<Operation> {
        // The parts taken that no plane crosses, not erased: they keep their shape, and so their
        // twins elsewhere (docs/model/twins.md).
        let kept: Vec<EntityPath> = parts
            .iter()
            .filter(|p| !targets.iter().any(|(t, _)| *t == p.path) && !removed.contains(&p.path))
            .map(|p| p.path.clone())
            .collect();
        let targets = targets.into_iter().map(|(p, s)| (p, GeneratorKind::Slice(s))).collect();
        crate::tools::kit::generator::operation(cx, targets, kept, removed)
    }

    /// At rest in the generator open: what it cuts read again on the next input.
    pub fn at_rest(&mut self) {
        self.stage = Stage::Rest;
        self.points.clear();
        (self.point, self.raw, self.hover, self.reference, self.picked, self.lock, self.snap) = (None, None, None, None, None, None, None);
    }

    /// Is `px` on the plane of the generator open (as drawn: past the source by its margin)?
    fn on_plane(&self, cx: &Cx<'_>, r: &Reference, px: DVec2) -> bool {
        let parts = self.parts(cx);
        let at = r.point + r.normal * self.distance;
        let Some(q) = cx.ray(px).hit_plane(at, r.normal) else { return false };
        let pad = cx.camera.world_per_pixel(cx.size, at) * PLANE_PX;
        let u = r.normal.any_orthonormal_vector();
        let v = r.normal.cross(u);
        let inside = |dir: DVec3| {
            let (a, b) = span(&parts, dir);
            (a - pad..=b + pad).contains(&q.dot(dir))
        };
        inside(u) && inside(v)
    }

    /// An input at rest in the generator open, the reference `r` read on it: Enter leaves it;
    /// a click on its plane (when `movable`) takes it again, on its source a new reference,
    /// elsewhere leaves it. What is the tool's comes back.
    pub fn input_rest(&mut self, input: &ToolInput, cx: &Cx<'_>, r: Reference, movable: bool) -> Rest {
        match input {
            // Enter: validated, left (as a click off its source).
            ToolInput::Key { key: Key::Enter, .. } => Rest::Done(vec![Command::LeaveGenerator(None)]),
            ToolInput::Key { key: key @ (Key::Right | Key::Left | Key::Up), .. } => {
                let k = match key {
                    Key::Right => 0,
                    Key::Left => 1,
                    _ => 2,
                };
                match self.axis_reference(cx, k, self.last_px.unwrap_or_default()) {
                    Some(a) => Rest::Axis(a),
                    None => Rest::Done(vec![]),
                }
            }
            ToolInput::Value(crate::vcb::VcbValue::Lengths(l)) => Rest::Length(l[0]),
            ToolInput::Click { px, .. } => {
                // Its one plane: taken again, it follows the cursor.
                if movable && self.on_plane(cx, &r, *px) {
                    self.picked = Some(r.clone());
                    self.reference = Some(r);
                    self.stage = Stage::Plane;
                    return Rest::Done(vec![]);
                }
                let source = cx.generator_edit.map(|e| e.source.clone());
                let on_source = cx.pick(*px).is_some_and(|h| Some(&h.path) == source.as_ref());
                if !on_source {
                    return Rest::Done(vec![Command::LeaveGenerator(Some(*px))]);
                }
                self.stage = Stage::Reference;
                Rest::Reference(self.input_reference(input, cx))
            }
            _ => Rest::Other,
        }
    }

    /// Esc, past the pick: in the generator open, from the plane at rest to the reference
    /// (then Esc leaves it), from a plane placed back to rest; else from the plane to the
    /// reference, a point taken back, the pick.
    pub fn back(&mut self) {
        match self.stage {
            Stage::Rest if self.editing => {
                self.stage = Stage::Reference;
                self.reference = None;
            }
            Stage::Rest => {}
            Stage::Reference if !self.points.is_empty() => {
                self.points.pop();
                self.lock = None;
            }
            _ if self.editing => self.at_rest(),
            Stage::Plane => {
                self.stage = Stage::Reference;
                self.reference = None;
                self.picked = None;
            }
            Stage::Reference => self.picker.drop(),
        }
    }

    /// Something to step back from (Esc): in the generator open, past its reference only.
    pub fn busy(&self) -> bool {
        let past = self.stage != Stage::Reference || !self.points.is_empty();
        if self.editing { past } else { self.picker.busy() || past }
    }

    /// The cursor of a cut tool whose own is `own`: the picker's while picking, none at the
    /// reference (the face or the points under it say it).
    pub fn cursor(&self, cx: &Cx<'_>, own: Cursor) -> Option<Cursor> {
        if self.picking(cx) {
            return Some(self.picker.cursor(cx, own));
        }
        (self.stage != Stage::Reference).then_some(own)
    }

    pub fn leave(&mut self) {
        self.hover = None;
        self.point = None;
        self.picker.leave();
    }

    /// The status of the pick and the reference (`pick`, `face`: the tool's), none past them.
    pub fn status(&self, pick: String, face: String) -> Option<String> {
        if !self.aimed {
            return Some(self.picker.status(pick, t!("tool.handle.hint.gather")));
        }
        Some(match self.stage {
            Stage::Reference if self.points.len() == 3 => t!("tool.cut_plane.hint.points_done"),
            Stage::Reference if !self.points.is_empty() => t!("tool.cut_plane.hint.point", index = self.points.len() + 1),
            Stage::Reference if self.by_points => t!("tool.cut_plane.hint.point", index = 1),
            Stage::Reference => face,
            _ => return None,
        })
    }

    /// The steps before the plane's (OCL's): the pick (none in the generator open), the
    /// reference — one step, or one per point and one to validate them.
    pub fn steps_before(&self) -> usize {
        usize::from(!self.editing) + if self.by_points { 4 } else { 1 }
    }

    /// The step of the pick and the reference (`pick`: the tool's text), none past them.
    pub fn step(&self, pick: String) -> Option<(usize, String)> {
        let first = usize::from(!self.editing);
        Some(match self.stage {
            _ if !self.aimed => (0, pick),
            Stage::Reference if self.by_points && self.points.len() >= 3 => (first + 3, t!("tool.cut_plane.step.points_validate")),
            Stage::Reference if self.by_points => {
                (first + self.points.len(), t!("tool.cut_plane.step.point", index = self.points.len() + 1))
            }
            Stage::Reference => (first, t!("tool.cut_plane.step.reference")),
            _ => return None,
        })
    }

    /// The options it shares: the reference, the axes, the scope (`scope`: its tip, the tips of
    /// its two choices; none in the generator open, whose generator is what changes).
    pub fn options(cx: &Cx<'_>, scope_tips: [String; 3]) -> Vec<ToolOption> {
        let [scope_tip, this_tip, all_tip] = scope_tips;
        let mut options = vec![
            ToolOption {
                key: REFERENCE,
                label: t!("tool.cut_plane.option.reference"),
                tip: t!("tool.cut_plane.option.reference_tip"),
                value: OptionValue::Choice(if by_points(cx) { POINTS } else { FACE }.into()),
                choices: vec![
                    OptionChoice {
                        value: FACE,
                        label: t!("tool.cut_plane.option.face"),
                        tip: t!("tool.cut_plane.option.face_tip"),
                        icon: Some("reference_face"),
                    },
                    OptionChoice {
                        value: POINTS,
                        label: t!("tool.cut_plane.option.points"),
                        tip: t!("tool.cut_plane.option.points_tip"),
                        icon: Some("reference_points"),
                    },
                ],
                saved: true,
                icon: None,
                swatch: None,
            },
            // Along the axes the plane is placed by, as « Retourner » turns along them.
            crate::tools::kit::handle::axes_option(
                axes(cx),
                [
                    t!("tool.cut_plane.option.axes_tip"),
                    t!("tool.flip.option.active_tip"),
                    t!("tool.flip.option.context_tip"),
                    t!("tool.flip.option.entity_tip"),
                ],
            ),
        ];
        let texts = crate::tools::kit::scope::ScopeTexts {
            label: t!("tool.boolean.option.scope"),
            tip: scope_tip,
            all: t!("tool.boolean.option.all"),
            all_tip,
            this: t!("tool.boolean.option.this"),
            this_tip,
        };
        options.extend(crate::tools::kit::generator::scope_option(cx, texts));
        options
    }

    /// The option `key` set to `value`, if it is the cut plane's (the way to the reference):
    /// the reference taken again. Whether it was.
    pub fn set_option(&mut self, key: &str, value: &OptionValue) -> bool {
        let (REFERENCE, OptionValue::Choice(v)) = (key, value) else { return false };
        self.by_points = v == POINTS;
        self.reference_changed();
        true
    }

    /// Another way to the reference chosen: taken again, the pick kept (in the generator open,
    /// at rest).
    pub fn reference_changed(&mut self) {
        let (picker, aimed, by_points, editing) = (self.picker.clone(), self.aimed, self.by_points, self.editing);
        *self = CutPlane { picker, aimed, by_points, editing, ..CutPlane::default() };
        if editing {
            self.at_rest();
        }
    }
}

/// A tool cutting parts by a plane (« Trancher », « Rogner »): its cut plane, what it does at
/// rest in its generator open; the start of an input and its cursor the same for each.
pub(in crate::tools) trait CutTool: Tool {
    fn plane(&mut self) -> &mut CutPlane;

    /// The tool started again, keeping what it keeps from one cut to the next (Slice its planes
    /// spread, Trim its last distance); a new plane.
    fn fresh(&self) -> Self
    where
        Self: Sized;

    /// `op` committed: in the generator open, pending (applied once it is left validated), the
    /// plane at rest; else applied, the tool started again ([`CutTool::fresh`]) picking anew,
    /// the selection let go.
    fn committed(&mut self, op: Operation) -> Vec<Command>
    where
        Self: Sized,
    {
        if let Operation::SetGenerator { kind, .. } = op {
            self.plane().at_rest();
            return vec![Command::PendGenerator(kind)];
        }
        *self = self.fresh();
        self.plane().picker.drop();
        vec![Command::Apply(op), Command::Select(Vec::new())]
    }

    /// Reset: the tool started again ([`CutTool::fresh`]); in the generator open, still editing
    /// it, at rest.
    fn start_again(&mut self)
    where
        Self: Sized,
    {
        let editing = self.plane().editing;
        *self = self.fresh();
        let plane = self.plane();
        (plane.editing, plane.aimed) = (editing, editing);
        if editing {
            plane.at_rest();
        }
    }

    /// An input at rest in its generator open.
    fn input_rest(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command>;

    /// The start of an input: while picking, the tool started again, its pick kept, and the
    /// input the picker's; at rest in its generator open, [`CutTool::input_rest`]'s; the other
    /// modifier, the scope switched. `None`: the tool's own.
    fn input_start(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Option<Vec<Command>> {
        self.plane().picker.shift_released(cx);
        if self.plane().picking(cx) {
            let picker = self.plane().picker.clone();
            self.reset();
            self.plane().picker = picker;
            return Some(self.plane().pick(input, cx));
        }
        self.plane().enter(input, cx);
        if self.plane().stage == Stage::Rest {
            return Some(self.input_rest(input, cx));
        }
        crate::tools::kit::generator::switch_scope(input, cx)
    }
}

/// The [`Tool`] methods every cut tool answers alike from its [`CutPlane`] (`self.plane`),
/// written once: it picks parts first, as the copy tools do; Tab turns its plane; started, the
/// options and the selection are read at once, the generator open read back
/// (`self.read_open`), so the steps bar shows the right step.
macro_rules! cut_tool {
    () => {
        fn busy(&self) -> bool {
            self.plane.busy()
        }

        fn picks_first(&self) -> bool {
            true
        }

        fn picking(&self) -> bool {
            false
        }

        fn picks_parts(&self) -> bool {
            true
        }

        fn takes_arrows(&self) -> bool {
            true
        }

        fn started(&mut self, cx: &Cx<'_>) {
            self.plane.started(cx);
            if self.plane.editing {
                self.read_open(cx);
            }
        }

        fn leave(&mut self) {
            self.plane.leave();
        }
    };
}
pub(in crate::tools) use cut_tool;

/// The [`Replays`](crate::tools::kit::again::Replays) methods every cut tool answers alike, in its
/// `impl Replays`: its whole self kept as the step (`self.done`), put back to play a value,
/// then afresh (`CutTool::fresh`) keeping what it did. Each tool's `play` reads the value
/// (Slice's planes spread, Trim's distance).
macro_rules! cut_replays {
    () => {
        type Step = Box<Self>;
        fn made(&mut self) -> &mut Option<crate::tools::kit::again::Made<Box<Self>>> {
            &mut self.done
        }
        fn resume(&mut self, step: &Box<Self>) {
            *self = (**step).clone();
        }
        fn settle(&mut self) {
            let done = self.done.take();
            *self = self.fresh();
            self.done = done;
        }
    };
}
pub(in crate::tools) use cut_replays;

/// What [`CutPlane::input_rest`] leaves to the tool.
pub(in crate::tools) enum Rest {
    /// Done: these commands out.
    Done(Vec<Command>),
    /// Went on to the reference step: what it gave.
    Reference(Vec<Command>),
    /// An arrow: the end of the source along an axis, as a new reference.
    Axis(Reference),
    /// A distance typed.
    Length(f64),
    /// Not the cut plane's.
    Other,
}

// The drawings.
impl CutPlane {
    /// The preview's start: the picker's while picking (then `None`); else the parts it cuts,
    /// their selection marks left to the tool's boxes, and in the generator open its source
    /// shown, the parts it made hidden.
    pub fn preview_start(&self, cx: &Cx<'_>, p: &mut Preview) -> Option<Vec<TakenPart>> {
        // The parts taken: their boxes drawn by the tool, not their selection's marks (which
        // would draw over the reference's outline, as the stretch's).
        crate::tools::kit::generator::preview_start(&self.picker, cx, p).then(|| self.parts(cx))
    }

    /// The parts' boxes (out of the generator open) and the reference's outline `shown`.
    pub fn draw_reference(&self, cx: &Cx<'_>, draw: &mut Drawer<'_>, parts: &[TakenPart], shown: Option<&Reference>) {
        if cx.generator_edit.is_none() {
            for s in parts {
                if !s.filled {
                    dotted_box(draw, s.lo, s.hi, s.to_world);
                }
            }
        }
        if let Some(r) = shown {
            let pen = match r.kind {
                Kind::Axis(_) => Pen::new(MAGENTA).dashed(),
                _ => Pen::new(MAGENTA).width(SIDE),
            };
            let near = |p: DVec3| toward_eye(cx, p);
            draw.pen(pen.x_ray()).segments(r.outline.iter().map(|(a, b)| (near(*a), near(*b))));
        }
    }

    /// The reference step's drawing (« points »: OCL's `_preview_reference_points`): those
    /// placed, the side being drawn from the last to the cursor in the colour of the axis it
    /// follows (bolder locked, the cursor dotted to its projection), the others in magenta, the
    /// triangle tinted once the three are known. The inference to mark, if any.
    /// The first steps of a cut tool's preview: the reference drawn — under the cursor at its
    /// step, then the one taken while `chosen` (not once the plane is placed further, nor at
    /// rest) — and, at its step, the points it may be taken by, `true` then: the preview ends
    /// there. `inference`: the points', or the cursor's while the plane is placed (`placing`).
    pub fn preview_reference(
        &self,
        cx: &Cx<'_>,
        draw: &mut Drawer<'_>,
        parts: &[TakenPart],
        chosen: bool,
        placing: bool,
        inference: &mut Option<crate::infer::Inference>,
    ) -> bool {
        let shown = match self.stage {
            Stage::Reference if self.by_points => None,
            Stage::Reference => self.hover.as_ref(),
            Stage::Plane if chosen => self.reference.as_ref(),
            _ => None,
        };
        self.draw_reference(cx, draw, parts, shown);
        if self.stage == Stage::Reference {
            *inference = self.draw_points(cx, draw);
            return true;
        }
        if placing {
            *inference = self.snap.clone();
        }
        false
    }

    pub fn draw_points(&self, cx: &Cx<'_>, draw: &mut Drawer<'_>) -> Option<crate::infer::Inference> {
        if !self.by_points {
            return None;
        }
        let mouse = if self.points.len() < 3 { self.point } else { None };
        let points: Vec<DVec3> = self.points.iter().copied().chain(mouse).collect();
        if !points.is_empty() {
            // The sides but the one being drawn, drawn below.
            let outline: Vec<DVec3> = match (mouse, &self.points[..]) {
                (None, _) => points.clone(),
                (Some(m), [a, b]) => vec![m, *a, *b],
                _ => Vec::new(),
            };
            if outline.len() > 1 {
                let pen = Pen::new(MAGENTA).width(SIDE).x_ray();
                if mouse.is_none() && outline.len() == 3 {
                    draw.pen(pen).polygon(&outline);
                } else {
                    draw.pen(pen).polyline(&outline);
                }
            }
            if let (Some(m), Some(last)) = (mouse, self.points.last()) {
                let color = cx.ink_along(m - *last, 1e-6).unwrap_or(MAGENTA);
                let width = if self.lock.is_some() { crate::draw::BOLD } else { SIDE };
                draw.pen(Pen::new(color).width(width).x_ray()).line(*last, m);
                if let (Some(k), Some(raw)) = (self.lock, self.raw)
                    && (raw - m).length() > THINNEST
                {
                    draw.pen(Pen::new(axis_ink(k)).dotted().over()).line(raw, m);
                }
            }
            if let [a, b, c] = points[..] {
                draw.brush(Brush::new(crate::tools::translucent(MAGENTA, 0.1))).fill_triangles(&[a, b, c]);
            }
            for q in &self.points {
                draw.grip(*q, 3.0, Some(crate::tools::WHITE), Some(MAGENTA), crate::tools::PointShape::Round);
            }
        }
        self.snap.clone().filter(|_| self.points.len() < 3)
    }

    /// The planes at distances `planes` from the reference `r`, as wide as the selection seen
    /// along them, with their measure; `side` the side kept, an arrow from the one plane.
    #[allow(clippy::too_many_arguments)]
    pub fn draw_planes(
        cx: &Cx<'_>,
        draw: &mut Drawer<'_>,
        parts: &[TakenPart],
        r: &Reference,
        planes: &[f64],
        measure: Measure,
        side: Option<f64>,
        detached: &[usize],
    ) {
        let (u, v) = (r.normal.any_orthonormal_vector(), r.normal.cross(r.normal.any_orthonormal_vector()));
        let ((u0, u1), (v0, v1)) = (span(parts, u), span(parts, v));
        let color = match r.kind {
            Kind::Axis(k) => axis_ink(k),
            _ => cx.ink_along(r.normal, 1e-6).unwrap_or(MAGENTA),
        };
        for d in planes {
            let at = r.point + r.normal * *d;
            let pad = draw.px(at, PLANE_PX);
            let (cu, cv) = (u * (u0 - pad - at.dot(u)), v * (v0 - pad - at.dot(v)));
            let origin = at + cu + cv;
            let (eu, ev) = (u * (u1 - u0 + 2.0 * pad), v * (v1 - v0 + 2.0 * pad));
            let crossing = parts.iter().any(|s| s.crossed(at, r.normal));
            let fill = if crossing { FILL } else { FILL_IDLE };
            draw.brush(Brush::new([color[0], color[1], color[2], fill])).fill_rectangle(origin, eu, ev);
            let pen = if crossing { Pen::new(color).width(SIDE) } else { Pen::new(color).dashed() };
            draw.pen(pen).rectangle(origin, eu, ev);
        }
        let middle = |x: DVec3| x + u * ((u0 + u1) * 0.5 - x.dot(u)) + v * ((v0 + v1) * 0.5 - x.dot(v));
        // The planes fixed: the copy tools' measure across the whole part, along its middle, a
        // dot at each end and at each plane's centre, each piece's length between (OCL's).
        if measure == Measure::Fixed && !planes.is_empty() {
            let base = r.point.dot(r.normal);
            let (a, b) = span(parts, r.normal);
            let mut ends: Vec<f64> = vec![a - base];
            let mut inner = planes.to_vec();
            inner.sort_by(f64::total_cmp);
            ends.extend(inner);
            ends.push(b - base);
            let at = |t: f64| middle(r.point + r.normal * t);
            draw_measure(cx, draw, at(ends[0]), at(ends[ends.len() - 1]), color);
            // The kit's « Round dot » (its gallery's `overlay::grip`): a disc of the plane's
            // colour, no ring.
            for t in &ends {
                draw.grip(at(*t), DOT, Some(color), None, crate::tools::PointShape::Round);
            }
            // Each piece's, a hollow dot before it when its part is detached (`detached`: their
            // ranks along the normal).
            // At rest: they stay where they are as the cursor comes, to be hovered.
            for (k, e) in ends.windows(2).enumerate() {
                draw.length_always(at(e[0]), at(e[1]), color, None).stays();
                if detached.contains(&k) {
                    draw.detached(t!("tool.slice.say.detached"));
                }
            }
        }
        let [d] = planes[..] else { return };
        // The plane's centre, over the selection: the measure runs to it from the reference
        // across, whatever point of the reference was clicked.
        let c = middle(r.point + r.normal * d);
        if let Measure::Live(field) = measure
            && d.abs() > THINNEST
        {
            // The copy tools' measure: dashed, seen through, a round grip at each end, its
            // length the measurements box's value (typed, it shows what is typed).
            let from = c - r.normal * d;
            draw_measure(cx, draw, from, c, color);
            for end in [from, c] {
                draw.grip(end, 4.0, Some(crate::tools::WHITE), Some(color), crate::tools::PointShape::Round);
            }
            draw.length_always(from, c, color, field);
        }
        if let Some(s) = side {
            // Beside the fixed measure, which runs along the normal through the centre.
            let from = if measure == Measure::Fixed { c + u * draw.px(c, ARROW_OFF_PX) } else { c };
            let len = draw.px(from, ARROW_PX);
            draw.pen(Pen::new(color).width(SIDE).x_ray()).edge(from, from + r.normal * s * len, Ends::End);
        }
    }
}

/// The generator open, and its slice as the document has it now
/// (docs/decisions/0078-generators-parts-made-from-a-source.md).
pub(in crate::tools) fn opened(cx: &Cx<'_>) -> Option<(crate::tools::GeneratorEdit, Slice)> {
    let e = cx.generator_edit?;
    // Pending: what it will cut once validated.
    let GeneratorKind::Slice(s) = &e.kind else { return None };
    Some((e.clone(), s.clone()))
}

/// The plane the generator open cuts from: its frame's, in the world.
pub(in crate::tools) fn rest_reference(cx: &Cx<'_>) -> Option<Reference> {
    let (e, s) = opened(cx)?;
    let w = e.source_world * s.frame;
    Some(Reference { point: w.translation, normal: w.matrix3.z_axis.normalize(), kind: Kind::Face, outline: Vec::new() })
}

/// The planes of the generator open, by their distances from its reference: a share of the
/// extent read on the source's box.
pub(in crate::tools) fn rest_planes(cx: &Cx<'_>, parts: &[TakenPart]) -> Vec<f64> {
    let (Some((_, s)), Some(r), Some(part)) = (opened(cx), rest_reference(cx), parts.first()) else { return Vec::new() };
    let base = r.point.dot(r.normal);
    let (a, b) = part.extent(r.normal);
    let (a, b) = (a - base, b - base);
    s.cuts
        .iter()
        .map(|c| match *c {
            Bound::At(z) => z,
            Bound::Extent { fraction, offset } => a + fraction * (b - a) + offset,
            Bound::Open => 0.0,
        })
        .collect()
}

/// `p` moved a pixel or two towards the eye (OCL's `depth_offset`): a line on the edges of a
/// face drawn over them, its hidden parts still hidden.
fn toward_eye(cx: &Cx<'_>, p: DVec3) -> DVec3 {
    let Some(px) = cx.camera.project(p, cx.size) else { return p };
    p - cx.ray(px).dir * cx.camera.world_per_pixel(cx.size, p) * EYE_PX
}

/// The plane through three points, normal `(b − a) × (c − a)`: none when they are in line.
fn plane_of(a: DVec3, b: DVec3, c: DVec3) -> Option<Reference> {
    let normal = (b - a).cross(c - a).try_normalize()?;
    Some(Reference { point: a, normal, kind: Kind::Points, outline: vec![(a, b), (b, c), (c, a)] })
}

/// The pixel an input is at.
fn input_px(input: &ToolInput) -> Option<DVec2> {
    match input {
        ToolInput::Hover { px } | ToolInput::Click { px, .. } | ToolInput::DoubleClick { px, .. } => Some(*px),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_points_in_line_make_no_plane() {
        assert!(plane_of(DVec3::ZERO, DVec3::X, DVec3::X * 2.0).is_none());
        let r = plane_of(DVec3::ZERO, DVec3::X, DVec3::Y).unwrap();
        assert!((r.normal - DVec3::Z).length() < 1e-12);
    }
}
