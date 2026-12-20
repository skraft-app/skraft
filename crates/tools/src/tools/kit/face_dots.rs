//! Dots on faces (docs/tools/kit.md#face-dots), as « Panneauter » and « Effiler » take faces with
//! them (OpenCutList's): a disc lying in its face's plane, 25 px across where it is, drawn over
//! everything; hovered a little wider than drawn; a press dragged over dots takes them in turn.
//! Each tool says where its dots are and their colours.

use glam::{DVec2, DVec3};

use crate::draw::{Brush, Drawer};
use crate::tools::{Cx, WHITE};

/// A dot's radius (OCL's 25 px across), how far from its centre it is hovered (a little more
/// than drawn: easier to hit), how near a drag passes to take a dot (pixels).
pub(in crate::tools) const DOT: f64 = 12.5;
const DOT_PICK: f64 = 18.0;
const DRAG_PICK: f64 = 15.0;
/// A dot's white ring and its inside, as shares of its radius (OCL's look).
const RING_WHITE: f64 = 0.84;
pub(in crate::tools) const RING_INNER: f64 = 0.66;
/// A dot's chords.
const DISC_SEGMENTS: usize = 32;

/// The dot under `px` of `count` dots placed by `at` (its centre and its face's unit normal,
/// in the world; none: no dot): a disc in its face's plane, where the cursor's ray crosses
/// that plane; of dots overlapping there, the nearest the eye, the one drawn over the others
/// ([`back_to_front`]).
pub(in crate::tools) fn dot_at(cx: &Cx<'_>, count: usize, at: impl Fn(usize) -> Option<(DVec3, DVec3)>, px: DVec2) -> Option<usize> {
    let ray = cx.ray(px);
    let forward = cx.camera.forward();
    (0..count)
        .filter_map(|f| {
            let (c, n) = at(f)?;
            let across = ray.dir.dot(n);
            if across.abs() < 1e-6 {
                return None;
            }
            let hit = ray.origin + ray.dir * ((c - ray.origin).dot(n) / across);
            let d = hit.distance(c) / (cx.camera.world_per_pixel(cx.size, c) * DOT_PICK);
            (d <= 1.0).then_some((f, (c - cx.camera.eye).dot(forward)))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(f, _)| f)
}

/// The dots a drag crossed moving from `from` to `to` (pixels), of `count` centred by `at`
/// (world; none: no dot).
pub(in crate::tools) fn crossed(cx: &Cx<'_>, count: usize, at: impl Fn(usize) -> Option<DVec3>, from: DVec2, to: DVec2) -> Vec<usize> {
    (0..count)
        .filter(|&f| at(f).and_then(|c| cx.camera.project(c, cx.size)).is_some_and(|p| crate::segment::nearest(p, from, to).1 <= DRAG_PICK))
        .collect()
}

/// The order to draw `count` dots centred by `at` (world; none: no dot) in: the farthest from
/// the eye first, along the view (a parallel view's too). Drawn over everything, a dot drawn
/// later covers one drawn before: the nearer covers the farther, as the solids they lie on.
pub(in crate::tools) fn back_to_front(cx: &Cx<'_>, count: usize, at: impl Fn(usize) -> Option<DVec3>) -> Vec<usize> {
    let (eye, forward) = (cx.camera.eye, cx.camera.forward());
    let mut order: Vec<(usize, f64)> = (0..count).filter_map(|i| Some((i, (at(i)? - eye).dot(forward)))).collect();
    order.sort_by(|a, b| b.1.total_cmp(&a.1));
    order.into_iter().map(|(i, _)| i).collect()
}

/// A dot at `center` in the plane of `normal` (the drawer's axes), OCL's: a ring of `fill`, a
/// white one, `inner` within. Its radius, in those axes.
pub(in crate::tools) fn draw_dot(d: &mut Drawer<'_>, center: DVec3, normal: DVec3, fill: [f32; 4], inner: [f32; 4]) -> f64 {
    let radius = d.px(center, DOT);
    for (k, color) in [(1.0, fill), (RING_WHITE, WHITE), (RING_INNER, inner)] {
        d.brush(Brush::new(color).over()).fill_disc(center, normal, radius * k, DISC_SEGMENTS);
    }
    radius
}
