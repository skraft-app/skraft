//! Reads a solid's faces across a view as regions, and what is seen of them.

use std::borrow::Cow;
use std::collections::HashMap;

use glam::{DAffine3, DVec2, DVec3};
use solidcore_ops::body::Body;
use solidcore_ops::boolean::BooleanOp;
use solidcore_ops::prism::{RegionPlace, parallel_faces, planar_regions_boolean, region_place, segment_point};
use solidcore_record::{Loop2, Plane, Region2, Seg2, Vec3};

use super::curved::{curved, straight_cone};
use super::flat::{at, side, v};
use super::machinings::{Depth, Tool, machinings};
use super::slanted::{Height, LEAN, Laying, slanted};
use super::tiling::{Tiling, area, bounds, facets, inside, polygons, slack};
use super::{Cone, CrossBore, Level, Missed, Projection, ProjectionTask, Round, Slope};
use crate::clip::{self, Paths};
use crate::engine::guarded;
use crate::profile::Side;
use crate::{Error, Result, Solid};

const CALL: &str = "projection";
/// Levels nearer than this are one (mm).
pub(super) const LEVEL: f64 = 1e-5;
/// How near a mesh's heights are (mm).
const ROUGH: f64 = 1e-3;
/// Hidden faces of less than this in all are none (mm²).
const HIDDEN: f64 = 0.01;

fn err(message: impl std::fmt::Display) -> Error {
    Error::Kernel { call: CALL.into(), message: message.to_string() }
}

fn unclosed() -> Error {
    err("a border does not close")
}

pub(super) fn v3(a: DVec3) -> Vec3 {
    Vec3 { x: a.x, y: a.y, z: a.z }
}

/// A planar face's region laid on the view, and how high it is.
pub(super) struct Face {
    pub region: Region2,
    pub height: Height,
}

/// What is seen of a solid along the Z of a frame.
pub(super) struct Seen {
    pub top: f64,
    pub bottom: f64,
    /// The flat ones first, the highest first, then the slanted.
    pub faces: Vec<Face>,
    /// The faces turned away, those hidden from below with them.
    pub under: Paths,
    /// Faces not along the view that could not be laid on it, the cross bores' apart.
    pub other: Vec<u32>,
    pub hidden: f64,
    pub cross_bores: Vec<CrossBore>,
}

/// The plane a frame's view is laid on.
pub(super) fn view(frame: &DAffine3) -> Plane {
    Plane { origin: v3(frame.translation), x: v3(frame.matrix3.x_axis), y: v3(frame.matrix3.y_axis) }
}

pub(super) fn seen(solid: &Solid, frame: &DAffine3) -> Result<Seen> {
    if frame.matrix3.determinant() < 0.0 {
        // The solid stands mirrored: its twin, seen from a frame no longer so.
        return seen(&solid.transformed(&crate::MIRROR)?, &(crate::MIRROR * *frame));
    }
    let (body, _) = Body::from_record(solid.record(), true).map_err(err)?;
    let read = parallel_faces(&body, &view(frame)).map_err(err)?;
    let mut top = read.faces.iter().filter(|f| f.up).map(|f| f.level).fold(f64::NEG_INFINITY, f64::max);
    let mut bottom = read.faces.iter().filter(|f| !f.up).map(|f| f.level).fold(f64::INFINITY, f64::min);
    if read.other > 0 {
        // A slanted or curved face may stand past the flat ones.
        let (lo, hi) = solid.bounds_in(frame)?;
        if hi.z > top + LEVEL {
            top = hi.z;
        }
        if lo.z < bottom - LEVEL {
            bottom = lo.z;
        }
    }
    let (mut faces, mut under) = (Vec::new(), Paths::new());
    let mut add = |up: bool, region: Region2, height: Height| {
        if up {
            faces.push(Face { region, height });
        } else {
            under.extend(polygons([&region]));
        }
    };
    for f in read.faces {
        f.regions.into_iter().for_each(|r| add(f.up, r, Height::Flat(f.level)));
    }
    let (cross_bores, theirs) = cross_bores(solid, frame)?;
    let mut other = Vec::new();
    if read.other > 0 {
        let slanted = slanted(solid, frame);
        let total = slanted.all.len();
        other = slanted.empty;
        for (up, region, height) in slanted.straight {
            add(up, region, height);
        }
        for normal in slanted.directions {
            let laying = Laying::new(frame, normal);
            let Ok(read) = parallel_faces(&body, &laying.plane) else {
                // An edge the kernel cannot read exactly.
                other.extend(slanted.all.iter().filter(|(_, n)| n.dot(normal) >= 1.0 - LEAN).map(|f| f.0));
                continue;
            };
            for f in read.faces {
                for r in &f.regions {
                    let (region, height) = laying.lay(r, f.level);
                    add(f.up, region, height);
                }
            }
        }
        if read.other > total {
            let curved = curved(solid, frame, &theirs)?;
            other.extend(curved.left);
            for (up, regions, height) in curved.faces {
                regions.into_iter().for_each(|r| add(up, r, height.clone()));
            }
        }
    }
    if faces.is_empty() {
        return Err(err("no face to project turned to the view"));
    }
    let level = |f: &Face| if let Height::Flat(at) = &f.height { *at } else { f64::NEG_INFINITY };
    faces.sort_by(|a, b| level(b).total_cmp(&level(a)));
    let (faces, hidden) = uncovered(faces)?;
    Ok(Seen { top, bottom, faces, under, other, hidden, cross_bores })
}

