//! Slice (« Trancher », docs/decisions/0078-generators-parts-made-from-a-source.md): parts cut
//! by parallel planes into parts that follow them, after OpenCutList's
//! `SmartReshapeSliceActionHandler`.
//!
//! - **Pick** as the copy tools ([`Picker`]): the selection, else a click on a part.
//! - **Reference**: a face anywhere in the model (« face », its plane), or a plane through three
//!   points (« points »: each clicked, an arrow locking the next on an axis through the last);
//!   the arrows take instead the end of the selection's box along an axis (→ red, ← green, ↑ blue,
//!   in the axes chosen), ↓ going back to the plane picked.
//! - **Slice**: a plane parallel to the reference at the cursor's distance, or the distance typed;
//!   a click slices (« slice » mode) or goes on to the side to keep (« cut » mode, Shift taking the
//!   last distance again). Every part crossed becomes a module of its source and its slabs.
//! - **Distribute** (« slice » mode): `5x` planes, `/5` pieces, spacings `600;` (the first pieces,
//!   `;300` the last), over the selection's extent from its end nearest the reference; Shift with
//!   `+` / `−` one plane more or fewer. A click or Enter slices.
//!
//! Every plane is fixed in the parts' axes, but a distribution over one part: its shares of the
//! part's extent follow the part (docs/decisions/0078).

use glam::{DAffine3, DVec2, DVec3};
use skraft_i18n::t;
use skraft_kernel::Bound;
use skraft_model::{EntityPath, GeneratorKind, Id, Operation, Scope, Slice, frame_across};

use super::face::{Face, plane_at};
use super::handle::{ACTIVE, AXES, Axes, CONTEXT, ENTITY, Target, count_step, dotted_box, draw_measure};
use super::pick::Picker;
use super::{
    Command, Cursor, Cx, Key, OptionChoice, OptionValue, Preview, Steps, Tool, ToolInput, ToolKind, ToolOption, alt_key, axis_ink,
};
use crate::draw::{Brush, Ends, Pen};
use crate::vcb::{Repeat, Vcb, VcbKind, VcbValue};

/// The mode (saved): every slab kept, or one side only.
pub(super) const MODE: &str = "slice_mode";
const SLICE: &str = "slice";
const CUT: &str = "cut";
/// How the reference is taken (saved): a face, or three points.
pub(super) const REFERENCE: &str = "slice_reference";
const FACE: &str = "face";
const POINTS: &str = "points";
/// What it changes (saved, OCL's « make unique »): this occurrence, or the part everywhere.
const SCOPE: &str = "scope";
const ALL: &str = "all";
const THIS: &str = "this";

/// How far past the selection a plane is drawn (pixels; OCL's `PX_INFLATE_VALUE`).
const PLANE_PX: f64 = 50.0;
/// The planes' fill opacity: crossing parts, or not (OCL's 0.3, 0.1).
const FILL: f32 = 0.3;
const FILL_IDLE: f32 = 0.1;
/// The reference's colour (OCL's magenta), and the kept side's arrow length (pixels).
const MAGENTA: [f32; 4] = [1.0, 0.0, 1.0, 1.0];
const ARROW_PX: f64 = 75.0;
/// The radius of the dots on a measure of fixed planes (the kit's « Round dot »).
const DOT: f32 = 3.0;
/// How far a reference's outline comes towards the eye (pixels).
const EYE_PX: f64 = 2.0;
/// The reference's sides' width (OCL's 2 px; 3 locked, [`crate::draw::BOLD`]).
const SIDE: f32 = 2.0;
/// Thinner than this, a piece is none (mm).
const THINNEST: f64 = 1e-3;

/// What the reference plane is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Face,
    Points,
    /// The end of the selection's box along the axis `k` nearest the cursor.
    Axis(usize),
}

/// A reference plane (world): a point of it, its unit normal, what it is, and its outline.
#[derive(Clone, Debug, PartialEq)]
struct Reference {
    point: DVec3,
    normal: DVec3,
    kind: Kind,
    outline: Vec<(DVec3, DVec3)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    /// The generator open, at rest: its planes shown as they slice (docs/decisions/0078).
    Rest,
    Reference,
    Slice,
    Side,
    Distribute,
}

/// A part to slice: its path from the model, its axes to world, its box in them.
#[derive(Clone, Debug)]
struct Sliced {
    path: EntityPath,
    to_world: DAffine3,
    lo: DVec3,
    hi: DVec3,
    /// The part is that box exactly: its box is not drawn (over its edges).
    filled: bool,
}

impl Sliced {
    /// Its extent along the unit world direction `n`, from the origin.
    fn extent(&self, n: DVec3) -> (f64, f64) {
        let mut out = (f64::INFINITY, f64::NEG_INFINITY);
        for i in 0..8 {
            let c = DVec3::new([self.lo.x, self.hi.x][i & 1], [self.lo.y, self.hi.y][(i >> 1) & 1], [self.lo.z, self.hi.z][(i >> 2) & 1]);
            let z = self.to_world.transform_point3(c).dot(n);
            out = (out.0.min(z), out.1.max(z));
        }
        out
    }

    /// Does the plane through `p` normal to `n` cross it?
    fn crossed(&self, p: DVec3, n: DVec3) -> bool {
        let (a, b) = self.extent(n);
        let z = p.dot(n);
        a < z - THINNEST && b > z + THINNEST
    }
}

/// The pieces' boundaries (each `fraction` of the length plus `offset`, from the start) dividing
/// it in `pieces`, the `spacings` typed pinning the first pieces, then (after an empty slot) the
/// last ones; the others sharing what is left (OCL's `_set_distribution`).
fn shares(pieces: u32, spacings: &[Option<f64>]) -> Vec<(f64, f64)> {
    let n = pieces.max(1) as usize;
    let mut heads: Vec<f64> = spacings.iter().map_while(|s| *s).collect();
    let mut tails: Vec<f64> =
        if heads.len() == spacings.len() { Vec::new() } else { spacings.iter().rev().map_while(|s| *s).collect::<Vec<_>>() };
    heads.truncate(n);
    tails.truncate(n - heads.len());
    let middle = n - heads.len() - tails.len();
    let (h, tl): (f64, f64) = (heads.iter().sum(), tails.iter().sum());
    (1..n)
        .map(|i| {
            if i <= heads.len() {
                (0.0, heads[..i].iter().sum())
            } else if i >= heads.len() + middle {
                // The pieces after this boundary are tails, from the far end.
                let after = n - i;
                (1.0, -tails[..after].iter().sum::<f64>())
            } else {
                let j = (i - heads.len()) as f64 / middle as f64;
                (j, h * (1.0 - j) - tl * j)
            }
        })
        .collect()
}

