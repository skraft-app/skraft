//! Profile: edits the profile of a body of the open part (docs/tools/prism.md,
//! docs/model/bodies.md), in that body's axes: the one double-clicked (in Select or here, while the bodies
//! show), else its first profiled positive body.
//! The outline is drawn where the profile lies — the plane an extrusion was drawn on, a turned
//! body's XZ plane — whatever the view, with grips — its corners, its arcs' middles,
//! its straight sides' middles (to insert a corner). The thickness is the Stretch tool's (along
//! the body's Z, docs/model/bodies.md). A grip is taken by a click and dropped by another (SketchUp's Move; a drag works too), Esc
//! dropping the gesture; each gesture is one `Operation::SetProfile`, under the open part's
//! scope.
//!
//! One gesture per grip, no free mode (docs/decisions/0076-profiles-as-corners-with-radii.md):
//!
//! - A corner (a square) follows the cursor alone, its sides pivoting, inferred with the lines
//!   through where it was and brought onto the cap's plane. Shift held (pressed or released
//!   during the gesture) keeps its two sides' directions instead: translated through it, the
//!   corners beyond sliding along their sides (a rectangle stays one); Shift then holds no
//!   inferred line. Typed: a distance along the move, or a point.
//! - A side, taken anywhere along it (straight or bent), moves across itself, its neighbours
//!   extended; a bent side keeps its sagitta. A double-click on a straight side inserts a
//!   corner there.
//! - Either way the arcs are fitted again as they lay ([`profile::rearced`]): a half circle
//!   between parallel sides stays tangent to both, an arc tangent to a straight side stays so,
//!   any other keeps its sagitta. A whole circle (a cylinder's) has a single grip, its radius.
//! - Fillets: hovering a sharp corner, its sides straight or bent, shows a small grip on its
//!   bisector, just inside; dragged, it rounds the corner (typed: the radius). A rounded corner's
//!   grip sits at its arc's middle, always shown; brought back onto the corner (10 px) it makes
//!   it sharp again, as Delete over it does. A radius too big for the sides is kept, made
//!   smaller ([`profile::fillet_effective`]) and drawn so. Dragged, it snaps within 10 px to the
//!   radius where it runs out of a side — meeting a neighbour's fillet, tangent, or reaching
//!   the sharp corner at its other end — and to those where it touches a side where a guide
//!   crosses it ([`profile::fillet_stops`]). Shift held, or a
//!   double-click, takes the last radius set (in any profile of the document).
//! - A side's middle (a diamond; a straight side's shows under the cursor) sets its bulge (the
//!   arc through the cursor), snapping to the half circle and to straight within 10 px. Its
//!   measure is drawn dashed: the chord and the sagitta, or the radius from the centre. The
//!   copy modifier tapped turns the measure between the two (kept for the next diamonds).
//!   Typed: its height (sagitta), outwards for a straight side, negative the other way, or its
//!   radius `40r`; the radius measured, the radius without `r` (the shorter arc).
//!   A double-click takes the last bend set (in any profile of the document) by the measure
//!   shown, sagitta or radius, on the side it was (outwards or in). Delete over a bent side's
//!   diamond makes it straight again.
//! - Delete over a corner takes it away.
//! - A corner dropped on a neighbour merges into it: it goes with the side between them, the
//!   neighbour keeping its place, fillet and sides' names.
//!
//! The corners and sides that stay are inferred on while a corner or a side moves, the rest of
//! the part shown or not: their ends, middles, thirds and centres, as a solid's.
//!
//! An outline that would cross itself is refused, said in the status bar.
//!
//! A turned body's half profile (docs/tools/turned-bodies.md) is edited the same way in its XZ plane, with two
//! rules: a corner or a side
//! is stopped on the axis, never beyond it; a corner on the axis slides along it, and a side
//! lying on the axis stays there (it cannot be taken). An arc bulging across the axis is
//! refused.

use glam::{DAffine3, DVec2, DVec3};
use skraft_i18n::t;
use skraft_kernel::{SnapCurve, SnapEdge, Snaps};
use skraft_model::kernel::profile::{self, Corner, Mark, Side, Stop};
use skraft_model::{BodyProfile, EntityPath, Id, Operation};

use super::{
    Bend, Command, Cx, INK, Key, MAGENTA, PointMarker, PointShape, Preview, SELECTION, Tool, ToolInput, ToolKind, WHITE, copy_key,
};
use crate::draw::{Drawer, Drawing, Pen};
use crate::infer::{InferKind, Inference};
use crate::vcb::{PointRef, Vcb, VcbKind, VcbValue};

/// How near a grip (pixels) the cursor takes it.
const GRIP_PX: f64 = 10.0;
/// How near a side (pixels) the cursor takes it, when no grip is nearer.
const SIDE_PX: f64 = 6.0;
/// How near (pixels) a grip dragged snaps: an arc's middle to the chord or the half circle, a
/// fillet to its stops or back onto its corner (the Prism's too).
pub(crate) const SNAP_PX: f64 = 10.0;
/// How far inside a sharp corner (pixels) its fillet grip shows (the Prism's too).
pub(crate) const FILLET_INSET_PX: f64 = 18.0;
/// The smallest length or thickness (mm).
const MIN: f64 = 1e-3;
/// How far an arc turns between two points of what is picked on it (radians).
const STEP: f64 = 0.06;

/// A grip of the outline.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Grip {
    Corner(usize),
    /// A side, taken anywhere along it: moved across itself.
    Side(usize),
    /// The middle of a side: its bulge (a straight side's shown under the cursor).
    Bulge(usize),
    /// A whole circle's radius (its only grip).
    Radius,
    /// The fillet of a corner: at its arc's middle, or just inside a sharp corner hovered.
    Fillet(usize),
}

#[derive(Default)]
pub struct ProfileTool {
    state: State,
    snap: Option<Inference>,
    /// Shift held: a corner moved keeps its sides' directions.
    keep: bool,
    /// A side's bulge is measured and typed by its radius (the copy modifier tapped), else by
    /// its sagitta.
    by_radius: bool,
    /// The size of a pixel at each corner's depth (axes): its fillet grip [`FILLET_INSET_PX`]
    /// inside it.
    per_px: Vec<f64>,
    /// The body whose profile is edited; none: the open part's first profiled positive body.
    body: Option<Id>,
}

/// How near the axis (mm) a turned profile's corner lies on it.
const ON_AXIS: f64 = 1e-6;

#[derive(Default, Clone)]
enum State {
    #[default]
    Idle,
    /// The grip under the cursor.
    Over(Grip),
    /// A grip taken: the profile as it was, the grip, where it was taken (axes: a side's, the
    /// point on it), the profile now, whether it is dragged (dropped on release), where the grip
    /// went (world, typed points) and the cursor's last place.
    Moving { grip: Grip, from: DVec3, base: Box<BodyProfile>, now: BodyProfile, drag: bool, world: (DVec3, DVec3), px: Option<DVec2> },
}

/// The open part's path, the body `body` (none: its first profiled positive one), its
/// profile and its placement in the part's axes.
fn open(cx: &Cx<'_>, body: Option<Id>) -> Option<(EntityPath, Id, BodyProfile, DAffine3)> {
    let path = cx.open_part_path()?;
    let (_, part, _) = cx.doc.resolve_container(&path).ok()?;
    let b = match body {
        Some(id) => part.body(id)?,
        None => part.profiled()?,
    };
    Some((path, b.id, part.profile_of(b)?.clone(), b.placement))
}

/// The frame the profile is edited in (in the part's axes): the body's, for a turned body its
/// XZ plane made the frame's XY (the profile's `(x, y)` its `(x, z)`).
fn edit_frame(b: &BodyProfile, placement: DAffine3) -> DAffine3 {
    if !b.is_turned() {
        return placement;
    }
    placement * DAffine3::from_cols(DVec3::X, DVec3::Z, DVec3::NEG_Y, DVec3::ZERO)
}

