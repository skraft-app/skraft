//! The mesh of a source solid: its faces' outer loops over its record's vertices, each turning
//! counter-clockwise about the face's outward normal, as the paneling reads them; a curved face
//! cut in facets, as OpenCutList's SketchUp mesh has them (docs/tools/paneling.md).

use std::collections::HashMap;

use glam::DVec3;
use solidcore_record::brep::{Brep as Record, Curve, Loop, OrientedFace, Shell, Surface};

use super::PanelMesh;
use super::geom::TOLERANCE;
use super::mesh::loop_normal;
use crate::Mesh;
use crate::snaps::is_planar;

/// A face's outer ring of vertices, and its holes'.
type Rings = (Vec<usize>, Vec<Vec<usize>>);

/// Why a solid is no source the paneling reads (yet).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SourceError {
    /// No face.
    Empty,
    /// A face that is not planar, by record index.
    Curved(u32),
    /// A face with an edge that is not straight, by record index.
    CurvedEdge(u32),
}

fn straight(c: &Curve) -> bool {
    match c {
        Curve::Line { .. } => true,
        Curve::Polyline { points } => points.len() == 2,
        _ => false,
    }
}

/// Of a face's `rings`, each run as stored, the outer one and its holes, turned about its outward
/// normal: the outer runs counter-clockwise about the natural normal, the holes clockwise — the
/// largest positive one along any normal the loops agree on. Used reversed by its shell
/// (`forward` false), its outward normal is against the natural one.
fn outer_and_holes(points: &[DVec3], mut rings: Vec<Vec<usize>>, forward: bool) -> Option<Rings> {
    let normals: Vec<DVec3> = rings.iter().map(|ring| loop_normal(points, ring)).collect();
    let natural: DVec3 = normals.iter().sum();
    let outer =
        (0..rings.len()).filter(|&i| normals[i].dot(natural) > 0.0).max_by(|&a, &b| normals[a].length().total_cmp(&normals[b].length()))?;
    if !forward {
        rings.iter_mut().for_each(|ring| ring.reverse());
    }
    let outer = rings.remove(outer);
    Some((outer, rings))
}

/// The outer ring of vertices of `r`'s face `of` and its holes', turning about its outward normal
/// (its holes the other way); none for a face without an outline, refused unless it is planar and
/// its edges straight. `points`, the record's vertices.
pub(crate) fn straight_face(r: &Record, of: &OrientedFace, points: &[DVec3]) -> Result<Option<Rings>, SourceError> {
    let face = &r.faces[of.face as usize];
    if face.nurbs.is_some() || !is_planar(&face.surface) {
        return Err(SourceError::Curved(of.face));
    }
    // The loops as vertex rings, each run as stored: about the surface's natural normal.
    let mut rings: Vec<Vec<usize>> = Vec::new();
    for l in &face.loops {
        let Loop::Edges { edges } = l else { continue };
        let mut ring = Vec::with_capacity(edges.len());
        for e in edges {
            let edge = &r.edges[e.edge as usize];
            if edge.nurbs.is_some() || !straight(&edge.curve) {
                return Err(SourceError::CurvedEdge(of.face));
            }
            ring.push(if e.forward { edge.vertices[0] } else { edge.vertices[1] } as usize);
        }
        if ring.len() >= 3 {
            rings.push(ring);
        }
    }
    Ok(outer_and_holes(points, rings, of.forward))
}

impl PanelMesh {
    /// The mesh of `r`'s faces, and the record face of each: every face planar, every edge
    /// straight; a face's loop its outer one, its holes apart. The points are the record's
    /// vertices, by their index.
    pub fn from_record(r: &Record) -> Result<(PanelMesh, Vec<u32>), SourceError> {
        let points: Vec<DVec3> = r.vertices.iter().map(|v| DVec3::from_array(v.point)).collect();
        let mut faces = Vec::new();
        let mut holes = Vec::new();
        let mut records = Vec::new();
        for shell in &r.shells {
            let Shell::Faces { faces: used, .. } = shell else { continue };
            for of in used {
                if records.contains(&of.face) {
                    continue;
                }
                let Some((outer, inner)) = straight_face(r, of, &points)? else { continue };
                faces.push(outer);
                holes.push(inner);
                records.push(of.face);
            }
        }
        if faces.is_empty() {
            return Err(SourceError::Empty);
        }
        Ok((PanelMesh { points, faces, holes, ..Default::default() }, records))
    }
}

/// Points merged within the tolerance, found by a grid of millimetre cells.
struct Welder {
    points: Vec<DVec3>,
    grid: HashMap<(i64, i64, i64), Vec<usize>>,
}

impl Welder {
    fn cell(p: DVec3) -> (i64, i64, i64) {
        (p.x.floor() as i64, p.y.floor() as i64, p.z.floor() as i64)
    }

