//! Axes aimed at on a face, as OpenCutList's `SmartAxes` and `SmartExportPart2d`: the face under
//! the cursor, the side or the line X runs along, Shift holding what is aimed at while the line
//! is taken anywhere — « Réorienter », « Exporter à plat » (docs/tools/kit.md#planes).

use glam::{DAffine3, DMat3, DVec2, DVec3};
use skraft_model::GuideShape;

use super::face::Face;
use crate::infer::Curve;
use crate::tools::Cx;

/// An edge this close to the cursor (pixels) is the one aimed at.
const EDGE_PX: f64 = 8.0;

/// The side of `face` nearest the cursor, close enough to be aimed at.
pub(in crate::tools) fn side_near(face: &Face, px: DVec2, cx: &Cx<'_>) -> Option<(DVec3, DVec3)> {
    let near = |(a, b): &(DVec3, DVec3)| {
        let (p, q) = (cx.camera.project(*a, cx.size)?, cx.camera.project(*b, cx.size)?);
        Some(crate::segment::nearest(px, p, q).1)
    };
    face.sides.iter().filter_map(|s| near(s).filter(|d| *d < EDGE_PX).map(|d| (s, d))).min_by(|a, b| a.1.total_cmp(&b.1)).map(|(s, _)| *s)
}

/// Two points of the straight `curve`, along it (world).
pub(in crate::tools) fn line_ends(curve: &Curve) -> Option<(DVec3, DVec3)> {
    match curve {
        Curve::Segment(a, b) => Some((*a, *b)),
        Curve::Axis { origin, dir } | Curve::Guide(GuideShape::Line { origin, dir }) => Some((*origin, *origin + *dir)),
        _ => None,
    }
}

/// The straight line under the cursor anywhere (an edge, a guide, an axis; no point is
/// inferred), when it runs along the plane of `face`.
pub(in crate::tools) fn line_along(face: &Face, px: DVec2, cx: &Cx<'_>) -> Option<Curve> {
    let along = |c: &Curve| line_ends(c).is_some_and(|(a, b)| a != b && (b - a).normalize_or_zero().dot(face.normal).abs() < 1e-6);
    cx.straight_at(px).filter(along)
}

/// The axes on `face`, in those `to_world` places: blue its normal, red along `edge`, the face
/// on green's side; red turned round when `reversed`.
pub(in crate::tools) fn axes_on(face: &Face, edge: (DVec3, DVec3), to_world: &DAffine3, reversed: bool) -> Option<DMat3> {
    let into = to_world.inverse();
    let z = into.transform_vector3(face.normal).normalize_or_zero();
    let mut x = into.transform_vector3(edge.1 - edge.0).normalize_or_zero();
    if x == DVec3::ZERO || z == DVec3::ZERO {
        return None;
    }
    // The face on the side of green.
    let centre = face.corners.iter().fold(DVec3::ZERO, |s, c| s + into.transform_point3(*c)) / face.corners.len().max(1) as f64;
    if (centre - into.transform_point3(edge.0)).dot(z.cross(x)) < 0.0 {
        x = -x;
    }
    if reversed {
        x = -x;
    }
    Some(DMat3::from_cols(x, z.cross(x), z))
}

/// What Shift holds of what was aimed at when it was pressed (OpenCutList's locked picker
/// context).
#[derive(Debug)]
pub(in crate::tools) struct Hold<T> {
    held: Option<T>,
    /// Shift has been used for this press (something held or nothing to hold, a click made): it
    /// holds nothing more until released.
    spent: bool,
}

impl<T> Default for Hold<T> {
    fn default() -> Self {
        Hold { held: None, spent: false }
    }
}

impl<T> Hold<T> {
    /// Shift pressed holds what `aimed` gives; released, or nothing to be held now (`may` not),
    /// it lets it go.
    pub fn follow(&mut self, may: bool, cx: &Cx<'_>, aimed: impl FnOnce() -> Option<T>) {
        if !cx.shift_down || !may {
            self.held = None;
            self.spent = cx.shift_down;
        } else if !self.spent {
            self.held = aimed();
            self.spent = true;
        }
    }

    pub fn get(&self) -> Option<&T> {
        self.held.as_ref()
    }

    /// Holds it no more, until Shift is pressed again.
    pub fn let_go(&mut self) {
        self.held = None;
    }
}