/// Do the corners `i` and `i + 1` of a turned profile both lie on the axis (the side between
/// them on it)?
fn on_axis_side(b: &BodyProfile, i: usize) -> bool {
    let n = b.profile.len();
    b.is_turned() && b.profile[i].p.x.abs() < ON_AXIS && b.profile[(i + 1) % n].p.x.abs() < ON_AXIS && b.profile[i].bulge == 0.0
}

/// `cx` with its axes moved by `t` (in them): the tools' frame becomes a body's.
fn framed<'a>(cx: &Cx<'a>, t: DAffine3) -> Cx<'a> {
    Cx { axes_in_context: cx.axes_in_context * t, ..cx.clone() }
}

/// The height the profile lies at: the plane an extrusion was drawn on (0 in a turned body's
/// frame).
fn base_z(b: &BodyProfile) -> f64 {
    b.plane().unwrap_or(0.0)
}

/// Is the fillet of the corner `i` made (a radius, on a corner a fillet rounds)?
fn rounded_at(b: &BodyProfile, i: usize) -> bool {
    b.profile[i].fillet > 0.0 && profile::fillet_effective(&b.profile, i).is_some()
}

/// The radius `r` dragged on the fillet of the corner `i` of `p`, snapped to one of its stops
/// (`profile::fillet_stops`, the guides cut as `marks`) when their arcs' middles are `near`
/// each other on screen (within [`SNAP_PX`]), the nearest: where it runs out of a side (a
/// neighbour's fillet met, tangent, or the sharp corner at its other end), where it touches a
/// side a guide crosses. The grip's place, not the cursor's, which lies off it next to an arc
/// (the cursor is read along the corner's bisector).
fn fillet_snapped(p: &[Corner], i: usize, r: f64, marks: &[Mark], near: impl Fn(DVec2, DVec2) -> Option<f64>) -> f64 {
    let Some(at) = profile::fillet_middle(p, i, r) else { return r };
    profile::fillet_stops(p, i, marks)
        .into_iter()
        .filter_map(|(m, ..)| Some((m, near(at, profile::fillet_middle(p, i, m)?)?)))
        .filter(|&(_, d)| d <= SNAP_PX)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map_or(r, |(m, _)| m)
}

/// The stop the fillet of the corner `i` of `p` is set at, when it is ([`fillet_snapped`]):
/// where it touches its side, and why. Marked as the inferences mark their points
/// (docs/tools/inferences.md), said in the tooltip ([`stop_marker`], [`stop_tip`]).
pub(crate) fn fillet_met(p: &[Corner], i: usize, marks: &[Mark]) -> Option<(DVec2, Stop)> {
    let r = p[i].fillet;
    if r <= 0.0 {
        return None;
    }
    profile::fillet_stops(p, i, marks).into_iter().find(|(m, ..)| (r - m).abs() <= 1e-9 * m.max(1.0)).map(|(_, at, stop)| (at, stop))
}

/// The marker of where a fillet touches its side at a stop: an endpoint's (a neighbour's
/// fillet's end, a corner), the × of a crossing on an edge (a guide's).
pub(crate) fn stop_marker(stop: Stop) -> PointMarker {
    let theme = skraft_theme::Theme::default();
    match stop {
        Stop::Fillet | Stop::Corner => PointMarker::Point(theme.endpoint),
        Stop::Mark => PointMarker::Cross(theme.on_edge),
    }
}

/// What the tooltip says of a fillet set at a stop.
pub(crate) fn stop_tip(stop: Stop) -> String {
    match stop {
        Stop::Fillet => t!("tool.profile.met"),
        Stop::Corner => t!("tool.profile.met_corner"),
        Stop::Mark => t!("tool.profile.met_guide"),
    }
}

/// The guides of the scene on the plane through `o` along `u` and `v` (orthonormal, the
/// axes' coordinates), in that plane's coordinates ([`Mark`]): a guide line or circle parallel
/// to it, and a guide point, brought onto it (a guide drawn on an extrusion's cap crosses its
/// profile's sides, seen from above); where a line or a circle across it pierces it.
pub(crate) fn guide_marks(cx: &Cx<'_>, o: DVec3, u: DVec3, v: DVec3) -> Vec<Mark> {
    use skraft_model::GuideShape;
    const TOL: f64 = 1e-9;
    let n = u.cross(v);
    let local = |p: DVec3| DVec2::new((p - o).dot(u), (p - o).dot(v));
    let off = |p: DVec3| (p - o).dot(n);
    let mut out = Vec::new();
    for g in cx.scene.guides() {
        match g.shape {
            GuideShape::Point { at } => {
                out.push(Mark::Point(local(cx.to_axes(at))));
            }
            GuideShape::Line { origin, dir } => {
                let a = cx.to_axes(origin);
                let Some(d) = (cx.to_axes(origin + dir) - a).try_normalize() else { continue };
                let across = d.dot(n);
                if across.abs() <= TOL {
                    out.push(Mark::Line { a: local(a), u: DVec2::new(d.dot(u), d.dot(v)) });
                } else {
                    out.push(Mark::Point(local(a - d * (off(a) / across))));
                }
            }
            GuideShape::Circle { center, normal, radius } => {
                let c = cx.to_axes(center);
                let Some(m) = (cx.to_axes(center + normal) - c).try_normalize() else { continue };
                let r = (cx.to_axes(center + normal.any_orthonormal_vector() * radius) - c).length();
                if m.cross(n).length() <= TOL {
                    out.push(Mark::Circle { c: local(c), r });
                    continue;
                }
                // The line both planes share, the circle's points on it.
                let along = m.cross(n).normalize();
                let towards = m.cross(along);
                let step = off(c) / towards.dot(n);
                let foot = c - towards * step;
                let h2 = r * r - step * step;
                if h2 >= 0.0 {
                    let h = h2.sqrt();
                    out.push(Mark::Point(local(foot + along * h)));
                    if h > 1e-6 {
                        out.push(Mark::Point(local(foot - along * h)));
                    }
                }
            }
        }
    }
    out
}

/// The radius of the fillet of the corner `i` of `p` (laid by `at` where the drawer draws),
/// from its arc's middle to its centre, as the value `slot` of the measurements box if any: the
/// radius made; smaller than asked (docs/tools/prism.md#fillet-grip), written « made · demandé
/// asked », the arc asked dashed.
pub(crate) fn asked(cx: &Cx<'_>, d: &mut Drawer<'_>, p: &[Corner], i: usize, slot: Option<usize>, at: impl Fn(DVec2) -> DVec3) {
    let r = profile::fillet_effective(p, i).unwrap_or(p[i].fillet);
    let m = profile::fillet_middle(p, i, r).unwrap_or(p[i].p);
    let u = profile::fillet_bisector(p, i).unwrap_or_default();
    let (from, to) = (at(m), at(m + u * r));
    if !reduced(p, i) {
        d.length_always(from, to, MAGENTA, slot);
        return;
    }
    let f = |v: f64| crate::vcb::format(v, cx.units());
    d.label(from, to, t!("tool.profile.asked", made = f(r), asked = f(p[i].fillet)), MAGENTA, slot, false);
    if let Some(arc) = profile::fillet_arc(p, i, p[i].fillet) {
        let points: Vec<DVec3> = (0..=32).map(|k| at(arc.at(k as f64 / 32.0))).collect();
        d.pen(Pen::dimension(MAGENTA)).curve(&points, false);
    }
}

/// Is the fillet of the corner `i` of `p` made smaller than its radius (its sides too short,
/// an arc too small)?
pub(crate) fn reduced(p: &[Corner], i: usize) -> bool {
    profile::fillet_effective(p, i).is_some_and(|r| r < p[i].fillet - 1e-9)
}

