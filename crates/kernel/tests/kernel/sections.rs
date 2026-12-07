//! A blend's section beyond its kind and size (docs/tools/rounds.md#the-section): the round
//! curvature-continuous (on the circular one's rails, taking off its area), the chamfer by two distances or by a distance and an angle, its first
//! distance along the side the tool gives — a face pointed at, its name's side kept, or the one
//! of an edge picked next to it.

use std::sync::Arc;

use glam::{DAffine3, DVec2, DVec3};
use skraft_kernel::names::{Blend, NodeEdges, NodeOp, NodeRefusal, Section, Side, TreeBody, TreeNode};
use skraft_kernel::{Job, Output, Primitive, Solid, Task, profile, run};

const L: f64 = 100.0;
const W: f64 = 60.0;
const T: f64 = 20.0;

fn board() -> Primitive {
    let mut p = profile::polygon(&[DVec2::ZERO, DVec2::new(L, 0.0), DVec2::new(L, W), DVec2::new(0.0, W)]);
    profile::settle_ids(&mut p);
    Primitive::Prism { origin: DVec3::ZERO, profile: p, height: T }
}

/// The front top edge, at its middle.
const FRONT: [f64; 3] = [L / 2.0, 0.0, T];
/// Facing up, the top seen; facing the front, the front seen (from slightly above: the way a
/// view sees a face, not quite square).
const ON_TOP: [f64; 3] = [0.0, -0.3, 0.95];
const ON_FRONT: [f64; 3] = [0.0, -0.95, 0.3];

fn top_edges() -> Vec<[f64; 3]> {
    vec![FRONT, [L, W / 2.0, T], [L / 2.0, W, T], [0.0, W / 2.0, T]]
}

/// The node `op` over the board, its edges `picks` (sides `sides`), or, with no picks, by the
/// names `op` holds.
fn node(op: NodeOp, picks: Vec<[f64; 3]>, sides: Vec<Side>) -> Result<(Solid, Vec<NodeEdges>), NodeRefusal> {
    let b = board();
    let solid = Arc::new(b.build().unwrap());
    let leaf = TreeBody {
        id: 1,
        negative: false,
        intersect: false,
        placement: DAffine3::IDENTITY,
        node: TreeNode::Leaf { solid: 0, recipe: Some(b) },
    };
    let job = Job { inputs: vec![solid], tasks: vec![Task::Node { children: vec![leaf], op, picks, sides }] };
    match run(&job).unwrap().pop() {
        Some(Output::Node { solid, edges, refusal: None, failed, .. }) if failed.is_empty() => Ok((solid, edges)),
        Some(Output::Node { refusal: Some(r), .. }) => Err(r),
        o => panic!("the node: {o:?}"),
    }
}

fn chamfer(section: Section, size: f64, picks: Vec<[f64; 3]>, sides: Vec<Side>) -> (Solid, Vec<NodeEdges>) {
    node(NodeOp::blend_with(Blend::Chamfer, size, section, Vec::new()), picks, sides).unwrap_or_else(|r| panic!("{section:?}: {r:?}"))
}

fn volume(s: &Solid) -> f64 {
    s.volume().unwrap()
}

/// Has the solid a vertex at `p`?
fn vertex_at(s: &Solid, p: [f64; 3]) -> bool {
    s.record().vertices.iter().any(|v| DVec3::from_array(v.point).distance(DVec3::from_array(p)) < 1e-6)
}

fn side(facing: [f64; 3]) -> Side {
    Side { facing: Some(facing), flip: false }
}

#[test]
fn a_chamfer_by_two_equal_distances_is_the_plain_one() {
    let picks = top_edges();
    let plain = chamfer(Section::Plain, 3.0, picks.clone(), Vec::new()).0;
    let two = chamfer(Section::Distances(3.0), 3.0, picks, Vec::new()).0;
    assert!((volume(&plain) - volume(&two)).abs() < 1e-6 * volume(&plain), "{} vs {}", volume(&plain), volume(&two));
}

#[test]
fn a_chamfer_s_first_distance_runs_along_the_face_pointed_at() {
    let whole = L * W * T - 0.5 * 2.0 * 5.0 * L;
    // Pointed at the top: 2 back along the top, 5 down the front.
    let (s, edges) = chamfer(Section::Distances(5.0), 2.0, vec![FRONT], vec![side(ON_TOP)]);
    assert!((volume(&s) - whole).abs() < 1e-6 * whole, "{}", volume(&s));
    assert!(vertex_at(&s, [0.0, 2.0, T]) && vertex_at(&s, [0.0, 0.0, T - 5.0]), "top first: {:?}", s.record().vertices);
    // Pointed at the front: the other way round.
    let (s, flipped) = chamfer(Section::Distances(5.0), 2.0, vec![FRONT], vec![side(ON_FRONT)]);
    assert!(vertex_at(&s, [0.0, 5.0, T]) && vertex_at(&s, [0.0, 0.0, T - 2.0]), "front first");
    assert_ne!(edges[0].first, flipped[0].first);
    // Pointed at the top, flipped: the front first.
    let (s, _) = chamfer(Section::Distances(5.0), 2.0, vec![FRONT], vec![Side { facing: Some(ON_TOP), flip: true }]);
    assert!(vertex_at(&s, [0.0, 5.0, T]) && vertex_at(&s, [0.0, 0.0, T - 2.0]), "flipped");
}