/// The faces less what lies under a higher one, and the area hidden so. Decided on polygons; only
/// the regions really under another are cut, exactly.
fn uncovered(faces: Vec<Face>) -> Result<(Vec<Face>, f64)> {
    let paths: Vec<Paths> = faces.iter().map(|f| polygons([&f.region])).collect();
    let all: Paths = paths.iter().flatten().cloned().collect();
    if area(&all) - area(&clip::union(clip::Fill::NonZero, &all)) < HIDDEN {
        return Ok((faces, 0.0));
    }
    let boxes: Vec<_> = paths.iter().map(bounds).collect();
    let mut over: Vec<Vec<usize>> = vec![Vec::new(); faces.len()];
    for i in 0..faces.len() {
        for j in 0..i {
            let apart = boxes[j].0.cmpge(boxes[i].1).any() || boxes[j].1.cmple(boxes[i].0).any();
            if apart {
                continue;
            }
            let common = clip::intersection(clip::Fill::NonZero, &paths[i], &paths[j]);
            if area(&common) <= slack(&paths[i]).min(slack(&paths[j])) {
                continue;
            }
            // A solid's faces do not cross: the one higher at a point is so over all they share.
            let Some(p) = inside(&common) else { continue };
            if faces[j].height.over(p) >= faces[i].height.over(p) {
                over[i].push(j);
            } else {
                over[j].push(i);
            }
        }
    }
    let (mut out, mut hidden) = (Vec::new(), 0.0);
    for (i, face) in faces.iter().enumerate() {
        if over[i].is_empty() {
            out.push(Face { region: face.region.clone(), height: face.height.clone() });
            continue;
        }
        let over: Vec<Region2> = over[i].iter().map(|&j| faces[j].region.clone()).collect();
        let left = less(&face.region, &over)?;
        hidden += area(&paths[i]) - area(&polygons(&left));
        out.extend(left.into_iter().filter(|r| area(&polygons([r])) > HIDDEN).map(|region| Face { region, height: face.height.clone() }));
    }
    Ok((out, hidden))
}

/// The region less the others: exactly by SolidCore, but by polygons (to their grid, a nanometre)
/// when all is straight.
fn less(region: &Region2, others: &[Region2]) -> Result<Vec<Region2>> {
    let straight = |r: &Region2| r.loops().flat_map(|l| &l.segs).all(|s| matches!(s, Seg2::Line { .. }));
    if !straight(region) || !others.iter().all(straight) {
        return planar_regions_boolean(std::slice::from_ref(region), others, BooleanOp::Subtract, 1e-6).map_err(err);
    }
    let left = clip::difference(clip::Fill::NonZero, &polygons([region]), &polygons(others));
    if left.is_empty() {
        return Ok(vec![]);
    }
    let loops = left.iter().map(|p| {
        let p: Vec<_> = p.iter().map(|q| at((*q).into())).collect();
        Loop2 { segs: (0..p.len()).map(|i| Seg2::Line { a: p[i], b: p[(i + 1) % p.len()] }).collect() }
    });
    Tiling::sorted(loops.collect()).ok_or_else(unclosed)
}

