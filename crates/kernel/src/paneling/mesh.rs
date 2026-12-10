//! The polyhedral mesh the paneling lines (OpenCutList's `PanelingMeshDef`): points, and faces
//! as loops of point indices, each turning counter-clockwise about its outward normal, two
//! faces sharing an edge sharing its two indices. An edge is the sorted pair of its indices.

use std::collections::HashMap;

use glam::DVec3;

use super::geom::Plane;

/// An edge: its two point indices, the smaller first.
pub type Edge = (usize, usize);

pub(super) fn edge_key(a: usize, b: usize) -> Edge {
    if a < b { (a, b) } else { (b, a) }
}

/// A face of the mesh: its outer loop, a point of its plane and its unit outward normal.
#[derive(Clone, Debug)]
pub(super) struct Face {
    pub ring: Vec<usize>,
    pub position: DVec3,
    pub normal: DVec3,
    /// A facet of a curved face: it bounds its neighbours square, never lined.
    pub facet: bool,
}

impl Face {
    pub fn plane(&self) -> Plane {
        Plane::new(self.position, self.normal)
    }
}

/// The mesh and its topology.
#[derive(Clone, Debug)]
pub(super) struct Mesh {
    pub points: Vec<DVec3>,
    pub faces: Vec<Face>,
    edge_faces: HashMap<Edge, Vec<usize>>,
    vertex_faces: HashMap<usize, Vec<usize>>,
    vertex_edges: HashMap<usize, Vec<Edge>>,
}

/// Twice the area vector of the loop (Newell), outward for a loop turning counter-clockwise.
pub(super) fn loop_normal(points: &[DVec3], ring: &[usize]) -> DVec3 {
    let mut n = DVec3::ZERO;
    for (i, &a) in ring.iter().enumerate() {
        let (p1, p2) = (points[a], points[ring[(i + 1) % ring.len()]]);
        n += DVec3::new((p1.y - p2.y) * (p1.z + p2.z), (p1.z - p2.z) * (p1.x + p2.x), (p1.x - p2.x) * (p1.y + p2.y));
    }
    n
}

impl Mesh {
    /// The mesh of `rings`, each face's normal its loop's and its position its first point
    /// unless given; a vertex's edges in the order the loops meet them.
    pub fn new(points: Vec<DVec3>, rings: Vec<Vec<usize>>, facets: &[bool]) -> Mesh {
        let faces: Vec<Face> = rings
            .into_iter()
            .enumerate()
            .map(|(i, ring)| {
                let (position, normal) = (points[ring[0]], loop_normal(&points, &ring));
                Face { ring, position, normal: normal.normalize(), facet: facets.get(i).copied().unwrap_or(false) }
            })
            .collect();
        let mut edge_faces: HashMap<Edge, Vec<usize>> = HashMap::new();
        let mut vertex_faces: HashMap<usize, Vec<usize>> = HashMap::new();
        let mut vertex_edges: HashMap<usize, Vec<Edge>> = HashMap::new();
        for (f, face) in faces.iter().enumerate() {
            let n = face.ring.len();
            for (i, &v) in face.ring.iter().enumerate() {
                let edge = edge_key(v, face.ring[(i + 1) % n]);
                edge_faces.entry(edge).or_default().push(f);
                vertex_faces.entry(v).or_default().push(f);
                for end in [edge.0, edge.1] {
                    let edges = vertex_edges.entry(end).or_default();
                    if !edges.contains(&edge) {
                        edges.push(edge);
                    }
                }
            }
        }
        Mesh { points, faces, edge_faces, vertex_faces, vertex_edges }
    }

    pub fn loop_points(&self, face: usize) -> Vec<DVec3> {
        self.faces[face].ring.iter().map(|&i| self.points[i]).collect()
    }

    pub fn face_edges(&self, face: usize) -> Vec<Edge> {
        let ring = &self.faces[face].ring;
        (0..ring.len()).map(|i| edge_key(ring[i], ring[(i + 1) % ring.len()])).collect()
    }

    pub fn edge_faces(&self, edge: Edge) -> &[usize] {
        self.edge_faces.get(&edge).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn vertex_faces(&self, vertex: usize) -> &[usize] {
        self.vertex_faces.get(&vertex).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn vertex_edges(&self, vertex: usize) -> &[Edge] {
        self.vertex_edges.get(&vertex).map(Vec::as_slice).unwrap_or(&[])
    }

    pub fn common_edge(&self, a: usize, b: usize) -> Option<Edge> {
        let edge = edge_key(a, b);
        self.edge_faces.contains_key(&edge).then_some(edge)
    }

    /// The face across `edge` from `face`.
    pub fn across(&self, edge: Edge, face: usize) -> Option<usize> {
        self.edge_faces(edge).iter().copied().find(|&f| f != face)
    }

    /// `edge` as a vector, run the way `face`'s loop runs it.
    pub fn edge_direction_in(&self, edge: Edge, face: usize) -> Option<DVec3> {
        let ring = &self.faces[face].ring;
        (0..ring.len()).find_map(|i| {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            (edge_key(a, b) == edge).then(|| self.points[b] - self.points[a])
        })
    }
}
