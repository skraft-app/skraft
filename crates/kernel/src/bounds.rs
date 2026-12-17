//! Axis-aligned boxes: their corners, and a box placed by a transform.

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
