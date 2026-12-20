//! Stretch (docs/tools/stretch.md), OpenCutList's Smart Reshape stretch
//! (`SmartReshapeStretchActionHandler`) as faithfully as the app allows.
//!
//! - **Pick** (OCL's `SmartSelectActionHandler`): what to stretch — the open part, the
//!   occurrences (of parts or modules) selected in the active context, else the one clicked,
//!   as the selection takes it. Several are taken with Shift held — each click adds or removes
//!   one, the set stretched once Shift is released — or by a rectangle (left to right: what it
//!   encloses, right to left: what it touches).
//! - **Axes** (OCL's option): the occurrence's own (entity; the context's for several), the
//!   context's, or the model's (active). Several share one box in them.
//! - **Bodies** (docs/model/bodies.md): in an open part showing its bodies, the bodies
//!   selected are stretched alone (`Operation::StretchBodies`), along the body's own axes
//!   (one), the part's (several, or « context »), or the model's; their cutters kept for the
//!   session. With none selected, the open part whole, as before.
//! - **Grips and cutters** (OCL's `STATE_STRETCH_START`): a grip at the centre of each face of
//!   the part's box, a point drawn over everything and taken near it on screen, seen or not
//!   (30 px for the active axis's, 10 for the others'). Hovering a grip makes its axis the
//!   active one (the arrow keys lock it); the active axis is drawn dashed between its grips, in
//!   its colour, the others in grey. The active axis's cutters are translucent planes across the
//!   box, 50 px wider than it, drawn in the scene (hidden behind faces): pressed and dragged
//!   along the axis, out of the box to remove one; with the copy modifier held a click adds one
//!   where the cursor is, with the other modifier held a click removes the one under it. A click on a grip starts the stretch (or press, drag
//!   and release); a click on nothing lets the part go.
//! - **Locks**: removing the last cutter of an axis locks it (its component's `Behavior`): no
//!   grips nor cutters, a closed padlock at its end; a click on it unlocks the axis, one cutter
//!   in the middle.
//! - **Interior handles** (OCL's `_get_interior_handle_defs`): with two cutters or more on the
//!   active axis, each section between two of them has one — its stretch of the line between the
//!   grips, taken anywhere along it (20 px), drawn bold with arrows when hovered. It is grabbed
//!   where an inferred point that tells a place along the axis is (its grip larger), else at
//!   its point nearest the cursor's ray; Shift held keeps it and takes its start anywhere,
//!   projected on its line. Moved, that section goes by the move, the others by a share
//!   falling to 0 at both ends: the overall length stays, so the measure is the offset and
//!   « centred » is moot.
//! - **Stretch** (OCL's `STATE_STRETCH`): the part drawn stretched, alone, with the measure line
//!   and its length; the cursor near the start point snaps back to it, else an inferred point
//!   that tells a place along the axis (a point, an edge across it, a face facing it), else the
//!   closest point of the axis to the cursor's ray. Shift holds the last measure, the copy
//!   modifier tapped centres, the other one tapped makes it a separate part; a double-click takes
//!   the last measure again; a typed one ends it. Then back to the grips, on the same part.
//!
//! Cutters are kept on the component, as ratios of its box along its own axes (its `Behavior`,
//! saved with the model, as OCL keeps them on the definition): every change to them is an
//! operation, those in a row one undo step; a stretch sets them again in its own. Several
//! occurrences share one set, the last used, for the session — as one occurrence whose axes
//! the stretch's are not square to (its cutters then have no place on its own axes).

use std::cell::RefCell;
use std::collections::HashMap;

use glam::{DAffine3, DVec2, DVec3};
use skraft_i18n::{t, tp};
use skraft_model::{Behavior, EntityPath, Id, Operation, Scope, StretchWarnings};

use super::kit::again::{Made, Replays, keep_made, typed_again};
use super::kit::handle::{AXES, Axes, dotted_box, fills, square};
use super::kit::pick::Picker;
use super::translucent;
use super::{
    Command, Cx, GREY, Key, OptionChoice, OptionValue, PointShape, Preview, StretchPreview, Tool, ToolInput, ToolKind, ToolOption, WHITE,
    alt_key, axis_ink, copy_key,
};
use crate::camera::Ray;
use crate::draw::{Brush, Drawer, Pen};
use crate::infer::{EdgeRef, InferKind, Inference};
use crate::vcb::{self, Vcb, VcbKind, VcbValue};

/// Both ends move, as far each (saved).
const CENTERED: &str = "centered";
/// What the measure is (saved): the overall dimension, or the offset of the face pulled.
const MEASURE: &str = "measure";
const OVERALL: &str = "overall";
const OFFSET: &str = "offset";

/// How near a grip the cursor takes it (pixels): the active axis's, the others'.
const GRIP_PX: f64 = 30.0;
const OTHER_GRIP_PX: f64 = 10.0;
/// How near a cutter's outline the cursor takes it (pixels).
const CUTTER_PX: f64 = 20.0;
/// How near a padlock the cursor takes it (pixels), and its size (its radius).
const PADLOCK_PX: f64 = 12.0;
const PADLOCK_RADIUS: f32 = 8.0;
/// How near an interior handle the cursor takes it (pixels).
const HANDLE_PX: f64 = 20.0;
/// An interior handle's arrowheads (pixels).
const ARROW_PX: f64 = 10.0;
/// How far the cutters stand out of the box (pixels).
const INFLATE_PX: f64 = 50.0;
/// How near the start point the cursor snaps back to it (pixels).
const START_PX: f64 = 15.0;
/// What a compression leaves between the matter of two sections (mm), as OpenCutList does.
const KEEP: f64 = 1.0;
/// Shorter than this (mm), nothing.
const MIN: f64 = 1e-3;
/// An exact move (typed, snapped) shorter than this (mm) is none: the end is already there.
const EXACT_MIN: f64 = 1e-9;
/// Closer than this, two cutters are one; at or past it from an end, a cutter is removed (ratio).
const SAME_CUT: f64 = 1e-3;

/// The inactive axes' dashes: a dark grey half seen through, so they take the tone of what
/// lies under them.
const AXIS_GREY: [f32; 4] = [0.1, 0.1, 0.1, 0.45];

thread_local! {
    /// The cutters kept for the session, per axis: under `None`, those several occurrences share
    /// (OCL's `@@last_cutters_data`); under a component, those of one occurrence whose axes the
    /// stretch's are not square to. The tools run on one thread; each test on its own.
    static CUTTERS: RefCell<HashMap<Option<Id>, [Vec<f64>; 3]>> = RefCell::default();
}

fn load_cutters(key: Option<Id>) -> Option<[Vec<f64>; 3]> {
    CUTTERS.with_borrow(|c| c.get(&key).cloned())
}

fn store_cutters(key: Option<Id>, cutters: &[Vec<f64>; 3]) {
    CUTTERS.with_borrow_mut(|c| c.insert(key, cutters.clone()));
}

/// The axes stretched along (saved, OCL's: [`super::kit::handle::axes_option`]): the model's, the
/// context's, the occurrence's own — the default, as OCL's stretch; the context's for several.
fn axes(cx: &Cx<'_>) -> Axes {
    super::kit::handle::axes_or(cx, Axes::Entity)
}

/// Ratios sorted, inside ]0, 1[ and apart (OCL's `_load_cutters`); none left, the axis locked
/// when it can be (`lockable`: kept on a component), else one in the middle.
fn sanitized(mut ratios: Vec<f64>, lockable: bool) -> Vec<f64> {
    ratios.retain(|r| (SAME_CUT..=1.0 - SAME_CUT).contains(r));
    ratios.sort_by(f64::total_cmp);
    ratios.dedup_by(|a, b| (*a - *b).abs() < SAME_CUT);
    if ratios.is_empty() && !lockable { vec![0.5] } else { ratios }
}

/// Ratios read the other way along their axis.
fn reversed(ratios: &[f64]) -> Vec<f64> {
    ratios.iter().rev().map(|r| 1.0 - r).collect()
}

/// Where a target's cutters are kept.
#[derive(Clone, Debug, PartialEq)]
enum Keep {
    /// On the one occurrence's component (its `Behavior`): the stretch's axis `k` is its own
    /// axis `map[k].0`, the other way when `map[k].1`. Its axes can be locked.
    Component { id: Id, map: [(usize, bool); 3] },
    /// For the session, under this key ([`CUTTERS`]).
    Session(Option<Id>),
}

/// What is stretched — occurrences of parts or modules of one context: the context's path,
/// the occurrences, the axes stretched along and the bounds, in them, of what they hold (exact
/// for what lies square to them, else from the display meshes).
#[derive(Clone, Debug)]
struct Target {
    context: Vec<Id>,
    occurrences: Vec<Id>,
    /// Bodies of the part the one occurrence places (open, its bodies shown): they alone are
    /// stretched, `in_context` then placing the stretch's axes in the part's (docs/model/bodies.md).
    bodies: Option<Vec<Id>>,
    /// The composition open they lie in (docs/model/bodies.md#compositions), the stretch then in its axes.
    composition: Vec<Id>,
    /// Where its cutters are kept.
    keep: Keep,
    /// The stretch's axes in the context's (the operation's frame), and to world.
    in_context: DAffine3,
    frame: DAffine3,
    lo: DVec3,
    hi: DVec3,
    /// The axes locked for good: a turned body across them spans the whole box, so any cutter
    /// would cut it across its axis (docs/tools/turned-bodies.md).
    fixed: [bool; 3],
    /// One part (or body) that is its box exactly, square to the axes: no dotted box drawn
    /// before the stretch (it would only redraw its edges).
    filled: bool,
    /// Per axis, the cutter it takes when none is kept: the middle, else the nearest ratio clear
    /// of its holes and round sections (docs/decisions/0058-stretch-scales-curves-across-a-cutter.md).
    defaults: [f64; 3],
}

/// The ratio nearest the middle of `lo..hi` clear of the extents `closed` (1 mm away), the
/// middle when none is.
fn clear_ratio(lo: f64, hi: f64, closed: &[(f64, f64)]) -> f64 {
    let len = hi - lo;
    if len <= MIN {
        return 0.5;
    }
    let m = KEEP / len;
    let spans: Vec<(f64, f64)> = closed.iter().map(|(a, b)| ((a - lo) / len - m, (b - lo) / len + m)).collect();
    let free = |r: f64| (SAME_CUT..=1.0 - SAME_CUT).contains(&r) && spans.iter().all(|(a, b)| r <= *a || r >= *b);
    std::iter::once(0.5)
        .chain(spans.iter().flat_map(|(a, b)| [*a, *b]))
        .filter(|r| free(*r))
        .min_by(|x, y| (x - 0.5).abs().total_cmp(&(y - 0.5).abs()))
        .unwrap_or(0.5)
}

/// The axes of a box `lo..hi` a turned body spans whole across its axis: `turned`, each such
/// body's box and its axis (in the box's axes).
fn fixed_axes(turned: &[(DVec3, DVec3, DVec3)], lo: DVec3, hi: DVec3) -> [bool; 3] {
    std::array::from_fn(|k| {
        let tol = MIN.max((hi[k] - lo[k]) * 1e-6);
        turned.iter().any(|(blo, bhi, z)| z[k].abs() < 1.0 - 1e-9 && blo[k] <= lo[k] + tol && bhi[k] >= hi[k] - tol)
    })
}

