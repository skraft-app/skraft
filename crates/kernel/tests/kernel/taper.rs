//! Tapers (docs/tools/taper.md): a body node leaning faces about the plane of a fixed face,
//! the faces picked by points and named, found again by their names, refusals.

use std::sync::Arc;

use glam::{DAffine3, DVec2, DVec3};
use skraft_kernel::names::{FaceName, NodeOp, NodeRefusal, TaperLimit, TreeBody, TreeNode};
use skraft_kernel::profile;
use skraft_kernel::{Job, Output, Primitive, Solid, Task, run};

use crate::common::board;

struct Ran {
    solid: Solid,
    op: NodeOp,
    refusal: Option<NodeRefusal>,
}

/// The node `op` over the leaf `p` alone, its faces `picks`.
fn tapered(p: &Primitive, op: NodeOp, picks: Vec<[f64; 3]>) -> Ran {
    let solid = Arc::new(p.build().unwrap());
    let recipe = matches!(p, Primitive::Prism { .. }).then(|| p.clone());
    let children = vec![TreeBody {
        id: 1,
        negative: false,
        intersect: false,
        placement: DAffine3::IDENTITY,
        node: TreeNode::Leaf { solid: 0, recipe },
    }];
    let job = Job { inputs: vec![solid], tasks: vec![Task::Node { children, op, picks }] };
    match run(&job).unwrap().pop() {
        Some(Output::Node { solid, op, refusal, failed, .. }) if failed.is_empty() => Ran { solid, op, refusal },
        o => panic!("{o:?}"),
    }
}

/// A prismatoid's volume: its two ends' areas, its middle section's, its height.
fn prismatoid(bottom: f64, middle: f64, top: f64, h: f64) -> f64 {
    h / 6.0 * (bottom + 4.0 * middle + top)
}

/// The board 100 × 60 × 40, its top fixed, its four sides leaning `angle` going down.
fn all_round(angle: f64) -> Ran {
    let picks = vec![[50.0, 30.0, 40.0], [50.0, 0.0, 20.0], [100.0, 30.0, 20.0], [50.0, 60.0, 20.0], [0.0, 30.0, 20.0]];
    tapered(&board(100.0, 60.0, 40.0), NodeOp::taper_of(angle, [0.0, 0.0, -1.0]), picks)
}

#[test]
fn a_board_tapered_all_round_from_its_top_is_a_frustum_named_by_its_recipe() {
    let r = all_round(5.0);
    assert_eq!(r.refusal, None);
    let d = 40.0 * 5f64.to_radians().tan();
    let area = |k: f64| (100.0 - 2.0 * k) * (60.0 - 2.0 * k);
    let expected = prismatoid(area(d), area(d / 2.0), area(0.0), 40.0);
    let v = r.solid.volume().unwrap();
    assert!((v - expected).abs() < 1e-3 * expected, "{v} against {expected}");
    // The top keeps its outline: its four corners are vertices still.
    let b = r.solid.bounds().unwrap();
    assert!((b.1 - b.0 - DVec3::new(100.0, 60.0, 40.0)).length() < 1e-6, "{b:?}");
    let taper = r.op.taper().unwrap();
    assert_eq!(taper.fixed.as_ref().map(|f| (&f.face, f.path.as_slice())), Some((&FaceName::Top, &[1u64][..])));
    let mut sides: Vec<FaceName> = taper.faces.iter().map(|f| f.face.clone()).collect();
    sides.sort();
    assert_eq!(sides, (1..=4).map(FaceName::Side).collect::<Vec<_>>());
    // Computed again by its names, no picks: the same solid.
    let again = tapered(&board(100.0, 60.0, 40.0), r.op.clone(), Vec::new());
    assert_eq!(again.refusal, None);
    assert_eq!(again.op, r.op);
    assert!((again.solid.volume().unwrap() - v).abs() < 1e-6);
}

