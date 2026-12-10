//! « Panneauter »'s panels (docs/tools/paneling.md, docs/decisions/0078-generators-parts-made-from-a-source.md
//! point 30): OpenCutList's `CommonPanelingComputeWorker` ported — its algorithm, with Skraft's
//! thresholds in millimetres (`geom`).
//!
//! The source is a polyhedral mesh (its planar faces' outer loops); each face picked, in order,
//! gives a panel between its plane and that plane offset by the thickness, bounded by one plane
//! per edge of its face — the bisector for a mitre; for a flat joint, the neighbour's plane
//! offset by the thickness when the neighbour comes earlier (this panel butts against it), else
//! the neighbour's plane (it runs through) —, faces meeting it at a vertex only bounding it
//! too, reflex corners and joints that disagree settled by the zones a panel gives up. A panel
//! comes out as its sections on the two levels and its sides, made a [`Polyhedron`].

mod compute;
mod congruent;
#[cfg(feature = "engine")]
mod engine;
mod geom;
mod mesh;
mod named;
mod sides;
mod source;

use std::collections::HashMap;

use glam::{DAffine3, DMat3, DVec3};
use serde::{Deserialize, Serialize};

use crate::{PolyFace, Polyhedron};

pub use mesh::Edge;
pub use named::{PANEL_LEVEL, PANEL_SOURCE, PANEL_ZONE, PanelMade, PanelTask, source_tags};
pub use source::SourceError;

/// The joint along an edge between two panels.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Joint {
    /// The earlier panel runs through, the later butts against it.
    Flat,
    /// Both cut along the bisector.
    Mitre,
}

/// A closed polyhedral source (mm): points, and each face's outer loop turning counter-clockwise
/// about its outward normal, two faces sharing an edge sharing its two points. A curved face of
/// the solid is cut in facets, as OpenCutList's SketchUp mesh has them: they bound their
/// neighbours, never lined.
#[derive(Clone, Debug, Default)]
pub struct PanelMesh {
    pub points: Vec<DVec3>,
    pub faces: Vec<Vec<usize>>,
    /// Which faces are facets of a curved face (empty: none).
    pub facets: Vec<bool>,
}

impl PanelMesh {
    /// Is face `f` a facet of a curved face?
    pub fn is_facet(&self, f: usize) -> bool {
        self.facets.get(f).copied().unwrap_or(false)
    }
}

impl PanelMesh {
    /// The edge between faces `a` and `b`, if they share one.
    pub fn edge_between(&self, a: usize, b: usize) -> Option<Edge> {
        self.edges_between(a, b).into_iter().next()
    }

    /// The edges between faces `a` and `b`: several where a point splits their edge.
    pub fn edges_between(&self, a: usize, b: usize) -> Vec<Edge> {
        let eb = self.ring_edges(b);
        self.ring_edges(a).into_iter().filter(|e| eb.contains(e)).collect()
    }

    /// The edges of face `f`'s loop, in its order.
    pub fn ring_edges(&self, f: usize) -> Vec<Edge> {
        let ring = &self.faces[f];
        (0..ring.len()).map(|i| mesh::edge_key(ring[i], ring[(i + 1) % ring.len()])).collect()
    }

    fn mesh(&self) -> mesh::Mesh {
        mesh::Mesh::new(self.points.clone(), self.faces.clone(), &self.facets)
    }
}

/// What to panel and how.
#[derive(Clone, Debug)]
pub struct Paneling {
    /// The faces, in the order of the panels: with a flat joint, the earlier runs through.
    pub faces: Vec<usize>,
    /// Signed (mm): outward along the faces' normals when positive, inward when negative.
    pub thickness: f64,
    pub joint: Joint,
    /// The edges whose joint is not `joint`.
    pub joints: HashMap<Edge, Joint>,
}

/// What a face of a panel is, for its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PanelFace {
    /// On the face it lines.
    Ground,
    /// Across, at the thickness.
    Up,
    /// A side, made on the plane a face of the source gives (the face across an edge, or met
    /// at a vertex), or on a zone given up (`None`).
    Side(Option<usize>),
}