/// The radius of the fillet of the corner `i` of `p` whose grip is dragged to `q` (its plane):
/// none back onto the corner (`at_corner`, within [`SNAP_PX`] on screen), else through `q` read
/// along the corner's bisector, snapped to its stops ([`fillet_snapped`]). The Prism's grip
/// too; the Profile adds the last radius with Shift, the Prism keeping Shift for its guides
/// (docs/tools/prism.md#fillet-grip).
pub(crate) fn fillet_dragged(
    p: &[Corner],
    i: usize,
    q: DVec2,
    at_corner: bool,
    marks: &[Mark],
    near: impl Fn(DVec2, DVec2) -> Option<f64>,
) -> Option<f64> {
    if at_corner {
        return Some(0.0);
    }
    let r = profile::fillet_through(p, i, (q - p[i].p).dot(profile::fillet_bisector(p, i)?))?;
    Some(fillet_snapped(p, i, r, marks, near))
}

/// The sagitta `h` of a side whose chord is `chord` long (signed, along the chord's left),
/// snapped to straight or to the half circle when the point it gives is `near` the cursor on
/// screen ([`SNAP_PX`]): `near(h)` for the point `h` off the chord's middle. The Prism's too.
pub(crate) fn sagitta_snapped(h: f64, chord: f64, near: impl Fn(f64) -> bool) -> f64 {
    let half = chord / 2.0 * h.signum();
    if near(0.0) {
        0.0
    } else if near(half) {
        half
    } else {
        h
    }
}

/// Is the fillet of the corner `i` made smaller than its radius (its sides too short, an arc
/// too small)?
fn reduced_at(b: &BodyProfile, i: usize) -> bool {
    reduced(&b.profile, i)
}

/// The middle of the side `i`'s chord.
fn chord_middle(b: &BodyProfile, i: usize) -> DVec2 {
    (b.profile[i].p + b.profile[(i + 1) % b.profile.len()].p) / 2.0
}

/// Where a grip is (axes); `per_px[i]` the size of a pixel at the corner `i`'s depth.
fn grip_at(b: &BodyProfile, g: Grip, per_px: &[f64]) -> DVec3 {
    let z = base_z(b);
    let n = b.profile.len();
    match g {
        Grip::Corner(i) => b.profile[i].p.extend(z),
        Grip::Side(i) | Grip::Bulge(i) => Side::new(b.profile[i].p, b.profile[(i + 1) % n].p, b.profile[i].bulge).at(0.5).extend(z),
        Grip::Radius => b.profile[0].p.extend(z),
        Grip::Fillet(i) => {
            // A corner the gesture added: the last one's pixel.
            let per_px = per_px.get(i).or(per_px.last()).copied().unwrap_or_default();
            fillet_grip(&b.profile, i, per_px).map_or(b.profile[i].p, |(q, _)| q).extend(z)
        }
    }
}

/// From each corner a fillet rounds, the stretches of its two sides the fillet cuts off, as
/// segments at the height `z`, as fine as `d`'s view sees them ([`profile::fillet_stubs`]).
fn fillet_stubs(d: &Drawer<'_>, b: &BodyProfile, z: f64) -> Vec<(DVec3, DVec3)> {
    profile::fillet_stubs(&b.profile)
        .iter()
        .flat_map(|s| d.side_points(s, |q| q.extend(z)).windows(2).map(|w| (w[0], w[1])).collect::<Vec<_>>())
        .collect()
}

/// Every grip of the outline (the sides are taken along themselves, [`ProfileTool::side_under`]):
/// the corners, the arcs' middles and the middle of the straight side `side` (hovered), the
/// fillets' of the rounded corners and of the corner `hover` (hovered, itself or its fillet
/// grip).
fn grips(b: &BodyProfile, hover: Option<usize>, side: Option<usize>) -> Vec<Grip> {
    if profile::circle(&b.profile).is_some() {
        return vec![Grip::Radius];
    }
    let n = b.profile.len();
    let mut out: Vec<Grip> = (0..n).map(Grip::Corner).collect();
    out.extend((0..n).filter(|&i| b.profile[i].bulge != 0.0 || side == Some(i) && !on_axis_side(b, i)).map(Grip::Bulge));
    out.extend(
        (0..n).filter(|&i| rounded_at(b, i) || hover == Some(i) && profile::fillet_bisector(&b.profile, i).is_some()).map(Grip::Fillet),
    );
    out
}

/// The profile with a corner inserted at `q` on its straight side `i`: the new corner is
/// `i + 1`.
fn inserted(b: &BodyProfile, i: usize, q: DVec2) -> BodyProfile {
    let mut p = b.profile.clone();
    p.insert(i + 1, Corner::new(q));
    BodyProfile { profile: p, ..b.clone() }
}

/// `base` with its side `i` bent to the sagitta `h`: on the side it bulges to in `now`, a
/// straight side's outwards (right of a counter-clockwise outline); negative, the other.
fn bent(base: &BodyProfile, now: &BodyProfile, i: usize, h: f64) -> BodyProfile {
    let n = base.profile.len();
    let (a, c) = (base.profile[i].p, base.profile[(i + 1) % n].p);
    let left = (c - a).normalize().perp();
    let bulge = now.profile[i].bulge;
    let side = if bulge != 0.0 {
        -bulge.signum()
    } else if profile::signed_area2(&base.profile) > 0.0 {
        -1.0
    } else {
        1.0
    };
    let side = if h < 0.0 { -side } else { side };
    let mut b = base.clone();
    b.profile[i].bulge = profile::bulge_through(a, (a + c) / 2.0 + left * h.abs() * side, c);
    b
}

/// The bend of the side `i` of `b`, if it is bent.
fn bend_of(b: &BodyProfile, i: usize) -> Option<Bend> {
    let n = b.profile.len();
    let Side::Arc { a, b: c, r, .. } = Side::new(b.profile[i].p, b.profile[(i + 1) % n].p, b.profile[i].bulge) else { return None };
    let s = Side::new(a, c, b.profile[i].bulge);
    let out = if profile::signed_area2(&b.profile) > 0.0 { 1.0 } else { -1.0 };
    let sagitta = s.at(0.5).distance((a + c) / 2.0) * b.profile[i].bulge.signum() * out;
    Some(Bend { sagitta, radius: r })
}

/// `base` with its side `i` bent to the radius `r` (the shorter arc on the chord), the sagitta
/// `h`'s sign telling the side as [`bent`] does with `now`; under half the chord, why not
/// (said).
fn bent_by_radius(cx: &Cx<'_>, base: &BodyProfile, now: &BodyProfile, i: usize, r: f64, h: f64) -> Result<BodyProfile, String> {
    let n = base.profile.len();
    let l = base.profile[i].p.distance(base.profile[(i + 1) % n].p);
    if r < l / 2.0 - MIN {
        return Err(t!("tool.profile.say.radius_too_small", min = crate::vcb::format(l / 2.0, cx.units())));
    }
    let h = (r - (r * r - l * l / 4.0).max(0.0).sqrt()).copysign(h);
    Ok(bent(base, now, i, h))
}

/// The profile with its corner `i` merged into a neighbour it lies on (a side of no length
/// between them): `i` goes with the side between, the neighbour keeps its place, its fillet and
/// its sides' names; none when it lies on neither.
fn merged(b: &BodyProfile, i: usize) -> Option<BodyProfile> {
    let n = b.profile.len();
    if n < 3 {
        return None;
    }
    let (before, next) = ((i + n - 1) % n, (i + 1) % n);
    let mut p = b.profile.clone();
    if p[i].p.distance(p[next].p) <= MIN {
        // The side leaving `i` goes: the one before runs on to the next corner.
    } else if p[i].p.distance(p[before].p) <= MIN {
        // The side coming into `i` goes: the corner before takes the side leaving `i`.
        p[before].bulge = p[i].bulge;
        p[before].id = p[i].id;
    } else {
        return None;
    }
    p.remove(i);
    Some(BodyProfile { profile: p, ..b.clone() })
}