#[test]
fn two_sides_tapered_from_the_bottom_lean_in_going_up() {
    // The bottom fixed (pull +Z): sides 1 and 2 lean in, the others stay upright.
    let picks = vec![[50.0, 30.0, 0.0], [50.0, 0.0, 20.0], [100.0, 30.0, 20.0]];
    let r = tapered(&board(100.0, 60.0, 40.0), NodeOp::taper_of(3.0, [0.0, 0.0, 1.0]), picks);
    assert_eq!(r.refusal, None);
    let d = 40.0 * 3f64.to_radians().tan();
    let area = |k: f64| (100.0 - k) * (60.0 - k);
    let expected = prismatoid(area(0.0), area(d / 2.0), area(d), 40.0);
    let v = r.solid.volume().unwrap();
    assert!((v - expected).abs() < 1e-3 * expected, "{v} against {expected}");
}

#[test]
fn a_negative_angle_leans_out() {
    let r = all_round(-4.0);
    assert_eq!(r.refusal, None);
    let d = -40.0 * 4f64.to_radians().tan();
    let area = |k: f64| (100.0 - 2.0 * k) * (60.0 - 2.0 * k);
    let expected = prismatoid(area(d), area(d / 2.0), area(0.0), 40.0);
    let v = r.solid.volume().unwrap();
    assert!((v - expected).abs() < 1e-3 * expected, "{v} against {expected}");
}

#[test]
fn a_cylinder_tapered_from_its_base_is_a_cone_frustum() {
    let c = Primitive::Cylinder { origin: DVec3::ZERO, radius: 20.0, height: 50.0 };
    let r = tapered(&c, NodeOp::taper_of(10.0, [0.0, 0.0, 1.0]), vec![[5.0, 5.0, 0.0], [20.0, 0.0, 25.0]]);
    assert_eq!(r.refusal, None);
    let top = 20.0 - 50.0 * 10f64.to_radians().tan();
    let expected = std::f64::consts::PI * 50.0 / 3.0 * (20.0 * 20.0 + 20.0 * top + top * top);
    let v = r.solid.volume().unwrap();
    assert!((v - expected).abs() < 1e-3 * expected, "{v} against {expected}");
}

#[test]
fn a_cones_side_is_refused_as_inclined_already() {
    let c = Primitive::Cone { origin: DVec3::ZERO, base_radius: 20.0, top_radius: 10.0, height: 50.0 };
    let r = tapered(&c, NodeOp::taper_of(5.0, [0.0, 0.0, 1.0]), vec![[5.0, 5.0, 0.0], [15.0, 0.0, 25.0]]);
    assert_eq!(r.refusal, Some(NodeRefusal::Inclined));
}

#[test]
fn a_face_not_square_to_the_fixed_one_is_refused() {
    // The top fixed, the bottom (parallel to it) asked to lean.
    let picks = vec![[50.0, 30.0, 40.0], [50.0, 30.0, 0.0]];
    let r = tapered(&board(100.0, 60.0, 40.0), NodeOp::taper_of(5.0, [0.0, 0.0, -1.0]), picks);
    assert_eq!(r.refusal, Some(NodeRefusal::Inclined));
}

#[test]
fn a_curved_fixed_face_is_refused() {
    let c = Primitive::Cylinder { origin: DVec3::ZERO, radius: 20.0, height: 50.0 };
    let r = tapered(&c, NodeOp::taper_of(5.0, [-1.0, 0.0, 0.0]), vec![[20.0, 0.0, 25.0], [5.0, 5.0, 50.0]]);
    assert_eq!(r.refusal, Some(NodeRefusal::NotFlat));
}

/// [`Task::Steepest`] of the node `op` over the leaf `p` alone, its faces `picks`.
fn steepest_of(p: &Primitive, op: NodeOp, picks: Vec<[f64; 3]>) -> Option<TaperLimit> {
    let solid = Arc::new(p.build().unwrap());
    let recipe = matches!(p, Primitive::Prism { .. }).then(|| p.clone());
    let children = vec![TreeBody {
        id: 1,
        negative: false,
        intersect: false,
        placement: DAffine3::IDENTITY,
        node: TreeNode::Leaf { solid: 0, recipe },
    }];
    let job = Job { inputs: vec![solid], tasks: vec![Task::Steepest { children, op, picks }] };
    match run(&job).unwrap().pop() {
        Some(Output::Steepest(angle)) => angle,
        o => panic!("{o:?}"),
    }
}