/// A machining body's footprint, when it is a plain prism along the view.
fn tool(rank: u32, solid: &Solid, placed: &DAffine3, frame: &DAffine3) -> Result<Option<Tool>> {
    let turned;
    // A mirrored placement is no frame: the body itself is mirrored.
    let (solid, frame) = if placed.matrix3.determinant() > 0.0 {
        (solid, placed.inverse() * *frame)
    } else {
        turned = solid.transformed(placed)?;
        (&turned, *frame)
    };
    // One without a flat face turned to the view, or not read, leaves no trace of its own.
    let Ok(s) = seen(solid, &frame) else { return Ok(None) };
    if !s.other.is_empty() || s.hidden > 0.0 || s.faces.iter().any(|f| !f.height.is_flat()) {
        return Ok(None);
    }
    let regions: Vec<Region2> = s.faces.into_iter().map(|f| f.region).collect();
    let tiling = Tiling::new(&regions);
    let Some(cover) = tiling.cover(&vec![true; tiling.regions]) else { return Ok(None) };
    Ok(Some(Tool { rank, top: s.top, bottom: s.bottom, footprint: cover.into_iter().map(|c| c.region).collect() }))
}

impl Solid {
    /// This solid seen flat, and its machinings (docs/model/projection.md); `tools`, the task's
    /// machining bodies, in its order.
    ///
    /// # Errors
    /// A solid without a planar face turned to the view, or one the kernel cannot read.
    pub fn project(&self, task: &ProjectionTask, tools: &[&Solid]) -> Result<Projection> {
        guarded(CALL, || {
            let s = seen(self, &task.frame)?;
            let regions: Vec<Region2> = s.faces.iter().map(|f| f.region.clone()).collect();
            let mut tiling = Tiling::new(&regions);
            let holes = tiling.fill_holes().ok_or_else(unclosed)?;
            let thickness = s.top - s.bottom;
            let mut depths: Vec<Depth> = s.faces.iter().map(|f| depth(f, s.top)).collect();
            // A round starting at a floor, or at the top, is there: its mesh is only near.
            let flat: Vec<f64> = s.faces.iter().zip(&depths).filter(|f| f.0.height.is_flat()).map(|f| f.1.from).chain([0.0]).collect();
            for (_, d) in s.faces.iter().zip(&mut depths).filter(|f| matches!(f.0.height, Height::Round(_))) {
                if let Some(floor) = flat.iter().find(|l| (*l - d.from).abs() <= ROUGH) {
                    d.from = *floor;
                }
            }
            for hole in regions.len()..regions.len() + holes {
                // Something of the solid under it: a face not projected hides there.
                let alone: Vec<bool> = (0..tiling.regions).map(|i| i == hole).collect();
                let hole = tiling.cover(&alone).ok_or_else(unclosed)?;
                let hole = polygons(hole.iter().map(|c| &c.region));
                let through = area(&hole) > HIDDEN && area(&clip::intersection(clip::Fill::NonZero, &hole, &s.under)) <= slack(&hole);
                depths.push(if through { Depth { from: thickness, floor: true } } else { Depth { from: 0.0, floor: false } });
            }
            let through = |d: &Depth| d.floor && d.from >= thickness - LEVEL;
            let covered: Vec<bool> = depths.iter().map(|d| !through(d)).collect();
            let outline = tiling.cover(&covered).ok_or_else(unclosed)?.into_iter().map(|c| c.region).collect();

            let bodies = || -> Result<Vec<Tool>> {
                let mut out = Vec::new();
                for ((_, placed), (rank, solid)) in task.tools.iter().zip(tools.iter().enumerate()) {
                    out.extend(tool(rank as u32, solid, placed, &task.frame)?);
                }
                Ok(out)
            };
            let machinings = machinings(&tiling, &depths, thickness, s.top, task.overflow, bodies)?.ok_or_else(unclosed)?;

            let mut levels: Vec<Level> = Vec::new();
            let (mut slopes, mut cones, mut rounds) = (Vec::new(), Vec::new(), Vec::new());
            for Face { region, height } in s.faces {
                let depth = match height {
                    Height::Flat(at) => (s.top - at).max(0.0),
                    Height::Slope { at, grade } => {
                        slopes.push(Slope { region, depth: s.top - at, grade: -grade });
                        continue;
                    }
                    Height::Round(mesh) => {
                        let [low, high] = heights(&mesh);
                        let mesh = mesh.iter().map(|t| t.map(|p| p.truncate().extend(s.top - p.z))).collect();
                        rounds.push(Round { region, depths: [(s.top - high).max(0.0), s.top - low], mesh });
                        continue;
                    }
                    Height::Cone { centre, apex, rise } => {
                        cones.push(Cone { radii: reach(&region, centre), region, centre, apex: s.top - apex, grade: -rise });
                        continue;
                    }
                };
                match levels.last_mut() {
                    Some(l) if depth - l.depth <= LEVEL => l.regions.push(region),
                    _ => levels.push(Level { depth, regions: vec![region] }),
                }
            }
            let missed = Missed { faces: s.other, hidden: s.hidden };
            Ok(Projection { outline, top: s.top, thickness, levels, slopes, cones, rounds, machinings, cross_bores: s.cross_bores, missed })
        })
    }
}

