//! What the tools drawing guides share (docs/tools/tape-measure.md): the plane a guide is drawn in
//! from an edge, and the operation that adds it.

use glam::DVec3;
use skraft_model::{GuideShape, Operation};

use crate::infer::Inference;
use crate::tools::Cx;

/// The plane a guide taken from the edge `dir` (world, unit) clicked at `inf` is drawn in
/// when the cursor points at nothing: the horizontal one through the point clicked (the
/// axes'), unless the edge is upright — then the face clicked, else the upright plane through
/// the edge facing the eye.
pub(in crate::tools) fn offset_plane(cx: &Cx<'_>, inf: &Inference, dir: DVec3) -> Option<(DVec3, DVec3)> {
    let up = cx.axis(2);
    if dir.dot(up).abs() < 1.0 - 1e-6 {
        return Some((inf.point, up));
    }
    let facing = || {
        let f = cx.camera.forward();
        (f - dir * f.dot(dir)).try_normalize().map(|n| (inf.point, n))
    };
    // Right on the edge of a corner turned to the eye, the ray may slip between its faces and
    // meet one behind, across the edge.
    let along = |n: DVec3| n.dot(dir).abs() < 1e-3;
    inf.hit.as_ref().filter(|h| along(h.normal)).map(|h| (h.point, h.normal)).or_else(facing)
}

/// The operation adding the guide `shape` (world) to what is open.
pub(in crate::tools) fn add_guide(cx: &Cx<'_>, shape: GuideShape) -> Operation {
    let (component, frame) = cx.guide_owner();
    Operation::AddGuide { component, shape: shape.transformed(&frame.inverse()) }
}