#[test]
fn an_angle_closing_the_sides_is_refused_at_once_its_steepest_apart() {
    // 40 mm high: past atan(30 / 40) ≈ 36.9° the long sides meet. The node refuses without
    // seeking how far it could go: a taper or so, not a dozen.
    let r = all_round(40.0);
    assert_eq!(r.refusal, Some(NodeRefusal::TooSteep { angle: None, inset: None, height: None }));
    // The steepest that builds, a tenth down, its own task's, and the inset it gives at the
    // far end: short of half the width.
    let picks = vec![[50.0, 30.0, 40.0], [50.0, 0.0, 20.0], [100.0, 30.0, 20.0], [50.0, 60.0, 20.0], [0.0, 30.0, 20.0]];
    let l = steepest_of(&board(100.0, 60.0, 40.0), NodeOp::taper_of(40.0, [0.0, 0.0, -1.0]), picks.clone()).unwrap();
    let steepest = (30f64 / 40.0).atan().to_degrees();
    assert!(l.angle <= steepest && l.angle > steepest - 0.25, "{l:?} against {steepest}");
    // The inset its own largest tenth: the sides meeting in a ridge at half the width build.
    assert_eq!(l.inset, 30.0, "{l:?}");
    // The faces' height, the inset's: the board's.
    assert!((l.height - 40.0).abs() < 1e-9, "{l:?}");
    // Sought whatever the angle: a taper that builds has the same.
    assert_eq!(steepest_of(&board(100.0, 60.0, 40.0), NodeOp::taper_of(5.0, [0.0, 0.0, -1.0]), picks.clone()), Some(l));
    // Twice as high, the angle halves about, the inset does not change.
    let picks2: Vec<[f64; 3]> = picks.iter().map(|p| [p[0], p[1], p[2] * 2.0]).collect();
    let h = steepest_of(&board(100.0, 60.0, 80.0), NodeOp::taper_of(5.0, [0.0, 0.0, -1.0]), picks2).unwrap();
    assert!(h.angle < l.angle * 0.6 && h.inset == l.inset, "{h:?} against {l:?}");
}

#[test]
fn an_inset_kept_gives_the_angle_of_the_faces_height() {
    let picks = vec![[50.0, 30.0, 40.0], [50.0, 0.0, 20.0], [100.0, 30.0, 20.0], [50.0, 60.0, 20.0], [0.0, 30.0, 20.0]];
    let mut op = NodeOp::taper_of(3.0, [0.0, 0.0, -1.0]);
    op.taper_mut().unwrap().inset = Some(10.0);
    let r = tapered(&board(100.0, 60.0, 40.0), op, picks);
    assert_eq!(r.refusal, None);
    // The angle it gave, kept on the node; the bottom 10 mm in all round.
    let t = r.op.taper().unwrap();
    assert_eq!(t.inset, Some(10.0));
    assert!((t.angle - (10f64 / 40.0).atan().to_degrees()).abs() < 1e-9, "{t:?}");
    let area = |k: f64| (100.0 - 2.0 * k) * (60.0 - 2.0 * k);
    let expected = prismatoid(area(10.0), area(5.0), area(0.0), 40.0);
    let v = r.solid.volume().unwrap();
    assert!((v - expected).abs() < 1e-3 * expected, "{v} against {expected}");
}

/// The same inset on a board twice as high builds still, its faces leaning half as much about:
/// what a stretch does to a taper keeping its inset (docs/tools/taper.md#what-it-makes).
#[test]
fn an_inset_kept_builds_on_a_higher_board_its_angle_lessened() {
    let picks = vec![[50.0, 30.0, 80.0], [50.0, 0.0, 40.0], [100.0, 30.0, 40.0], [50.0, 60.0, 40.0], [0.0, 30.0, 40.0]];
    let mut op = NodeOp::taper_of(3.0, [0.0, 0.0, -1.0]);
    op.taper_mut().unwrap().inset = Some(25.0);
    let r = tapered(&board(100.0, 60.0, 80.0), op, picks);
    assert_eq!(r.refusal, None);
    let t = r.op.taper().unwrap();
    assert!((t.angle - (25f64 / 80.0).atan().to_degrees()).abs() < 1e-9, "{t:?}");
}

