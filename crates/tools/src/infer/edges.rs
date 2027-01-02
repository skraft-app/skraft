//! The B-rep edge under the cursor, and the edges running on from it tangentially: what the
//! round and chamfer tools pick (docs/tools/rounds.md, docs/decisions/0042-body-nodes-operators.md).

use glam::{DAffine3, DVec2, DVec3};
use skraft_model::EntityPath;
use skraft_model::kernel::{Join, SnapCurve, SnapEdge, Snaps};

use super::curves::{drawn, on_curve};
use super::{APERTURE_PX, Curve, near_ray};
use crate::camera::{Camera, Projector, Ray};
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

/// The edge nearest the cursor `px` within the aperture, among those `take` accepts of the
/// shapes `keep` accepts, and seen: nothing `hide` accepts in front of it (what is shown,
/// `keep`'s at least).
pub fn edge_at(
    scene: &DisplayScene,
    camera: &Camera,
    size: DVec2,
    px: DVec2,
    keep: &dyn Fn(&Owner<'_>) -> bool,
    take: &dyn Fn(&SnapEdge) -> bool,
    hide: &dyn Fn(&Owner<'_>) -> bool,
) -> Option<EdgeHit> {
    let ray = camera.ray(px, size);
    let screen = camera.projector(size);
    let mut near = Vec::new();
    for (place, part, piece) in scene.inferable_where(|b| near_ray(camera, size, &ray, *b)) {
        let path = place.entity_path();
        if !keep(&Owner { path: &path, piece }) {
            continue;
        }
        let t = &place.transform;
        for (i, e) in part.snaps.edges.iter().enumerate().filter(|(_, e)| take(e)) {
            near.extend(Near::of(&e.curve, t, &ray, &screen, px, (place, part, piece, i)));
        }
    }
    let (place, part, piece, i) = nearest_seen(near, &|p| seen(scene, camera, size, p, hide))?;
    hit(&place.entity_path(), piece, &place.transform, &part.snaps, i)
}

/// An edge within the cursor's aperture.
struct Near<T> {
    /// How far from the cursor on screen (px), and its point there.
    off: f64,
    at: DVec3,
    /// How deep that point lies along the cursor's ray.
    depth: f64,
    edge: T,
}

impl<T> Near<T> {
    /// `edge`, drawn along `c` placed by `t`, when it passes within the aperture of `px`.
    fn of(c: &SnapCurve, t: &DAffine3, ray: &Ray, screen: &Projector, px: DVec2, edge: T) -> Option<Self> {
        let at = on_curve(c, t, ray, screen, px)?;
        let off = screen.project(at)?.distance(px);
        (off <= APERTURE_PX).then(|| Near { off, at, depth: (at - ray.origin).dot(ray.dir), edge })
    }
}

/// Edges this close on screen (px) lie one under the other: the one before is taken.
const ONE_UNDER_THE_OTHER: f64 = 0.5;

/// The edge of `near` nearest the cursor that `seen` accepts; of those one under the other (a
/// board's top and bottom edges, seen from straight above), the one nearest the eye: on an
/// outline, nothing drawn hides the one below.
fn nearest_seen<T>(mut near: Vec<Near<T>>, seen: &dyn Fn(DVec3) -> bool) -> Option<T> {
    near.sort_by(|a, b| a.off.total_cmp(&b.off));
    let mut best: Option<Near<T>> = None;
    let mut limit = f64::INFINITY;
    for n in near {
        if n.off > limit {
            break;
        }
        if best.as_ref().is_some_and(|b| b.depth <= n.depth) || !seen(n.at) {
            continue;
        }
        limit = limit.min(n.off + ONE_UNDER_THE_OTHER);
        best = Some(n);
    }
    best.map(|n| n.edge)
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
        // Its samples' chords lean off it: only the tangents its faces tell.
        SnapCurve::Polyline { ref points, tangents, .. } => tangents[usize::from(at.distance(*points.first()?) >= 1e-6)],
    }
}

/// The most an edge may turn from running straight on into the next of its chain (2°, as
/// SolidCraft's fillet picks: an imported arc meets its lines to its file's precision).
const RUNS_ON: f64 = 2.0 * std::f64::consts::PI / 180.0;

/// The edges of the solid `of` was hit on that run on from it tangentially, at either end,
/// one after another (what the round tools take in one click): `of` first. Only edges `take`
/// accepts, convex or concave as the one they run on from.
pub fn tangent_chain(scene: &DisplayScene, of: &EdgeHit, take: &dyn Fn(&SnapEdge) -> bool) -> Vec<EdgeHit> {
    let Some(part) = scene
        .inferable_where(|(lo, hi)| of.middle.cmpge(*lo - 1.0).all() && of.middle.cmple(*hi + 1.0).all())
        .into_iter()
        .find(|(p, _, piece)| p.entity_path() == of.path && *piece == of.piece)
        .map(|(_, m, _)| m)
    else {
        return vec![of.clone()];
    };
    chain_in(&part.snaps, of, take)
}

/// The edges `ids` (record indices) of the solid `piece` of `path` draws, those drawn.
pub fn edges_of(scene: &DisplayScene, path: &EntityPath, piece: Piece, ids: &[u32]) -> Vec<EdgeHit> {
    let pieces = scene.inferable_of(path);
    let Some((place, part, _)) = pieces.iter().find(|p| p.2 == piece) else { return vec![] };
    let edges = part.snaps.edges.iter().enumerate().filter(|(_, e)| ids.contains(&e.id));
    edges.filter_map(|(i, _)| hit(path, piece, &place.transform, &part.snaps, i)).collect()
}

/// [`tangent_chain`] among the edges of `snaps`, those of the solid `of` is on.
fn chain_in(snaps: &Snaps, of: &EdgeHit, take: &dyn Fn(&SnapEdge) -> bool) -> Vec<EdgeHit> {
    let edges = &snaps.edges;
    let Some(start) = edges.iter().position(|e| e.id == of.edge) else { return vec![of.clone()] };
    if !take(&edges[start]) {
        return vec![of.clone()];
    }
    // The edges accepted and their ends, read once: walked at each hover.
    let open: Vec<(usize, Vec<DVec3>)> = edges.iter().enumerate().filter(|(_, e)| take(e)).map(|(i, e)| (i, e.curve.ends())).collect();
    let alike = |a: Join, b: Join| a == b || a == Join::Unknown || b == Join::Unknown;
    let mut chain = vec![start];
    let mut ends: Vec<(usize, DVec3)> = edges[start].curve.ends().into_iter().map(|at| (start, at)).collect();
    while let Some((from, at)) = ends.pop() {
        let Some(out) = outward(&edges[from].curve, at) else { continue };
        // The edge leaving that end the straightest, not taken yet.
        let next = open
            .iter()
            .filter(|(j, e)| e.iter().any(|e| e.distance(at) < 1e-6) && alike(edges[from].join, edges[*j].join) && !chain.contains(j))
            .filter_map(|(j, e)| Some((*j, e, -outward(&edges[*j].curve, at)?.dot(out))))
            .filter(|(.., along)| *along > RUNS_ON.cos())
            .max_by(|a, b| a.2.total_cmp(&b.2));
        if let Some((j, e, _)) = next {
            chain.push(j);
            ends.extend(e.iter().filter(|e| e.distance(at) >= 1e-6).map(|e| (j, *e)));
        }
    }
    chain.into_iter().filter_map(|i| hit(&of.path, of.piece, &of.transform, snaps, i)).collect()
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
    /// The edge nearest the cursor `px` within the aperture with something to round, and seen:
    /// nothing `hide` accepts in front of it.
    pub fn at(&self, scene: &DisplayScene, camera: &Camera, size: DVec2, px: DVec2, hide: &dyn Fn(&Owner<'_>) -> bool) -> Option<EdgeHit> {
        let ray = camera.ray(px, size);
        let screen = camera.projector(size);
        let near = self.snaps.edges.iter().enumerate().filter(|(_, e)| e.blendable());
        let near = near.filter_map(|(i, e)| Near::of(&e.curve, &self.transform, &ray, &screen, px, i)).collect();
        let i = nearest_seen(near, &|p| seen(scene, camera, size, p, hide))?;
        hit(self.path, Piece::Shape, &self.transform, self.snaps, i)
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
        chain_in(self.snaps, of, &SnapEdge::blendable)
    }
}
