//! Reads a solid's faces across a view as regions, and what is seen of them.

use glam::{DAffine3, DVec3};
use solidcore_ops::body::Body;
use solidcore_ops::boolean::BooleanOp;
use solidcore_ops::prism::{parallel_faces, planar_regions_boolean};
use solidcore_record::{Plane, Region2, Vec3};

use super::machinings::{Tool, machinings};
use super::tiling::{Tiling, area, bounds, polygons, slack};
use super::{CrossBore, Level, Missed, Projection, ProjectionTask};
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

/// What is seen of a solid along the Z of a frame: the regions at each level.
pub(super) struct Seen {
    pub top: f64,
    pub bottom: f64,
    /// Each region with its level, the highest first.
    pub regions: Vec<(f64, Region2)>,
    /// Faces neither across the view nor along it.
    pub other: usize,
    pub hidden: f64,
}

pub(super) fn seen(solid: &Solid, frame: &DAffine3) -> Result<Seen> {
    let v = |a: DVec3| Vec3 { x: a.x, y: a.y, z: a.z };
    let plane = Plane { origin: v(frame.translation), x: v(frame.matrix3.x_axis), y: v(frame.matrix3.y_axis) };
    let (body, _) = Body::from_record(solid.record(), true).map_err(err)?;
    let read = parallel_faces(&body, &plane).map_err(err)?;
    let top = read.faces.iter().filter(|f| f.up).map(|f| f.level).fold(f64::NEG_INFINITY, f64::max);
    let bottom = read.faces.iter().filter(|f| !f.up).map(|f| f.level).fold(f64::INFINITY, f64::min);
    if !(top - bottom).is_finite() {
        return Err(err("no flat face across the view"));
    }
    let mut faces: Vec<(f64, Region2)> =
        read.faces.into_iter().filter(|f| f.up).flat_map(|f| f.regions.into_iter().map(move |r| (f.level, r))).collect();
    faces.sort_by(|a, b| b.0.total_cmp(&a.0));
    let (regions, hidden) = uncovered(faces)?;
    Ok(Seen { top, bottom, regions, other: read.other, hidden })
}

/// The regions less what lies under a higher one, and the area hidden so. Decided on polygons;
/// only the regions really under another are cut, exactly.
fn uncovered(faces: Vec<(f64, Region2)>) -> Result<(Vec<(f64, Region2)>, f64)> {
    let paths: Vec<Paths> = faces.iter().map(|f| polygons([&f.1])).collect();
    let all: Paths = paths.iter().flatten().cloned().collect();
    if area(&all) - area(&clip::union(clip::Fill::NonZero, &all)) < HIDDEN {
        return Ok((faces, 0.0));
    }
    let boxes: Vec<_> = paths.iter().map(bounds).collect();
    let (mut out, mut hidden) = (Vec::new(), 0.0);
    for (i, (level, region)) in faces.iter().enumerate() {
        let mut over: Vec<Region2> = Vec::new();
        for j in 0..i {
            let apart = boxes[j].0.cmpge(boxes[i].1).any() || boxes[j].1.cmple(boxes[i].0).any();
            if apart {
                continue;
            }
            let common = area(&clip::intersection(clip::Fill::NonZero, &paths[i], &paths[j]));
            if common > slack(&paths[i]).min(slack(&paths[j])) {
                over.push(faces[j].1.clone());
            }
        }
        if over.is_empty() {
            out.push((*level, region.clone()));
            continue;
        }
        let left = planar_regions_boolean(std::slice::from_ref(region), &over, BooleanOp::Subtract, 1e-6).map_err(err)?;
        let kept = polygons(&left);
        hidden += area(&paths[i]) - area(&kept);
        out.extend(left.into_iter().filter(|r| area(&polygons([r])) > HIDDEN).map(|r| (*level, r)));
    }
    Ok((out, hidden))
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
    if s.other > 0 || s.hidden > 0.0 {
        return Ok(None);
    }
    let regions: Vec<Region2> = s.regions.into_iter().map(|r| r.1).collect();
    let tiling = Tiling::new(&regions);
    let Some(cover) = tiling.cover(&vec![true; tiling.regions]) else { return Ok(None) };
    Ok(Some(Tool { rank, top: s.top, bottom: s.bottom, footprint: cover.into_iter().map(|c| c.region).collect() }))
}

impl Solid {
    /// This solid seen flat, and its machinings (docs/model/projection.md); `tools`, the task's
    /// machining bodies, in its order.
    ///
    /// # Errors
    /// A solid without a flat face across the view, or one the kernel cannot read.
    pub fn project(&self, task: &ProjectionTask, tools: &[&Solid]) -> Result<Projection> {
        guarded(CALL, || {
            let s = seen(self, &task.frame)?;
            let regions: Vec<Region2> = s.regions.iter().map(|r| r.1.clone()).collect();
            let mut tiling = Tiling::new(&regions);
            let outline = tiling.cover(&vec![true; tiling.regions]).ok_or_else(unclosed)?.into_iter().map(|c| c.region).collect();
            let holes = tiling.fill_holes().ok_or_else(unclosed)?;
            let thickness = s.top - s.bottom;
            let mut depths: Vec<f64> = s.regions.iter().map(|r| (s.top - r.0).max(0.0)).collect();
            depths.extend(std::iter::repeat_n(thickness, holes));

            let bodies = || -> Result<Vec<Tool>> {
                let mut out = Vec::new();
                for ((_, placed), (rank, solid)) in task.tools.iter().zip(tools.iter().enumerate()) {
                    out.extend(tool(rank as u32, solid, placed, &task.frame)?);
                }
                Ok(out)
            };
            let machinings = machinings(&tiling, &depths, thickness, s.top, task.overflow, bodies)?.ok_or_else(unclosed)?;

            let mut levels: Vec<Level> = Vec::new();
            for (level, region) in s.regions {
                let depth = (s.top - level).max(0.0);
                match levels.last_mut() {
                    Some(l) if depth - l.depth <= LEVEL => l.regions.push(region),
                    _ => levels.push(Level { depth, regions: vec![region] }),
                }
            }
            let (cross_bores, theirs) = cross_bores(self, &task.frame)?;
            let missed = Missed { faces: s.other.saturating_sub(theirs) as u32, hidden: s.hidden };
            Ok(Projection { outline, thickness, levels, machinings, cross_bores, missed })
        })
    }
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