/// The corners of `b` but `moving`, and its sides that touch none of them, in the world (on
/// the plane at `z`): what a corner or a side moved is inferred on.
fn staying(cx: &Cx<'_>, b: &BodyProfile, moving: &[usize], z: f64) -> Snaps {
    let p = &b.profile;
    let n = p.len();
    let w = |q: DVec2| cx.to_world(q.extend(z));
    let dir = |c: DVec2, u: DVec2| (w(c + u) - w(c)).normalize();
    let vertices = (0..n).filter(|i| !moving.contains(i)).map(|i| w(p[i].p)).collect();
    let edges = (0..n)
        .filter(|&i| n > 1 && !moving.contains(&i) && !moving.contains(&((i + 1) % n)))
        .map(|i| {
            let curve = match Side::new(p[i].p, p[(i + 1) % n].p, p[i].bulge) {
                Side::Line { a, b } => SnapCurve::Segment { a: w(a), b: w(b) },
                // From its start, the way it turns.
                Side::Arc { c, r, start, sweep, .. } => {
                    let x = DVec2::from_angle(start);
                    SnapCurve::Arc { center: w(c), x: dir(c, x), y: dir(c, x.perp() * sweep.signum()), radius: r, sweep: sweep.abs() }
                }
            };
            SnapEdge { id: i as u32, curve }
        })
        .collect();
    Snaps { vertices, edges, planes: Vec::new() }
}

/// The profile without its corner `i`, the side before it running on straight to the next one.
fn removed(b: &BodyProfile, i: usize) -> BodyProfile {
    let n = b.profile.len();
    let mut p = b.profile.clone();
    p.remove(i);
    let before = (i + n - 1) % n;
    let before = if before > i { before - 1 } else { before };
    if let Some(c) = p.get_mut(before) {
        c.bulge = 0.0;
    }
    BodyProfile { profile: p, ..b.clone() }
}

/// The size of a pixel at each corner's depth, at this zoom (axes).
fn per_px(cx: &Cx<'_>, b: &BodyProfile) -> Vec<f64> {
    let z = base_z(b);
    b.profile.iter().map(|c| cx.camera.world_per_pixel(cx.size, cx.to_world(c.p.extend(z)))).collect()
}

/// Where the fillet grip of the corner `i` of `p` is, and whether the corner is rounded: its
/// arc's middle, else [`FILLET_INSET_PX`] inside the corner on its bisector, `per_px` the size of
/// a pixel at the corner's own depth (zoomed in close, in perspective, the grip stays as near its
/// corner on screen as from afar). None: a corner no fillet rounds (its sides run on tangent).
pub(crate) fn fillet_grip(p: &[Corner], i: usize, per_px: f64) -> Option<(DVec2, bool)> {
    if p[i].fillet > 0.0
        && let Some(m) = profile::fillet_effective(p, i).and_then(|r| profile::fillet_middle(p, i, r))
    {
        return Some((m, true));
    }
    Some((p[i].p + profile::fillet_bisector(p, i)? * per_px * FILLET_INSET_PX, false))
}

/// A fillet grip at `at` (magenta): a round, a half moon when its fillet is made smaller than
/// asked (`reduced`); hovered (`hot`), grown and filled with its own colour, a half moon keeping
/// its white, its halves told apart (docs/render/drawer.md).
pub(crate) fn fillet_grip_drawn(d: &mut Drawer<'_>, at: DVec3, reduced: bool, hot: bool) {
    lit_grip(d, at, 4.0, if reduced { PointShape::Half } else { PointShape::Round }, MAGENTA, hot);
}

/// A tool's grip at `at`, ringed with `stroke`; hovered (`hot`), grown and filled with it, a half
/// moon keeping its white (docs/render/drawer.md).
pub(crate) fn lit_grip(d: &mut Drawer<'_>, at: DVec3, radius: f32, shape: PointShape, stroke: [f32; 4], hot: bool) {
    let radius = if hot { radius + 2.0 } else { radius };
    let fill = if hot && shape != PointShape::Half { stroke } else { WHITE };
    d.grip(at, radius, Some(fill), Some(stroke), shape);
}

impl ProfileTool {
    /// The tool on the body `id` of the open part.
    pub fn of_body(id: Id) -> Self {
        ProfileTool { body: Some(id), ..Default::default() }
    }

    /// The corner hovered, by itself or its fillet grip (its fillet grip then shows).
    fn hovered(&self) -> Option<usize> {
        match self.state {
            State::Over(Grip::Corner(i) | Grip::Fillet(i)) | State::Moving { grip: Grip::Fillet(i), .. } => Some(i),
            _ => None,
        }
    }

    /// The side hovered, by itself or its middle's grip (a straight side's then shows).
    fn side_hovered(&self) -> Option<usize> {
        match self.state {
            State::Over(Grip::Side(i) | Grip::Bulge(i)) | State::Moving { grip: Grip::Bulge(i), .. } => Some(i),
            _ => None,
        }
    }

    /// The corners the grip `grip` moves, of `n`: a corner alone, or with its neighbours as its
    /// sides keep their directions (Shift held); a side's two; a circle's all.
    fn moving(&self, grip: Grip, n: usize) -> Vec<usize> {
        match grip {
            Grip::Corner(i) if self.lone(grip).is_some() => vec![i],
            Grip::Corner(i) => vec![(i + n - 1) % n, i, (i + 1) % n],
            Grip::Side(i) => vec![i, (i + 1) % n],
            Grip::Radius => (0..n).collect(),
            Grip::Bulge(_) | Grip::Fillet(_) => Vec::new(),
        }
    }

    /// The corner moved alone, if the gesture moves one (a corner, Shift not held).
    fn lone(&self, grip: Grip) -> Option<usize> {
        match grip {
            Grip::Corner(i) if !self.keep => Some(i),
            _ => None,
        }
    }

    /// `base` with the grip `grip` brought to `q` (axes, on the cap): a corner alone or with its
    /// sides keeping their direction (Shift held), a side across itself from `from`.
    fn placed(&self, grip: Grip, from: DVec3, base: &BodyProfile, q: DVec2) -> Option<BodyProfile> {
        if !base.is_turned() {
            return self.placed_anywhere(grip, from, base, q);
        }
        // A turned profile: a corner on the axis slides along it; a side on it stays.
        let mut q = q;
        match (grip, self.lone(grip)) {
            (_, Some(i)) | (Grip::Corner(i), None) if base.profile[i].p.x.abs() < ON_AXIS => q.x = 0.0,
            (Grip::Side(i), None) if on_axis_side(base, i) => return None,
            _ => {}
        }
        let turnable = |b: &BodyProfile| profile::is_turnable(&b.profile);
        if let Some(b) = self.placed_anywhere(grip, from, base, q).filter(turnable) {
            return Some(b);
        }
        // Across the axis: stopped on it, as far along the move as it stays on its side.
        let o = from.truncate();
        let (mut lo, mut hi) = (0.0, 1.0);
        for _ in 0..40 {
            let m = (lo + hi) / 2.0;
            if self.placed_anywhere(grip, from, base, o + (q - o) * m).is_some_and(|b| turnable(&b)) {
                lo = m;
            } else {
                hi = m;
            }
        }
        self.placed_anywhere(grip, from, base, o + (q - o) * lo).filter(turnable)
    }

