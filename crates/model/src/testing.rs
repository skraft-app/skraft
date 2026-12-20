//! Checks the model's and the editor's tests share.

use glam::{DAffine3, DVec3};
use skraft_kernel::Solid;

use crate::{Id, Part};

/// Whether `part`'s shape is made with its body occurrence `body` where its recipe places it:
/// each corner of the body standing out of the part's generated body is a vertex of the shape —
/// a shape computed with the body placed otherwise has them elsewhere
/// (docs/decisions/0092-an-operation-s-second-pass-checks-its-calls.md). False without a
/// generated body, or a body all inside it.
pub fn shape_follows(part: &Part, body: Id) -> bool {
    let corners = |s: &Solid, t: &DAffine3| -> Vec<DVec3> {
        s.record().vertices.iter().map(|v| t.transform_point3(DVec3::from_array(v.point))).collect()
    };
    let (Some(b), Some(generated)) = (part.child(body), part.children.iter().find(|x| part.body_of(x).is_generated())) else {
        return false;
    };
    let panel = corners(&part.body_of(generated).solid, &generated.placement);
    let (lo, hi) = panel.iter().fold((DVec3::splat(f64::MAX), DVec3::splat(f64::MIN)), |(l, h), q| (l.min(*q), h.max(*q)));
    let shape = corners(part.shape(), &DAffine3::IDENTITY);
    let out: Vec<DVec3> = corners(&part.body_of(b).solid, &b.placement)
        .into_iter()
        .filter(|q| !(q.cmpge(lo - 1e-6).all() && q.cmple(hi + 1e-6).all()))
        .collect();
    !out.is_empty() && out.iter().all(|q| shape.iter().any(|v| v.distance(*q) < 1e-6))
}
