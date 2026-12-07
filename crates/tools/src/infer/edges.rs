//! The B-rep edge under the cursor, and the edges running on from it tangentially: what the
//! round and chamfer tools pick (docs/tools/rounds.md, docs/decisions/0042-body-nodes-operators.md).

use glam::{DAffine3, DVec2, DVec3};
use skraft_model::EntityPath;
use skraft_model::kernel::{SnapCurve, Snaps};

use super::curves::{drawn, on_curve};
use super::{APERTURE_PX, Curve, near_ray};
use crate::camera::Camera;
use crate::scene::{DisplayScene, Owner, Piece};

/// An edge of a shape shown: its owner, its index in its solid's record, where it lies.
#[derive(Clone, Debug, PartialEq)]
pub struct EdgeHit {
    /// The occurrence (the open part's, for its bodies) and the piece.
    pub path: EntityPath,
    pub piece: Piece,
    /// The edge's index in its solid's record.
    pub edge: u32,
    /// Its solid's axes to the world.
    pub transform: DAffine3,
    /// A point inside it, away from its ends (world): what names it to the kernel.
    pub middle: DVec3,
    /// The edge as drawn (world).
    pub drawn: Vec<DVec3>,
}

/// A point inside `c`, away from its ends: its middle, half way round a whole circle.
fn middle(c: &SnapCurve) -> Option<DVec3> {
    match c {
        SnapCurve::Arc { center, x, y, radius, .. } if c.is_closed_arc() => {
            Some(SnapCurve::arc_point(*center, *x, *y, *radius, std::f64::consts::PI))
        }
        SnapCurve::Polyline { points, .. } if points.len() > 2 => Some(points[points.len() / 2]),
        _ => c.midpoint(),
    }
}

fn points_of(c: &Curve) -> Vec<DVec3> {
    match c {
        Curve::Segment(a, b) => vec![*a, *b],
        Curve::Arc(points) => points.clone(),
        _ => Vec::new(),
    }
}

/// The edge `e` of `snaps` (placed by `t`) as an [`EdgeHit`].
fn hit(path: &EntityPath, piece: Piece, t: &DAffine3, snaps: &Snaps, e: usize) -> Option<EdgeHit> {
    let edge = snaps.edges.get(e)?;
    Some(EdgeHit {
        path: path.clone(),
        piece,
        edge: edge.id,
        transform: *t,
        middle: t.transform_point3(middle(&edge.curve)?),
        drawn: points_of(&drawn(&edge.curve, t)),
    })
}