/// The turned bodies of `part` (those of `only`, if given), placed in the axes by `t`: their
/// box and their axis.
fn turned_bodies(cx: &Cx<'_>, part: &skraft_model::Part, t: DAffine3, only: Option<&[Id]>) -> Vec<(DVec3, DVec3, DVec3)> {
    part.children
        .iter()
        .filter(|b| only.is_none_or(|o| o.contains(&b.id)) && part.profile_of(b).is_some_and(|f| f.is_turned()))
        .filter_map(|b| {
            let at = t * b.placement;
            // Exact corners of its own box, placed.
            let shape = part.solid_of(b);
            let (lo, hi) = cx.scene.bounds_of(shape).or_else(|| shape.vertex_bounds())?;
            let (lo, hi) = skraft_kernel::placed_bounds(&at, lo, hi);
            Some((lo, hi, at.matrix3.z_axis.normalize()))
        })
        .collect()
}

impl Target {
    fn of(cx: &Cx<'_>, context: Vec<Id>, occurrences: Vec<Id>, axes: Axes) -> Option<Target> {
        let a = cx.doc.module(cx.doc.context_of(&context).ok()?).ok()?;
        let occs = occurrences.iter().map(|id| a.occurrence(*id)).collect::<Option<Vec<_>>>()?;
        let to_world = cx.doc.transform_of(&context).ok()?;
        let in_context = match (axes, &occs[..]) {
            (_, []) => return None,
            (Axes::Entity, [o]) => o.transform,
            (Axes::Active, _) => to_world.inverse(),
            _ => DAffine3::IDENTITY,
        };
        let keep = match &occs[..] {
            // The stretch's axes in the component's: each one of its own, maybe turned over.
            [o] => {
                let m = o.transform.matrix3.inverse() * in_context.matrix3;
                let own = |k: usize| {
                    let c = m.col(k);
                    (0..3).find(|j| (c[*j].abs() - 1.0).abs() < 1e-9).map(|j| (j, c[j] < 0.0))
                };
                match (square(&m), own(0), own(1), own(2)) {
                    (true, Some(x), Some(y), Some(z)) => Keep::Component { id: o.component, map: [x, y, z] },
                    _ => Keep::Session(Some(o.component)),
                }
            }
            _ => Keep::Session(None),
        };
        let frame = to_world * in_context;
        let (lo, hi) = super::kit::handle::occurrences_bounds(cx, &context, &occs, in_context)?;
        let to_target = in_context.inverse();
        let turned: Vec<_> = occs
            .iter()
            .filter_map(|o| cx.doc.part(o.component).ok().map(|part| turned_bodies(cx, part, to_target * o.transform, None)))
            .flatten()
            .collect();
        let fixed = fixed_axes(&turned, lo, hi);
        let filled = matches!(&occs[..], [o] if cx.doc.part(o.component).is_ok_and(|p| fills(p.shape(), to_target * o.transform)));
        let defaults = std::array::from_fn(|k| {
            let closed = cx.doc.closed_curve_spans(occs.iter().map(|o| (o.component, to_target * o.transform)), DVec3::AXES[k]);
            clear_ratio(lo[k], hi[k], &closed)
        });
        Some(Target {
            context,
            occurrences,
            bodies: None,
            composition: Vec::new(),
            keep,
            in_context,
            frame,
            lo,
            hi,
            fixed,
            filled,
            defaults,
        })
    }

    /// The bodies `ids` of the part `path` places (docs/model/bodies.md): along the body's own axes (one, and
    /// the option « entity »), the model's (« active »), else the part's.
    fn of_bodies(cx: &Cx<'_>, path: &EntityPath, ids: Vec<Id>, axes: Axes) -> Option<Target> {
        let (_, part, to_world) = cx.doc.resolve_container(path).ok()?;
        let bodies = ids.iter().map(|id| part.child(*id)).collect::<Option<Vec<_>>>()?;
        let in_part = match (axes, &bodies[..]) {
            (_, []) => return None,
            (Axes::Entity, [b]) => b.placement,
            (Axes::Active, _) => to_world.inverse(),
            _ => DAffine3::IDENTITY,
        };
        let keep = Keep::Session(match &bodies[..] {
            [b] => Some(b.id),
            _ => None,
        });
        let frame = to_world * in_part;
        let (lo, hi) = super::kit::handle::bodies_bounds(cx, &part, &bodies, in_part)?;
        let fixed = fixed_axes(&turned_bodies(cx, &part, in_part.inverse(), Some(&ids)), lo, hi);
        let filled = matches!(&bodies[..], [b] if fills(part.solid_of(b), in_part.inverse() * b.placement));
        let defaults = std::array::from_fn(|k| {
            let closed: Vec<(f64, f64)> = bodies
                .iter()
                .filter_map(|b| {
                    let t = in_part.inverse() * b.placement;
                    let s = skraft_model::kernel::Stretch::new(DVec3::AXES[k], Vec::new(), vec![0.0]).ok()?.in_frame(&t);
                    let at = DVec3::AXES[k].dot(t.translation);
                    Some(s.closed_curve_spans(part.solid_of(b)).into_iter().map(move |(a, b)| (a + at, b + at)))
                })
                .flatten()
                .collect();
            clear_ratio(lo[k], hi[k], &closed)
        });
        let (context, occurrences) = (path.occurrences.clone(), vec![path.entity]);
        let composition = path.composition.clone();
        Some(Target {
            context,
            occurrences,
            bodies: Some(ids),
            composition,
            keep,
            in_context: in_part,
            frame,
            lo,
            hi,
            fixed,
            filled,
            defaults,
        })
    }

    /// The path of the part (or composition) whose bodies are stretched.
    fn body_path(&self) -> EntityPath {
        EntityPath::new(self.context.clone(), self.occurrences[0]).in_composition(self.composition.clone())
    }

    /// The paths of the occurrences stretched.
    fn paths(&self) -> Vec<EntityPath> {
        self.occurrences.iter().map(|o| EntityPath::new(self.context.clone(), *o)).collect()
    }

    /// The one occurrence's path, if only one.
    fn single(&self) -> Option<EntityPath> {
        match self.occurrences[..] {
            [o] => Some(EntityPath::new(self.context.clone(), o)),
            _ => None,
        }
    }

    fn length(&self, k: usize) -> f64 {
        self.hi[k] - self.lo[k]
    }

    /// The axis `k` of the part, in the world (unit).
    fn dir(&self, k: usize) -> DVec3 {
        self.frame.matrix3.col(k).normalize()
    }

    /// The ray in the part's axes.
    fn ray(&self, cx: &Cx<'_>, px: DVec2) -> Ray {
        let r = cx.ray(px);
        let inv = self.frame.inverse();
        Ray { origin: inv.transform_point3(r.origin), dir: inv.transform_vector3(r.dir).normalize(), t_min: r.t_min }
    }

    /// The centre of the face of axis `k` on `side` (part's axes).
    fn grip(&self, k: usize, side: f64) -> DVec3 {
        let mut c = (self.lo + self.hi) / 2.0;
        c[k] = if side > 0.0 { self.hi[k] } else { self.lo[k] };
        c
    }

    /// Where the ratio `r` of axis `k` is along it.
    fn at(&self, k: usize, r: f64) -> f64 {
        self.lo[k] + r * self.length(k)
    }

    fn world(&self, p: DVec3) -> DVec3 {
        self.frame.transform_point3(p)
    }

    /// The cutter of axis `k` at `at`, a rectangle across the box standing `inflate` out of it
    /// (world corners).
    fn plane(&self, k: usize, at: f64, inflate: f64) -> [DVec3; 4] {
        let (u, v) = ((k + 1) % 3, (k + 2) % 3);
        let (lo, hi) = (self.lo - DVec3::splat(inflate), self.hi + DVec3::splat(inflate));
        [(lo[u], lo[v]), (hi[u], lo[v]), (hi[u], hi[v]), (lo[u], hi[v])].map(|(a, b)| {
            let mut p = DVec3::ZERO;
            (p[k], p[u], p[v]) = (at, a, b);
            self.world(p)
        })
    }

    /// The box's stretchable axes: those it has a length along.
    fn axes(&self) -> impl Iterator<Item = usize> + '_ {
        (0..3).filter(|k| self.length(*k) > MIN)
    }

    /// The cutters kept for it, per axis of the stretch (empty: the axis locked).
    fn load_cutters(&self, cx: &Cx<'_>) -> [Vec<f64>; 3] {
        let Keep::Component { id, map } = &self.keep else {
            let Keep::Session(key) = &self.keep else { unreachable!() };
            return load_cutters(*key).unwrap_or_else(|| self.defaults.map(|r| vec![r]));
        };
        let behavior = cx.doc.component(*id).map(|c| c.behavior.clone()).unwrap_or_default();
        std::array::from_fn(|k| {
            let (j, flip) = map[k];
            if behavior.no_stretch.locks(j) {
                return Vec::new();
            }
            let fresh = if flip { 1.0 - self.defaults[k] } else { self.defaults[k] };
            let own = behavior.cutters.as_ref().map(|c| c[j].clone()).filter(|c| !c.is_empty()).unwrap_or_else(|| vec![fresh]);
            sanitized(if flip { reversed(&own) } else { own }, false)
        })
    }

    /// The behavior of its component with the cutters `cutters` (per axis of the stretch; empty:
    /// the axis locked) — if they are kept on it.
    fn behavior(&self, cx: &Cx<'_>, cutters: &[Vec<f64>; 3]) -> Option<(Id, Behavior)> {
        let Keep::Component { id, map } = &self.keep else { return None };
        let mut b = cx.doc.component(*id).ok()?.behavior.clone();
        let mut own: [Vec<f64>; 3] = b.cutters.take().unwrap_or_else(|| [vec![0.5], vec![0.5], vec![0.5]]);
        for (k, ratios) in cutters.iter().enumerate() {
            let (j, flip) = map[k];
            b.no_stretch = b.no_stretch.with(j, ratios.is_empty());
            own[j] = if flip { reversed(ratios) } else { ratios.clone() };
        }
        b.cutters = Some(own);
        Some((*id, b.normalized()))
    }
}

/// The share of the move of each of `n` sections, the grip on `side` (OpenCutList's profile):
/// from 0 at the anchored end to 1 at the grip, proportional to the section's rank; centred,
/// from −1 to 1. Times the move and the side, each section's displacement along the axis.
fn shares(n: usize, side: f64, centered: bool) -> Vec<f64> {
    (0..n)
        .map(|i| {
            let t = if n == 1 {
                1.0
            } else if side > 0.0 {
                i as f64 / (n - 1) as f64
            } else {
                (n - 1 - i) as f64 / (n - 1) as f64
            };
            side * if centered { 2.0 * t - 1.0 } else { t }
        })
        .collect()
}