/// The pieces' lengths `shares` gives over `length`.
fn lengths(shares: &[(f64, f64)], length: f64) -> Vec<f64> {
    let at = |(f, o): &(f64, f64)| f * length + o;
    let mut cuts: Vec<f64> = vec![0.0];
    cuts.extend(shares.iter().map(at));
    cuts.push(length);
    cuts.windows(2).map(|w| w[1] - w[0]).collect()
}

#[derive(Clone)]
pub struct SliceTool {
    picker: Picker,
    state: State,
    /// The reference under the cursor (a face, or the plane of the points so far).
    hover: Option<Reference>,
    /// The points placed (« points »), the one under the cursor (the point inferred, `raw`,
    /// projected on the axis locked), the axis the next is locked on.
    points: Vec<DVec3>,
    point: Option<DVec3>,
    raw: Option<DVec3>,
    lock: Option<usize>,
    /// The point inferred under the cursor, marked as the inferences are.
    snap: Option<crate::infer::Inference>,
    /// The plane picked (a face or three points), which ↓ goes back to from an axis.
    picked: Option<Reference>,
    reference: Option<Reference>,
    /// The plane's distance from the reference, along its normal.
    distance: f64,
    /// The side kept (« cut »): along the normal, or against it.
    side: Option<f64>,
    /// The planes spread (none: one plane at the cursor) and the spacings typed.
    number: u32,
    spacings: Vec<Option<f64>>,
    /// The last cut's distance, which Shift takes again (OCL's `@@last_cut_distance`).
    last_cut: f64,
    /// Where the cursor last was (the arrows' axis reference reads its end from it).
    last_px: Option<DVec2>,
    /// The selection taken: past the pick step.
    aimed: bool,
    /// The options as last seen (the status bar has no view of them).
    by_points: bool,
    cut: bool,
    /// Started in a generator open (« Modifier le tranchage »): read from the editor
    /// ([`Cx::generator_edit`]), never kept here — an option changed leaves it open.
    editing: bool,
}

impl Default for SliceTool {
    fn default() -> Self {
        SliceTool {
            picker: Picker::default(),
            state: State::Reference,
            hover: None,
            points: Vec::new(),
            point: None,
            raw: None,
            lock: None,
            snap: None,
            picked: None,
            reference: None,
            distance: 0.0,
            side: None,
            number: 0,
            spacings: Vec::new(),
            last_cut: 0.0,
            last_px: None,
            aimed: false,
            by_points: false,
            cut: false,
            editing: false,
        }
    }
}

/// The axes option now (the part's own by default, as OCL's slice).
fn axes(cx: &Cx<'_>) -> Axes {
    match cx.choice(AXES) {
        Some(ACTIVE) => Axes::Active,
        Some(CONTEXT) => Axes::Context,
        _ => Axes::Entity,
    }
}

fn cutting(cx: &Cx<'_>) -> bool {
    cx.choice(MODE) == Some(CUT)
}

fn by_points(cx: &Cx<'_>) -> bool {
    cx.choice(REFERENCE) == Some(POINTS)
}

fn scope(cx: &Cx<'_>) -> Scope {
    if cx.choice(SCOPE) == Some(ALL) { Scope::All } else { Scope::This }
}

/// The parts the module `module` holds at any depth, from the path `at` leading to it.
fn parts_under(cx: &Cx<'_>, module: Id, at: &[Id], depth: usize, out: &mut Vec<EntityPath>) {
    let Ok(m) = cx.doc.module(module) else { return };
    if depth > skraft_model::MAX_DEPTH {
        return;
    }
    for o in m.occurrences().iter().filter(|o| !o.hidden) {
        if cx.doc.part(o.component).is_ok() {
            out.push(EntityPath::new(at.to_vec(), o.id));
        } else {
            let at: Vec<Id> = at.iter().copied().chain([o.id]).collect();
            parts_under(cx, o.component, &at, depth + 1, out);
        }
    }
}

impl SliceTool {
    /// The parts the tool slices: those the selection holds, at any depth.
    fn parts(&self, cx: &Cx<'_>) -> Vec<Sliced> {
        let mut paths = Vec::new();
        // The generator open: the part made it was opened on, its source standing there.
        if let Some(e) = cx.generator_edit {
            paths.push(e.source.clone());
        } else if cx.open_part.is_some() || !self.picker.taken(cx) {
            return Vec::new();
        }
        for p in self.picker.deep(cx).into_iter().filter(|_| cx.generator_edit.is_none()) {
            if cx.doc.resolve(&p).is_ok_and(|o| cx.doc.part(o.component).is_ok()) {
                paths.push(p);
            } else if let Ok(o) = cx.doc.resolve(&p) {
                let at: Vec<Id> = p.occurrences.iter().copied().chain([p.entity]).collect();
                parts_under(cx, o.component, &at, 0, &mut paths);
            }
        }
        if let Ok(m) = cx.doc.module(cx.context_def)
            && cx.generator_edit.is_none()
        {
            for id in self.picker.selection(cx) {
                let Some(o) = m.occurrence(id) else { continue };
                if cx.doc.part(o.component).is_ok() {
                    paths.push(EntityPath::new(cx.context.to_vec(), id));
                } else {
                    let at: Vec<Id> = cx.context.iter().copied().chain([id]).collect();
                    parts_under(cx, o.component, &at, 0, &mut paths);
                }
            }
        }
        paths
            .into_iter()
            .filter_map(|path| {
                let o = cx.doc.resolve(&path).ok()?;
                // Its shape, or what stands in its stead (a generator open's source).
                let shape = cx.placed_shape(&path.occurrences, o)?;
                if shape.is_empty() {
                    return None;
                }
                let (lo, hi) = cx.scene.bounds_of(shape).or_else(|| shape.vertex_bounds())?;
                let to_world = cx.doc.transform_of(&path.occurrences).ok()? * o.transform;
                let filled = super::handle::fills(shape, DAffine3::IDENTITY);
                Some(Sliced { path, to_world, lo, hi, filled })
            })
            .collect()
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
    fn axis_reference(&self, cx: &Cx<'_>, k: usize, px: DVec2) -> Option<Reference> {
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
        let outline = Face::at(cx.scene, &hit).map(|f| f.sides.clone()).unwrap_or_default();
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
    /// the reference's normal; a plane through points turned to the cursor's side; Shift (« cut »)
    /// the last distance again, on the cursor's side.
    fn aim_distance(&mut self, cx: &Cx<'_>, px: DVec2) {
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
        if cutting(cx) && cx.shift_down && self.last_cut.abs() > THINNEST {
            d = self.last_cut.abs() * d.signum();
        }
        self.distance = d;
    }

    /// The planes now, by their distances from the reference along its normal; the pieces'
    /// boundaries as shares of the extent when spread.
    fn planes(&self, cx: &Cx<'_>) -> Result<Vec<f64>, String> {
        if self.state == State::Rest {
            return Ok(rest_planes(cx, &self.parts(cx)));
        }
        let Some(r) = &self.reference else { return Ok(Vec::new()) };
        if self.state != State::Distribute {
            return Ok(vec![self.distance]);
        }
        let (start, u, length) = self.spread_over(cx, r).ok_or_else(|| t!("tool.slice.say.nothing"))?;
        let shares = shares(self.number + 1, &self.spacings);
        if lengths(&shares, length).iter().any(|l| *l <= THINNEST) {
            return Err(t!("tool.slice.say.overflow", count = self.number + 1));
        }
        let along = u.dot(r.normal);
        Ok(shares.iter().map(|(f, o)| (start + (f * length + o)) * along).collect())
    }

    /// What a distribution spreads over: the selection's extent along the normal — its start
    /// (its end nearest the reference, as a distance from it along `u`), the way `u` into it,
    /// its length.
    fn spread_over(&self, cx: &Cx<'_>, r: &Reference) -> Option<(f64, DVec3, f64)> {
        let parts = self.parts(cx);
        let base = r.point.dot(r.normal);
        let (a, b) =
            parts.iter().map(|p| p.extent(r.normal)).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), (x, y)| (a.min(x), b.max(y)));
        if a > b {
            return None;
        }
        let (a, b) = (a - base, b - base);
        Some(if a.abs() <= b.abs() { (a, r.normal, b - a) } else { (-b, -r.normal, b - a) })
    }