    /// [`ProfileTool::placed`], whatever the axis.
    fn placed_anywhere(&self, grip: Grip, from: DVec3, base: &BodyProfile, q: DVec2) -> Option<BodyProfile> {
        let profile = match (grip, self.lone(grip)) {
            (_, Some(i)) => {
                let mut p = base.profile.clone();
                p[i].p = q;
                p
            }
            (Grip::Corner(i), None) => profile::corner_moved(&base.profile, i, q)?,
            (Grip::Side(i), None) => profile::side_moved(&base.profile, i, q - from.truncate())?,
            (Grip::Radius, _) => {
                let (c, _) = profile::circle(&base.profile)?;
                return Some(BodyProfile { profile: profile::with_radius(&base.profile, c.distance(q).max(MIN))?, ..base.clone() });
            }
            _ => return None,
        };
        Some(BodyProfile { profile: profile::rearced(&base.profile, &profile), ..base.clone() })
    }

    /// Where the grip moved is in `now` (axes): a corner, or a side's middle.
    /// The length the grip taken changes, as the measurements box takes it ([`Tool::vcb`]):
    /// the way a corner or a side went (dashed), an arc's bulge, a fillet's or a circle's
    /// radius. `b` is the profile now.
    fn lengths(&self, cx: &Cx<'_>, d: &mut Drawer<'_>, b: &BodyProfile, per_px: &[f64]) {
        let State::Moving { grip, from, base, px, .. } = &self.state else { return };
        let px = *px;
        let (p, z) = (&b.profile, base_z(b));
        let n = p.len();
        let dashed = Pen::dimension(INK);
        match *grip {
            Grip::Corner(_) | Grip::Side(_) => {
                let to = self.grip_now(*grip, b, *from, base);
                d.pen(dashed).line(*from, to).length_always(*from, to, INK, Some(0));
            }
            // Dashed: the chord and the sagitta from its middle, or the radius from the centre.
            Grip::Bulge(i) => {
                let s = Side::new(p[i].p, p[(i + 1) % n].p, p[i].bulge);
                let (a, b, top) = (s.a().extend(z), s.b().extend(z), s.at(0.5).extend(z));
                match s {
                    Side::Arc { c, .. } if self.by_radius => {
                        let c = c.extend(z);
                        d.pen(dashed).line(c, top).length_always(c, top, INK, Some(0));
                    }
                    _ => {
                        let mid = (a + b) / 2.0;
                        d.pen(dashed).line(a, b);
                        if top.distance(mid) > MIN {
                            d.pen(dashed).line(mid, top).length_always(mid, top, INK, Some(0));
                        }
                    }
                }
            }
            // From the fillet's middle to its centre, on the bisector: the radius made; smaller
            // than asked, the one asked too, and its arc.
            Grip::Fillet(i) => asked(cx, d, p, i, Some(0), |q| q.extend(z)),
            // From the centre towards the cursor, the radius long, dashed.
            Grip::Radius => {
                let Some((c, r)) = profile::circle(p) else { return };
                let toward = px
                    .and_then(|px| cx.axes_ray(px).hit_plane(DVec3::new(0.0, 0.0, z), DVec3::Z))
                    .and_then(|q| (q.truncate() - c).try_normalize());
                let to = toward.map_or(grip_at(b, Grip::Radius, per_px), |u| (c + u * r).extend(z));
                d.pen(dashed).line(c.extend(z), to).length_always(c.extend(z), to, INK, Some(0));
            }
        }
    }

    /// Where the grip taken at `from` in `base` is in `now` (axes): a corner, a side's point
    /// moved across with it, a middle.
    fn grip_now(&self, grip: Grip, now: &BodyProfile, from: DVec3, base: &BodyProfile) -> DVec3 {
        match (grip, self.lone(grip)) {
            (_, Some(i)) => now.profile[i].p.extend(from.z),
            // Across the side as it was: its neighbours extended slide its middle along it too.
            (Grip::Side(i), None) => {
                let n = base.profile.len();
                let normal = (base.profile[(i + 1) % n].p - base.profile[i].p).try_normalize().map_or(DVec2::ZERO, |u| u.perp());
                from + (normal * normal.dot(chord_middle(now, i) - chord_middle(base, i))).extend(0.0)
            }
            (g, None) => grip_at(now, g, &self.per_px),
        }
    }

    fn grips_of(&self, b: &BodyProfile) -> Vec<Grip> {
        grips(b, self.hovered(), self.side_hovered())
    }