/// A face's shallowest depth. A drill's tip, a cone down to its apex, is a floor: a bore's depth is
/// where its tip starts.
fn depth(f: &Face, top: f64) -> Depth {
    let corners = || facets(&f.region.outer).into_iter().map(|p| f.height.over(p.into())).fold(f64::NEG_INFINITY, f64::max);
    let (highest, floor) = match &f.height {
        &Height::Flat(at) => (at, true),
        Height::Slope { .. } => (corners(), false),
        &Height::Cone { centre, apex, rise } => {
            let [near, far] = reach(&f.region, centre);
            (apex + rise * if rise > 0.0 { far } else { near }, rise > 0.0 && near == 0.0)
        }
        Height::Round(mesh) => {
            let [low, high] = heights(mesh);
            // A bowl, its rim its highest all round: a ball-nosed bore's end, a floor as a drill's tip.
            (high, f.region.holes.is_empty() && rim(mesh) > high - 0.05 * (high - low))
        }
    };
    Depth { from: (top - highest).max(0.0), floor }
}

/// The lowest of a mesh's border: its edges on one triangle only.
fn rim(mesh: &[[DVec3; 3]]) -> f64 {
    let key = |p: DVec3| p.to_array().map(|x| (x / LEVEL).round() as i64);
    let mut edges: HashMap<_, (u32, f64)> = HashMap::new();
    for t in mesh {
        for i in 0..3 {
            let (a, b) = (t[i], t[(i + 1) % 3]);
            let (m, n) = (key(a), key(b));
            edges.entry((m.min(n), m.max(n))).or_insert((0, a.z.min(b.z))).0 += 1;
        }
    }
    edges.values().filter(|e| e.0 == 1).map(|e| e.1).fold(f64::INFINITY, f64::min)
}

/// A mesh's lowest and highest.
fn heights(mesh: &[[DVec3; 3]]) -> [f64; 2] {
    mesh.iter().flatten().fold([f64::INFINITY, f64::NEG_INFINITY], |[lo, hi], p| [lo.min(p.z), hi.max(p.z)])
}

/// The nearest and the farthest a cone's region gets from its axis.
fn reach(region: &Region2, centre: DVec2) -> [f64; 2] {
    let near = |s: &Seg2| match side(s) {
        Some(Side::Arc { c, r, .. }) if c.distance(centre) <= LEVEL => r,
        Some(s) => s.distance(centre),
        None => 0.0,
    };
    let nearest = region.loops().flat_map(|l| &l.segs).map(near).fold(f64::INFINITY, f64::min);
    let farthest = region.outer.segs.iter().map(|s| v(segment_point(s, 0.0)).distance(centre)).fold(0.0, f64::max);
    let over_apex = matches!(region_place(region, at(centre)), Ok(RegionPlace::Inside));
    [if over_apex { 0.0 } else { nearest }, farthest]
}

/// The whole round holes not along the view, in the frame, and their faces.
pub(super) fn cross_bores(solid: &Solid, frame: &DAffine3) -> Result<(Vec<CrossBore>, Vec<usize>)> {
    let inverse = frame.inverse();
    let mut record = Cow::Borrowed(solid.record());
    for (i, f) in solid.record().faces.iter().enumerate() {
        if let Some(cylinder) = straight_cone(&f.surface) {
            record.to_mut().faces[i].surface = cylinder;
        }
    }
    let found = solidcore_ops::like_features::like_features(&record).map_err(err)?;
    let (mut out, mut faces) = (Vec::new(), Vec::new());
    for f in found.into_iter().flatten().filter(|f| f.inward) {
        let axis = inverse.transform_vector3(DVec3::from_array(f.axis));
        if axis.x.hypot(axis.y) < 1e-6 {
            continue;
        }
        faces.extend(&f.faces);
        out.push(CrossBore { from: inverse.transform_point3(DVec3::from_array(f.origin)), axis, radius: f.radius, length: f.length });
    }
    Ok((out, faces))
}