/// The share of the move of each of `n` sections, the interior section `index` (in 1..n−1)
/// moved (OCL's `interior_t_coefs`): from 0 at the first end to 1 at that section, back to 0 at
/// the other end, each gap taking an equal part on its side; the overall length stays.
fn interior_shares(n: usize, index: usize) -> Vec<f64> {
    let gaps = n.saturating_sub(1) as f64;
    let i = index as f64;
    (0..n).map(|j| j as f64).map(|j| if j <= i { j / i } else { (gaps - j) / (gaps - i) }).collect()
}

/// The range of the move `d` that keeps [`KEEP`] between the matter of the sections a
/// compression brings together (`spans`, per section, as [`Stretch::section_spans`]).
fn move_range(spans: &[Option<(f64, f64)>], shares: &[f64]) -> (f64, f64) {
    let (mut lo, mut hi) = (f64::NEG_INFINITY, f64::INFINITY);
    let filled: Vec<(usize, (f64, f64))> = spans.iter().enumerate().filter_map(|(i, s)| s.map(|s| (i, s))).collect();
    for w in filled.windows(2) {
        let ((a, (_, a_hi)), (b, (b_lo, _))) = (w[0], w[1]);
        let room = (b_lo - a_hi - KEEP).max(0.0);
        // The gap closes by (share_a − share_b)·d.
        let closing = shares[a] - shares[b];
        if closing > 0.0 {
            hi = hi.min(room / closing);
        } else if closing < 0.0 {
            lo = lo.max(room / closing);
        }
    }
    (lo, hi)
}

/// The cutters after a stretch (OCL's `StretchDef#cutter_ratios`), as ratios of the box it
/// leaves (`lo..hi` along the axis): one in the middle of each gap between the matter of two
/// sections that hold some (`spans`, before the stretch), once moved (`moves`) — so that each
/// stays between the same vertices, however hard the compression. A run of empty sections is
/// one gap (one cutter); matter that overlaps across a cutter leaves none there.
fn kept_cutters(spans: &[Option<(f64, f64)>], moves: &[f64], lo: f64, hi: f64) -> Vec<f64> {
    let filled: Vec<(usize, (f64, f64))> = spans.iter().enumerate().filter_map(|(i, s)| s.map(|s| (i, s))).collect();
    filled
        .windows(2)
        .filter_map(|w| {
            let ((a, (_, a_hi)), (b, (b_lo, _))) = (w[0], w[1]);
            let (end, start) = (a_hi + moves[a], b_lo + moves[b]);
            (start > end + MIN && hi > lo).then(|| ((end + start) / 2.0 - lo) / (hi - lo))
        })
        .collect()
}

/// Is `p` inside the convex polygon `poly` (either winding; not when it is flat)?
fn inside(p: DVec2, poly: &[DVec2]) -> bool {
    let n = poly.len();
    let signs: Vec<f64> = (0..n).map(|i| (poly[(i + 1) % n] - poly[i]).perp_dot(p - poly[i])).collect();
    signs.iter().all(|s| *s > 0.0) || signs.iter().all(|s| *s < 0.0)
}

/// The scope a stretch takes now: the open part's, else the tool's.
fn scope(cx: &Cx<'_>) -> Scope {
    if cx.open_part.is_some() { cx.part_scope } else { super::kit::scope::scope(cx, Scope::All) }
}

/// Does the inferred point tell a place along `dir` (OCL's `_stretch_ip_stable_along?`): a
/// point (of the geometry, or where two curves cross: guides, axes, edges), an edge, a guide or
/// a line across it, a face facing it? Elsewhere it slides along the axis.
fn stable_along(i: &Inference, dir: DVec3) -> bool {
    let across = |v: DVec3| v.dot(dir).abs() < 1e-6;
    match i.kind {
        k if k.is_point() => true,
        InferKind::OnEdgeAndLine(_)
        | InferKind::OnTwoLines(..)
        | InferKind::OnGuideAndLine(_)
        | InferKind::OnGuideAndEdge
        | InferKind::OnTwoGuides => true,
        InferKind::OnLine(_) => i.line.is_some_and(|(_, l)| across(l)),
        InferKind::OnEdge | InferKind::OnGuide => match i.edge {
            Some(EdgeRef::Straight(e)) => across(e),
            // An arc (or a guide circle) in a plane across the axis.
            Some(EdgeRef::Arc { tangent, radial, .. }) => across(tangent) && across(radial),
            None => false,
        },
        InferKind::OnFace => i.hit.as_ref().is_some_and(|h| h.normal.cross(dir).length() < 1e-6),
        _ => false,
    }
}

/// What the cursor is over, the grips shown.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Over {
    Nothing,
    /// The grip of axis `k` on `side`.
    Grip {
        k: usize,
        side: f64,
    },
    /// An interior handle of the active axis.
    Handle(Handle),
    /// The cutter of this index, on the active axis.
    Cutter(usize),
    /// The padlock of the locked axis `k`.
    Padlock(usize),
}

/// An interior handle taken (OCL's `_get_interior_handle_defs`): the section `index` (in
/// 1..n−1, between the cutters `index − 1` and `index`), grabbed `at` (the part's axes, on the
/// line between the axis's grips); `magnetized`: from an inferred point that tells a place along
/// the axis; `from`: that point when away from the line (the handle held by Shift).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Handle {
    index: usize,
    at: DVec3,
    magnetized: bool,
    from: Option<DVec3>,
}

/// A grip or interior handle hovered and the cutters of its axis (their ratios' bits): what the
/// profiles a stretch would lose depend on.
#[derive(Clone, Debug, PartialEq)]
struct Warned {
    k: usize,
    side: f64,
    handle: Option<usize>,
    cutters: Vec<u64>,
}

/// The warnings `w` of a stretch, said at the grip hovered before it starts, one a line; none
/// when there is nothing to say.
fn said(w: &StretchWarnings) -> Option<String> {
    let said = [
        (w.detached > 0).then(|| tp!("tool.stretch.say.detached", w.detached)),
        (w.left_behind > 0).then(|| tp!("tool.stretch.say.left_behind", w.left_behind)),
        (w.profiles_lost > 0).then(|| tp!("tool.stretch.say.profile_dropped", w.profiles_lost)),
    ];
    let lines: Vec<String> = said.into_iter().flatten().collect();
    (!lines.is_empty()).then(|| lines.join("\n"))
}

/// What a click does among the grips, by the modifiers held (OCL's cutter states).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Normal,
    /// The copy modifier held: a click adds a cutter.
    Add,
    /// The other modifier held: a click removes one.
    Remove,
}

#[derive(Clone, Debug)]
enum State {
    /// The grips and cutters of the target, if any (none: a click picks a part).
    Grips,
    /// The cutter `index` of axis `k` dragged, from `from` (the part's axes, on its plane).
    Cutter { k: usize, index: usize, from: DVec3 },
    /// The grip on `side` of axis `k` pulled by `d` (outward), within `range`; `drag`: started by
    /// a drag, ended by its release. Or the interior handle `handle` moved by `d` along the
    /// axis (`side` 1).
    /// `spans`: the matter wholly in each section, along the axis, before the stretch.
    /// `lost`: how many bodies would lose their profile past each end of `range` (0: that end
    /// is not the profiles', docs/decisions/0084-stretch-keeps-profile-arcs-circular.md).
    Stretch {
        target: Box<Target>,
        k: usize,
        side: f64,
        handle: Option<Handle>,
        d: f64,
        range: (f64, f64),
        lost: (usize, usize),
        spans: Vec<Option<(f64, f64)>>,
        drag: bool,
    },
}

/// A stretch done, as it was before it (docs/tools/interaction.md#the-previous-tool): its
/// stretch step, its move the one done, and the cutters then — what a value typed after it
/// plays again; where its grip is shown (the turning arc's place while it is done again).
#[derive(Clone)]
pub(in crate::tools) struct Stretched {
    state: State,
    cutters: [Vec<f64>; 3],
    synced: Option<(Keep, [Vec<f64>; 3])>,
    shown: Option<DVec3>,
}

impl Stretched {
    /// The grip (or interior handle) pulled, where the stretch took it (world).
    fn grip(&self) -> Option<DVec3> {
        let State::Stretch { target, k, side, handle, d, .. } = &self.state else { return None };
        let mut at = handle.map_or_else(|| target.grip(*k, *side), |h| h.at);
        at[*k] += side * d;
        Some(target.world(at))
    }
}

/// A measure typed after the stretch done (docs/tools/interaction.md#the-previous-tool): it is
/// done again from where it started, its cutters as they were then, as if typed then, in its
/// place.
impl Replays for StretchTool {
    type Step = Stretched;
    fn made(&mut self) -> &mut Option<Made<Stretched>> {
        &mut self.done
    }
    fn resume(&mut self, step: &Stretched) {
        self.state = step.state.clone();
        self.cutters = step.cutters.clone();
        self.synced = step.synced.clone();
    }
    fn settle(&mut self) {
        self.state = State::Grips;
    }
    fn play(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        self.input_state(input, cx)
    }
    /// The grip shown where it was; back where it started, its measure the start's.
    fn replayed(&mut self, from: &Stretched) {
        let shown = from.shown.or_else(|| from.grip());
        if let Some(done) = &mut self.done {
            done.step.shown = shown;
            if done.op.is_none()
                && let State::Stretch { d, .. } = &mut done.step.state
            {
                *d = 0.0;
            }
        }
    }
}

#[derive(Clone)]
pub struct StretchTool {
    state: State,
    /// The occurrence clicked, when nothing is open nor selected.
    picked: Option<EntityPath>,
    /// Picking what to stretch, when nothing is taken (docs/tools/selection.md): occurrences of the
    /// context, not its guides.
    picker: Picker,
    /// The active axis (0 red, 1 green, 2 blue): the last grip hovered's.
    axis: Option<usize>,
    /// The target's cutters, per axis of the stretch, as increasing ratios of its box in
    /// ]0, 1[; none: the axis locked.
    cutters: [Vec<f64>; 3],
    /// The target's axes locked for good (turned bodies across them, [`Target::fixed`]).
    fixed: [bool; 3],
    /// Where they were last read from or written to, and what was there then: read again when
    /// it changes (another target, an undo).
    synced: Option<(Keep, [Vec<f64>; 3])>,
    over: Over,
    mode: Mode,
    /// The ratio a click would add a cutter at ([`Mode::Add`]).
    adding: Option<f64>,
    /// A part was there to stretch at the last input (for the hints).
    aimed: bool,
    /// Parts selected at any depth in several modules, at the last input: one only is
    /// stretched (for the hints).
    split: bool,
    snap: Option<Inference>,
    /// The last measures applied, per kind (a double-click or Shift takes it again): an overall
    /// dimension, a signed offset.
    last_overall: Option<f64>,
    last_offset: Option<f64>,
    /// Shift was down when the stretch started: it holds the last measure only once released
    /// and pressed again.
    shift_ignored: bool,
    /// The grip or handle hovered, and how many bodies its stretch turns into free shapes,
    /// their profile lost (a cutter across a half circle, a stretch askew): warned of at the
    /// cursor before the stretch starts (docs/decisions/0084-stretch-keeps-profile-arcs-circular.md).
    /// Counted again when another grip, handle or set of cutters is hovered. With them, how many
    /// parts made it detaches (one panel of a carcass stretched alone,
    /// docs/model/generators.md#the-parts-made).
    warned: Option<(Warned, StretchWarnings)>,
    /// The pull held at an end of its range by the profiles past it: how many bodies would lose
    /// theirs, said at the cursor while it is held.
    held: usize,
    /// The saved options, as the editor last gave them.
    centered: bool,
    overall: bool,
    /// The last target worked out, and what from: asked again at each input and preview,
    /// costly for many occurrences (their bounds).
    memo: RefCell<Option<(TargetKey, Option<Target>)>>,
    /// The stretch done: this tool is then the previous one, taking the measure typed after it.
    done: Option<Made<Stretched>>,
}