    /// The operation slicing the parts the planes cross; the cut mode erasing the parts of the
    /// context wholly on the side left.
    fn operation(&self, cx: &Cx<'_>) -> Result<Option<Operation>, String> {
        let Some(r) = &self.reference else { return Ok(None) };
        let planes = self.planes(cx)?;
        let parts = self.parts(cx);
        let crossed: Vec<&Sliced> = parts.iter().filter(|p| planes.iter().any(|d| p.crossed(r.point + r.normal * *d, r.normal))).collect();
        if crossed.is_empty() {
            return Ok(None);
        }
        let mut targets = Vec::new();
        if self.state == State::Distribute {
            let (start, u, _) = self.spread_over(cx, r).ok_or_else(|| t!("tool.slice.say.nothing"))?;
            let shares = shares(self.number + 1, &self.spacings);
            let frame = frame_across(r.point, u);
            for p in &crossed {
                // One part: its own extent, followed; several: the planes where they are.
                let cuts = if parts.len() == 1 {
                    shares.iter().map(|(f, o)| Bound::Extent { fraction: *f, offset: *o }).collect()
                } else {
                    let (_, _, length) = self.spread_over(cx, r).unwrap_or((0.0, u, 0.0));
                    shares.iter().map(|(f, o)| Bound::At(start + f * length + o)).collect()
                };
                targets.push((p.path.clone(), Slice { frame: p.to_world.inverse() * frame, cuts, dropped: Vec::new() }));
            }
        } else {
            let frame = frame_across(r.point, r.normal);
            let dropped = match (self.state, self.side) {
                (State::Side, Some(s)) if s > 0.0 => vec![0],
                (State::Side, Some(_)) => vec![1],
                _ => Vec::new(),
            };
            for p in &crossed {
                let slice = Slice { frame: p.to_world.inverse() * frame, cuts: vec![Bound::At(self.distance)], dropped: dropped.clone() };
                targets.push((p.path.clone(), slice));
            }
        }
        if let Some(e) = cx.generator_edit {
            let Some((_, slice)) = targets.into_iter().next() else { return Ok(None) };
            return Ok(Some(Operation::SetGenerator { generator: e.generator, kind: GeneratorKind::Slice(slice) }));
        }
        let targets = targets.into_iter().map(|(p, s)| (p, GeneratorKind::Slice(s))).collect();
        // « cut »: the parts of the context wholly on the side left are erased (OCL's).
        let gone: Vec<Id> = match (self.state, self.side) {
            (State::Side, Some(s)) => {
                let z = r.point.dot(r.normal) + self.distance;
                parts
                    .iter()
                    .filter(|p| p.path.occurrences == cx.context && !p.crossed(r.point + r.normal * self.distance, r.normal))
                    .filter(|p| {
                        let (a, b) = p.extent(r.normal);
                        if s > 0.0 { b <= z + THINNEST } else { a >= z - THINNEST }
                    })
                    .map(|p| p.path.entity)
                    .collect()
            }
            _ => Vec::new(),
        };
        // The parts taken that no plane crosses, not erased: they keep their shape, and so their
        // twins elsewhere (docs/model/twins.md).
        let kept: Vec<EntityPath> = parts
            .iter()
            .filter(|p| !crossed.iter().any(|c| c.path == p.path))
            .filter(|p| !(p.path.occurrences == cx.context && gone.contains(&p.path.entity)))
            .map(|p| p.path.clone())
            .collect();
        let slice = Operation::Generate { targets, kept, scope: scope(cx) };
        Ok(Some(if gone.is_empty() {
            slice
        } else {
            Operation::Batch(vec![slice, Operation::Delete { context: cx.context_def, entities: gone }])
        }))
    }

    /// Slices now: the tool starts again, the planes spread kept for the next (OCL's).
    fn commit(&mut self, cx: &Cx<'_>) -> Vec<Command> {
        match self.operation(cx) {
            Ok(Some(op)) => {
                if self.state == State::Side {
                    self.last_cut = self.distance;
                }
                // In the generator open: pending, applied once it is left validated; at rest.
                if let Operation::SetGenerator { kind, .. } = op {
                    self.at_rest();
                    return vec![Command::PendGenerator(kind)];
                }
                let (number, spacings, last_cut) = (self.number, self.spacings.clone(), self.last_cut);
                *self = SliceTool { number, spacings, last_cut, ..SliceTool::default() };
                self.picker.drop();
                vec![Command::Apply(op), Command::Select(Vec::new())]
            }
            Ok(None) => vec![super::refuse(t!("tool.slice.say.nothing"))],
            Err(say) => vec![super::refuse(say)],
        }
    }

    /// The plane placed (« cut »): on to the side, one always chosen — at first the one towards
    /// the reference, what the distance measured.
    fn enter_side(&mut self) {
        self.state = State::Side;
        self.side = Some(if self.distance > THINNEST { -1.0 } else { 1.0 });
    }

