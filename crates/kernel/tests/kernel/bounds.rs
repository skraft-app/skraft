//! `box_corners` and `placed_bounds`: a box's corners and its axis-aligned box once placed.

use glam::{DAffine3, DVec3};
use skraft_kernel::{box_corners, placed_bounds};

#[test]
fn corners_go_x_then_y_then_z() {
    let c = box_corners(DVec3::new(1.0, 2.0, 3.0), DVec3::new(4.0, 5.0, 6.0));
    assert_eq!(c[0], DVec3::new(1.0, 2.0, 3.0));
    assert_eq!(c[1], DVec3::new(4.0, 2.0, 3.0));
    assert_eq!(c[2], DVec3::new(1.0, 5.0, 3.0));
    assert_eq!(c[4], DVec3::new(1.0, 2.0, 6.0));
    assert_eq!(c[7], DVec3::new(4.0, 5.0, 6.0));
}

#[test]
fn a_box_turned_a_quarter_about_z_swaps_x_and_y() {
    let t = DAffine3::from_translation(DVec3::new(10.0, 0.0, 0.0)) * DAffine3::from_rotation_z(std::f64::consts::FRAC_PI_2);
    let (lo, hi) = placed_bounds(&t, DVec3::ZERO, DVec3::new(4.0, 2.0, 1.0));
    assert!(lo.distance(DVec3::new(8.0, 0.0, 0.0)) < 1e-12, "{lo}");
    assert!(hi.distance(DVec3::new(10.0, 4.0, 1.0)) < 1e-12, "{hi}");
}

#[test]
fn a_box_turned_an_eighth_grows() {
    let (lo, hi) = placed_bounds(&DAffine3::from_rotation_z(std::f64::consts::FRAC_PI_4), DVec3::splat(-1.0), DVec3::splat(1.0));
    let r = std::f64::consts::SQRT_2;
    assert!(lo.distance(DVec3::new(-r, -r, -1.0)) < 1e-12, "{lo}");
    assert!(hi.distance(DVec3::new(r, r, 1.0)) < 1e-12, "{hi}");
}