/// The edge nearest the cursor `px` within the aperture, among the shapes `keep` accepts, and
/// seen: nothing `hide` accepts in front of it (what is shown, `keep`'s at least).
pub fn edge_at(
    scene: &DisplayScene,
    camera: &Camera,
    size: DVec2,
    px: DVec2,
    keep: &dyn Fn(&Owner<'_>) -> bool,
    hide: &dyn Fn(&Owner<'_>) -> bool,
) -> Option<EdgeHit> {
    let ray = camera.ray(px, size);
    let screen = camera.projector(size);
    let mut best: Option<(f64, EdgeHit)> = None;
    for (place, part, piece) in scene.inferable_where(|b| near_ray(camera, size, &ray, *b)) {
        let path = place.entity_path();
        if !keep(&Owner { path: &path, piece }) {
            continue;
        }
        let t = &place.transform;
        for (i, e) in part.snaps.edges.iter().enumerate() {
            let Some(p) = on_curve(&e.curve, t, &ray, &screen, px) else { continue };
            let Some(d) = screen.project(p).map(|s| s.distance(px)) else { continue };
            if d > APERTURE_PX || best.as_ref().is_some_and(|(b, _)| *b <= d) || !seen(scene, camera, size, p, hide) {
                continue;
            }
            if let Some(h) = hit(&path, piece, t, &part.snaps, i) {
                best = Some((d, h));
            }
        }
    }
    best.map(|(_, h)| h)
}

/// Is `p` seen: not cut away by the section, and nothing `keep` accepts before it on its ray?
fn seen(scene: &DisplayScene, camera: &Camera, size: DVec2, p: DVec3, keep: &dyn Fn(&Owner<'_>) -> bool) -> bool {
    if scene.section().is_some_and(|s| s.cuts(p)) {
        return false;
    }
    let Some(s) = camera.projector(size).project(p) else { return false };
    let ray = camera.ray(s, size);
    let depth = (p - ray.origin).dot(ray.dir);
    match scene.pick_inferable(&ray, |o| keep(o) && !scene.see_through(o.piece)) {
        None => true,
        Some(h) => h.t >= depth - camera.world_per_pixel(size, p) * 3.0 - 1e-9 * p.length().max(1.0),
    }
}

/// The unit tangent of `c` at its end `at`, pointing out of the curve.
fn outward(c: &SnapCurve, at: DVec3) -> Option<DVec3> {
    match *c {
        SnapCurve::Segment { a, b } => {
            let d = (b - a).try_normalize()?;
            if at.distance(a) < 1e-6 { Some(-d) } else { Some(d) }
        }
        SnapCurve::Arc { x, y, sweep, center, radius } => {
            let tangent = |t: f64| -x * t.sin() + y * t.cos();
            if at.distance(SnapCurve::arc_point(center, x, y, radius, 0.0)) < 1e-6 { Some(-tangent(0.0)) } else { Some(tangent(sweep)) }
        }
        SnapCurve::Polyline { ref points, .. } => {
            let n = points.len();
            if n < 2 {
                return None;
            }
            if at.distance(points[0]) < 1e-6 {
                (points[0] - points[1]).try_normalize()
            } else {
                (points[n - 1] - points[n - 2]).try_normalize()
            }
        }
    }
}

/// The edges of the solid `of` was hit on that run on from it tangentially, at either end,
/// one after another (the round tools' double click): `of` first.
pub fn tangent_chain(scene: &DisplayScene, of: &EdgeHit) -> Vec<EdgeHit> {
    let Some(part) = scene
        .inferable_where(|_| true)
        .into_iter()
        .find(|(p, _, piece)| p.entity_path() == of.path && *piece == of.piece)
        .map(|(_, m, _)| m)
    else {
        return vec![of.clone()];
    };
    chain_in(&part.snaps, of)
}

/// [`tangent_chain`] among the edges of `snaps`, those of the solid `of` is on.
fn chain_in(snaps: &Snaps, of: &EdgeHit) -> Vec<EdgeHit> {
    let edges = &snaps.edges;
    let Some(start) = edges.iter().position(|e| e.id == of.edge) else { return vec![of.clone()] };
    let mut chain = vec![start];
    let mut ends: Vec<DVec3> = edges[start].curve.ends();
    while let Some(at) = ends.pop() {
        let Some(&from) = chain.iter().find(|&&i| edges[i].curve.ends().iter().any(|e| e.distance(at) < 1e-6)) else { continue };
        let Some(out) = outward(&edges[from].curve, at) else { continue };
        // The edge leaving that end along the same tangent, not taken yet.
        let next = (0..edges.len()).find(|&j| {
            !chain.contains(&j)
                && edges[j].curve.ends().iter().any(|e| e.distance(at) < 1e-6)
                && outward(&edges[j].curve, at).is_some_and(|o| o.dot(out) < -1.0 + 1e-6)
        });
        if let Some(j) = next {
            chain.push(j);
            ends.extend(edges[j].curve.ends().into_iter().filter(|e| e.distance(at) >= 1e-6));
        }
    }
    chain.into_iter().filter_map(|i| hit(&of.path, of.piece, &of.transform, snaps, i)).collect()
}

/// One of the two faces an edge lies between, at its middle (world): its outward normal and
/// the way from the edge into it, square to the edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EdgeFace {
    pub normal: DVec3,
    pub into: DVec3,
}

/// The two faces the edge `of` lies between at its middle, read on `mesh` (its solid's, in its
/// axes): of the triangles with a side on the edge, the nearest its middle of each face; none
/// for an edge with fewer than two faces meshed beside it (a seam). What the chamfer's arrows
/// run along (docs/tools/rounds.md#the-section).
pub fn edge_faces(mesh: &skraft_model::kernel::Mesh, of: &EdgeHit) -> Option<[EdgeFace; 2]> {
    let to_local = of.transform.inverse();
    let local = |p: DVec3| to_local.transform_point3(p) - mesh.origin;
    let m = local(of.middle);
    let line: Vec<DVec3> = of.drawn.iter().map(|&p| local(p)).collect();
    let seg_dist = |p: DVec3, a: DVec3, b: DVec3| {
        let ab = b - a;
        let t = if ab.length_squared() > 0.0 { ((p - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0) } else { 0.0 };
        p.distance(a + ab * t)
    };
    let to_line = |p: DVec3| line.windows(2).map(|w| seg_dist(p, w[0], w[1])).fold(f64::INFINITY, f64::min);
    // The edge's tangent at its middle: the side of its polyline nearest it.
    let tangent = line
        .windows(2)
        .min_by(|x, y| seg_dist(m, x[0], x[1]).total_cmp(&seg_dist(m, y[0], y[1])))
        .and_then(|w| (w[1] - w[0]).try_normalize())?;
    let tol = 1e-3 + 1e-6 * m.length();
    let pos = |i: u32| DVec3::from_array(mesh.positions[i as usize].map(f64::from));
    let normal = |i: u32| DVec3::from_array(mesh.normals[i as usize].map(f64::from));
    // Per face: its best triangle, by how far its side on the edge is from the middle.
    let mut best: Vec<(u32, f64, [u32; 3])> = Vec::new();
    for (k, t) in mesh.indices.chunks_exact(3).enumerate() {
        let on: Vec<bool> = t.iter().map(|&i| to_line(pos(i)) < tol).collect();
        if on.iter().filter(|&&o| o).count() != 2 {
            continue;
        }
        let (a, b) = match (on[0], on[1], on[2]) {
            (true, true, _) => (t[0], t[1]),
            (true, _, true) => (t[0], t[2]),
            _ => (t[1], t[2]),
        };
        let d = seg_dist(m, pos(a), pos(b));
        let face = mesh.tri_face[k];
        match best.iter_mut().find(|(f, ..)| *f == face) {
            Some(e) if e.1 <= d => {}
            Some(e) => *e = (face, d, [t[0], t[1], t[2]]),
            None => best.push((face, d, [t[0], t[1], t[2]])),
        }
    }
    best.sort_by(|x, y| x.1.total_cmp(&y.1));
    let face = |(_, _, t): &(u32, f64, [u32; 3])| -> Option<EdgeFace> {
        let off = t.iter().copied().max_by(|&i, &j| to_line(pos(i)).total_cmp(&to_line(pos(j))))?;
        let c = pos(off) - m;
        let into = (c - tangent * c.dot(tangent)).try_normalize()?;
        let n = (normal(t[0]) + normal(t[1]) + normal(t[2])).try_normalize()?;
        Some(EdgeFace {
            normal: of.transform.transform_vector3(n).try_normalize()?,
            into: of.transform.transform_vector3(into).try_normalize()?,
        })
    };
    match best.as_slice() {
        [a, b, ..] => Some([face(a)?, face(b)?]),
        _ => None,
    }
}

/// The edges of a solid no piece of the scene draws: an open body node's children's result,
/// its children being shown apart (docs/tools/rounds.md). Its hits are `path`'s shape.
pub struct EdgesOn<'a> {
    pub snaps: &'a Snaps,
    pub path: &'a EntityPath,
    /// Its axes to the world.
    pub transform: DAffine3,
}

impl EdgesOn<'_> {
    /// The edge nearest the cursor `px` within the aperture and seen: nothing `hide` accepts
    /// in front of it.
    pub fn at(&self, scene: &DisplayScene, camera: &Camera, size: DVec2, px: DVec2, hide: &dyn Fn(&Owner<'_>) -> bool) -> Option<EdgeHit> {
        let ray = camera.ray(px, size);
        let screen = camera.projector(size);
        let mut best: Option<(f64, usize)> = None;
        for (i, e) in self.snaps.edges.iter().enumerate() {
            let Some(p) = on_curve(&e.curve, &self.transform, &ray, &screen, px) else { continue };
            let Some(d) = screen.project(p).map(|s| s.distance(px)) else { continue };
            if d > APERTURE_PX || best.is_some_and(|(b, _)| b <= d) || !seen(scene, camera, size, p, hide) {
                continue;
            }
            best = Some((d, i));
        }
        hit(self.path, Piece::Shape, &self.transform, self.snaps, best?.1)
    }

    /// Its edges `ids` (record indices).
    pub fn with_ids(&self, ids: &[u32]) -> Vec<EdgeHit> {
        (0..self.snaps.edges.len())
            .filter(|&i| ids.contains(&self.snaps.edges[i].id))
            .filter_map(|i| hit(self.path, Piece::Shape, &self.transform, self.snaps, i))
            .collect()
    }

    /// [`tangent_chain`] of its edge `of`.
    pub fn chain(&self, of: &EdgeHit) -> Vec<EdgeHit> {
        chain_in(self.snaps, of)
    }
}