/// What a [`Target`] is worked out from, but the document and its meshes (the scene's
/// generation tells they changed).
#[derive(Clone, Debug, PartialEq)]
struct TargetKey {
    generation: u64,
    context: Vec<Id>,
    occurrences: Vec<Id>,
    bodies: Option<Vec<Id>>,
    axes: Axes,
}

impl Default for StretchTool {
    fn default() -> Self {
        StretchTool {
            state: State::Grips,
            picked: None,
            picker: Picker::keeping(StretchTool::occurrences),
            axis: None,
            cutters: [vec![0.5], vec![0.5], vec![0.5]],
            fixed: [false; 3],
            synced: None,
            over: Over::Nothing,
            mode: Mode::Normal,
            adding: None,
            aimed: false,
            split: false,
            snap: None,
            last_overall: None,
            last_offset: None,
            shift_ignored: false,
            warned: None,
            held: 0,
            centered: false,
            overall: true,
            memo: RefCell::new(None),
            done: None,
        }
    }
}

impl StretchTool {
    /// What the tool works on: the one stretched, the open part, the occurrences selected, the
    /// one picked.
    fn target(&self, cx: &Cx<'_>) -> Option<Target> {
        if let State::Stretch { target, .. } = &self.state {
            return Some((**target).clone());
        }
        let (context, occurrences, bodies) = if let Some(id) = cx.open_part {
            (cx.context.to_vec(), vec![id], self.selected_bodies(cx))
        } else if !cx.deep.is_empty() {
            // Parts at any depth (« Parts », docs/tools/selection.md): those of one module.
            let (parent, ids) = Self::one_module(cx)?;
            (parent, ids, None)
        } else {
            let selected = self.selected(cx);
            if !selected.is_empty() {
                (cx.context.to_vec(), selected, None)
            } else {
                let p = self.picked.as_ref()?;
                (p.occurrences.clone(), vec![p.entity], None)
            }
        };
        let key = TargetKey { generation: cx.scene.generation(), context, occurrences, bodies, axes: axes(cx) };
        if let Some((k, target)) = &*self.memo.borrow()
            && *k == key
        {
            return target.clone();
        }
        let target = match &key.bodies {
            Some(ids) => {
                let path = EntityPath::new(key.context.clone(), key.occurrences[0]).in_composition(cx.open_composition.to_vec());
                Target::of_bodies(cx, &path, ids.clone(), key.axes)
            }
            None => Target::of(cx, key.context.clone(), key.occurrences.clone(), key.axes),
        };
        *self.memo.borrow_mut() = Some((key, target.clone()));
        target
    }

    /// The occurrences (of parts or modules) selected in the context — none while the
    /// selection is being made.
    fn selected(&self, cx: &Cx<'_>) -> Vec<Id> {
        self.picker.selection(cx)
    }

    /// The parts selected at any depth, when they are all in one module: its path, and
    /// their occurrences in it.
    fn one_module(cx: &Cx<'_>) -> Option<(Vec<Id>, Vec<Id>)> {
        let parent = &cx.deep.first()?.occurrences;
        cx.deep.iter().all(|p| p.occurrences == *parent).then(|| (parent.clone(), cx.deep.iter().map(|p| p.entity).collect()))
    }

    /// The bodies of the open part selected, while they show (docs/model/bodies.md); none when none is.
    fn selected_bodies(&self, cx: &Cx<'_>) -> Option<Vec<Id>> {
        let r = cx.recipe?;
        let ids: Vec<Id> = cx.selection.iter().copied().filter(|id| r.body(*id).is_some()).collect();
        if ids.is_empty() {
            // Nothing selected in a generator's source open: all its bodies, not the part made
            // it was reached through (docs/decisions/0078-generators-parts-made-from-a-source.md).
            let path = cx.open_part_path()?;
            cx.doc.source_through(&path)?;
            let (_, source, _) = cx.doc.resolve_container(&path).ok()?;
            let all: Vec<Id> = source.children.iter().map(|b| b.id).collect();
            return (!all.is_empty()).then_some(all);
        }
        Some(ids)
    }

    /// The occurrences of the context `ids` names (not its guides).
    fn occurrences(cx: &Cx<'_>, ids: Vec<Id>) -> Vec<Id> {
        let Ok(a) = cx.doc.context_of(cx.context).and_then(|c| cx.doc.module(c)) else { return Vec::new() };
        ids.into_iter().filter(|id| a.occurrence(*id).is_some()).collect()
    }

    /// The cutters kept for `target`, read again when they changed there (another target, an
    /// undo). Returns whether they were.
    fn sync_cutters(&mut self, cx: &Cx<'_>, target: &Target) -> bool {
        self.fixed = target.fixed;
        let mut kept = target.load_cutters(cx);
        for (k, c) in kept.iter_mut().enumerate() {
            if target.fixed[k] {
                c.clear();
            }
        }
        let stale = self.synced.as_ref().is_none_or(|(keep, seen)| *keep != target.keep || *seen != kept);
        if stale {
            self.cutters = kept.clone();
            self.synced = Some((target.keep.clone(), kept));
        }
        stale
    }

    /// The cutters of axis `k` set to `ratios` (none: the axis locked, when it can be), and
    /// kept: an operation on the component, or for the session.
    fn set_cutters(&mut self, cx: &Cx<'_>, target: &Target, k: usize, ratios: Vec<f64>) -> Vec<Command> {
        self.cutters[k] = sanitized(ratios, matches!(target.keep, Keep::Component { .. }));
        self.synced = Some((target.keep.clone(), self.cutters.clone()));
        // The axes locked for good are kept as they were (their lock is the turned bodies').
        let loaded = target.load_cutters(cx);
        let mut kept = self.cutters.clone();
        for (j, c) in kept.iter_mut().enumerate() {
            if target.fixed[j] {
                c.clone_from(&loaded[j]);
            }
        }
        if loaded == kept {
            return vec![];
        }
        match (&target.keep, target.behavior(cx, &kept)) {
            (_, Some((component, behavior))) => vec![Command::Apply(Operation::SetBehavior { component, behavior })],
            (Keep::Session(key), None) => {
                store_cutters(*key, &kept);
                vec![]
            }
            _ => vec![],
        }
    }

    /// Is the axis `k` locked (no cutters)?
    fn locked(&self, k: usize) -> bool {
        self.cutters[k].is_empty()
    }

    /// The active axis: the arrow keys', else the last grip hovered's, if stretchable.
    fn active(&self, cx: &Cx<'_>, target: &Target) -> Option<usize> {
        cx.axis_lock.or(self.axis).filter(|k| target.length(*k) > MIN && !self.locked(*k))
    }

    /// Where the padlock of axis `k` stands: at its end (world).
    fn padlock(target: &Target, k: usize) -> DVec3 {
        target.world(target.grip(k, 1.0))
    }

    /// The padlock under the cursor, of a locked axis.
    fn padlock_at(&self, cx: &Cx<'_>, target: &Target, px: DVec2) -> Option<usize> {
        target
            .axes()
            .filter(|k| self.locked(*k))
            .find(|k| cx.camera.project(Self::padlock(target, *k), cx.size).is_some_and(|at| at.distance(px) <= PADLOCK_PX))
    }

    /// The grip under the cursor: the nearest on screen within its reach, the nearer the eye
    /// first when two coincide (a face's and its opposite's, seen along the axis).
    fn grip_at(&self, cx: &Cx<'_>, target: &Target, px: DVec2) -> Option<(usize, f64)> {
        let active = self.active(cx, target);
        let depth = |p: DVec3| (p - cx.camera.eye).dot(cx.camera.forward());
        target
            .axes()
            .filter(|k| cx.axis_lock.is_none_or(|l| l == *k) && !self.locked(*k))
            .flat_map(|k| [(k, -1.0), (k, 1.0)])
            .filter_map(|(k, side)| {
                let p = target.world(target.grip(k, side));
                let d = cx.camera.project(p, cx.size)?.distance(px);
                let reach = if active == Some(k) { GRIP_PX } else { OTHER_GRIP_PX };
                (d <= reach).then_some(((k, side), (d * 4.0).round(), depth(p)))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1).then(a.2.total_cmp(&b.2)))
            .map(|(g, _, _)| g)
    }

    /// [`INFLATE_PX`] in model length at the box's centre.
    fn inflate(cx: &Cx<'_>, target: &Target) -> f64 {
        cx.camera.world_per_pixel(cx.size, target.world((target.lo + target.hi) / 2.0)) * INFLATE_PX
    }

    /// The cutter of axis `k` under the cursor: inside its plane on screen, or near its outline.
    fn cutter_at(&self, cx: &Cx<'_>, target: &Target, k: usize, px: DVec2) -> Option<usize> {
        let inflate = Self::inflate(cx, target);
        self.cutters[k].iter().position(|r| {
            let corners = target.plane(k, target.at(k, *r), inflate);
            let Some(c) = corners.iter().map(|w| cx.camera.project(*w, cx.size)).collect::<Option<Vec<_>>>() else { return false };
            inside(px, &c) || (0..4).any(|i| crate::segment::nearest(px, c[i], c[(i + 1) % 4]).1 <= CUTTER_PX)
        })
    }

    /// The ratio along `k` a new cutter takes at the cursor (OCL's `_snap_stretch_cutter_add`):
    /// on the plane through the box's centre along the axis and its larger other side.
    fn ratio_to_add(cx: &Cx<'_>, target: &Target, k: usize, px: DVec2) -> f64 {
        let (u, v) = ((k + 1) % 3, (k + 2) % 3);
        let normal = if target.length(u) > target.length(v) { DVec3::AXES[v] } else { DVec3::AXES[u] };
        let c = (target.lo + target.hi) / 2.0;
        let ray = target.ray(cx, px);
        let denom = ray.dir.dot(normal);
        let p = if denom.abs() > 1e-12 { ray.at((c - ray.origin).dot(normal) / denom) } else { ray.origin };
        ((p[k] - target.lo[k]) / target.length(k)).clamp(0.0, 1.0)
    }

    /// The interior handles of axis `k` (OCL's `_get_interior_handle_defs`): per section between
    /// two cutters, its index and its segment on the line between the grips (the part's axes).
    fn handles(&self, target: &Target, k: usize) -> Vec<(usize, DVec3, DVec3)> {
        let point = |r: f64| {
            let mut c = (target.lo + target.hi) / 2.0;
            c[k] = target.at(k, r);
            c
        };
        self.cutters[k].windows(2).enumerate().map(|(i, w)| (i + 1, point(w[0]), point(w[1]))).collect()
    }