    /// The side under `px` within [`SIDE_PX`] and the point of it there (axes): any side but
    /// one lying on a turned profile's axis; none on a whole circle.
    fn side_under(&self, cx: &Cx<'_>, b: &BodyProfile, px: DVec2) -> Option<(usize, DVec2)> {
        if profile::circle(&b.profile).is_some() {
            return None;
        }
        let (n, z) = (b.profile.len(), base_z(b));
        let screen = |p: DVec2| cx.camera.project(cx.to_world(p.extend(z)), cx.size);
        let mut best: Option<(f64, usize, DVec2)> = None;
        for i in (0..n).filter(|&i| !on_axis_side(b, i)) {
            let pts = Side::new(b.profile[i].p, b.profile[(i + 1) % n].p, b.profile[i].bulge).points(STEP);
            for w in pts.windows(2) {
                let (Some(a), Some(c)) = (screen(w[0]), screen(w[1])) else { continue };
                let ac = c - a;
                let t = if ac.length_squared() > 0.0 { ((px - a).dot(ac) / ac.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
                let d = (a + ac * t).distance(px);
                if d <= SIDE_PX && best.is_none_or(|(e, ..)| d < e) {
                    best = Some((d, i, w[0].lerp(w[1], t)));
                }
            }
        }
        best.map(|(_, i, q)| (i, q))
    }

    /// The grip under `px`, the nearest within reach, else the side there (and the point of it).
    fn grip_under(&self, cx: &Cx<'_>, b: &BodyProfile, px: DVec2) -> Option<(Grip, Option<DVec2>)> {
        self.grips_of(b)
            .into_iter()
            .filter_map(|g| Some((g, cx.camera.project(cx.to_world(grip_at(b, g, &self.per_px)), cx.size)?.distance(px))))
            .filter(|(_, d)| *d <= GRIP_PX)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(g, _)| (g, None))
            .or_else(|| self.side_under(cx, b, px).map(|(i, q)| (Grip::Side(i), Some(q))))
    }

    /// The profile with the grip moved by the cursor at `px`, and what it snapped to.
    fn moved(&self, cx: &Cx<'_>, px: DVec2, grip: Grip, from: DVec3, base: &BodyProfile) -> Option<(BodyProfile, Option<Inference>)> {
        let z = base_z(base);
        let n = base.profile.len();
        match grip {
            Grip::Corner(_) | Grip::Side(_) | Grip::Radius => {
                let plane = (cx.to_world(DVec3::new(0.0, 0.0, z)), cx.axis(2));
                // A corner: Shift keeps its sides, it holds no inferred line.
                let lock = if matches!(grip, Grip::Corner(_)) { Cx { shift_lock: None, ..cx.clone() }.lock() } else { cx.lock() };
                // The corners and sides that stay, inferred on (a neighbour's corner too: the
                // corner dropped on it merges).
                let own = staying(cx, base, &self.moving(grip, n), z);
                let inf = cx.infer_from_geometry(px, |_| true, Some(plane), cx.to_world(from), lock, &own)?;
                let (q, inf) = cx.onto_plane(px, inf, DVec3::new(0.0, 0.0, z), DVec3::Z);
                // A corner on a guide where it crosses a side or the line it is held on, the
                // guide off the profile's plane as well.
                if let Grip::Corner(i) = grip
                    && !inf.as_ref().is_some_and(|f| f.kind.is_point())
                    && let Some(g) = self.on_guide(cx, base, i, from, z, inf.as_ref(), px)
                {
                    let at = cx.to_world(g.extend(z));
                    let hit = inf.and_then(|f| f.hit);
                    let inf = Inference {
                        point: at,
                        kind: InferKind::OnGuideAndEdge,
                        path: None,
                        hit,
                        line: None,
                        line2: None,
                        edge: None,
                        curve: None,
                        crossed: Vec::new(),
                    };
                    return Some((self.placed(grip, from, base, g)?, Some(inf)));
                }
                Some((self.placed(grip, from, base, q.truncate())?, inf))
            }
            Grip::Bulge(i) => {
                let (a, c) = (base.profile[i].p, base.profile[(i + 1) % n].p);
                let q = cx.axes_ray(px).hit_plane(DVec3::new(0.0, 0.0, z), DVec3::Z)?.truncate();
                let l = a.distance(c);
                let u = (c - a).try_normalize()?;
                let left = u.perp();
                let mid = (a + c) / 2.0;
                let near =
                    |h: f64| cx.camera.project(cx.to_world((mid + left * h).extend(z)), cx.size).is_some_and(|w| w.distance(px) <= SNAP_PX);
                let s = sagitta_snapped((q - a).dot(left), l, near);
                let mut b = base.clone();
                b.profile[i].bulge = if s.abs() < MIN { 0.0 } else { profile::bulge_through(a, mid + left * s, c) };
                Some((b, None))
            }
            Grip::Fillet(i) => {
                let p = &base.profile;
                let corner = p[i].p;
                let q = cx.axes_ray(px).hit_plane(DVec3::new(0.0, 0.0, z), DVec3::Z)?.truncate();
                let near_corner = cx.camera.project(cx.to_world(corner.extend(z)), cx.size).is_some_and(|w| w.distance(px) <= SNAP_PX);
                // The radius asked, kept when too big for the sides (made smaller, drawn so).
                let r = if let Some(last) = cx.last_fillet.filter(|_| cx.shift_down) {
                    last
                } else {
                    let screen = |m: DVec2| cx.camera.project(cx.to_world(m.extend(z)), cx.size);
                    let near = |a: DVec2, b: DVec2| screen(a).zip(screen(b)).map(|(a, b)| a.distance(b));
                    fillet_dragged(p, i, q, near_corner, &self.marks(cx, z), near)?
                };
                let mut b = base.clone();
                b.profile[i].fillet = if r < MIN { 0.0 } else { r };
                Some((b, None))
            }
        }
    }

    /// The gesture done with `now`: the operation, or why not.
    fn apply(&mut self, cx: &Cx<'_>, now: BodyProfile) -> Vec<Command> {
        let Some((target, body, _, _)) = open(cx, self.body) else {
            self.state = State::Idle;
            return vec![];
        };
        // A corner dropped on a neighbour: merged into it.
        let now = match self.state {
            State::Moving { grip: Grip::Corner(i), .. } => merged(&now, i).unwrap_or(now),
            _ => now,
        };
        // Fewer than three corners, all sides straight: no outline left (a corner deleted or
        // merged).
        if now.profile.len() < 3 && now.profile.iter().all(|c| c.bulge == 0.0) {
            return vec![super::refuse(t!("tool.profile.say.too_few"))];
        }
        if !now.is_valid() {
            return vec![super::refuse(if now.is_folded() { t!("tool.profile.say.folded") } else { t!("tool.profile.say.crossed") })];
        }
        self.done();
        vec![Command::Apply(Operation::SetProfile { target, body, profile: now, scope: cx.part_scope })]
    }

    /// The side `i` bent as in `now` (from its diamond): the operation, its bend remembered.
    fn set_bend(&mut self, cx: &Cx<'_>, now: BodyProfile, i: usize) -> Vec<Command> {
        let bend = bend_of(&now, i);
        let mut out = self.apply(cx, now);
        if let (Some(b), Some(Command::Apply(_))) = (bend, out.first()) {
            out.push(Command::RememberBend(b));
        }
        out
    }

    /// The fillet of the corner `i` of `base` set to `r` (0: sharp), remembered when it rounds;
    /// too big for its sides, kept and made smaller; on a corner no fillet rounds, refused and
    /// said.
    fn set_fillet(&mut self, cx: &Cx<'_>, base: &BodyProfile, i: usize, r: f64) -> Vec<Command> {
        if profile::fillet_bisector(&base.profile, i).is_none() {
            return vec![super::refuse(t!("tool.profile.say.no_fillet"))];
        }
        let r = if r < MIN { 0.0 } else { r };
        let mut b = base.clone();
        b.profile[i].fillet = r;
        let mut out = self.apply(cx, b);
        if r > 0.0 && matches!(out.first(), Some(Command::Apply(_))) {
            out.push(Command::RememberFillet(r));
        }
        out
    }

    /// Takes the grip `grip` of `b`, a side at its point `at`.
    fn take(&mut self, b: &BodyProfile, (grip, at): (Grip, Option<DVec2>), drag: bool) {
        let from = match at {
            Some(q) => q.extend(base_z(b)),
            None => grip_at(b, grip, &self.per_px),
        };
        self.state =
            State::Moving { grip, from, now: b.clone(), base: Box::new(b.clone()), drag, world: (DVec3::ZERO, DVec3::ZERO), px: None };
    }

    /// Follows the cursor at `px` with the grip taken.
    fn follow(&mut self, cx: &Cx<'_>, px: DVec2) {
        let State::Moving { grip, from, base, drag, .. } = self.state.clone() else { return };
        if let Some((now, snap)) = self.moved(cx, px, grip, from, &base) {
            self.snap = snap.filter(|i| i.kind != crate::infer::InferKind::OnPlane);
            let world = (cx.to_world(from), cx.to_world(self.grip_now(grip, &now, from, &base)));
            self.state = State::Moving { grip, from, base, now, drag, world, px: Some(px) };
        }
    }

    /// The gesture is over.
    fn done(&mut self) {
        self.state = State::Idle;
        self.snap = None;
    }
}

impl ProfileTool {
    /// [`Tool::input`], `cx` in the body's axes.
    fn input_in(&mut self, input: &ToolInput, cx: &Cx<'_>, b: BodyProfile) -> Vec<Command> {
        self.per_px = per_px(cx, &b);
        // Held or not, read at every input: the editor hovers again when it changes.
        self.keep = cx.shift_down;
        match (input, self.state.clone()) {
            (ToolInput::Hover { px }, State::Idle | State::Over(_)) => {
                self.state = self.grip_under(cx, &b, *px).map_or(State::Idle, |(g, _)| State::Over(g));
            }
            (ToolInput::Click { px, .. }, State::Idle | State::Over(_)) => match self.grip_under(cx, &b, *px) {
                Some(g) => self.take(&b, g, false),
                // Off the part: as Select's click off (docs/model/opening-a-part.md).
                None => return vec![Command::ClickOff(*px)],
            },
            (ToolInput::DragStart { px, .. }, State::Idle | State::Over(_)) => {
                if let Some(g) = self.grip_under(cx, &b, *px) {
                    self.take(&b, g, true);
                }
            }
            (ToolInput::Hover { px } | ToolInput::Drag { px }, State::Moving { .. }) => self.follow(cx, *px),
            (ToolInput::Click { px, .. }, State::Moving { grip, from, base, drag: false, .. })
            | (ToolInput::DragEnd { px, .. }, State::Moving { grip, from, base, drag: true, .. }) => {
                if let Some((now, _)) = self.moved(cx, *px, grip, from, &base) {
                    if let Grip::Fillet(i) = grip {
                        return self.set_fillet(cx, &base, i, now.profile[i].fillet);
                    }
                    if let Grip::Bulge(i) = grip {
                        return self.set_bend(cx, now, i);
                    }
                    return self.apply(cx, now);
                }
            }
            // A double-click on a straight side: a corner inserted there.
            (ToolInput::DoubleClick { .. }, State::Moving { grip: Grip::Side(i), base, from, .. }) if base.profile[i].bulge == 0.0 => {
                return self.apply(cx, inserted(&base, i, from.truncate()));
            }
            (ToolInput::DoubleClick { px, .. }, State::Idle | State::Over(_)) => {
                if let Some((i, q)) = self.side_under(cx, &b, *px).filter(|(i, _)| b.profile[*i].bulge == 0.0) {
                    return self.apply(cx, inserted(&b, i, q));
                }
            }
            // A double-click on a fillet's grip: the last radius set again.
            (ToolInput::DoubleClick { .. }, State::Moving { grip: Grip::Fillet(i), base, .. }) => {
                if let Some(last) = cx.last_fillet {
                    return self.set_fillet(cx, &base, i, last);
                }
            }
            // A double-click on a diamond: the last bend set again, by the measure shown (sagitta
            // or radius), on the side it was (outwards or in).
            (ToolInput::DoubleClick { .. }, State::Moving { grip: Grip::Bulge(i), base, .. }) => {
                if let Some(last) = cx.last_bend {
                    let mut straight = base.clone();
                    straight.profile[i].bulge = 0.0;
                    let now = if self.by_radius {
                        match bent_by_radius(cx, &base, &straight, i, last.radius, last.sagitta) {
                            Ok(now) => now,
                            Err(why) => return vec![super::refuse(why)],
                        }
                    } else {
                        bent(&base, &straight, i, last.sagitta)
                    };
                    return self.set_bend(cx, now, i);
                }
            }
            // The copy modifier tapped on a diamond: its measure turned, sagitta or radius.
            (ToolInput::Key { key: Key::Copy, .. }, State::Moving { grip: Grip::Bulge(_), .. }) => self.by_radius = !self.by_radius,
            (ToolInput::Key { key: Key::Delete, .. }, State::Over(Grip::Corner(i))) => return self.apply(cx, removed(&b, i)),
            (ToolInput::Key { key: Key::Delete, .. }, State::Over(Grip::Fillet(i))) => {
                let mut sharp = b.clone();
                sharp.profile[i].fillet = 0.0;
                return self.apply(cx, sharp);
            }
            (ToolInput::Key { key: Key::Delete, .. }, State::Over(Grip::Bulge(i))) if b.profile[i].bulge != 0.0 => {
                let mut straight = b.clone();
                straight.profile[i].bulge = 0.0;
                return self.apply(cx, straight);
            }
            (ToolInput::Value(VcbValue::Lengths(v)), State::Moving { grip: Grip::Fillet(i), base, .. }) => {
                return self.set_fillet(cx, &base, i, v[0].abs());
            }
            (ToolInput::Value(v), State::Moving { grip, from, base, now, .. }) => {
                let typed = match (grip, v) {
                    // A distance along the move made so far.
                    (Grip::Corner(_) | Grip::Side(_), VcbValue::Lengths(v)) => {
                        let o = from.truncate();
                        let d = (self.grip_now(grip, &now, from, &base).truncate() - o).try_normalize();
                        d.and_then(|d| self.placed(grip, from, &base, o + d * v[0]))
                    }
                    (Grip::Corner(_) | Grip::Side(_), VcbValue::Point(w)) => self.placed(grip, from, &base, cx.to_axes(*w).truncate()),
                    (Grip::Radius, VcbValue::Lengths(v)) if v[0].abs() >= MIN => {
                        profile::with_radius(&base.profile, v[0].abs()).map(|profile| BodyProfile { profile, ..(*base).clone() })
                    }
                    (Grip::Bulge(i), VcbValue::Lengths(v)) if !self.by_radius => Some(bent(&base, &now, i, v[0])),
                    // A radius: the shorter arc of it on the chord, none under half the chord.
                    (Grip::Bulge(i), VcbValue::Lengths(lengths) | VcbValue::Suffixed { suffix: 'r', lengths }) => {
                        match bent_by_radius(cx, &base, &now, i, lengths[0].abs(), lengths[0]) {
                            Ok(now) => Some(now),
                            Err(why) => return vec![super::refuse(why)],
                        }
                    }
                    _ => None,
                };
                if let Some(now) = typed {
                    if let Grip::Bulge(i) = grip {
                        return self.set_bend(cx, now, i);
                    }
                    return self.apply(cx, now);
                }
            }
            _ => {}
        }
        vec![]
    }

