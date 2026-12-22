//! A source without its openings: what its panels are kept within, or out of
//! (docs/tools/paneling.md#beyond-its-neighbours). A panel leaves its face's holes out (its outer loop
//! only): cut by the source as it is, it would get them back.

use std::collections::HashMap;

use glam::DVec3;
use solidcore_record::brep::{Brep as Record, Curve, Edge, EdgeUseRef, Loop, OrientedFace, Region, Shell, Vertex};

use crate::Solid;
use crate::snaps::is_planar;

/// The edges of loop `l`.
fn edges_of(l: &Loop) -> impl Iterator<Item = usize> + '_ {
    let edges = match l {
        Loop::Edges { edges } => edges.as_slice(),
        Loop::Vertex { .. } => &[],
    };
    edges.iter().map(|e| e.edge as usize)
}

/// The size of the box of loop `l`: the largest is its face's outer one.
fn extent(r: &Record, l: &Loop) -> f64 {
    let mut lo = DVec3::splat(f64::MAX);
    let mut hi = DVec3::splat(f64::MIN);
    let mut add = |p: DVec3| {
        lo = lo.min(p);
        hi = hi.max(p);
    };
    for e in edges_of(l) {
        let edge = &r.edges[e];
        for v in edge.vertices {
            add(DVec3::from_array(r.vertices[v as usize].point));
        }
        // A whole circle has one vertex.
        if let Curve::Circle { frame, radius } = &edge.curve
            && edge.vertices[0] == edge.vertices[1]
        {
            let (c, x, y) = (DVec3::from_array(frame.origin), DVec3::from_array(frame.x_axis), DVec3::from_array(frame.y_axis));
            for d in [x, -x, y, -y] {
                add(c + d * *radius);
            }
        }
    }
    if lo.x > hi.x { 0.0 } else { lo.distance(hi) }
}

/// The lump of `r` that record face `face` bounds, the holes of its planar faces filled: the
/// faces met from it by their outer loops, what stands in their holes left out. A pocket's face,
/// or a boss's, is met from the hole it stands in: that hole kept, the face it is of and on.
/// None when they are not one shell's.
pub(super) fn filled(r: &Record, face: usize) -> Option<Solid> {
    lump(r, face, true)
}

/// The lump of `r` that record face `face` bounds, `fill` the holes of its planar faces or not.
pub(super) fn lump(r: &Record, face: usize, fill: bool) -> Option<Solid> {
    let used: &Vec<OrientedFace> = r.shells.iter().find_map(|s| match s {
        Shell::Faces { faces, .. } if faces.iter().any(|f| f.face as usize == face) => Some(faces),
        _ => None,
    })?;
    // Each planar face's outer loop, to fill its others; none for a face whose loops all bound it.
    let outer: Vec<Option<usize>> = r
        .faces
        .iter()
        .map(|f| {
            let flat = fill && f.nurbs.is_none() && is_planar(&f.surface);
            flat.then(|| (0..f.loops.len()).max_by(|&a, &b| extent(r, &f.loops[a]).total_cmp(&extent(r, &f.loops[b])))).flatten()
        })
        .collect();
    let bounds = |f: usize, l: usize| outer[f].is_none_or(|o| o == l);
    // The faces along each edge: by any of their loops, by one that bounds them.
    let mut around: Vec<Vec<usize>> = vec![Vec::new(); r.edges.len()];
    let mut along = around.clone();
    for (f, face) in r.faces.iter().enumerate() {
        for (l, loop_) in face.loops.iter().enumerate() {
            for e in edges_of(loop_) {
                around[e].push(f);
                if bounds(f, l) {
                    along[e].push(f);
                }
            }
        }
    }
    let mut kept = vec![false; r.faces.len()];
    kept[face] = true;
    let mut queue = vec![face];
    while let Some(f) = queue.pop() {
        for (_, l) in r.faces[f].loops.iter().enumerate().filter(|(l, _)| bounds(f, *l)) {
            for e in edges_of(l) {
                for &g in &around[e] {
                    if !std::mem::replace(&mut kept[g], true) {
                        queue.push(g);
                    }
                }
            }
        }
    }
    // A hole is kept with its walls: the one `face` is met through, or one leading round to a
    // face kept (out through a curved side).
    let mut out = Record {
        version: r.version,
        tolerance: r.tolerance,
        regions: vec![Region { shells: vec![0], void: false }, Region { shells: vec![0], void: false }],
        shells: Vec::new(),
        faces: Vec::new(),
        edges: Vec::new(),
        vertices: Vec::new(),
    };
    let mut face_at: HashMap<u32, u32> = HashMap::new();
    let mut loop_at: HashMap<(u32, u32), u32> = HashMap::new();
    for (f, face) in r.faces.iter().enumerate().filter(|(f, _)| kept[*f]) {
        face_at.insert(f as u32, out.faces.len() as u32);
        let mut face = face.clone();
        let mut loops = Vec::new();
        for (l, loop_) in face.loops.into_iter().enumerate() {
            if bounds(f, l) || edges_of(&loop_).any(|e| along[e].iter().any(|&g| kept[g])) {
                loop_at.insert((f as u32, l as u32), loops.len() as u32);
                loops.push(loop_);
            }
        }
        face.loops = loops;
        out.faces.push(face);
    }
    let mut vertex_at: HashMap<u32, u32> = HashMap::new();
    let mut vertex = |v: u32, to: &mut Vec<Vertex>| {
        *vertex_at.entry(v).or_insert_with(|| {
            to.push(r.vertices[v as usize].clone());
            to.len() as u32 - 1
        })
    };
    let mut edge_at: HashMap<u32, u32> = HashMap::new();
    for face in &mut out.faces {
        for l in &mut face.loops {
            match l {
                Loop::Vertex { vertex: v } => *v = vertex(*v, &mut out.vertices),
                Loop::Edges { edges } => {
                    for e in edges {
                        e.edge = *edge_at.entry(e.edge).or_insert_with(|| {
                            let edge = &r.edges[e.edge as usize];
                            let uses = edge
                                .uses
                                .iter()
                                .filter_map(|u| {
                                    Some(EdgeUseRef { face: *face_at.get(&u.face)?, r#loop: *loop_at.get(&(u.face, u.r#loop))?, ..*u })
                                })
                                .collect();
                            let vertices = edge.vertices.map(|v| vertex(v, &mut out.vertices));
                            out.edges.push(Edge { vertices, uses, ..edge.clone() });
                            out.edges.len() as u32 - 1
                        });
                    }
                }
            }
        }
    }
    let faces: Vec<OrientedFace> = used.iter().filter_map(|f| Some(OrientedFace { face: *face_at.get(&f.face)?, ..*f })).collect();
    if faces.len() != out.faces.len() {
        return None;
    }
    out.shells.push(Shell::Faces { faces, wires: Vec::new() });
    Some(Solid::from_record(out))
}