    fn weld(&mut self, p: DVec3) -> usize {
        let (x, y, z) = Self::cell(p);
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if let Some(ids) = self.grid.get(&(x + dx, y + dy, z + dz))
                        && let Some(&i) = ids.iter().find(|&&i| self.points[i].distance(p) < TOLERANCE)
                    {
                        return i;
                    }
                }
            }
        }
        self.points.push(p);
        let i = self.points.len() - 1;
        self.grid.entry((x, y, z)).or_default().push(i);
        i
    }
}

/// The welded points sorted along each axis: the points near a segment are searched along the
/// axis it spans least (a facet's long side spans one axis, the grid's cells a millimetre: a box
/// of cells, walked, cost the most of a curved source's time).
struct Sorted {
    points: Vec<DVec3>,
    by: [Vec<(f64, usize)>; 3],
}

impl Sorted {
    fn new(points: Vec<DVec3>) -> Self {
        let by = std::array::from_fn(|k| {
            let mut v: Vec<(f64, usize)> = points.iter().enumerate().map(|(i, p)| (p[k], i)).collect();
            v.sort_by(|x, y| x.0.total_cmp(&y.0));
            v
        });
        Sorted { points, by }
    }

    /// The points lying strictly inside the segment `a`–`b`, from `a` on.
    fn on_segment(&self, a: usize, b: usize) -> Vec<usize> {
        let (pa, pb) = (self.points[a], self.points[b]);
        let d = pb - pa;
        let length = d.length();
        if length < TOLERANCE {
            return Vec::new();
        }
        let u = d / length;
        let (lo, hi) = (pa.min(pb) - DVec3::splat(TOLERANCE), pa.max(pb) + DVec3::splat(TOLERANCE));
        let span = hi - lo;
        let k = if span.x <= span.y && span.x <= span.z {
            0
        } else if span.y <= span.z {
            1
        } else {
            2
        };
        let by = &self.by[k];
        let from = by.partition_point(|(v, _)| *v < lo[k]);
        let mut found: Vec<(f64, usize)> = Vec::new();
        for &(v, i) in &by[from..] {
            if v > hi[k] {
                break;
            }
            if i == a || i == b {
                continue;
            }
            let p = self.points[i];
            if p.cmplt(lo).any() || p.cmpgt(hi).any() {
                continue;
            }
            let w = p - pa;
            let t = w.dot(u);
            if t > TOLERANCE && t < length - TOLERANCE && (w - u * t).length() < TOLERANCE {
                found.push((t, i));
            }
        }
        found.sort_by(|x, y| x.0.total_cmp(&y.0));
        found.into_iter().map(|(_, i)| i).collect()
    }
}