    /// Where the corner `i` of `base`, taken at `from`, snaps onto a guide (`cx` in the body's
    /// axes, the profile at height `z`): where a guide ([`guide_marks`]) crosses a side of the
    /// profile as it was, one of the corner's two sides run on past their ends (the corner slid
    /// along them), or the line `inf` holds it on; a guide point itself. The nearest to the
    /// cursor at `px`, within [`SNAP_PX`] on screen.
    #[allow(clippy::too_many_arguments)]
    fn on_guide(
        &self,
        cx: &Cx<'_>,
        base: &BodyProfile,
        i: usize,
        from: DVec3,
        z: f64,
        inf: Option<&Inference>,
        px: DVec2,
    ) -> Option<DVec2> {
        let marks = self.marks(cx, z);
        if marks.is_empty() {
            return None;
        }
        let p = &base.profile;
        let n = p.len();
        let mut lines: Vec<(DVec2, DVec2)> = Vec::new();
        let o = from.truncate();
        for k in [(i + n - 1) % n, (i + 1) % n] {
            if let Some(u) = (p[k].p - o).try_normalize() {
                lines.push((o, u));
            }
        }
        if let Some((a, u)) = inf.and_then(|f| f.line) {
            let (a, u) = (cx.to_axes(a), (cx.to_axes(a + u) - cx.to_axes(a)));
            if u.z.abs() < 1e-9 && u.truncate().length() > 1e-9 {
                lines.push((a.truncate(), u.truncate()));
            }
        }
        let mut points: Vec<DVec2> = Vec::new();
        for m in &marks {
            if let Mark::Point(q) = *m {
                points.push(q);
            }
            for (a, u) in &lines {
                points.extend(profile::mark_line_crossings(*a, *u, m));
            }
            for s in profile::sides(p) {
                points.extend(profile::mark_crossings(&s, m));
            }
        }
        let screen = |q: DVec2| cx.camera.project(cx.to_world(q.extend(z)), cx.size).map(|w| w.distance(px));
        points
            .into_iter()
            .filter_map(|q| Some((q, screen(q)?)))
            .filter(|&(_, d)| d <= SNAP_PX)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(q, _)| q)
    }

    /// The guides as the profile's plane, at height `z`, cuts them (`cx` in the body's axes).
    fn marks(&self, cx: &Cx<'_>, z: f64) -> Vec<Mark> {
        guide_marks(cx, DVec3::new(0.0, 0.0, z), DVec3::X, DVec3::Y)
    }