#[test]
fn a_chamfer_by_an_angle_to_its_first_face() {
    // 3 back along the top at 45°: the plain chamfer 3.
    let (s, _) = chamfer(Section::Angle(std::f64::consts::FRAC_PI_4), 3.0, vec![FRONT], vec![side(ON_TOP)]);
    let whole = L * W * T - 0.5 * 3.0 * 3.0 * L;
    assert!((volume(&s) - whole).abs() < 1e-6 * whole, "{}", volume(&s));
    // At 60° to the top: 3 back along it, 3·tan 60° down the front.
    let (s, _) = chamfer(Section::Angle(std::f64::consts::FRAC_PI_3), 3.0, vec![FRONT], vec![side(ON_TOP)]);
    let down = 3.0 * 3f64.sqrt();
    assert!(vertex_at(&s, [0.0, 3.0, T]) && vertex_at(&s, [0.0, 0.0, T - down]), "60°: {:?}", s.record().vertices);
}

#[test]
fn a_side_spreads_from_the_edge_pointed_at_to_the_others_picked() {
    // The four top edges, the top pointed at on the first only: 2 along the top all round.
    let sides = vec![side(ON_TOP), Side::default(), Side::default(), Side::default()];
    let (s, edges) = chamfer(Section::Distances(5.0), 2.0, top_edges(), sides);
    for p in [[2.0, 2.0, T], [L - 2.0, 2.0, T], [L - 2.0, W - 2.0, T], [2.0, W - 2.0, T]] {
        assert!(vertex_at(&s, p), "top inset 2 at {p:?}: {:?}", s.record().vertices);
    }
    assert!(edges.iter().all(|e| e.first.is_some()), "{edges:?}");
    // Computed again by its names, no picks: the same.
    let again = node(NodeOp::blend_with(Blend::Chamfer, 2.0, Section::Distances(5.0), edges), Vec::new(), Vec::new()).unwrap().0;
    assert!((volume(&again) - volume(&s)).abs() < 1e-6 * volume(&s));
    assert!(vertex_at(&again, [2.0, 2.0, T]));
}

#[test]
fn edges_picked_again_keep_their_side() {
    let (_, edges) = chamfer(Section::Distances(5.0), 2.0, vec![FRONT], vec![side(ON_FRONT)]);
    // Picked again with no side (the tool loads a node's edges so): the side its name had.
    let op = NodeOp::blend_with(Blend::Chamfer, 2.0, Section::Distances(5.0), edges);
    let (s, _) = node(op, vec![FRONT], vec![Side::default()]).unwrap();
    assert!(vertex_at(&s, [0.0, 0.0, T - 2.0]), "front first kept");
}

#[test]
fn a_continuous_round_takes_off_the_circular_one_s_area() {
    let round = |section| node(NodeOp::blend_with(Blend::Round, 5.0, section, Vec::new()), vec![FRONT], Vec::new()).unwrap().0;
    let (circular, continuous) = (round(Section::Plain), round(Section::Continuous));
    let (a, b) = (volume(&circular), volume(&continuous));
    // The same area taken off.
    assert!((a - b).abs() < 1e-6 * (L * W * T - a), "circular {a}, continuous {b}");
    // On the same rails (its curvature nought there, it runs nearer the faces, then nearer the
    // edge): no cylinder, the kernel's blend surface.
    let kinds = |s: &Solid| -> Vec<String> { s.record().faces.iter().map(|f| format!("{:?}", f.surface)).collect() };
    assert!(vertex_at(&continuous, [0.0, 5.0, T]) && vertex_at(&continuous, [0.0, 0.0, T - 5.0]), "the circle's rails");
    assert!(kinds(&circular).iter().any(|k| k.starts_with("Cylinder")), "{:?}", kinds(&circular));
    assert!(!kinds(&continuous).iter().any(|k| k.starts_with("Cylinder")), "{:?}", kinds(&continuous));
}

#[test]
fn a_section_of_the_other_kind_is_refused() {
    let r = node(NodeOp::blend_with(Blend::Round, 2.0, Section::Distances(3.0), Vec::new()), vec![FRONT], Vec::new());
    assert!(matches!(r, Err(NodeRefusal::Kernel(_))), "{r:?}");
}
