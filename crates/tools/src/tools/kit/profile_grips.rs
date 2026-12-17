//! The grips of a profile's outline and their snaps, as the Profile tool and the Prism draw and
//! drag them (docs/tools/prism.md#fillet-grip): a fillet's grip, where it is and the radius it
//! gives dragged, snapped to its stops and the guides; a side's bulge snapped straight or to the
//! half circle; a grip lit when hovered.

use glam::{DVec2, DVec3};
use skraft_i18n::t;
use skraft_model::kernel::profile::{self, Corner, Mark, Stop};

use crate::draw::{Drawer, Pen};
use crate::tools::{Cx, MAGENTA, PointMarker, PointShape, WHITE};

/// How near (pixels) a grip dragged snaps: an arc's middle to the chord or the half circle, a
/// fillet to its stops or back onto its corner (the Prism's too).
pub(in crate::tools) const SNAP_PX: f64 = 10.0;

/// How far inside a sharp corner (pixels) its fillet grip shows (the Prism's too).
pub(in crate::tools) const FILLET_INSET_PX: f64 = 18.0;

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
pub(in crate::tools) fn fillet_met(p: &[Corner], i: usize, marks: &[Mark]) -> Option<(DVec2, Stop)> {
    let r = p[i].fillet;
    if r <= 0.0 {
        return None;
    }
    profile::fillet_stops(p, i, marks).into_iter().find(|(m, ..)| (r - m).abs() <= 1e-9 * m.max(1.0)).map(|(_, at, stop)| (at, stop))
}

/// The marker of where a fillet touches its side at a stop: an endpoint's (a neighbour's
/// fillet's end, a corner), the × of a crossing on an edge (a guide's).
pub(in crate::tools) fn stop_marker(stop: Stop) -> PointMarker {
    let theme = skraft_theme::Theme::default();
    match stop {
        Stop::Fillet | Stop::Corner => PointMarker::Point(theme.endpoint),
        Stop::Mark => PointMarker::Cross(theme.on_edge),
    }
}

/// What the tooltip says of a fillet set at a stop.
pub(in crate::tools) fn stop_tip(stop: Stop) -> String {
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
pub(in crate::tools) fn guide_marks(cx: &Cx<'_>, o: DVec3, u: DVec3, v: DVec3) -> Vec<Mark> {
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
pub(in crate::tools) fn asked(cx: &Cx<'_>, d: &mut Drawer<'_>, p: &[Corner], i: usize, slot: Option<usize>, at: impl Fn(DVec2) -> DVec3) {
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
pub(in crate::tools) fn reduced(p: &[Corner], i: usize) -> bool {
    profile::fillet_effective(p, i).is_some_and(|r| r < p[i].fillet - 1e-9)
}

/// The radius of the fillet of the corner `i` of `p` whose grip is dragged to `q` (its plane):
/// none back onto the corner (`at_corner`, within [`SNAP_PX`] on screen), else through `q` read
/// along the corner's bisector, snapped to its stops ([`fillet_snapped`]). The Prism's grip
/// too; the Profile adds the last radius with Shift, the Prism keeping Shift for its guides
/// (docs/tools/prism.md#fillet-grip).
pub(in crate::tools) fn fillet_dragged(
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
pub(in crate::tools) fn sagitta_snapped(h: f64, chord: f64, near: impl Fn(f64) -> bool) -> f64 {
    let half = chord / 2.0 * h.signum();
    if near(0.0) {
        0.0
    } else if near(half) {
        half
    } else {
        h
    }
}

/// The way a side bent to the sagitta `h` bulges, as a sign along its chord's left: the way it
/// bulges `now` (its middle's offset along that left, nought when straight), a straight side's
/// outwards (right of a counter-clockwise outline, `ccw`); `h` negative, the other way. The
/// Prism's too.
pub(in crate::tools) fn bend_way(now: f64, ccw: bool, h: f64) -> f64 {
    let way = if now != 0.0 {
        now.signum()
    } else if ccw {
        -1.0
    } else {
        1.0
    };
    if h < 0.0 { -way } else { way }
}

/// The sagitta (unsigned) of a side whose chord is `chord` long bent to the radius `r`, the
/// shorter arc of it; under half the chord, why not (said). The Prism's too.
pub(in crate::tools) fn bend_sagitta(cx: &Cx<'_>, r: f64, chord: f64) -> Result<f64, String> {
    let r = r.abs();
    if r < chord / 2.0 - 1e-3 {
        return Err(t!("tool.profile.say.radius_too_small", min = crate::vcb::format(chord / 2.0, cx.units())));
    }
    Ok(r - (r * r - chord * chord / 4.0).max(0.0).sqrt())
}

/// Where the fillet grip of the corner `i` of `p` is, and whether the corner is rounded: its
/// arc's middle, else [`FILLET_INSET_PX`] inside the corner on its bisector, `per_px` the size of
/// a pixel at the corner's own depth (zoomed in close, in perspective, the grip stays as near its
/// corner on screen as from afar). None: a corner no fillet rounds (its sides run on tangent).
pub(in crate::tools) fn fillet_grip(p: &[Corner], i: usize, per_px: f64) -> Option<(DVec2, bool)> {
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
pub(in crate::tools) fn fillet_grip_drawn(d: &mut Drawer<'_>, at: DVec3, reduced: bool, hot: bool) {
    lit_grip(d, at, 4.0, if reduced { PointShape::Half } else { PointShape::Round }, MAGENTA, hot);
}

/// A tool's grip at `at`, ringed with `stroke`; hovered (`hot`), grown and filled with it, a half
/// moon keeping its white (docs/render/drawer.md).
pub(in crate::tools) fn lit_grip(d: &mut Drawer<'_>, at: DVec3, radius: f32, shape: PointShape, stroke: [f32; 4], hot: bool) {
    let radius = if hot { radius + 2.0 } else { radius };
    let fill = if hot && shape != PointShape::Half { stroke } else { WHITE };
    d.grip(at, radius, Some(fill), Some(stroke), shape);
}