/// One panel (mm, the source's space).
#[derive(Clone, Debug)]
pub struct Panel {
    /// The face of the source it lines.
    pub face: usize,
    /// Its faces, each a polygon and what it is.
    pub faces: Vec<(Vec<DVec3>, PanelFace)>,
    /// Its axes, OpenCutList's: blue on the outward normal of the face it lines, red along that
    /// face's longest outer edge (run as its loop runs), the origin at the face's centroid.
    pub frame: DAffine3,
    /// The centroid of its front face's corners: the one outside the source (on the face it
    /// lines when inward, across when outward).
    pub front: DVec3,
}

/// The panels of `paneling` over `mesh`, in its order; a face giving no panel (nothing left of
/// it) is left out.
pub fn panels(mesh: &PanelMesh, paneling: &Paneling) -> Vec<Panel> {
    let m = mesh.mesh();
    let worker = compute::Worker {
        mesh: &m,
        faces: paneling.faces.clone(),
        thickness: paneling.thickness,
        joints: &paneling.joints,
        default_joint: paneling.joint,
    };
    worker
        .run()
        .into_iter()
        .map(|p| {
            let mut faces: Vec<(Vec<DVec3>, PanelFace)> = Vec::new();
            faces.extend(p.ground.iter().map(|g| (g.clone(), PanelFace::Ground)));
            faces.extend(p.up.iter().map(|u| (u.clone(), PanelFace::Up)));
            for side in &p.sides {
                let source = p.side_planes.iter().find(|(plane, _)| side.iter().all(|q| geom::on_plane(*q, plane))).and_then(|(_, s)| *s);
                faces.push((side.clone(), PanelFace::Side(source)));
            }
            let level = if paneling.thickness > 0.0 { &p.up } else { &p.ground };
            let corners: Vec<DVec3> = level.iter().flatten().copied().collect();
            let front = corners.iter().copied().sum::<DVec3>() / corners.len().max(1) as f64;
            Panel { face: p.face, faces, frame: frame_of(&m, p.face), front }
        })
        .collect()
}

/// The axes of the panel lining `face`: blue on its outward normal, red along its longest edge,
/// the origin at its centroid.
fn frame_of(m: &mesh::Mesh, face: usize) -> DAffine3 {
    let f = &m.faces[face];
    let ring = m.loop_points(face);
    let n = ring.len();
    let longest = (0..n).max_by(|&a, &b| ring[a].distance(ring[(a + 1) % n]).total_cmp(&ring[b].distance(ring[(b + 1) % n]))).unwrap_or(0);
    let z = f.normal;
    let along = ring[(longest + 1) % n] - ring[longest];
    let x = (along - z * along.dot(z)).normalize();
    let y = z.cross(x);
    // The area centroid, from a fan about the first corner.
    let (mut sum, mut area) = (DVec3::ZERO, 0.0);
    for k in 1..n.saturating_sub(1) {
        let a = (ring[k] - ring[0]).cross(ring[k + 1] - ring[0]).dot(z) / 2.0;
        sum += (ring[0] + ring[k] + ring[k + 1]) / 3.0 * a;
        area += a;
    }
    let origin = if area.abs() > geom::AREA_NIL { sum / area } else { ring.iter().copied().sum::<DVec3>() / n as f64 };
    DAffine3::from_mat3_translation(DMat3::from_cols(x, y, z), origin)
}