    /// The interior handle of axis `k` under the cursor, grabbed where an inferred point that
    /// tells a place along the axis is (projected on its segment), else at the segment's point
    /// nearest the cursor's ray (OCL's `_get_segment_grab_point`).
    fn handle_at(&self, cx: &Cx<'_>, target: &Target, k: usize, px: DVec2) -> Option<Handle> {
        let screen = |p: DVec3| cx.camera.project(target.world(p), cx.size);
        let (index, a, b) = self.handles(target, k).into_iter().find(|(_, a, b)| {
            let (Some(sa), Some(sb)) = (screen(*a), screen(*b)) else { return false };
            crate::segment::nearest(px, sa, sb).1 <= HANDLE_PX
        })?;
        let clamp = |mut p: DVec3| {
            let mut on = a;
            on[k] = p[k].clamp(a[k], b[k]);
            p = on;
            p
        };
        let inv = target.frame.inverse();
        let inferred = cx.infer(px, |_| true, None).filter(|i| stable_along(i, target.dir(k)));
        Some(match inferred {
            Some(i) => Handle { index, at: clamp(inv.transform_point3(i.point)), magnetized: true, from: None },
            None => Handle { index, at: clamp(target.ray(cx, px).closest_on_line(a, DVec3::AXES[k])), magnetized: false, from: None },
        })
    }

    /// The handle held by Shift (OCL's `_snap_stretch_start_locked_interior_handle`): its start
    /// taken anywhere, an inferred point that tells a place along the axis projected on its
    /// line (and shown), else the line's point nearest the cursor's ray.
    fn hold_handle(&mut self, cx: &Cx<'_>, target: &Target, k: usize, mut h: Handle, px: DVec2) {
        let inv = target.frame.inverse();
        let on_line = |p: DVec3| {
            let mut q = h.at;
            q[k] = p[k];
            q
        };
        self.snap = cx.infer(px, |_| true, None).filter(|i| stable_along(i, target.dir(k)));
        match &self.snap {
            Some(i) => {
                let p = inv.transform_point3(i.point);
                (h.at, h.magnetized, h.from) = (on_line(p), true, Some(p));
            }
            None => (h.at, h.magnetized, h.from) = (on_line(target.ray(cx, px).closest_on_line(h.at, DVec3::AXES[k])), false, None),
        }
        self.over = Over::Handle(h);
    }

    /// The grips' hover: a grip, else an interior handle or a cutter of the active axis (or
    /// where one would be added), by the mode. Shift holds the interior handle hovered.
    /// What is under the pointer among the grips (`hover_grips_at`), and the profiles its
    /// stretch would lose, counted when it changes.
    fn hover_grips(&mut self, cx: &Cx<'_>, target: &Target, px: DVec2) {
        self.hover_grips_at(cx, target, px);
        let Some(w) = self.hovered(cx, target) else { return };
        if self.warned.as_ref().is_some_and(|(seen, _)| *seen == w) {
            return;
        }
        let (side, handle) = match self.over {
            Over::Handle(h) => (1.0, Some(h)),
            _ => (w.side, None),
        };
        let op = self.operation(cx, target, w.k, side, handle, 1.0);
        self.warned = Some((w, cx.doc.stretch_warnings(&op)));
    }

    /// The grip or interior handle hovered, with the cutters of its axis.
    fn hovered(&self, cx: &Cx<'_>, target: &Target) -> Option<Warned> {
        let (k, side, handle) = match (self.over, self.active(cx, target)) {
            (Over::Grip { k, side }, _) => (k, side, None),
            (Over::Handle(h), Some(k)) => (k, 1.0, Some(h.index)),
            _ => return None,
        };
        Some(Warned { k, side, handle, cutters: self.cutters[k].iter().map(|r| r.to_bits()).collect() })
    }

    fn hover_grips_at(&mut self, cx: &Cx<'_>, target: &Target, px: DVec2) {
        self.adding = None;
        self.snap = None;
        if let (true, Mode::Normal, Over::Handle(h), Some(k)) = (cx.shift_down, self.mode, self.over, self.active(cx, target)) {
            self.hold_handle(cx, target, k, h, px);
            return;
        }
        self.over = Over::Nothing;
        if self.mode == Mode::Normal
            && let Some(k) = self.padlock_at(cx, target, px)
        {
            self.over = Over::Padlock(k);
            return;
        }
        if self.mode != Mode::Remove
            && let Some((k, side)) = self.grip_at(cx, target, px)
        {
            if cx.axis_lock.is_none() {
                self.axis = Some(k);
            }
            if self.mode == Mode::Normal {
                self.over = Over::Grip { k, side };
                return;
            }
        }
        let Some(k) = self.active(cx, target) else { return };
        if self.mode == Mode::Add {
            self.adding = Some(Self::ratio_to_add(cx, target, k, px));
        } else if let Some(h) = self.handle_at(cx, target, k, px).filter(|_| self.mode == Mode::Normal) {
            self.over = Over::Handle(h);
        } else if let Some(i) = self.cutter_at(cx, target, k, px) {
            self.over = Over::Cutter(i);
        }
    }

    /// The stretch of the grip on `side` of `k` (or of the interior handle `handle`) starts, if
    /// the part can be stretched there.
    fn start(&mut self, cx: &Cx<'_>, target: Target, k: usize, side: f64, handle: Option<Handle>, drag: bool) -> Vec<Command> {
        let cuts: Vec<f64> = self.cutters[k].iter().map(|r| target.at(k, *r)).collect();
        let shares = self.shares(cuts.len() + 1, side, handle);
        // Refused now rather than at the end: the operation for a 1 mm pull, prepared.
        if let Err(e) = cx.doc.prepare(&self.operation(cx, &target, k, side, handle, 1.0)) {
            return vec![super::refuse(e.to_string())];
        }
        let spans = match &target.bodies {
            Some(ids) => cx.doc.body_stretch_spans(&target.body_path(), ids, &target.in_context, DVec3::AXES[k], &cuts),
            None => cx.doc.stretch_spans(&target.context, &target.occurrences, &target.in_context, DVec3::AXES[k], &cuts),
        }
        .unwrap_or_default();
        // An interior handle moves the matter wholly in its section: none (the cutters both
        // across one arc, scaled by its ends), nothing would move
        // (docs/decisions/0058-stretch-scales-curves-across-a-cutter.md).
        if let Some(h) = handle
            && spans.get(h.index).is_some_and(Option::is_none)
        {
            return vec![super::refuse(t!("tool.stretch.say.interior_empty"))];
        }
        // Stopped where a profile could no longer follow (docs/decisions/0084-stretch-keeps-profile-arcs-circular.md).
        let probe = self.operation(cx, &target, k, side, handle, 1.0);
        let skraft_model::ProfileRange { range, lost } = cx.doc.profile_range(&probe, move_range(&spans, &shares));
        self.held = 0;
        if let Some(path) = target.single() {
            self.picked = Some(path);
        }
        self.over = Over::Nothing;
        self.snap = None;
        self.shift_ignored = cx.shift_down;
        self.state = State::Stretch { target: Box::new(target), k, side, handle, d: 0.0, range, lost, spans, drag };
        vec![]
    }

    /// Each section's share of the move: the interior handle's profile, else the grip's.
    fn shares(&self, n: usize, side: f64, handle: Option<Handle>) -> Vec<f64> {
        match handle {
            Some(h) => interior_shares(n, h.index),
            None => shares(n, side, self.centered),
        }
    }

    /// The operation stretching `target`'s grip on `side` of `k` by `d` (outward), or moving its
    /// interior handle `handle` by `d` along the axis.
    fn operation(&self, cx: &Cx<'_>, target: &Target, k: usize, side: f64, handle: Option<Handle>, d: f64) -> Operation {
        let cuts: Vec<f64> = self.cutters[k].iter().map(|r| target.at(k, *r)).collect();
        let moves = self.shares(cuts.len() + 1, side, handle).into_iter().map(|s| s * d).collect();
        if let Some(bodies) = &target.bodies {
            return Operation::StretchBodies {
                target: target.body_path(),
                occurrences: bodies.clone(),
                frame: target.in_context,
                axis: DVec3::AXES[k],
                cuts,
                moves,
                scope: scope(cx),
            };
        }
        Operation::Stretch {
            context: target.context.clone(),
            occurrences: target.occurrences.clone(),
            frame: target.in_context,
            axis: DVec3::AXES[k],
            cuts,
            moves,
            scope: scope(cx),
            cutters: None,
        }
    }

    /// Is the measure the overall dimension? Not for an interior handle, which keeps it: the
    /// offset then, whatever the option.
    fn overall(&self) -> bool {
        self.overall && !matches!(self.state, State::Stretch { handle: Some(_), .. })
    }

    /// The stretch done by `d`: the operation, the cutters set again in the middle of the gaps
    /// between the matter ([`kept_cutters`]); back to the grips, on the same part (the axis kept: an interior handle leaves the
    /// cursor away from the grips). A move shorter than [`MIN`] is a click without a move, unless
    /// `exact` (typed, taken again, or snapped to a feature or a face): any length asked for is
    /// made, a tiny gap closed too.
    fn finish(&mut self, cx: &Cx<'_>, d: f64, exact: bool) -> Vec<Command> {
        // The stretch as it is before it, kept for a value typed after it.
        let mut before = Stretched { state: self.state.clone(), cutters: self.cutters.clone(), synced: self.synced.clone(), shown: None };
        if let State::Stretch { d: done, .. } = &mut before.state {
            *done = d;
        }
        let overall = self.overall();
        let measure = match &self.state {
            State::Stretch { target, k, .. } => self.measure(target, *k, d),
            _ => d,
        };
        let State::Stretch { target, k, side, handle, spans, .. } = std::mem::replace(&mut self.state, State::Grips) else {
            return vec![];
        };
        if d.abs() < if exact { EXACT_MIN } else { MIN } {
            return vec![];
        }
        let mut op = self.operation(cx, &target, k, side, handle, d);
        let (moves, cutters) = match &mut op {
            Operation::Stretch { moves, cutters, .. } => (moves.clone(), Some(cutters)),
            Operation::StretchBodies { moves, .. } => (moves.clone(), None),
            _ => unreachable!(),
        };
        let (lo, hi) = (target.lo[k] + moves[0], target.hi[k] + moves[moves.len() - 1]);
        // None left between the matter: one in the middle (not a lock).
        self.cutters[k] = sanitized(kept_cutters(&spans, &moves, lo, hi), false);
        self.synced = Some((target.keep.clone(), self.cutters.clone()));
        // Kept on the component by the stretch itself, else for the session.
        match (&target.keep, target.behavior(cx, &self.cutters), cutters) {
            (_, Some((_, behavior)), Some(cutters)) => *cutters = behavior.cutters.map(Box::new),
            (Keep::Session(key), None, _) => store_cutters(*key, &self.cutters),
            _ => {}
        }
        self.axis = Some(k);
        if overall {
            self.last_overall = Some(measure);
        } else {
            self.last_offset = Some(d);
        }
        keep_made(vec![Command::Apply(op)], Some(before), &mut self.done)
    }

