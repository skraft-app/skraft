//! A drag that takes what it passes over (Erase's, « Mesurer une surface »'s).

use glam::DVec2;

/// The distance (pixels) between the points a drag is sampled at, so that a quick stroke
/// misses nothing between two cursor positions.
const SWEEP_STEP_PX: f64 = 4.0;

/// The points a drag going from `from` to `to` passes over, `to` the last, `from` left out.
pub(in crate::tools) fn swept(from: DVec2, to: DVec2) -> impl Iterator<Item = DVec2> {
    let steps = ((to - from).length() / SWEEP_STEP_PX).ceil().max(1.0) as usize;
    (1..=steps).map(move |k| from.lerp(to, k as f64 / steps as f64))
}