    /// The reference validated: on to the slice, or to the distribution when planes are spread.
    fn referenced(&mut self, r: Reference) {
        self.reference = Some(r);
        self.distance = 0.0;
        self.state = if self.number > 0 { State::Distribute } else { State::Slice };
    }

    fn input_reference(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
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
                    return vec![super::refuse(t!("tool.slice.say.bad_point"))];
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
                None => return vec![super::refuse(t!("tool.slice.say.no_face"))],
            },
            _ => {}
        }
        vec![]
    }
}

impl SliceTool {
    /// The reference's points (OCL's `_preview_reference_points`): those placed, the side
    /// being drawn from the last to the cursor in the colour of the axis it follows (bolder
    /// locked, the cursor dotted to its projection), the others in magenta, the triangle
    /// tinted once the three are known.
    fn preview_points(&self, cx: &Cx<'_>, draw: &mut crate::draw::Drawer<'_>) {
        let mouse = if self.points.len() < 3 { self.point } else { None };
        let points: Vec<DVec3> = self.points.iter().copied().chain(mouse).collect();
        if points.is_empty() {
            return;
        }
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
            draw.brush(Brush::new([MAGENTA[0], MAGENTA[1], MAGENTA[2], 0.1])).fill_triangles(&[a, b, c]);
        }
        for q in &self.points {
            draw.grip(*q, 3.0, Some(super::WHITE), Some(MAGENTA), super::PointShape::Round);
        }
    }
}

/// The generator open, and its slice as the document has it now
/// (docs/decisions/0078-generators-parts-made-from-a-source.md).
fn opened(cx: &Cx<'_>) -> Option<(super::GeneratorEdit, Slice)> {
    let e = cx.generator_edit?;
    // Pending: what it will slice once validated.
    let skraft_model::GeneratorKind::Slice(s) = &e.kind;
    Some((e.clone(), s.clone()))
}

/// The options of « Trancher » a generator open sets, as it slices: its mode.
pub(super) fn options_of(s: &Slice) -> Vec<(&'static str, OptionValue)> {
    let mode = if s.dropped.is_empty() { SLICE } else { CUT };
    vec![(MODE, OptionValue::Choice(mode.into()))]
}

/// The plane the generator open slices from: its frame's, in the world.
fn rest_reference(cx: &Cx<'_>) -> Option<Reference> {
    let (e, s) = opened(cx)?;
    let w = e.source_world * s.frame;
    Some(Reference { point: w.translation, normal: w.matrix3.z_axis.normalize(), kind: Kind::Face, outline: Vec::new() })
}

/// The side the generator open keeps, along its normal, when it cuts.
fn rest_side(cx: &Cx<'_>) -> Option<f64> {
    match opened(cx)?.1.dropped[..] {
        [0] => Some(1.0),
        [_] => Some(-1.0),
        _ => None,
    }
}

/// The planes of the generator open, by their distances from its reference: a share of the
/// extent read on the source's box.
fn rest_planes(cx: &Cx<'_>, parts: &[Sliced]) -> Vec<f64> {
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

impl SliceTool {
    /// At rest in the generator open: what it slices read again on the next input.
    fn at_rest(&mut self) {
        self.state = State::Rest;
        self.points.clear();
        (self.point, self.raw, self.hover, self.reference, self.picked, self.lock, self.snap) = (None, None, None, None, None, None, None);
    }

    /// What the generator open slices now, read into the tool's values: its distance, or its
    /// pieces and spacings spread, the side it keeps; its reference.
    fn read_open(&mut self, cx: &Cx<'_>) -> Option<Reference> {
        let (_, s) = opened(cx)?;
        self.side = rest_side(cx);
        match &s.cuts[..] {
            [Bound::At(d)] => {
                self.distance = *d;
                (self.number, self.spacings) = (0, Vec::new());
            }
            cuts => {
                let shares: Option<Vec<(f64, f64)>> = cuts
                    .iter()
                    .map(|c| match *c {
                        Bound::Extent { fraction, offset } => Some((fraction, offset)),
                        _ => None,
                    })
                    .collect();
                self.number = cuts.len() as u32;
                self.spacings = shares.map(|s| spacings_of(&s)).unwrap_or_default();
            }
        }
        rest_reference(cx)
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
            let (a, b) =
                parts.iter().map(|s| s.extent(dir)).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), (x, y)| (a.min(x), b.max(y)));
            (a - pad..=b + pad).contains(&q.dot(dir))
        };
        inside(u) && inside(v)
    }

    /// An input at rest in the generator open: a value typed applied at once; a click on its
    /// plane takes it again, on its source a new reference, elsewhere leaves it.
    fn input_rest(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        let Some(r) = self.read_open(cx) else { return vec![] };
        let apply = |tool: &mut Self, state: State| {
            tool.reference = Some(r.clone());
            tool.state = state;
            tool.commit(cx)
        };
        if let Some(by) = count_step(input).filter(|_| !cutting(cx)) {
            self.number = (self.number as i64 + by).max(1) as u32;
            return apply(self, State::Distribute);
        }
        match input {
            // Enter: validated, left (as a click off its source).
            ToolInput::Key { key: Key::Enter, .. } => return vec![Command::LeaveGenerator(None)],
            ToolInput::Key { key: key @ (Key::Right | Key::Left | Key::Up), .. } => {
                let k = match key {
                    Key::Right => 0,
                    Key::Left => 1,
                    _ => 2,
                };
                if let Some(a) = self.axis_reference(cx, k, self.last_px.unwrap_or_default()) {
                    self.number = 0;
                    self.referenced(a);
                }
            }
            ToolInput::Value(VcbValue::Lengths(l)) => {
                self.distance = l[0];
                self.number = 0;
                let state = if cutting(cx) && self.side.is_some() { State::Side } else { State::Slice };
                return apply(self, state);
            }
            ToolInput::Value(VcbValue::Counts(c)) if !cutting(cx) => {
                match c.first().copied().flatten() {
                    Some(Repeat::Times(n)) if n > 0 => self.number = n,
                    Some(Repeat::Divide(n)) if n >= 2 => self.number = n - 1,
                    Some(Repeat::Divide(n)) => return vec![super::refuse(t!("tool.slice.say.divisor", value = n))],
                    _ => return vec![],
                }
                return apply(self, State::Distribute);
            }
            ToolInput::Value(VcbValue::Spacings(sp)) if !cutting(cx) => {
                let typed = sp.iter().filter(|s| s.is_some_and(|v| v > 0.0)).count() as u32;
                self.spacings = sp.clone();
                self.number = self.number.max(typed).max(1);
                return apply(self, State::Distribute);
            }
            ToolInput::Click { px, .. } => {
                // Its one plane: taken again, it follows the cursor.
                if self.number == 0 && self.on_plane(cx, &r, *px) {
                    self.picked = Some(r.clone());
                    self.reference = Some(r);
                    self.state = State::Slice;
                    return vec![];
                }
                let source = cx.generator_edit.map(|e| e.source.clone());
                let on_source = cx.pick(*px).is_some_and(|h| Some(&h.path) == source.as_ref());
                if !on_source {
                    return vec![Command::LeaveGenerator(Some(*px))];
                }
                self.number = 0;
                self.state = State::Reference;
                return self.input_reference(input, cx);
            }
            _ => {}
        }
        vec![]
    }
}

