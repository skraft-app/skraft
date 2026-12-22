//! Axis-aligned boxes: their corners, a box placed by a transform, and positions welded by
//! their place in a cloud of points.

use glam::{DAffine3, DVec3};

/// The eight corners of the box `lo..hi`: bit 0 of the index picks x, bit 1 y, bit 2 z, `lo`'s
/// coordinate when the bit is clear, `hi`'s when it is set.
pub fn box_corners(lo: DVec3, hi: DVec3) -> [DVec3; 8] {
    std::array::from_fn(|i| {
        DVec3::new(if i & 1 == 0 { lo.x } else { hi.x }, if i & 2 == 0 { lo.y } else { hi.y }, if i & 4 == 0 { lo.z } else { hi.z })
    })
}

/// The axis-aligned box of the box `lo..hi` placed by `t`: the bounds of its corners placed.
pub fn placed_bounds(t: &DAffine3, lo: DVec3, hi: DVec3) -> (DVec3, DVec3) {
    box_corners(lo, hi)
        .into_iter()
        .map(|c| t.transform_point3(c))
        .fold((DVec3::INFINITY, DVec3::NEG_INFINITY), |(a, b), p| (a.min(p), b.max(p)))
}

/// A key welding the points of a cloud by position: each coordinate rounded to `fraction` of the
/// cloud's extent (its largest coordinate's size), so that one point computed twice — a mesh's
/// vertex split along an edge, an edge's point and the vertices on it — gets one key whatever
/// the cloud's scale.
#[derive(Clone, Copy, Debug)]
pub struct PositionKey {
    step: f64,
}

impl PositionKey {
    pub fn of_cloud(points: impl IntoIterator<Item = [f64; 3]>, fraction: f64) -> Self {
        let extent = points.into_iter().fold(0f64, |e, p| e.max(p[0].abs()).max(p[1].abs()).max(p[2].abs())).max(1e-6);
        PositionKey { step: fraction * extent }
    }

    pub fn key(&self, p: [f64; 3]) -> [i64; 3] {
        p.map(|c| (c / self.step).round() as i64)
    }
}
