//! Reads a solid's faces across a view as regions, and what is seen of them.

use glam::{DAffine3, DVec3};
use solidcore_ops::body::Body;
use solidcore_ops::boolean::BooleanOp;
use solidcore_ops::prism::{parallel_faces, planar_regions_boolean};
use solidcore_record::{Loop2, Plane, Region2, Seg2, Vec3};

use super::machinings::{Depth, Tool, machinings};
use super::slanted::{Height, Laying, slanted};
use super::tiling::{Tiling, area, at, bounds, centroid, facets, polygons, slack};
use super::{CrossBore, Level, Missed, Projection, ProjectionTask, Slope};
use crate::clip::{self, Paths};
use crate::engine::guarded;
use crate::{Error, Result, Solid};

const CALL: &str = "projection";
/// Levels nearer than this are one (mm).
pub(super) const LEVEL: f64 = 1e-5;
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
    /// Faces neither planar nor along the view.
    pub other: usize,
    pub hidden: f64,
}

pub(super) fn seen(solid: &Solid, frame: &DAffine3) -> Result<Seen> {
    let plane = Plane { origin: v3(frame.translation), x: v3(frame.matrix3.x_axis), y: v3(frame.matrix3.y_axis) };
    let (body, _) = Body::from_record(solid.record(), true).map_err(err)?;
    let read = parallel_faces(&body, &plane).map_err(err)?;
    let mut other = read.other;
    let mut top = read.faces.iter().filter(|f| f.up).map(|f| f.level).fold(f64::NEG_INFINITY, f64::max);
    let mut bottom = read.faces.iter().filter(|f| !f.up).map(|f| f.level).fold(f64::INFINITY, f64::min);
    if other > 0 {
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
        f.regions.into_iter().for_each(|r| add(f.up, r, Height::flat(f.level)));
    }
    if other > 0 {
        let slanted = slanted(solid, frame);
        other = other.saturating_sub(slanted.straight.len());
        for (up, region, height) in slanted.straight {
            add(up, region, height);
        }
        for normal in slanted.directions {
            let laying = Laying::new(frame, normal);
            // A face whose edges the kernel cannot read exactly stays among the others.
            let Ok(read) = parallel_faces(&body, &laying.plane) else { continue };
            other = other.saturating_sub(read.faces.len());
            for f in read.faces {
                for r in &f.regions {
                    let (region, height) = laying.lay(r, f.level);
                    add(f.up, region, height);
                }
            }
        }
    }
    if faces.is_empty() {
        return Err(err("no planar face turned to the view"));
    }
    faces.sort_by(|a, b| b.height.is_flat().cmp(&a.height.is_flat()).then(b.height.at.total_cmp(&a.height.at)));
    let (faces, hidden) = uncovered(faces)?;
    Ok(Seen { top, bottom, faces, under, other, hidden })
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
            // A solid's faces do not cross: the one higher at a point between them all is so over
            // all they share, and their heights being affine, the centroid is as good as one.
            let p = centroid(&common);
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
            out.push(Face { region: face.region.clone(), height: face.height });
            continue;
        }
        let over: Vec<Region2> = over[i].iter().map(|&j| faces[j].region.clone()).collect();
        let left = less(&face.region, &over)?;
        hidden += area(&paths[i]) - area(&polygons(&left));
        out.extend(left.into_iter().filter(|r| area(&polygons([r])) > HIDDEN).map(|region| Face { region, height: face.height }));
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
    // One tile of all its loops: its cover sorts them into regions.
    let mut loops = left.iter().map(|p| {
        let p: Vec<_> = p.iter().map(|q| at((*q).into())).collect();
        Loop2 { segs: (0..p.len()).map(|i| Seg2::Line { a: p[i], b: p[(i + 1) % p.len()] }).collect() }
    });
    let all = Region2 { outer: loops.next().unwrap_or_default(), holes: loops.collect() };
    Ok(Tiling::new(&[all]).cover(&[true]).ok_or_else(unclosed)?.into_iter().map(|c| c.region).collect())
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
    let s = seen(solid, &frame)?;
    if s.other > 0 || s.hidden > 0.0 || s.faces.iter().any(|f| !f.height.is_flat()) {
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
            for hole in regions.len()..regions.len() + holes {
                // Something of the solid under it: a face not projected hides there.
                let alone: Vec<bool> = (0..tiling.regions).map(|i| i == hole).collect();
                let hole = tiling.cover(&alone).ok_or_else(unclosed)?;
                let hole = polygons(hole.iter().map(|c| &c.region));
                let through = area(&clip::intersection(clip::Fill::NonZero, &hole, &s.under)) <= slack(&hole);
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
            let mut slopes = Vec::new();
            for Face { region, height } in s.faces {
                if !height.is_flat() {
                    slopes.push(Slope { region, depth: s.top - height.at, grade: -height.grade });
                    continue;
                }
                let depth = (s.top - height.at).max(0.0);
                match levels.last_mut() {
                    Some(l) if depth - l.depth <= LEVEL => l.regions.push(region),
                    _ => levels.push(Level { depth, regions: vec![region] }),
                }
            }
            let (cross_bores, theirs) = cross_bores(self, &task.frame)?;
            let missed = Missed { faces: s.other.saturating_sub(theirs) as u32, hidden: s.hidden };
            Ok(Projection { outline, thickness, levels, slopes, machinings, cross_bores, missed })
        })
    }
}

fn depth(f: &Face, top: f64) -> Depth {
    let highest = if f.height.is_flat() {
        f.height.at
    } else {
        facets(&f.region.outer).iter().map(|p| f.height.over((*p).into())).fold(f64::NEG_INFINITY, f64::max)
    };
    Depth { from: (top - highest).max(0.0), floor: f.height.is_flat() }
}

/// The whole round holes not along the view, in the frame, and how many faces they have.
fn cross_bores(solid: &Solid, frame: &DAffine3) -> Result<(Vec<CrossBore>, usize)> {
    let inverse = frame.inverse();
    let found = solidcore_ops::like_features::like_features(solid.record()).map_err(err)?;
    let (mut out, mut faces) = (Vec::new(), 0);
    for f in found.into_iter().flatten().filter(|f| f.inward) {
        let axis = inverse.transform_vector3(DVec3::from_array(f.axis));
        if axis.x.hypot(axis.y) < 1e-6 {
            continue;
        }
        faces += f.faces.len();
        out.push(CrossBore { from: inverse.transform_point3(DVec3::from_array(f.origin)), axis, radius: f.radius, length: f.length });
    }
    Ok((out, faces))
}