impl PanelMesh {
    /// The mesh of `r`'s faces, its curved faces cut in the facets of its display mesh
    /// `display`, and the record face of each: a planar face's outer loop runs along its curved
    /// edges as the display draws them; the points merged within the tolerance, and each edge
    /// split where another point lies on it (the display's faces are meshed each on its own).
    pub fn from_faceted(r: &Record, display: &Mesh) -> Result<(PanelMesh, Vec<u32>), SourceError> {
        let mut welder = Welder { points: Vec::new(), grid: HashMap::new() };
        let vertex_ids: Vec<usize> = r.vertices.iter().map(|v| welder.weld(DVec3::from_array(v.point))).collect();
        let at = |p: &[f32; 3]| display.point(p);
        let mut polylines: HashMap<u32, Vec<DVec3>> = HashMap::new();
        for (k, line) in display.edges.iter().enumerate() {
            if let Some(&id) = display.edge_ids.get(k) {
                polylines.insert(id, line.iter().map(at).collect());
            }
        }
        let mut faces: Vec<Vec<usize>> = Vec::new();
        let mut holes: Vec<Vec<Vec<usize>>> = Vec::new();
        let mut facets: Vec<bool> = Vec::new();
        let mut records: Vec<u32> = Vec::new();
        // The chords of circular edges, as the loops run them (split below with their edges),
        // each with its circle; another curve's are plain facets' edges.
        let mut circles: Vec<super::Circle> = Vec::new();
        let mut chords: HashMap<super::Edge, usize> = HashMap::new();
        let mut cylinders: Vec<super::Cylinder> = Vec::new();
        let mut facet_cylinders: HashMap<usize, usize> = HashMap::new();
        for shell in &r.shells {
            let Shell::Faces { faces: used, .. } = shell else { continue };
            for of in used {
                if records.contains(&of.face) {
                    continue;
                }
                let face = &r.faces[of.face as usize];
                if face.nurbs.is_none() && is_planar(&face.surface) {
                    let mut rings: Vec<Vec<usize>> = Vec::new();
                    for l in &face.loops {
                        let Loop::Edges { edges } = l else { continue };
                        let mut ring = Vec::new();
                        for e in edges {
                            let edge = &r.edges[e.edge as usize];
                            let (start, end) =
                                if e.forward { (edge.vertices[0], edge.vertices[1]) } else { (edge.vertices[1], edge.vertices[0]) };
                            let from = DVec3::from_array(r.vertices[start as usize].point);
                            ring.push(vertex_ids[start as usize]);
                            if straight(&edge.curve) && edge.nurbs.is_none() {
                                continue;
                            }
                            // A curved edge: its points between its ends, as the display draws it.
                            if let Some(line) = polylines.get(&e.edge)
                                && line.len() > 2
                            {
                                // Drawn from the edge's start to its end: run as the loop runs it.
                                let mut line = line.clone();
                                if !e.forward {
                                    line.reverse();
                                }
                                if line[line.len() - 1].distance(from) + TOLERANCE < line[0].distance(from) {
                                    line.reverse();
                                }
                                let closed = start == end;
                                let inner = &line[1..line.len() - 1];
                                let mut chain = vec![vertex_ids[start as usize]];
                                chain.extend(inner.iter().map(|p| welder.weld(*p)));
                                if closed && line[line.len() - 1].distance(line[0]) > TOLERANCE {
                                    chain.push(welder.weld(line[line.len() - 1]));
                                }
                                chain.push(vertex_ids[end as usize]);
                                if let Curve::Circle { frame, radius } = &edge.curve {
                                    circles.push(super::Circle { centre: DVec3::from_array(frame.origin), radius: *radius });
                                    let circle = circles.len() - 1;
                                    chords.extend(chain.windows(2).map(|w| (super::mesh::edge_key(w[0], w[1]), circle)));
                                }
                                ring.extend(&chain[1..chain.len() - 1]);
                            }
                        }
                        ring.dedup();
                        while ring.len() > 1 && ring.first() == ring.last() {
                            ring.pop();
                        }
                        if ring.len() >= 3 {
                            rings.push(ring);
                        }
                    }
                    let Some((outer, inner)) = outer_and_holes(&welder.points, rings, of.forward) else { continue };
                    faces.push(outer);
                    holes.push(inner);
                    facets.push(false);
                    records.push(of.face);
                } else {
                    let cylinder = match &face.surface {
                        // Its NURBS form, when it has one, is the same cylinder.
                        Surface::Cylinder { frame, radius } => {
                            let axis = DVec3::from_array(frame.x_axis).cross(DVec3::from_array(frame.y_axis)).normalize_or_zero();
                            cylinders.push(super::Cylinder { point: DVec3::from_array(frame.origin), axis, radius: *radius });
                            Some(cylinders.len() - 1)
                        }
                        _ => None,
                    };
                    // Its triangles, turned outward as the display's normals.
                    for t in 0..display.tri_face.len() {
                        if display.tri_face[t] != of.face {
                            continue;
                        }
                        let corner = |k: usize| display.indices[3 * t + k] as usize;
                        let mut ring: Vec<usize> = (0..3).map(|k| welder.weld(at(&display.positions[corner(k)]))).collect();
                        if ring[0] == ring[1] || ring[1] == ring[2] || ring[0] == ring[2] {
                            continue;
                        }
                        let outward: DVec3 = (0..3).map(|k| DVec3::from_array(display.normals[corner(k)].map(f64::from))).sum();
                        if loop_normal(&welder.points, &ring).dot(outward) < 0.0 {
                            ring.reverse();
                        }
                        if let Some(c) = cylinder {
                            facet_cylinders.insert(faces.len(), c);
                        }
                        faces.push(ring);
                        holes.push(Vec::new());
                        facets.push(true);
                        records.push(of.face);
                    }
                }
            }
        }
        if !facets.contains(&false) {
            return Err(SourceError::Empty);
        }
        // Conforming: each edge split where another point lies on it.
        let sorted = Sorted::new(welder.points);
        let mut split_chords = Vec::new();
        let mut split_ring = |ring: Vec<usize>| {
            let n = ring.len();
            let mut split = Vec::with_capacity(n);
            for i in 0..n {
                let (a, b) = (ring[i], ring[(i + 1) % n]);
                let inner = sorted.on_segment(a, b);
                if let Some(&circle) = chords.get(&super::mesh::edge_key(a, b))
                    && !inner.is_empty()
                {
                    let chain: Vec<usize> = std::iter::once(a).chain(inner.iter().copied()).chain(std::iter::once(b)).collect();
                    split_chords.extend(chain.windows(2).map(|w| (super::mesh::edge_key(w[0], w[1]), circle)));
                }
                split.push(a);
                split.extend(inner);
            }
            split
        };
        let faces = faces.into_iter().map(&mut split_ring).collect();
        let holes = holes.into_iter().map(|h| h.into_iter().map(&mut split_ring).collect()).collect();
        chords.extend(split_chords);
        Ok((PanelMesh { points: sorted.points, faces, holes, facets, circles, chords, cylinders, facet_cylinders }, records))
    }
}
