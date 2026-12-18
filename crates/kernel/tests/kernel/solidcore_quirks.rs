//! SolidCore's known bugs, reproduced on SolidCore itself — **without** our workarounds. Each
//! test asserts that the bug is **still there**: when one fails after a SolidCore upgrade, the
//! bug is fixed upstream; drop its workaround, then the test.
//!
//! Checked at: tangency-labs/solidcore `4e4a075` (2026-12-15), the `rev` pinned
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

/// A face's names, joined where faces merge or one lies on another: as the kernel's own tags
/// do (`node.rs`), the smallest attribute showing the bug.
#[derive(Clone, Debug, PartialEq)]
struct Names(std::collections::BTreeSet<u32>);

const NAMES: u64 = solidcore::geom::attribute::ids::USER_1 + 7;

fn join(
    view: &solidcore::geom::attribute::AttributeView<'_>,
    x: solidcore::geom::attribute::ObjectKey,
    names: &Names,
) -> Vec<solidcore::geom::attribute::Placement> {
    use solidcore::geom::attribute::{ApplicationValue, Attribute, AttributeValue, Behavior, Placement};
    match view.find_attribute(x, NAMES) {
        Some((handle, a)) => {
            let now = a.application_value::<Names>().cloned().unwrap_or(Names(Default::default()));
            let joined = Names(now.0.union(&names.0).copied().collect());
            if joined == now {
                return Vec::new();
            }
            vec![Placement::Edit { handle, value: AttributeValue::Application(ApplicationValue::new(joined)) }]
        }
        None => vec![Placement::Add { on: x, attribute: Attribute::application(NAMES, Behavior::Copy, names.clone()) }],
    }
}

impl solidcore::geom::attribute::AttributeHandlers for Names {
    fn merge(
        &self,
        view: &solidcore::geom::attribute::AttributeView<'_>,
        a: solidcore::geom::attribute::ObjectKey,
        b: solidcore::geom::attribute::ObjectKey,
        merged: solidcore::geom::attribute::ObjectKey,
    ) -> solidcore::Result<Vec<solidcore::geom::attribute::Placement>> {
        let mut all = self.0.clone();
        for x in [a, b, merged] {
            if let Some(n) = view.find_attribute(x, NAMES).and_then(|(_, a)| a.application_value::<Names>().cloned()) {
                all.extend(n.0);
            }
        }
        Ok(join(view, merged, &Names(all)))
    }

    fn coincident(
        &self,
        view: &solidcore::geom::attribute::AttributeView<'_>,
        _from: solidcore::geom::attribute::ObjectKey,
        to: solidcore::geom::attribute::ObjectKey,
    ) -> solidcore::Result<Vec<solidcore::geom::attribute::Placement>> {
        Ok(join(view, to, self))
    }
}

/// **A union mixes up the names of its second operand's faces when that operand is itself a
/// union.** Six copies of one wedge (`fixtures/pyramid-wedge.json`, a part's body as Skraft
/// wrote it, its edges' ends ~1e-13 off its vertices) turned about X by 60° make a hexagonal
/// pyramid. Each face of each copy named (`10 × copy + face`): the first copy joined to the
/// union of the five others (`union(first, others)`) gives one side the names of its
/// neighbour, loses others' (a whole side's, five bottoms), and puts a side's on the bottom.
/// `union(others, first)` — or the six joined one by one — names every face right. Not with
/// the same wedge built clean (`Solid::from_polyhedron`). Reported: tangency-labs/solidcore#3764.
///
/// Workaround: a recipe joins its base after its added positives, `union(shape, base)`
/// (`engine.rs`'s `recipe_session`; `node.rs`'s test of a hexagonal pyramid).
#[test]
fn a_union_mixes_up_the_names_of_a_unioned_second_operand() {
    use solidcore::EntityRef;
    use solidcore::boolean::api_brep as b;
    use solidcore::geom::attribute::{Attribute, Behavior};
    let record: solidcore_record::brep::Brep = serde_json::from_str(include_str!("../fixtures/pyramid-wedge.json")).unwrap();
    let mut k = kernel();
    let copy = |k: &mut Kernel, i: u32| {
        let (mut body, order) = solidcore_convert::brep::to_kernel(k, &record, true).unwrap();
        for (f, &face) in order.faces.iter().enumerate() {
            let names = Names([10 * i + f as u32].into());
            body.add_attribute(EntityRef::Face(face), Attribute::application(NAMES, Behavior::Copy, names)).unwrap();
        }
        transformed(k, body, &DAffine3::from_rotation_x(i as f64 * std::f64::consts::FRAC_PI_3))
    };
    // Each face's names, read back.
    let names = |k: &mut Kernel, mut body: Brep| -> Vec<Vec<u32>> {
        let (_, order) = solidcore_convert::brep::to_record(k, &mut body).unwrap();
        order
            .faces
            .iter()
            .map(|&f| {
                body.find_attribute(EntityRef::Face(f), NAMES)
                    .and_then(|a| a.application_value::<Names>().cloned())
                    .map(|n| n.0.into_iter().collect())
                    .unwrap_or_default()
            })
            .collect()
    };
    let others = |k: &mut Kernel| {
        (2..6).fold(copy(k, 1), |s, i| {
            let c = copy(k, i);
            b::boolean_union(k, s, c).unwrap()
        })
    };
    // Right: every name on one face at most, none lost (6 bottoms on one, 6 outer sides).
    let right = |faces: &[Vec<u32>]| {
        let mut all: Vec<u32> = faces.iter().flatten().copied().collect();
        let n = all.len();
        all.sort_unstable();
        all.dedup();
        faces.len() == 7 && n == 12 && all.len() == 12
    };
    let (first, rest) = (copy(&mut k, 0), others(&mut k));
    let last = b::boolean_union(&mut k, rest, first).unwrap();
    let last = names(&mut k, last);
    assert!(right(&last), "union(others, first): {last:?}");
    let (first, rest) = (copy(&mut k, 0), others(&mut k));
    let joined = b::boolean_union(&mut k, first, rest).unwrap();
    let joined = names(&mut k, joined);
    assert!(!right(&joined), "fixed upstream? union(first, others) names every face right: drop the workaround, then this test");
}