/// The spacings `shares` were made from ([`shares`] turned back): the first pieces pinned
/// (boundaries at no share of the length), then the last ones (at all of it); empty when none.
fn spacings_of(shares: &[(f64, f64)]) -> Vec<Option<f64>> {
    let heads: Vec<f64> = shares.iter().take_while(|(f, _)| *f == 0.0).map(|(_, o)| *o).collect();
    let tails: Vec<f64> = shares.iter().rev().take_while(|(f, _)| *f == 1.0).map(|(_, o)| -o).collect();
    if heads.is_empty() && tails.is_empty() || heads.len() + tails.len() > shares.len() {
        return Vec::new();
    }
    // Boundaries to pieces: the heads from the start, the tails (from the end) back in order.
    let mut out: Vec<Option<f64>> = heads.iter().scan(0.0, |at, h| Some(Some(h - std::mem::replace(at, *h)))).collect();
    out.push(None);
    let mut last: Vec<Option<f64>> = tails.iter().scan(0.0, |at, t| Some(Some(t - std::mem::replace(at, *t)))).collect();
    last.reverse();
    out.extend(last);
    out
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

impl Tool for SliceTool {
    fn kind(&self) -> ToolKind {
        ToolKind::Slice
    }

    fn cursor(&self, cx: &Cx<'_>) -> Option<Cursor> {
        if cx.generator_edit.is_none() && (!self.picker.taken(cx) || !self.picker.aims()) {
            return Some(self.picker.cursor(cx, Cursor::Slice));
        }
        match self.state {
            State::Reference => None,
            _ => Some(Cursor::Slice),
        }
    }

    fn input(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        self.picker.shift_released(cx);
        if cx.generator_edit.is_none() && (!self.picker.taken(cx) || !self.picker.aims()) {
            let picker = self.picker.clone();
            self.reset();
            self.picker = picker;
            let out = self.picker.input(input, cx).0;
            self.aimed = self.picker.taken(cx) && self.picker.aims();
            (self.by_points, self.cut) = (by_points(cx), cutting(cx));
            return out;
        }
        self.aimed = true;
        (self.by_points, self.cut) = (by_points(cx), cutting(cx));
        if let Some(px) = input_px(input) {
            self.last_px = Some(px);
        }
        if self.state == State::Rest {
            return self.input_rest(input, cx);
        }
        // The other modifier tapped: this occurrence or every one (OCL's « make unique »).
        if let ToolInput::Key { key: Key::Alt, .. } = input {
            let next = if scope(cx) == Scope::This { ALL } else { THIS };
            return vec![Command::SetOption { key: SCOPE, value: OptionValue::Choice(next.into()) }];
        }
        // Shift with + / −: one plane more or fewer (« slice »).
        if let (Some(by), State::Slice | State::Distribute) = (count_step(input), self.state)
            && !cutting(cx)
        {
            self.number = (self.number as i64 + by).max(0) as u32;
            self.state = if self.number > 0 { State::Distribute } else { State::Slice };
            return vec![];
        }
        // The arrows: the end of the selection along an axis; ↓ the plane picked again.
        if let ToolInput::Key { key, .. } = input {
            let k = match key {
                Key::Right => Some(0),
                Key::Left => Some(1),
                Key::Up => Some(2),
                _ => None,
            };
            if self.state == State::Reference && by_points(cx) && !self.points.is_empty() && self.points.len() < 3 {
                // Locking the next point on an axis through the last.
                match (key, k) {
                    (Key::Down, _) => self.lock = None,
                    (_, Some(k)) => self.lock = if self.lock == Some(k) { None } else { Some(k) },
                    _ => {}
                }
                return vec![];
            }
            if let Some(k) = k
                && self.state != State::Side
            {
                let px = self.last_px.unwrap_or_default();
                if let Some(r) = self.axis_reference(cx, k, px) {
                    self.referenced(r);
                }
                return vec![];
            }
            if *key == Key::Down && matches!(self.state, State::Slice | State::Distribute) {
                match (&self.reference, &self.picked) {
                    (Some(r), Some(p)) if matches!(r.kind, Kind::Axis(_)) => {
                        let p = p.clone();
                        self.referenced(p);
                    }
                    _ => {
                        self.state = State::Reference;
                        self.reference = None;
                    }
                }
                return vec![];
            }
        }
        match (self.state, input) {
            (State::Reference, _) => return self.input_reference(input, cx),
            (State::Slice, ToolInput::Hover { px }) => self.aim_distance(cx, *px),
            (State::Slice, ToolInput::Click { px, .. }) => {
                self.aim_distance(cx, *px);
                if cutting(cx) {
                    if self.operation(cx).ok().flatten().is_none() {
                        return vec![super::refuse(t!("tool.slice.say.nothing"))];
                    }
                    self.enter_side();
                    return vec![];
                }
                return self.commit(cx);
            }
            (State::Slice, ToolInput::Value(VcbValue::Lengths(l))) => {
                self.distance = l[0];
                if cutting(cx) {
                    self.enter_side();
                    return vec![];
                }
                return self.commit(cx);
            }
            (State::Slice | State::Distribute, ToolInput::Value(VcbValue::Counts(c))) if !cutting(cx) => {
                match c.first().copied().flatten() {
                    Some(Repeat::Times(n)) => self.number = n,
                    Some(Repeat::Divide(n)) if n >= 2 => self.number = n - 1,
                    Some(Repeat::Divide(n)) => return vec![super::refuse(t!("tool.slice.say.divisor", value = n))],
                    None => return vec![],
                }
                self.state = if self.number > 0 { State::Distribute } else { State::Slice };
            }
            (State::Slice | State::Distribute, ToolInput::Value(VcbValue::Spacings(s))) if !cutting(cx) => {
                let typed = s.iter().filter(|s| s.is_some_and(|v| v > 0.0)).count() as u32;
                self.spacings = s.clone();
                self.number = self.number.max(typed).max(1);
                self.state = State::Distribute;
            }
            (State::Side, ToolInput::Hover { px } | ToolInput::Click { px, .. }) => {
                let Some(r) = &self.reference else { return vec![] };
                let plane = r.point + r.normal * self.distance;
                let p = cx.infer(*px, |_| true, None).map(|i| i.point).unwrap_or_else(|| cx.ray(*px).closest_on_line(plane, r.normal));
                let d = (p - plane).dot(r.normal);
                // Always one side: on the plane, the last one stays.
                if d.abs() > THINNEST {
                    self.side = Some(d.signum());
                }
                if let ToolInput::Click { .. } = input {
                    return self.commit(cx);
                }
            }
            (State::Distribute, ToolInput::Click { .. } | ToolInput::Key { key: Key::Enter, .. }) => return self.commit(cx),
            _ => {}
        }
        vec![]
    }

    fn preview(&self, cx: &Cx<'_>) -> Preview {
        let mut p = Preview::default();
        if cx.generator_edit.is_none() && (!self.picker.taken(cx) || !self.picker.aims()) {
            self.picker.preview(&mut p);
            return p;
        }
        let parts = self.parts(cx);
        // The parts taken: their boxes drawn by the tool, not their selection's marks (which
        // would draw over the reference's outline, as the stretch's).
        p.hide_selection = true;
        // A generator edited: its source shown, the parts it made not.
        if let Some(e) = cx.generator_edit {
            p.shows = vec![e.source.clone()];
            // Those beside it: in the module it was opened in.
            let made: Vec<Id> = cx.doc.generator(e.generator).map(|g| g.outputs.iter().map(|o| o.part).collect()).unwrap_or_default();
            if let Ok(m) = cx.doc.context_of(&e.source.occurrences).and_then(|c| cx.doc.module(c)) {
                p.hides = m
                    .occurrences()
                    .iter()
                    .filter(|o| made.contains(&o.component))
                    .map(|o| EntityPath::new(e.source.occurrences.clone(), o.id))
                    .collect();
            }
        }
        let draw = &mut cx.drawer(&mut p.drawing);
        if cx.generator_edit.is_none() {
            for s in &parts {
                if !s.filled {
                    dotted_box(draw, s.lo, s.hi, s.to_world);
                }
            }
        }
        // The reference: under the cursor, or chosen.
        let shown = match self.state {
            State::Reference if self.by_points => None,
            State::Reference => self.hover.as_ref(),
            // The side chosen, at rest: the plane and the part kept only.
            State::Side | State::Rest => None,
            _ => self.reference.as_ref(),
        };
        if let Some(r) = shown {
            let pen = match r.kind {
                Kind::Axis(_) => Pen::new(MAGENTA).dashed(),
                _ => Pen::new(MAGENTA).width(SIDE),
            };
            let near = |p: DVec3| toward_eye(cx, p);
            draw.pen(pen.x_ray()).segments(r.outline.iter().map(|(a, b)| (near(*a), near(*b))));
        }
        if self.state == State::Reference {
            if self.by_points {
                self.preview_points(cx, draw);
                p.inference = self.snap.clone().filter(|_| self.points.len() < 3);
            }
            return p;
        }
        if self.state == State::Slice {
            p.inference = self.snap.clone();
        }
        // « cut », a side chosen: each part crossed drawn as the slab it keeps, which the kernel
        // computes (OCL draws it in wireframe).
        // At rest, cutting: the part kept as pending, computed as at the side's step.
        if self.state == State::Rest
            && let (Some((e, s)), Some(side)) = (opened(cx), rest_side(cx))
        {
            let cut = s.cuts.first().copied().unwrap_or(Bound::Open);
            let (lower, upper) = if side > 0.0 { (cut, Bound::Open) } else { (Bound::Open, cut) };
            let source = Some(e.generator);
            p.slab = Some(vec![super::SlabPreview { path: e.source.clone(), source, world: e.source_world, frame: s.frame, lower, upper }]);
        }
        if let (State::Side, Some(side), Some(r)) = (self.state, self.side, &self.reference) {
            // As the operation slices: its frame, its bounds, so the slab computed here is the
            // one it takes (docs/decisions/0078-generators-parts-made-from-a-source.md).
            let at = r.point + r.normal * self.distance;
            let frame = frame_across(r.point, r.normal);
            let cut = Bound::At(self.distance);
            let (lower, upper) = if side > 0.0 { (cut, Bound::Open) } else { (Bound::Open, cut) };
            let slabs: Vec<super::SlabPreview> = parts
                .iter()
                .filter(|s| s.crossed(at, r.normal))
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
        }
        let rest = if self.state == State::Rest { rest_reference(cx) } else { None };
        let Some(r) = rest.as_ref().or(self.reference.as_ref()) else { return p };
        let Ok(planes) = self.planes(cx) else { return p };
        // The planes, as wide as the selection seen along them.
        let (u, v) = (r.normal.any_orthonormal_vector(), r.normal.cross(r.normal.any_orthonormal_vector()));
        let span = |dir: DVec3| {
            parts.iter().map(|s| s.extent(dir)).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), (x, y)| (a.min(x), b.max(y)))
        };
        let ((u0, u1), (v0, v1)) = (span(u), span(v));
        let color = match r.kind {
            Kind::Axis(k) => axis_ink(k),
            _ => cx.ink_along(r.normal, 1e-6).unwrap_or(MAGENTA),
        };
        for d in &planes {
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
        // The planes fixed (spread, or the generator open at rest): the copy tools' measure
        // across the whole part, along its middle, a dot at each end and at each plane's centre,
        // each piece's length between (OCL's).
        if matches!(self.state, State::Distribute | State::Rest) && !planes.is_empty() {
            let base = r.point.dot(r.normal);
            let (a, b) = span(r.normal);
            let mut ends: Vec<f64> = vec![a - base];
            let mut inner = planes.clone();
            inner.sort_by(f64::total_cmp);
            ends.extend(inner);
            ends.push(b - base);
            let middle = |x: DVec3| x + u * ((u0 + u1) * 0.5 - x.dot(u)) + v * ((v0 + v1) * 0.5 - x.dot(v));
            let at = |t: f64| middle(r.point + r.normal * t);
            draw_measure(cx, draw, at(ends[0]), at(ends[ends.len() - 1]), color);
            // The kit's « Round dot » (its gallery's `overlay::grip`): a disc of the plane's
            // colour, no ring.
            for t in &ends {
                draw.grip(at(*t), DOT, Some(color), None, super::PointShape::Round);
            }
            for e in ends.windows(2) {
                draw.length_always(at(e[0]), at(e[1]), color, None);
            }
        }
        // The measure from the reference to the plane (one plane, not spread).
        if let ([d], false) = (&planes[..], matches!(self.state, State::Distribute | State::Rest)) {
            let d = *d;
            let at = r.point + r.normal * d;
            // The plane's centre, over the selection: the measure runs to it from the reference
            // across, whatever point of the reference was clicked.
            let c = at + u * ((u0 + u1) * 0.5 - at.dot(u)) + v * ((v0 + v1) * 0.5 - at.dot(v));
            if !matches!(self.state, State::Side | State::Rest) && d.abs() > THINNEST {
                // The copy tools' measure: dashed, seen through, a round grip at each end, its
                // length the measurements box's value (typed, it shows what is typed).
                let from = c - r.normal * d;
                draw_measure(cx, draw, from, c, color);
                for end in [from, c] {
                    draw.grip(end, 4.0, Some(super::WHITE), Some(color), super::PointShape::Round);
                }
                draw.length_always(from, c, color, (self.state == State::Slice).then_some(0));
            }
            // « cut »: the side kept, an arrow from the plane's centre.
            let side = match self.state {
                State::Side => self.side,
                State::Rest => rest_side(cx),
                _ => None,
            };
            if let Some(s) = side {
                let len = draw.px(c, ARROW_PX);
                draw.pen(Pen::new(color).width(SIDE).x_ray()).edge(c, c + r.normal * s * len, Ends::End);
            }
        }
        p
    }

    fn status(&self) -> String {
        if !self.aimed {
            return self.picker.status(t!("tool.slice.hint.pick"), t!("tool.handle.hint.gather"));
        }
        match self.state {
            State::Rest => t!("tool.slice.hint.rest"),
            State::Reference if self.points.len() == 3 => t!("tool.slice.hint.points_done"),
            State::Reference if !self.points.is_empty() => t!("tool.slice.hint.point", index = self.points.len() + 1),
            State::Reference if self.by_points => t!("tool.slice.hint.point", index = 1),
            State::Reference => t!("tool.slice.hint.reference"),
            State::Slice if self.cut => t!("tool.slice.hint.cut", alt_key = alt_key()),
            State::Slice => t!("tool.slice.hint.slice", alt_key = alt_key()),
            State::Side => t!("tool.slice.hint.side"),
            State::Distribute => t!("tool.slice.hint.distribute", count = self.number + 1),
        }
    }

    fn vcb(&self) -> Option<Vcb> {
        match self.state {
            State::Slice => {
                let vcb = Vcb::new(t!("tool.slice.vcb.distance"), VcbKind::Lengths(vec![self.distance]));
                Some(vcb.counts(1).spacings())
            }
            State::Distribute => Some(Vcb::new(t!("tool.slice.vcb.spacings"), VcbKind::Count).counts(1).spacings()),
            State::Rest if self.number == 0 => {
                Some(Vcb::new(t!("tool.slice.vcb.distance"), VcbKind::Lengths(vec![self.distance])).counts(1).spacings())
            }
            State::Rest => Some(Vcb::new(t!("tool.slice.vcb.spacings"), VcbKind::Count).counts(1).spacings()),
            _ => None,
        }
    }

    fn busy(&self) -> bool {
        // In the generator open: Esc steps back to the reference, then leaves it.
        if self.editing {
            return self.state != State::Reference || !self.points.is_empty();
        }
        self.picker.busy() || self.state != State::Reference || !self.points.is_empty()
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

    fn takes_counts(&self) -> bool {
        matches!(self.state, State::Slice | State::Distribute | State::Rest)
    }

    fn steps(&self) -> Option<Steps> {
        // OCL's: the parts, the reference — one step per point and one to validate them by
        // points —, the plane, then the side when cutting.
        let reference = if self.by_points { 4 } else { 1 };
        // In the generator open: no pick, the source is what it slices; at rest, at the plane
        // (docs/decisions/0078-generators-parts-made-from-a-source.md).
        let pick = usize::from(!self.editing);
        let (index, text) = match self.state {
            _ if !self.aimed => (0, t!("tool.slice.step.pick")),
            State::Rest => (pick + reference, t!("tool.slice.step.slice")),
            State::Reference if self.by_points && self.points.len() >= 3 => (pick + 3, t!("tool.slice.step.points_validate")),
            State::Reference if self.by_points => (pick + self.points.len(), t!("tool.slice.step.point", index = self.points.len() + 1)),
            State::Reference => (pick, t!("tool.slice.step.reference")),
            State::Slice | State::Distribute => (pick + reference, t!("tool.slice.step.slice")),
            State::Side => (pick + 1 + reference, t!("tool.slice.step.side")),
        };
        let count = pick + 1 + reference + usize::from(self.cut);
        Some(Steps { count, index, text, names: Vec::new() })
    }

    fn options(&self, cx: &Cx<'_>) -> Vec<ToolOption> {
        let choice = |value: &'static str, label: String, tip: String| OptionChoice { value, label, tip, icon: None };
        let axes_value = match axes(cx) {
            Axes::Active => ACTIVE,
            Axes::Context => CONTEXT,
            Axes::Entity => ENTITY,
        };
        let mut options = vec![
            ToolOption {
                key: MODE,
                label: t!("tool.slice.option.mode"),
                tip: t!("tool.slice.option.mode_tip"),
                value: OptionValue::Choice(if cutting(cx) { CUT } else { SLICE }.into()),
                choices: vec![
                    choice(SLICE, t!("tool.slice.option.slice"), t!("tool.slice.option.slice_tip")),
                    choice(CUT, t!("tool.slice.option.cut"), t!("tool.slice.option.cut_tip")),
                ],
                saved: true,
                icon: None,
                swatch: None,
            },
            ToolOption {
                key: REFERENCE,
                label: t!("tool.slice.option.reference"),
                tip: t!("tool.slice.option.reference_tip"),
                value: OptionValue::Choice(if by_points(cx) { POINTS } else { FACE }.into()),
                choices: vec![
                    choice(FACE, t!("tool.slice.option.face"), t!("tool.slice.option.face_tip")),
                    choice(POINTS, t!("tool.slice.option.points"), t!("tool.slice.option.points_tip")),
                ],
                saved: true,
                icon: None,
                swatch: None,
            },
            ToolOption {
                key: AXES,
                label: t!("tool.flip.option.axes"),
                tip: t!("tool.slice.option.axes_tip"),
                value: OptionValue::Choice(axes_value.into()),
                choices: vec![
                    OptionChoice {
                        value: ACTIVE,
                        label: t!("tool.handle.option.active"),
                        tip: t!("tool.flip.option.active_tip"),
                        icon: Some("axes_active"),
                    },
                    OptionChoice {
                        value: CONTEXT,
                        label: t!("tool.handle.option.context"),
                        tip: t!("tool.flip.option.context_tip"),
                        icon: Some("axes_context"),
                    },
                    OptionChoice {
                        value: ENTITY,
                        label: t!("tool.handle.option.entity"),
                        tip: t!("tool.flip.option.entity_tip"),
                        icon: Some("axes_entity"),
                    },
                ],
                saved: true,
                icon: None,
                swatch: None,
            },
            ToolOption {
                key: SCOPE,
                label: t!("tool.boolean.option.scope"),
                tip: t!("tool.slice.option.scope_tip", alt_key = alt_key()),
                value: OptionValue::Choice(if scope(cx) == Scope::All { ALL } else { THIS }.into()),
                choices: vec![
                    OptionChoice {
                        value: THIS,
                        label: t!("tool.boolean.option.this"),
                        tip: t!("tool.slice.option.this_tip"),
                        icon: Some("scope_this"),
                    },
                    OptionChoice {
                        value: ALL,
                        label: t!("tool.boolean.option.all"),
                        tip: t!("tool.slice.option.all_tip"),
                        icon: Some("scope_all"),
                    },
                ],
                saved: true,
                icon: None,
                swatch: None,
            },
        ];
        // In the generator open, what it changes is the generator: no scope.
        if cx.generator_edit.is_some() {
            options.retain(|o| o.key != SCOPE);
        }
        options
    }

    fn set_option(&mut self, key: &str, value: &OptionValue) {
        match (key, value) {
            (MODE, OptionValue::Choice(v)) => self.cut = v == CUT,
            (REFERENCE, OptionValue::Choice(v)) => self.by_points = v == POINTS,
            _ => {}
        }
        match key {
            // Another mode: no planes spread, the reference kept (OCL's).
            MODE => {
                (self.number, self.spacings) = (0, Vec::new());
                if matches!(self.state, State::Side | State::Distribute) {
                    self.state = State::Slice;
                }
            }
            // Another way to the reference: taken again.
            REFERENCE => {
                let (number, spacings, last_cut, picker) = (self.number, self.spacings.clone(), self.last_cut, self.picker.clone());
                let (aimed, cut, by_points, editing) = (self.aimed, self.cut, self.by_points, self.editing);
                *self = SliceTool { number, spacings, last_cut, picker, aimed, cut, by_points, editing, ..SliceTool::default() };
                if editing {
                    self.at_rest();
                }
            }
            _ => {}
        }
    }

    /// The options and the selection read at once: the steps bar shows the right step.
    fn started(&mut self, cx: &Cx<'_>) {
        (self.by_points, self.cut) = (by_points(cx), cutting(cx));
        self.aimed = self.picker.taken(cx) && self.picker.aims();
        if cx.generator_edit.is_some() {
            (self.editing, self.aimed) = (true, true);
            self.at_rest();
            self.read_open(cx);
        }
    }

    fn leave(&mut self) {
        self.hover = None;
        self.point = None;
        self.picker.leave();
    }

    fn back(&mut self) {
        if self.picker.back() {
            return;
        }
        // In the generator open: from the plane at rest to the reference (then Esc leaves it),
        // from a plane placed or spread back to rest, from the side to the plane.
        if self.editing {
            match self.state {
                State::Rest => {
                    self.state = State::Reference;
                    self.reference = None;
                }
                State::Side => self.state = State::Slice,
                State::Reference if !self.points.is_empty() => {
                    self.points.pop();
                    self.lock = None;
                }
                _ => self.at_rest(),
            }
            return;
        }
        match self.state {
            State::Rest => {}
            State::Side => self.state = State::Slice,
            State::Distribute if !self.spacings.is_empty() => self.spacings.clear(),
            State::Distribute => {
                self.number = 0;
                self.state = State::Slice;
            }
            State::Slice => {
                self.state = State::Reference;
                self.reference = None;
                self.picked = None;
            }
            State::Reference if !self.points.is_empty() => {
                self.points.pop();
                self.lock = None;
            }
            State::Reference => self.picker.drop(),
        }
    }

    fn reset(&mut self) {
        let (number, spacings, last_cut, editing) = (self.number, self.spacings.clone(), self.last_cut, self.editing);
        *self = SliceTool { number, spacings, last_cut, editing, aimed: editing, ..SliceTool::default() };
        if editing {
            self.at_rest();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(a: &[f64], b: &[f64]) -> bool {
        a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-9)
    }

    #[test]
    fn equal_pieces_share_the_length() {
        let s = shares(4, &[]);
        assert!(near(&lengths(&s, 1000.0), &[250.0; 4]));
        assert!(near(&lengths(&s, 2000.0), &[500.0; 4]), "the shares follow the length");
    }

    #[test]
    fn spacings_pin_the_first_or_the_last_pieces() {
        // `600;`: the first 600, the rest shared.
        let s = shares(3, &[Some(600.0), None]);
        assert!(near(&lengths(&s, 1000.0), &[600.0, 200.0, 200.0]));
        // `;300`: the last 300.
        let s = shares(3, &[None, Some(300.0)]);
        assert!(near(&lengths(&s, 1000.0), &[350.0, 350.0, 300.0]));
        assert!(near(&lengths(&s, 1300.0), &[500.0, 500.0, 300.0]));
        // Both, nothing left to share: the first from the start, the last from the end.
        let s = shares(2, &[Some(100.0), None, Some(200.0)]);
        assert!(near(&lengths(&s, 1000.0), &[100.0, 900.0]));
    }

    #[test]
    fn spacings_come_back_from_their_shares() {
        for spacings in [vec![Some(600.0), None], vec![None, Some(300.0)], vec![Some(100.0), Some(50.0), None, Some(200.0)]] {
            let back = spacings_of(&shares(5, &spacings));
            assert!(near(&lengths(&shares(5, &back), 1000.0), &lengths(&shares(5, &spacings), 1000.0)), "{spacings:?} → {back:?}");
        }
        assert!(spacings_of(&shares(4, &[])).is_empty());
    }

    #[test]
    fn three_points_in_line_make_no_plane() {
        assert!(plane_of(DVec3::ZERO, DVec3::X, DVec3::X * 2.0).is_none());
        let r = plane_of(DVec3::ZERO, DVec3::X, DVec3::Y).unwrap();
        assert!((r.normal - DVec3::Z).length() < 1e-12);
    }
}
