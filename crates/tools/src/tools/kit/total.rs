//! The one measure a measuring tool writes in the view: the total of all it measures, at the
//! centre of them (docs/tools/measure-size.md).

use glam::{DVec2, DVec3};
use skraft_i18n::t;

use super::super::{Cx, INK, PATIENCE};
use crate::draw::Drawer;
use crate::measured::{Measured, Size};

/// Half the run a measure is written along (pixels).
const LABEL_PX: f64 = 24.0;
/// How far from the sides of the view a measure stays (pixels): about half its box.
const LABEL_MARGIN: DVec2 = DVec2::new(90.0, 20.0);

pub(in crate::tools) type Bounds = (DVec3, DVec3);

/// The box around both.
pub(in crate::tools) fn joined(a: Bounds, b: Bounds) -> Bounds {
    (a.0.min(b.0), a.1.max(b.1))
}

/// The box around `points`.
pub(in crate::tools) fn around(points: impl IntoIterator<Item = DVec3>) -> Option<Bounds> {
    points.into_iter().map(|p| (p, p)).reduce(joined)
}

/// Writes the total of `pieces` as `said` words it, or that it is not known, at the centre of
/// `bounds`, the box around them; brought back in the view when out of it.
pub(in crate::tools) fn write_total(
    d: &mut Drawer<'_>,
    cx: &Cx<'_>,
    pieces: &[Measured],
    bounds: Option<Bounds>,
    said: impl FnOnce(&Size) -> String,
) {
    let text = match Measured::total(pieces, cx.doc, cx.scene) {
        Some(total) => said(&total),
        None if pieces.iter().any(|p| p.failed(cx.unmeasured)) => t!("tool.measure_size.say.failed"),
        None if cx.measuring_since.is_some_and(|t| cx.now - t > PATIENCE) => skraft_i18n::ellipsis(t!("tool.measure_size.say.measuring")),
        None => return,
    };
    let Some((lo, hi)) = bounds else { return };
    let at = in_view(cx, (lo + hi) / 2.0);
    let run = cx.camera.right() * d.px(at, LABEL_PX);
    d.label(at - run, at + run, text, INK, None, false).stays();
}

/// `p`, or while it is out of the part of the view the panels leave, the point seen nearest it
/// there.
fn in_view(cx: &Cx<'_>, p: DVec3) -> DVec3 {
    if cx.in_free_area(p, LABEL_MARGIN) {
        return p;
    }
    let (lo, hi) = cx.free_area;
    let middle = (lo + hi) / 2.0;
    // A view too small for the margins: its middle.
    let (lo, hi) = ((lo + LABEL_MARGIN).min(middle), (hi - LABEL_MARGIN).max(middle));
    let ray = cx.ray(cx.camera.project(p, cx.size).map_or(middle, |px| px.clamp(lo, hi)));
    // As deep as it is; behind the eye, where the camera looks.
    let forward = cx.camera.forward();
    let depth = (p - cx.camera.eye).dot(forward);
    let depth = if depth > 0.0 { depth } else { cx.camera.focus };
    ray.origin + ray.dir * ((depth - (ray.origin - cx.camera.eye).dot(forward)) / ray.dir.dot(forward))
}
