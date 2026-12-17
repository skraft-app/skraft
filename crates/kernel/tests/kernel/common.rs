//! What the kernel's tests share: the boards they start from, the volume of a display mesh.

use glam::{DVec2, DVec3};
use skraft_kernel::profile::{self, Corner};
use skraft_kernel::{Primitive, Solid};

/// Volume enclosed by the display mesh, positive when its triangles face outwards.
pub fn mesh_volume(s: &Solid) -> f64 {
    let m = s.mesh().unwrap();
    let p = |i: u32| DVec3::from_array(m.positions[i as usize].map(f64::from)) + m.origin;
    m.indices.chunks(3).map(|t| p(t[0]).dot(p(t[1]).cross(p(t[2])))).sum::<f64>() / 6.0
}

/// The rectangle `l × w` from the origin, counter-clockwise.
pub fn rectangle(l: f64, w: f64) -> Vec<Corner> {
    profile::polygon(&[DVec2::ZERO, DVec2::new(l, 0.0), DVec2::new(l, w), DVec2::new(0.0, w)])
}

/// A rectangle's prism `l × w × t` from the origin, its sides' ids 1..4 from its corner at the
/// origin: 1 along y = 0, 2 along x = l, 3 along y = w, 4 along x = 0.
pub fn board(l: f64, w: f64, t: f64) -> Primitive {
    let mut p = rectangle(l, w);
    profile::settle_ids(&mut p);
    Primitive::Prism { origin: DVec3::ZERO, profile: p, height: t }
}

/// A board 600 × 300 × 18 from the origin, as a box.
pub fn board_box() -> Solid {
    Solid::new_box(DVec3::ZERO, DVec3::new(600.0, 300.0, 18.0)).unwrap()
}