    /// A move asked for (typed, or taken again), within the range, else said why not.
    fn finish_checked(&mut self, cx: &Cx<'_>, d: f64) -> Vec<Command> {
        let State::Stretch { target, k, range, lost, .. } = &self.state else { return vec![] };
        if d < range.0 - 1e-9 || d > range.1 + 1e-9 {
            let (end, n) = if d < range.0 { (range.0, lost.0) } else { (range.1, lost.1) };
            let say = if n > 0 {
                self.profile_limit(cx, target, *k, end, n)
            } else if self.overall() {
                let (value, min) = (self.measure(target, *k, d), self.measure(target, *k, range.0));
                t!("tool.stretch.say.min_length", value = self.format(cx, value), min = self.format(cx, min))
            } else {
                // An interior handle compresses either way.
                let max = if d < 0.0 { range.0.abs() } else { range.1 };
                t!("tool.stretch.say.max_compression", value = self.format(cx, d.abs()), max = self.format(cx, max))
            };
            return vec![super::refuse(say)];
        }
        self.finish(cx, d, true)
    }

    fn format(&self, cx: &Cx<'_>, v: f64) -> String {
        vcb::format(v, cx.units())
    }

    /// The move the cursor gives (OCL's `_snap_stretch`): back to the start near it; else an
    /// inferred point that tells a place along the axis, projected on it; else the closest point
    /// of the axis to the cursor's ray. Shift holds the last measure, the way the cursor's
    /// (once released, when it was down at the start).
    fn pull_at(&mut self, cx: &Cx<'_>, px: DVec2) {
        let (overall, centered) = (self.overall(), self.centered);
        let last = if overall { self.last_overall } else { self.last_offset };
        if !cx.shift_down {
            self.shift_ignored = false;
        }
        let shift = cx.shift_down && !self.shift_ignored;
        let State::Stretch { target, k, side, handle, d, range, lost, .. } = &mut self.state else { return };
        let (k, side) = (*k, *side);
        let start = handle.map_or_else(|| target.grip(k, side), |h| h.at);
        let (o, dir) = (target.world(start), target.dir(k));
        // The opposite face, where the end would flatten the part; an interior handle has none.
        let opposite = handle.is_none().then(|| target.world(target.grip(k, -side)));
        self.snap = None;
        let near_start = cx.camera.project(o, cx.size).is_some_and(|at| at.distance(px) <= START_PX);
        // Not on what the preview draws elsewhere — the parts stretched, or what of the
        // modules is stretched or moved (and, under the scope « all », their other
        // occurrences): they are not where they were.
        let paths = target.paths();
        let keep = |w: &crate::scene::Owner<'_>| match (&target.bodies, w.piece) {
            // Bodies stretched: those only.
            (Some(ids), crate::scene::Piece::Blank(id) | crate::scene::Piece::Tool(id)) => !ids.contains(&id),
            // The bodies around the composition open: not stretched from inside it.
            (Some(_), crate::scene::Piece::Around(_)) => true,
            (Some(_), _) => !cx.previewed.contains_key(w.path) || cx.in_place.contains(w.path),
            (None, _) => !paths.contains(w.path) && (!cx.previewed.contains_key(w.path) || cx.in_place.contains(w.path)),
        };
        let inf = cx.infer(px, keep, None);
        // A feature or a face snapped to, even by the grip (the face around it, a hair off):
        // there; else nothing by the grip, and elsewhere the cursor along the axis.
        let mut moved = match inf.filter(|i| stable_along(i, dir) && opposite.is_none_or(|op| (i.point - op).dot(dir).abs() > MIN)) {
            Some(i) => {
                let m = (i.point - o).dot(dir) * side;
                self.snap = Some(i);
                m
            }
            None if near_start => 0.0,
            None => (cx.ray(px).closest_on_line(o, dir) - o).dot(dir) * side,
        };
        if shift && let Some(last) = last {
            moved = if overall {
                (last - target.length(k)) / if centered { 2.0 } else { 1.0 }
            } else {
                last.abs() * if moved < 0.0 { -1.0 } else { 1.0 }
            };
            self.snap = None;
        }
        *d = moved.clamp(range.0, range.1);
        // Held by the profiles past an end: said, no inference over it.
        self.held = if moved < range.0 {
            lost.0
        } else if moved > range.1 {
            lost.1
        } else {
            0
        };
        if self.held > 0 {
            self.snap = None;
        }
    }

    /// Why the stretch stops at the move `end`: past it, `n` bodies would lose their profile.
    fn profile_limit(&self, cx: &Cx<'_>, target: &Target, k: usize, end: f64, n: usize) -> String {
        let max = if self.overall() { self.measure(target, k, end) } else { end.abs() };
        tp!("tool.stretch.say.profile_limit", n, max = self.format(cx, max))
    }

    /// What the measure shows for the move `d`: the overall dimension, or the offset.
    fn measure(&self, target: &Target, k: usize, d: f64) -> f64 {
        if self.overall() { target.length(k) + d * if self.centered { 2.0 } else { 1.0 } } else { d }
    }

    /// The interior handle taken (OCL's `_preview_stretch_start`): its segment bold, with arrows
    /// at both ends, over everything; where it is grabbed, a grip, larger when magnetized; held away
    /// from it, a dashed line from the point it is taken from.
    fn preview_handle(&self, cx: &Cx<'_>, target: &Target, k: usize, h: Handle, d: &mut Drawer<'_>) {
        let color = axis_ink(k);
        let Some((_, a, b)) = self.handles(target, k).into_iter().find(|(i, _, _)| *i == h.index) else { return };
        let (a, b) = (target.world(a), target.world(b));
        let dir = target.dir(k);
        let across = dir.cross(cx.camera.forward()).try_normalize().unwrap_or(DVec3::ZERO);
        let heads: Vec<(DVec3, DVec3)> = [(a, dir), (b, -dir)]
            .into_iter()
            .flat_map(|(tip, back)| {
                let s = d.px(tip, ARROW_PX);
                [-0.5, 0.5].map(|side| (tip, tip + back * s + across * side * s))
            })
            .collect();
        d.pen(Pen::new(color).over().bold()).line(a, b).segments(heads);
        let at = target.world(h.at);
        let radius = if h.magnetized { 6.0 } else { 5.0 };
        d.grip(at, radius, Some(color), Some(WHITE), PointShape::Round);
        if let Some(from) = h.from.map(|f| target.world(f)).filter(|f| (*f - at).length() > MIN) {
            d.pen(Pen::dimension(color)).line(from, at);
        }
    }

    /// The grips' drawing: the axes between their grips (not while a cutter moves), the active
    /// axis's cutters (in the scene: hidden behind the part's faces).
    fn preview_grips(&self, cx: &Cx<'_>, target: &Target, d: &mut Drawer<'_>, moving: Option<(usize, usize)>) {
        let active = match moving {
            Some((k, _)) => Some(k),
            None => self.active(cx, target),
        };
        if moving.is_none() {
            for k in target.axes().filter(|k| cx.axis_lock.is_none_or(|l| l == *k)) {
                let (a, b) = (target.world(target.grip(k, -1.0)), target.world(target.grip(k, 1.0)));
                // Locked: grey, no grips, its padlock (in its colour when hovered).
                if self.locked(k) {
                    d.pen(Pen::dimension(AXIS_GREY)).line(a, b);
                    let hovered = self.over == Over::Padlock(k);
                    let fill = if hovered { axis_ink(k) } else { GREY };
                    d.grip(b, PADLOCK_RADIUS, Some(fill), Some(WHITE), PointShape::Padlock);
                    continue;
                }
                let color = if active == Some(k) { axis_ink(k) } else { GREY };
                d.pen(Pen::dimension(if active == Some(k) { color } else { AXIS_GREY })).line(a, b);
                for (side, at) in [(-1.0, a), (1.0, b)] {
                    let fill = if self.over == (Over::Grip { k, side }) { color } else { WHITE };
                    let radius = if active == Some(k) { 5.0 } else { 4.0 };
                    d.grip(at, radius, Some(fill), Some(color), PointShape::Round);
                }
            }
        }
        // The active axis's cutters: translucent planes across the box, in the scene.
        let Some(k) = active else { return };
        if moving.is_none()
            && let Over::Handle(h) = self.over
        {
            self.preview_handle(cx, target, k, h, d);
        }
        let inflate = Self::inflate(cx, target);
        let color = axis_ink(k);
        let ratios: Vec<f64> = self.cutters[k].iter().copied().chain(self.adding).collect();
        for (i, r) in ratios.iter().enumerate() {
            let adding = self.adding.is_some() && i == ratios.len() - 1;
            let dragged = moving == Some((k, i));
            let picked = self.over == Over::Cutter(i) || dragged;
            let going = (picked && self.mode == Mode::Remove) || (dragged && !(SAME_CUT..=1.0 - SAME_CUT).contains(r));
            let c = target.plane(k, target.at(k, *r), inflate);
            let ink = if going { GREY } else { color };
            d.brush(Brush::new(translucent(ink, if picked && !going { 0.6 } else { 0.3 }))).fill_polygon(&c);
            let outline = if going || adding { Pen::new(ink).dashed() } else { Pen::new(ink).bold_if(picked) };
            d.pen(outline).polygon(&c);
            d.grip((c[0] + c[2]) / 2.0, 3.0, Some(ink), None, PointShape::Round);
        }
    }

    /// What the input does in the grips' state.
    fn input_grips(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        let Some(target) = self.target(cx) else {
            return self.input_pick(input, cx);
        };
        self.picker.leave();
        self.sync_cutters(cx, &target);
        match input {
            ToolInput::Hover { px } => self.hover_grips(cx, &target, *px),
            ToolInput::Click { px, .. } => {
                self.hover_grips(cx, &target, *px);
                let active = self.active(cx, &target);
                match (self.mode, self.over, active) {
                    (Mode::Add, _, Some(k)) => {
                        if let Some(r) = self.adding {
                            let mut ratios = self.cutters[k].clone();
                            ratios.push(r);
                            return self.set_cutters(cx, &target, k, ratios);
                        }
                    }
                    // The last one removed locks the axis.
                    (Mode::Remove, Over::Cutter(i), Some(k)) => {
                        let mut ratios = self.cutters[k].clone();
                        ratios.remove(i);
                        return self.set_cutters(cx, &target, k, ratios);
                    }
                    // A padlock clicked: the axis unlocked, one cutter in the middle.
                    (Mode::Normal, Over::Padlock(k), _) if target.fixed[k] => {
                        return vec![super::refuse(t!("tool.stretch.say.turned"))];
                    }
                    (Mode::Normal, Over::Padlock(k), _) => {
                        self.over = Over::Nothing;
                        return self.set_cutters(cx, &target, k, vec![0.5]);
                    }
                    (Mode::Normal, Over::Grip { k, side }, _) => return self.start(cx, target, k, side, None, false),
                    (Mode::Normal, Over::Handle(h), Some(k)) => return self.start(cx, target, k, 1.0, Some(h), false),
                    // A click on nothing lets the part go.
                    (Mode::Normal, Over::Nothing, _) => {
                        self.picked = None;
                        if !self.selected(cx).is_empty() || !cx.deep.is_empty() {
                            return vec![Command::Select(Vec::new())];
                        }
                    }
                    _ => {}
                }
            }
            ToolInput::DragStart { px, .. } => {
                self.hover_grips(cx, &target, *px);
                match (self.mode, self.over) {
                    (Mode::Normal, Over::Grip { k, side }) => return self.start(cx, target, k, side, None, true),
                    (Mode::Normal, Over::Handle(h)) => {
                        let Some(k) = self.active(cx, &target) else { return vec![] };
                        return self.start(cx, target, k, 1.0, Some(h), true);
                    }
                    (Mode::Normal, Over::Cutter(index)) => {
                        let Some(k) = self.active(cx, &target) else { return vec![] };
                        // Where the cursor's ray meets the cutter's plane, else on the axis.
                        let at = target.at(k, self.cutters[k][index]);
                        let ray = target.ray(cx, *px);
                        let from = if ray.dir[k].abs() > 1e-9 {
                            ray.at((at - ray.origin[k]) / ray.dir[k])
                        } else {
                            let mut c = (target.lo + target.hi) / 2.0;
                            c[k] = at;
                            c
                        };
                        if let Some(path) = target.single() {
                            self.picked = Some(path);
                        }
                        self.state = State::Cutter { k, index, from };
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        vec![]
    }

    /// Nothing taken yet (OCL's `SmartSelectActionHandler`, [`Picker`]): the occurrence of
    /// the active context under the cursor — a part, or the module holding it, as the
    /// selection takes it — picked by a click; Shift held, clicks add or remove occurrences to
    /// the selection, taken once Shift is released; a drag draws a rectangle, its occurrences
    /// selected.
    fn input_pick(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        self.picker.input(input, cx).0
    }

    fn input_state(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        // The other modifier tapped: a separate part or not (OCL's "make unique"); not in an
        // open part, whose scope is the part's.
        if cx.open_part.is_none()
            && !matches!(self.state, State::Cutter { .. })
            && let Some(out) = super::kit::scope::switch_scope(input, cx, Scope::All)
        {
            return out;
        }
        match (&self.state, input) {
            (State::Grips, _) => return self.input_grips(input, cx),

            // ---- a cutter dragged along the axis: its ratio, the ends removing it when dropped
            (State::Cutter { k, index, from }, ToolInput::Drag { px }) => {
                let (k, index, from) = (*k, *index, *from);
                if let Some(target) = self.target(cx) {
                    let p = target.ray(cx, *px).closest_on_line(from, DVec3::AXES[k]);
                    if let Some(r) = self.cutters[k].get_mut(index) {
                        *r = ((p[k] - target.lo[k]) / target.length(k)).clamp(0.0, 1.0);
                    }
                }
            }
            // Dropped out of the box, the last one locks the axis.
            (State::Cutter { k, .. }, ToolInput::DragEnd { .. }) => {
                let k = *k;
                self.state = State::Grips;
                let ratios = self.cutters[k].clone();
                if let Some(target) = self.target(cx) {
                    return self.set_cutters(cx, &target, k, ratios);
                }
            }

            // ---- the stretch
            (State::Stretch { .. }, ToolInput::Hover { px } | ToolInput::Drag { px }) => self.pull_at(cx, *px),
            (State::Stretch { d, drag: false, .. }, ToolInput::Click { .. })
            | (State::Stretch { d, drag: true, .. }, ToolInput::DragEnd { .. }) => {
                // Snapped to a feature or a face: that place, however close.
                let (d, snapped) = (*d, self.snap.is_some());
                return self.finish(cx, d, snapped);
            }
            (State::Stretch { target, k, .. }, ToolInput::DoubleClick { .. }) => {
                let (target, k) = ((**target).clone(), *k);
                let d = if self.overall() {
                    self.last_overall.map(|l| (l - target.length(k)) / if self.centered { 2.0 } else { 1.0 })
                } else {
                    self.last_offset
                };
                if let Some(d) = d {
                    return self.finish_checked(cx, d);
                }
            }
            // Centred: not for an interior handle, which keeps both ends.
            (State::Stretch { handle: None, .. }, ToolInput::Key { key: Key::Copy, .. }) => {
                return vec![Command::SetOption { key: CENTERED, value: OptionValue::Toggle(!self.centered) }];
            }
            (State::Stretch { target, k, .. }, ToolInput::Value(VcbValue::Lengths(v))) => {
                let (target, k) = ((**target).clone(), *k);
                if self.overall() && v[0] < 0.0 {
                    return vec![super::refuse(t!("tool.stretch.say.invalid_length", value = self.format(cx, v[0])))];
                }
                // The offset typed already goes the way the cursor takes it: the measurements box
                // gives it the sign of the move shown (vcb.rs), along the axis without a move yet.
                let d = if self.overall() { (v[0] - target.length(k)) / if self.centered { 2.0 } else { 1.0 } } else { v[0] };
                return self.finish_checked(cx, d);
            }
            _ => {}
        }
        vec![]
    }
}

impl Tool for StretchTool {
    fn kind(&self) -> ToolKind {
        ToolKind::Stretch
    }

    /// OCL's `STATE_SELECT`, `STATE_STRETCH_START` and `STATE_STRETCH` alike.
    fn cursor(&self, cx: &Cx<'_>) -> Option<crate::tools::Cursor> {
        Some(if self.picking() { self.picker.cursor(cx, crate::tools::Cursor::Stretch) } else { crate::tools::Cursor::Stretch })
    }

    fn input(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        // Shift released: the selection made is taken.
        self.picker.shift_released(cx);
        self.centered = cx.toggle(CENTERED);
        self.overall = cx.choice(MEASURE) != Some(OFFSET);
        self.mode = if cx.copy_down {
            Mode::Add
        } else if cx.alt_down {
            Mode::Remove
        } else {
            Mode::Normal
        };
        if let Some(out) = typed_again(self, input, cx) {
            return out;
        }
        let commands = self.input_state(input, cx);
        let target = self.target(cx);
        self.aimed = target.is_some();
        self.split = !cx.deep.is_empty() && Self::one_module(cx).is_none();
        // A target just taken (a click) shows its cutters and locks at once.
        if let (State::Grips, Some(target)) = (&self.state, &target) {
            self.sync_cutters(cx, target);
        }
        commands
    }

    fn preview(&self, cx: &Cx<'_>) -> Preview {
        let mut p = Preview::default();
        let Some(target) = self.target(cx) else {
            self.picker.preview(&mut p);
            return p;
        };
        // A target taken: its grips, cutters and preview show it, the selection's highlight
        // would only blur them (the Z cutters share its blue).
        p.hide_selection = true;
        let draw = &mut cx.drawer(&mut p.drawing);
        // Its box dotted, as the copy tools' (OCL's `_preview_stretch_start`); kept where it was
        // while stretching, the stretch then measured against it — a part that is its box too,
        // no longer on its edges.
        if !target.filled || matches!(self.state, State::Stretch { .. }) {
            dotted_box(draw, target.lo, target.hi, target.frame);
        }
        match &self.state {
            // Taken before any input (the tool started on a selection, or the document changed
            // since): drawn with the cutters and locks kept for it.
            State::Grips => {
                let mut fresh = None;
                if self.synced.as_ref().is_none_or(|(keep, seen)| *keep != target.keep || *seen != target.load_cutters(cx)) {
                    let mut t = self.clone();
                    t.sync_cutters(cx, &target);
                    fresh = Some(t);
                }
                fresh.as_ref().unwrap_or(self).preview_grips(cx, &target, draw, None)
            }
            State::Cutter { k, index, .. } => self.preview_grips(cx, &target, draw, Some((*k, *index))),
            State::Stretch { k, side, handle, d, .. } => {
                let (k, side, handle, d) = (*k, *side, *handle, *d);
                let cuts: Vec<f64> = self.cutters[k].iter().map(|r| target.at(k, *r)).collect();
                let moves: Vec<f64> = self.shares(cuts.len() + 1, side, handle).into_iter().map(|s| s * d).collect();
                // The measure line (OCL's lps → lpe): from the opposite face, moved when centred,
                // for the overall dimension; from the grip (or the handle's point) for the offset.
                let color = axis_ink(k);
                let grip = handle.map_or_else(|| target.grip(k, side), |h| h.at);
                let mut end = grip;
                end[k] += side * d;
                let start = if self.overall() {
                    let mut s = target.grip(k, -side);
                    s[k] -= if self.centered { side * d } else { 0.0 };
                    s
                } else {
                    grip
                };
                let (a, b) = (target.world(start), target.world(end));
                draw.pen(Pen::dimension(color)).line(a, b);
                for at in [a, b] {
                    draw.grip(at, 4.0, Some(WHITE), Some(color), PointShape::Round);
                }
                draw.grip(target.world(grip), 4.0, Some(color), None, PointShape::Round);
                // Too short: only while the length is typed.
                let text = self.format(cx, self.measure(&target, k, d).abs());
                draw.label(a, b, text, color, Some(0), (b - a).length() <= MIN);
                p.stretch = Some(StretchPreview {
                    context: target.context.clone(),
                    occurrences: target.occurrences.clone(),
                    children: target.bodies.clone(),
                    frame: target.in_context,
                    all: scope(cx) == Scope::All,
                    axis: DVec3::AXES[k],
                    cuts,
                    moves,
                });
            }
        }
        p.inference = self.snap.clone();
        if let State::Stretch { k, d, .. } = &self.state
            && self.held > 0
        {
            p.tip = Some(self.profile_limit(cx, &target, *k, *d, self.held));
            p.tip_kind = super::TipKind::Warning;
        }
        if let (State::Grips, Some((w, warnings))) = (&self.state, &self.warned)
            && let Some(tip) = said(warnings)
            && self.hovered(cx, &target).as_ref() == Some(w)
        {
            p.tip = Some(tip);
            p.tip_kind = super::TipKind::Warning;
        }
        p.propagate = target.single().filter(|_| scope(cx) == Scope::All);
        p
    }

    fn status(&self) -> String {
        if self.done.is_some() {
            return t!("tool.stretch.hint.again");
        }
        match (&self.state, self.aimed, self.mode) {
            (State::Grips, false, _) if self.split => t!("tool.stretch.hint.one_module"),
            (State::Grips, false, _) => self.picker.status(t!("tool.stretch.hint.pick"), t!("tool.stretch.hint.gather")),
            (State::Grips, true, Mode::Add) => t!("tool.stretch.hint.add"),
            (State::Grips, true, Mode::Remove) => t!("tool.stretch.hint.remove"),
            (State::Grips, true, Mode::Normal) if matches!(self.over, Over::Padlock(k) if self.fixed[k]) => {
                t!("tool.stretch.say.turned")
            }
            (State::Grips, true, Mode::Normal) if matches!(self.over, Over::Padlock(_)) => t!("tool.stretch.hint.unlock"),
            (State::Grips, true, Mode::Normal) if matches!(self.over, Over::Handle(_)) => {
                t!("tool.stretch.hint.interior", copy_key = copy_key(), alt_key = alt_key())
            }
            (State::Grips, true, Mode::Normal) => t!("tool.stretch.hint.grip", copy_key = copy_key(), alt_key = alt_key()),
            (State::Cutter { .. }, _, _) => t!("tool.stretch.hint.cutter"),
            (State::Stretch { handle: Some(_), .. }, _, _) => t!("tool.stretch.hint.stretch_interior", alt_key = alt_key()),
            (State::Stretch { .. }, _, _) => t!("tool.stretch.hint.stretch", copy_key = copy_key(), alt_key = alt_key()),
        }
    }

    fn vcb(&self) -> Option<Vcb> {
        // Done: its measure, as typed at its stretch step (`again`).
        let state = self.done.as_ref().map_or(&self.state, |m| &m.step.state);
        let State::Stretch { target, k, d, .. } = state else { return None };
        let label = if self.overall() { t!("tool.stretch.vcb.overall") } else { t!("tool.stretch.vcb.offset") };
        Some(Vcb::new(label, VcbKind::Lengths(vec![self.measure(target, *k, *d)])))
    }

    fn busy(&self) -> bool {
        !matches!(self.state, State::Grips) || self.picked.is_some() || self.picker.busy()
    }

    /// A part clicked is only aimed at: the stretch done before still takes a measure typed.
    fn under_way(&self) -> bool {
        !matches!(self.state, State::Grips) || self.picker.busy()
    }

    /// On the same part, its cutters, its active axis and the last measures (a double-click or
    /// Shift takes them again).
    fn restarted(&self) -> Box<dyn Tool> {
        Box::new(StretchTool {
            picked: self.picked.clone(),
            axis: self.axis,
            cutters: self.cutters.clone(),
            synced: self.synced.clone(),
            last_overall: self.last_overall,
            last_offset: self.last_offset,
            ..StretchTool::default()
        })
    }

    fn working_at(&self, _cx: &Cx<'_>) -> Option<DVec3> {
        self.done.as_ref().and_then(|m| m.step.shown.or_else(|| m.step.grip()))
    }

    fn options(&self, cx: &Cx<'_>) -> Vec<ToolOption> {
        let target = self.target(cx);
        // Drawn as OCL draws them (`get_action_option_btn_child`), by name (the app's icons).
        let choice =
            |value: &'static str, label: String, tip: String, icon: &'static str| OptionChoice { value, label, tip, icon: Some(icon) };
        let mut options = vec![
            ToolOption {
                key: MEASURE,
                label: t!("tool.stretch.option.measure"),
                tip: t!("tool.stretch.option.measure_tip"),
                value: OptionValue::Choice(if cx.choice(MEASURE) == Some(OFFSET) { OFFSET } else { OVERALL }.into()),
                choices: vec![
                    choice(OVERALL, t!("tool.stretch.option.overall"), t!("tool.stretch.option.overall_tip"), "measure_overall"),
                    choice(OFFSET, t!("tool.stretch.option.offset"), t!("tool.stretch.option.offset_tip"), "measure_offset"),
                ],
                saved: true,
                icon: None,
                swatch: None,
            },
            super::kit::handle::axes_option(
                axes(cx),
                [
                    t!("tool.stretch.option.axes_tip"),
                    t!("tool.stretch.option.active_tip"),
                    t!("tool.stretch.option.context_tip"),
                    t!("tool.stretch.option.entity_tip"),
                ],
            ),
            ToolOption {
                key: CENTERED,
                label: t!("tool.stretch.option.centered"),
                tip: t!("tool.stretch.option.centered_tip", copy_key = copy_key()),
                value: OptionValue::Toggle(cx.toggle(CENTERED)),
                choices: Vec::new(),
                saved: true,
                icon: Some("centered"),
                swatch: None,
            },
        ];
        // The open part has its own scope, in the bar already; a part placed once none: both
        // choices are the same (docs/model/data-model.md).
        let copies = target.as_ref().and_then(|t| t.single()).map(|p| cx.copies_shown(&p));
        if cx.open_part.is_none() && copies.is_none_or(|n| n > 1) {
            let all = match copies {
                Some(n) => t!("tool.boolean.option.all_count", count = n),
                None => t!("tool.boolean.option.all"),
            };
            let texts = super::kit::scope::ScopeTexts {
                label: t!("tool.boolean.option.scope"),
                tip: t!("tool.stretch.option.scope_tip", alt_key = alt_key()),
                all,
                all_tip: t!("tool.boolean.option.all_tip"),
                this: t!("tool.boolean.option.this"),
                this_tip: t!("tool.stretch.option.this_tip"),
            };
            options.push(super::kit::scope::scope_option(cx, Scope::All, texts));
        }
        options
    }

    fn set_option(&mut self, key: &str, value: &OptionValue) {
        match (key, value) {
            (CENTERED, OptionValue::Toggle(on)) => self.centered = *on,
            (MEASURE, OptionValue::Choice(v)) => self.overall = v != OFFSET,
            // Other axes, another box: back to its grips (OCL's `onToolActionOptionStored`).
            (AXES, _) => {
                self.state = State::Grips;
                self.over = Over::Nothing;
                self.snap = None;
            }
            _ => {}
        }
    }

    fn leave(&mut self) {
        self.over = Over::Nothing;
        self.adding = None;
        self.picker.leave();
        self.snap = None;
    }

    fn picks_first(&self) -> bool {
        true
    }

    /// No target: a click picks a part (or the selection is being gathered).
    fn picking(&self) -> bool {
        matches!(self.state, State::Grips) && !self.aimed
    }

    fn picks_parts(&self) -> bool {
        true
    }

    fn back(&mut self) {
        match self.state {
            State::Grips if self.picker.back() => {}
            State::Grips => self.picked = None,
            _ => self.state = State::Grips,
        }
        self.snap = None;
    }

    fn reset(&mut self) {
        self.state = State::Grips;
        self.picked = None;
        self.picker = Picker::keeping(StretchTool::occurrences);
        self.snap = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infer::LineKind;

    #[test]
    fn guides_tell_a_place_along_the_axis() {
        let at = |kind, line: Option<DVec3>, edge| Inference {
            point: DVec3::ZERO,
            kind,
            path: None,
            hit: None,
            line: line.map(|d| (DVec3::ZERO, d)),
            line2: None,
            edge,
            curve: None,
            crossed: Vec::new(),
        };
        let x = DVec3::X;
        // Where guides cross: a point.
        assert!(stable_along(&at(InferKind::OnTwoLines(LineKind::Guide, LineKind::Guide), Some(DVec3::Y), None), x));
        assert!(stable_along(&at(InferKind::OnEdgeAndLine(LineKind::Guide), Some(x), None), x));
        assert!(stable_along(&at(InferKind::OnGuideAndEdge, None, None), x));
        // A guide line across the axis, not along it.
        assert!(stable_along(&at(InferKind::OnLine(LineKind::Guide), Some(DVec3::Y), Some(EdgeRef::Straight(DVec3::Y))), x));
        assert!(!stable_along(&at(InferKind::OnLine(LineKind::Guide), Some(x), Some(EdgeRef::Straight(x))), x));
        // A guide circle in a plane across the axis, not tilted.
        let circle = |tangent, radial| Some(EdgeRef::Arc { tangent, radial, center: DVec3::ZERO, radius: 1.0 });
        assert!(stable_along(&at(InferKind::OnGuide, None, circle(DVec3::Y, DVec3::Z)), x));
        assert!(!stable_along(&at(InferKind::OnGuide, None, circle(DVec3::Y, x)), x));
    }

    #[test]
    fn shares_follow_the_grip() {
        assert_eq!(shares(2, 1.0, false), vec![0.0, 1.0]);
        assert_eq!(shares(2, -1.0, false), vec![-1.0, -0.0]);
        assert_eq!(shares(3, 1.0, false), vec![0.0, 0.5, 1.0]);
        assert_eq!(shares(3, 1.0, true), vec![-1.0, 0.0, 1.0]);
        assert_eq!(shares(2, -1.0, true), vec![-1.0, 1.0]);
    }

    #[test]
    fn compression_keeps_the_sections_apart() {
        // A board 0–600 cut at 300: its ends' matter at 0 and 600.
        let spans = [Some((0.0, 0.0)), Some((600.0, 600.0))];
        assert_eq!(move_range(&spans, &shares(2, 1.0, false)), (-599.0, f64::INFINITY));
        assert_eq!(move_range(&spans, &shares(2, 1.0, true)), (-299.5, f64::INFINITY));
        // Nothing whole in a section: no limit from it.
        assert_eq!(move_range(&[Some((0.0, 10.0)), None], &[0.0, 1.0]), (f64::NEG_INFINITY, f64::INFINITY));
    }

    #[test]
    fn an_interior_handle_keeps_both_ends() {
        assert_eq!(interior_shares(4, 1), vec![0.0, 1.0, 0.5, 0.0]);
        assert_eq!(interior_shares(4, 2), vec![0.0, 0.5, 1.0, 0.0]);
        // Matter at 0, 250 and 600 (cut at 200 and 300): either way a gap closes.
        let spans = [Some((0.0, 0.0)), Some((250.0, 250.0)), Some((600.0, 600.0))];
        assert_eq!(move_range(&spans, &interior_shares(3, 1)), (-249.0, 349.0));
    }

    #[test]
    fn cutters_stay_between_the_same_matter() {
        // A board 0–600, holes at 100, 250 (to 255) and 500 (from 495), cut at 300.
        let spans = [Some((0.0, 255.0)), Some((495.0, 600.0))];
        // Pulled 200: the cutter in the middle of the gap, 255–695.
        assert_eq!(kept_cutters(&spans, &[0.0, 200.0], 0.0, 800.0), vec![475.0 / 800.0]);
        // Compressed 239 (as far as it goes): still past the hole at 250, at 255.5.
        assert_eq!(kept_cutters(&spans, &[0.0, -239.0], 0.0, 361.0), vec![255.5 / 361.0]);
        // Two cutters with nothing between them: one, in the gap; overlapping matter: none.
        assert_eq!(kept_cutters(&[Some((0.0, 100.0)), None, Some((300.0, 400.0))], &[0.0, 50.0, 100.0], 0.0, 500.0), vec![0.5]);
        assert!(kept_cutters(&[Some((0.0, 350.0)), Some((250.0, 400.0))], &[0.0, 0.0], 0.0, 400.0).is_empty());
    }

    #[test]
    fn cutters_are_sanitized() {
        assert_eq!(sanitized(vec![0.7, 0.2, 0.2000001, 1.0, 0.0], false), vec![0.2, 0.7]);
        assert_eq!(sanitized(vec![1.0], false), vec![0.5]);
        // Kept on a component: none left locks the axis.
        assert!(sanitized(vec![1.0], true).is_empty());
        assert_eq!(reversed(&[0.25, 0.5]), vec![0.5, 0.75]);
    }

    #[test]
    fn the_default_cutter_keeps_clear_of_holes() {
        // A hole across the middle of a 600 long board: the cutter 1 mm before it.
        assert!((clear_ratio(0.0, 600.0, &[(275.0, 325.0)]) - 274.0 / 600.0).abs() < 1e-12);
        // None in the way, or no room anywhere: the middle.
        assert_eq!(clear_ratio(0.0, 600.0, &[(100.0, 150.0)]), 0.5);
        assert_eq!(clear_ratio(0.0, 100.0, &[(0.0, 100.0)]), 0.5);
    }
}