    /// [`Tool::preview`], `cx` in the body's axes.
    fn preview_in(&self, cx: &Cx<'_>, part: BodyProfile) -> Preview {
        let (b, grip) = match &self.state {
            State::Moving { now, grip, .. } => (now.clone(), Some(*grip)),
            _ => (part.clone(), None),
        };
        let mut drawing = Drawing::default();
        let d = &mut cx.axes_drawer(&mut drawing);
        // The outline where it lies (its fillets made arcs), and on the caps with the sides
        // while moving.
        let outline = b.outline();
        let ring = |d: &Drawer<'_>, z: f64| d.outline_points(&outline, |p| p.extend(z));
        let z = base_z(&b);
        let outline_pen = Pen::new(SELECTION).over();
        let r = ring(d, z);
        d.pen(outline_pen.bold()).curve(&r, true);
        // While moving, an extrusion's caps and sides too — not with the rest of the part hidden:
        // the outline alone then (docs/tools/prism.md#editing-the-profile).
        let alone = cx.doc.settings().display.hide_rest_of_part;
        if let (Some(_), Some((z0, height)), false) = (grip, b.extrusion(), alone) {
            let top = z0 + height;
            d.pen(outline_pen);
            for cap in [z0, top].into_iter().filter(|c| (c - z).abs() > 1e-9) {
                let r = ring(d, cap);
                d.curve(&r, true);
            }
            d.segments(outline.iter().map(|c| (c.p.extend(z0), c.p.extend(top))));
        }
        // While moving, where it was: the outline as it is, dashed.
        let dashed = Pen::new(INK).over().dashed();
        if grip.is_some() {
            let zp = base_z(&part);
            let was = d.outline_points(&part.outline(), |p| p.extend(zp));
            d.pen(dashed).curve(&was, true);
        }
        // A rounded corner's grip is off the outline: its sides run on to it, dashed.
        let stubs = fillet_stubs(d, &b, z);
        d.pen(dashed).segments(stubs);
        let over = match &self.state {
            State::Over(g) | State::Moving { grip: g, .. } => Some(*g),
            State::Idle => None,
        };
        // The side taken, or under the cursor: drawn over the outline.
        if let Some(Grip::Side(i)) = over {
            let n = b.profile.len();
            let s = Side::new(b.profile[i].p, b.profile[(i + 1) % n].p, b.profile[i].bulge);
            let pts = d.side_points(&s, |p| p.extend(z));
            d.pen(Pen::new(MAGENTA).over().bold()).curve(&pts, false);
        }
        let per_px = per_px(cx, &b);
        for g in self.grips_of(&b) {
            let at = grip_at(&b, g, &per_px);
            let hot = over == Some(g);
            match g {
                Grip::Corner(_) | Grip::Side(_) => lit_grip(d, at, 4.0, PointShape::Square, INK, hot),
                Grip::Bulge(_) => lit_grip(d, at, 5.0, PointShape::Diamond, MAGENTA, hot),
                Grip::Radius => lit_grip(d, at, 5.0, PointShape::Diamond, INK, hot),
                Grip::Fillet(i) => fillet_grip_drawn(d, at, reduced_at(&b, i), hot),
            }
        }
        self.lengths(cx, d, &b, &per_px);
        // A reduced fillet's grip hovered: the radius asked and its arc.
        if let State::Over(Grip::Fillet(i)) = self.state
            && reduced_at(&b, i)
        {
            asked(cx, d, &b.profile, i, None, |q| q.extend(z));
        }
        // A fillet held at a stop: where it touches its side, marked.
        let met = grip.and_then(|g| if let Grip::Fillet(i) = g { fillet_met(&b.profile, i, &self.marks(cx, z)) } else { None });
        if let Some((touch, stop)) = met {
            d.marker(touch.extend(z), stop_marker(stop));
        }
        let tip = match &self.state {
            State::Moving { grip: Grip::Corner(i), now, .. } if merged(now, *i).is_some() => Some(t!("tool.profile.merged")),
            State::Moving { grip: Grip::Corner(_), .. } if self.keep => Some(t!("tool.profile.kept")),
            State::Moving { grip: Grip::Fillet(_), .. } => met.map(|(_, stop)| stop_tip(stop)),
            _ => None,
        };
        Preview { drawing, inference: self.snap.clone(), tip, hide_selection: true, ..Default::default() }
    }
}

impl Tool for ProfileTool {
    fn kind(&self) -> ToolKind {
        ToolKind::Profile
    }

    fn profile_body(&self, cx: &Cx<'_>) -> Option<Id> {
        open(cx, self.body).map(|(_, id, ..)| id)
    }

    fn profile_frame(&self, cx: &Cx<'_>) -> Option<DAffine3> {
        open(cx, self.body).map(|(_, _, b, t)| edit_frame(&b, t))
    }

    fn input(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        // A double-click on another profiled body edits it.
        if let (ToolInput::DoubleClick { px, .. }, false) = (input, self.busy())
            && let Some(body) = cx.profiled_body_at(*px)
        {
            return vec![Command::EditProfile(body)];
        }
        let Some((_, _, b, t)) = open(cx, self.body) else {
            self.state = State::Idle;
            return vec![];
        };
        self.input_in(input, &framed(cx, edit_frame(&b, t)), b)
    }

    fn preview(&self, cx: &Cx<'_>) -> Preview {
        let Some((_, _, b, t)) = open(cx, self.body) else { return Preview::default() };
        self.preview_in(&framed(cx, edit_frame(&b, t)), b)
    }

    fn status(&self) -> String {
        let key = copy_key();
        match &self.state {
            State::Moving { grip: Grip::Bulge(_), .. } if self.by_radius => t!("tool.profile.hint.bulge_radius", copy_key = key),
            State::Moving { grip: Grip::Bulge(_), .. } => t!("tool.profile.hint.bulge", copy_key = key),
            State::Moving { grip: Grip::Radius, .. } => t!("tool.profile.hint.radius"),
            State::Moving { grip: Grip::Fillet(_), .. } => t!("tool.profile.hint.fillet"),
            State::Moving { grip: Grip::Side(_), .. } => t!("tool.profile.hint.side"),
            State::Moving { .. } => t!("tool.profile.hint.corner"),
            _ => t!("tool.profile.hint.idle"),
        }
    }

    fn vcb(&self) -> Option<Vcb> {
        let State::Moving { grip, from, base, now, world, .. } = &self.state else { return None };
        let n = base.profile.len();
        match grip {
            Grip::Corner(_) | Grip::Side(_) => {
                let to = self.grip_now(*grip, now, *from, base);
                Some(Vcb {
                    point: Some(PointRef { from: world.0, to: world.1 }),
                    ..Vcb::new(t!("tool.profile.vcb.distance"), VcbKind::Lengths(vec![from.distance(to)]))
                })
            }
            Grip::Bulge(i) => {
                let s = Side::new(now.profile[*i].p, now.profile[(i + 1) % n].p, now.profile[*i].bulge);
                if self.by_radius {
                    let r = match s {
                        Side::Arc { r, .. } => r,
                        Side::Line { .. } => 0.0,
                    };
                    return Some(Vcb::new(t!("tool.profile.vcb.radius"), VcbKind::Lengths(vec![r])).suffixed(&['r']));
                }
                let mid = (s.a() + s.b()) / 2.0;
                Some(Vcb::new(t!("tool.profile.vcb.bulge"), VcbKind::Lengths(vec![s.at(0.5).distance(mid)])).suffixed(&['r']))
            }
            Grip::Fillet(i) => Some(Vcb::new(t!("tool.profile.vcb.fillet"), VcbKind::Lengths(vec![now.profile[*i].fillet]))),
            Grip::Radius => {
                let r = profile::circle(&now.profile).map_or(0.0, |(_, r)| r);
                Some(Vcb::new(t!("tool.profile.vcb.radius"), VcbKind::Lengths(vec![r])))
            }
        }
    }

    fn cursor(&self, _cx: &Cx<'_>) -> Option<super::Cursor> {
        Some(super::Cursor::Profile)
    }

    fn busy(&self) -> bool {
        matches!(self.state, State::Moving { .. })
    }

    fn takes_delete(&self) -> bool {
        // A straight side's diamond too: nothing to take away, but not the selection erased.
        matches!(self.state, State::Over(Grip::Corner(_) | Grip::Fillet(_) | Grip::Bulge(_)))
    }

    fn leave(&mut self) {
        if !matches!(self.state, State::Moving { .. }) {
            self.state = State::Idle;
        }
    }

    fn back(&mut self) {
        self.done();
    }

    fn reset(&mut self) {
        self.done();
    }
}