#[test]
fn no_face_to_lean_is_refused() {
    let r = tapered(&board(100.0, 60.0, 40.0), NodeOp::taper_of(5.0, [0.0, 0.0, -1.0]), vec![[50.0, 30.0, 40.0]]);
    assert_eq!(r.refusal, Some(NodeRefusal::NoFace));
}

#[test]
fn a_large_cylinders_sides_are_found_from_its_display_mesh() {
    // Ø 300 × 500, its top fixed: the tool picks each half side on its display mesh, up to the
    // mesh's chord (0.1 mm) inside the surface.
    let mut p = vec![profile::Corner::arc(DVec2::new(150.0, 0.0), 1.0), profile::Corner::arc(DVec2::new(-150.0, 0.0), 1.0)];
    profile::settle_ids(&mut p);
    let c = Primitive::Prism { origin: DVec3::ZERO, profile: p, height: 500.0 };
    let picks = vec![[46.5, 37.4, 500.0], [0.0, -149.9, 259.259], [0.0, 149.9, 259.259]];
    let r = tapered(&c, NodeOp::taper_of(8.0, [0.0, 0.0, -1.0]), picks);
    assert_eq!(r.refusal, None);
    let NodeOp::Taper(d) = &r.op else { panic!("{:?}", r.op) };
    assert_eq!((d.fixed.as_ref().map(|f| &f.face), d.faces.len()), (Some(&FaceName::Top), 2));
}

/// A disc's profile (two half circles, ids settled) of radius `r` about the origin.
fn disc(r: f64) -> Vec<profile::Corner> {
    let mut p = vec![profile::Corner::arc(DVec2::new(r, 0.0), 1.0), profile::Corner::arc(DVec2::new(-r, 0.0), 1.0)];
    profile::settle_ids(&mut p);
    p
}

/// The node `op` over the leaf built from `solid`, named by `recipe`.
fn tapered_on(solid: &Primitive, recipe: &Primitive, op: NodeOp, picks: Vec<[f64; 3]>) -> Ran {
    let children = vec![TreeBody {
        id: 1,
        negative: false,
        intersect: false,
        placement: DAffine3::IDENTITY,
        node: TreeNode::Leaf { solid: 0, recipe: Some(recipe.clone()) },
    }];
    let job = Job { inputs: vec![Arc::new(solid.build().unwrap())], tasks: vec![Task::Node { children, op, picks }] };
    match run(&job).unwrap().pop() {
        Some(Output::Node { solid, op, refusal, failed, .. }) if failed.is_empty() => Ran { solid, op, refusal },
        o => panic!("{o:?}"),
    }
}

#[test]
fn a_drawn_cylinders_side_stays_whole_once_its_radius_changes() {
    // Drawn: a cylinder primitive, named by its disc's prism; its base fixed, its side picked.
    let drawn = Primitive::Cylinder { origin: DVec3::ZERO, radius: 20.0, height: 50.0 };
    let r = tapered_on(
        &drawn,
        &Primitive::Prism { origin: DVec3::ZERO, profile: disc(20.0), height: 50.0 },
        NodeOp::taper_of(10.0, [0.0, 0.0, 1.0]),
        vec![[5.0, 5.0, 0.0], [20.0, 0.0, 25.0]],
    );
    assert_eq!(r.refusal, None);
    // Its radius changed: the prism of its disc, its taper found again by name.
    let wider = Primitive::Prism { origin: DVec3::ZERO, profile: disc(30.0), height: 50.0 };
    let again = tapered_on(&wider, &wider, r.op.clone(), Vec::new());
    assert_eq!(again.refusal, None, "{:?}", r.op);
    let top = 30.0 - 50.0 * 10f64.to_radians().tan();
    let expected = std::f64::consts::PI * 50.0 / 3.0 * (30.0 * 30.0 + 30.0 * top + top * top);
    let v = again.solid.volume().unwrap();
    assert!((v - expected).abs() < 1e-3 * expected, "{v} against {expected}: {:?}", r.op);
    assert_eq!(again.solid.topology_counts().0, 3, "one side, two caps");
}
