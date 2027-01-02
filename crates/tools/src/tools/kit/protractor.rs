//! SketchUp's protractor, as Rotate draws it at its centre and its box's grips at a face
//! aimed at (docs/tools/inferences.md#selection-box): its radius fixed on screen, graduated
//! every 15°, in the colour of the axis it turns about.

use glam::DVec3;

use crate::draw::{Drawer, Pen};
use crate::tools::{Cx, INK};

/// The protractor's graduations, which the cursor snaps to inside it (radians), as an element turned
/// on a sheet does.
pub const SNAP_STEP: f64 = std::f64::consts::PI / 12.0;
/// Radius of the protractor, in pixels.
const PROTRACTOR_PX: f64 = 70.0;

/// A protractor's colour: that of the axis `axis` turns about, else the ink.
pub(in crate::tools) fn protractor_ink(cx: &Cx<'_>, axis: DVec3) -> [f32; 4] {
    cx.ink_along(axis, 1e-4).unwrap_or(INK)
}

/// The protractor's radius at `center`, in the world.
pub(in crate::tools) fn protractor_radius(cx: &Cx<'_>, center: DVec3) -> f64 {
    cx.camera.world_per_pixel(cx.size, center) * PROTRACTOR_PX
}

/// The protractor at `center`, its graduations starting from `u`, in its plane; over everything.
pub(in crate::tools) fn protractor(d: &mut Drawer<'_>, cx: &Cx<'_>, center: DVec3, axis: DVec3, u: DVec3, color: [f32; 4]) {
    let r = protractor_radius(cx, center);
    let v = axis.cross(u);
    const N: usize = 48;
    let circle: Vec<DVec3> = (0..N)
        .map(|i| {
            let a = i as f64 / N as f64 * std::f64::consts::TAU;
            center + (u * a.cos() + v * a.sin()) * r
        })
        .collect();
    d.pen(Pen::new(color).over()).curve(&circle, true);
    // Ticks every 15°.
    d.segments((0..24).map(|k| {
        let a = k as f64 * SNAP_STEP;
        let dir = u * a.cos() + v * a.sin();
        let inner = if k % 6 == 0 { 0.8 } else { 0.9 };
        (center + dir * r * inner, center + dir * r)
    }));
}