impl Panel {
    /// Its faces as triangles, each turning as its polygon (a preview draws them; concave ones
    /// too).
    pub fn triangles(&self) -> Vec<[DVec3; 3]> {
        let mut out = Vec::new();
        for (polygon, _) in &self.faces {
            let n = polygon.len();
            if n < 3 {
                continue;
            }
            if n == 3 {
                out.push([polygon[0], polygon[1], polygon[2]]);
                continue;
            }
            let ids: Vec<u32> = (0..n as u32).collect();
            let normal = newell(polygon, &ids);
            if normal.length() < 1e-12 {
                continue;
            }
            let frame = geom::Frame::of(&geom::Plane::new(polygon[0], normal));
            let path: clipper2_rust::PathD = polygon
                .iter()
                .map(|p| {
                    let l = frame.local(*p);
                    clipper2_rust::Point::new(l.x, l.y)
                })
                .collect();
            let mut solution = clipper2_rust::PathsD::new();
            if clipper2_rust::triangulate_d(&vec![path], 4, &mut solution, false) != clipper2_rust::TriangulateResult::Success {
                continue;
            }
            for t in solution.iter().filter(|t| t.len() == 3) {
                let p = |k: usize| frame.world(DVec3::new(t[k].x, t[k].y, 0.0));
                // Turning as the polygon: about its normal.
                let tri = [p(0), p(1), p(2)];
                if (tri[1] - tri[0]).cross(tri[2] - tri[0]).dot(normal) < 0.0 {
                    out.push([tri[0], tri[2], tri[1]]);
                } else {
                    out.push(tri);
                }
            }
        }
        out
    }

    /// The panel as planar faces over shared vertices: its corners merged within SketchUp's
    /// tolerance, each edge split where another corner lies on it (a conforming soup), the
    /// normals by Newell (turned by [`Polyhedron::oriented`]). With each face, what it is.
    pub fn polyhedron(&self) -> (Polyhedron, Vec<PanelFace>) {
        let tolerance = geom::TOLERANCE;
        let mut corners: Vec<DVec3> = Vec::new();
        let mut id = |p: DVec3| -> u32 {
            match corners.iter().position(|c| c.distance(p) < tolerance) {
                Some(i) => i as u32,
                None => {
                    corners.push(p);
                    (corners.len() - 1) as u32
                }
            }
        };
        let mut rings: Vec<(Vec<u32>, PanelFace)> = Vec::new();
        for (polygon, what) in &self.faces {
            let mut ring: Vec<u32> = polygon.iter().map(|p| id(*p)).collect();
            ring.dedup();
            while ring.len() > 1 && ring.first() == ring.last() {
                ring.pop();
            }
            rings.push((ring, *what));
        }
        let on_segment = |c: DVec3, a: DVec3, b: DVec3| {
            let d = b - a;
            if d.length() < 1e-12 {
                return false;
            }
            let u = d.normalize();
            let v = c - a;
            (v - u * v.dot(u)).length() < tolerance && (c - a).dot(b - c) > 0.0
        };
        let mut faces = Vec::new();
        let mut kinds = Vec::new();
        for (ring, what) in rings {
            let mut split: Vec<u32> = Vec::new();
            for (i, &a) in ring.iter().enumerate() {
                let b = ring[(i + 1) % ring.len()];
                let (pa, pb) = (corners[a as usize], corners[b as usize]);
                split.push(a);
                let mut inner: Vec<u32> =
                    (0..corners.len() as u32).filter(|&c| c != a && c != b && on_segment(corners[c as usize], pa, pb)).collect();
                inner.sort_by(|x, y| pa.distance(corners[*x as usize]).total_cmp(&pa.distance(corners[*y as usize])));
                split.extend(inner);
            }
            if split.len() < 3 {
                continue;
            }
            let normal = newell(&corners, &split);
            faces.push(PolyFace { normal, loops: vec![split] });
            kinds.push(what);
        }
        (Polyhedron { vertices: corners, faces }, kinds)
    }
}

fn newell(points: &[DVec3], ring: &[u32]) -> DVec3 {
    let mut n = DVec3::ZERO;
    for (i, &a) in ring.iter().enumerate() {
        let (p1, p2) = (points[a as usize], points[ring[(i + 1) % ring.len()] as usize]);
        n += DVec3::new((p1.y - p2.y) * (p1.z + p2.z), (p1.z - p2.z) * (p1.x + p2.x), (p1.x - p2.x) * (p1.y + p2.y));
    }
    n
}

#[cfg(test)]
mod tests;
