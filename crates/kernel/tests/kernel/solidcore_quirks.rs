//! SolidCore's known bugs, reproduced on SolidCore itself — **without** our workarounds. Each
//! test asserts that the bug is **still there**: when one fails after a SolidCore upgrade, the
//! bug is fixed upstream; drop its workaround, then the test.
//!
//! Checked at: tangency-labs/solidcore `fdb6fe1` (2026-12-06), the `rev` pinned
//! in the workspace's Cargo.toml. Update this line with each upgrade.
//!
//! That our results are right in spite of them is checked elsewhere (`engine.rs`'s tests,
//! `part_model.rs`).
//!
//! `cargo nextest run --workspace solidcore_quirks`

use glam::{DAffine3, DVec3};
use solidcore::topology::brep::mirror::transform_matrix;
use solidcore::{Brep, Kernel, KernelOptions};

fn kernel() -> Kernel {
    Kernel::new(&KernelOptions::default())
}

/// SolidCore's matrix convention: row vectors, translation in row 3.
fn row_major(t: &DAffine3) -> [[f64; 4]; 4] {
    let (x, y, z, w) = (t.matrix3.x_axis, t.matrix3.y_axis, t.matrix3.z_axis, t.translation);
    [[x.x, x.y, x.z, 0.0], [y.x, y.y, y.z, 0.0], [z.x, z.y, z.z, 0.0], [w.x, w.y, w.z, 1.0]]
}

fn transformed(k: &mut Kernel, mut b: Brep, t: &DAffine3) -> Brep {
    transform_matrix(k, &mut b, &row_major(t), false).expect("transform");
    b
}

/// **A turn undone by glam's `inverse()` cannot be written back on a filleted prism.** A
/// prism with fillets turned about Z and shifted far from the origin, then moved by
/// `DAffine3::inverse` of that placement: writing the result fails ("a conic's NURBS is off its
/// own frame and radii"). The same move as the transposed turn (the exact inverse) passes.
///
/// No workaround: the stretch's random test (`stretch_fuzz.rs`) measures in the frame stretched
/// rather than moving the result back.
#[test]
fn a_turn_undone_by_its_computed_inverse_refuses_a_fillet() {
    use glam::{DMat3, DVec2};
    use skraft_kernel::{Solid, profile};
    let (l, w, t) = (44.414383655095705, 125.81405566145175, 11.185254487771697);
    let corners = profile::polygon(&[DVec2::ZERO, DVec2::new(l, 0.0), DVec2::new(l, w), DVec2::new(0.0, w)]);
    let prism = Solid::new_prism(DVec3::ZERO, &profile::with_fillets(&corners, 3.8112282029142546), t).unwrap();
    let turn = DMat3::from_cols(
        DVec3::new(0.09942102223787042, 0.9950454564175333, 0.0),
        DVec3::new(-0.9950454564175333, 0.09942102223787042, 0.0),
        DVec3::Z,
    );
    let place = DAffine3::from_mat3_translation(turn, DVec3::new(432.5136528931441, 516.3013073979525, -678.8423399687913));
    let placed = prism.transformed(&place).unwrap();
    let back = |t: &DAffine3| {
        let mut k = kernel();
        let b = solidcore_convert::brep::to_kernel_body(&mut k, placed.record(), true).unwrap();
        let mut b = transformed(&mut k, b, t);
        solidcore_convert::brep::to_record(&mut k, &mut b).map(|_| ())
    };
    let exact = DAffine3::from_mat3_translation(turn.transpose(), -(turn.transpose() * place.translation));
    assert!(back(&exact).is_ok(), "the exact inverse is written back");
    assert!(
        back(&place.inverse()).is_err_and(|e| e.to_string().contains("off its own frame")),
        "fixed upstream? the computed inverse is written back: drop this test"
    );
}
