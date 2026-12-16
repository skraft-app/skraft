//! Prisms of outlines with arcs (docs/tools/prism.md), built by SolidCore.
#![cfg(feature = "engine")]

use glam::{DVec2, DVec3};
use skraft_kernel::Solid;
use skraft_kernel::profile::{Corner, polygon, with_fillets};

#[test]
fn a_prism_with_arcs_is_built() {
    let v = DVec2::new;
    // A square with its top a half circle out, 10 high.
    let tomb = [Corner::new(v(0.0, 0.0)), Corner::new(v(10.0, 0.0)), Corner::arc(v(10.0, 10.0), 1.0), Corner::new(v(0.0, 10.0))];
    let s = Solid::new_prism(DVec3::ZERO, &tomb, 10.0).unwrap();
    // 4 sides, 2 caps; 12 edges; 8 vertices.
    assert_eq!(s.topology_counts(), (6, 12, 8));
    // Clockwise, the same.
    let back = skraft_kernel::profile::reversed(&tomb);
    assert_eq!(Solid::new_prism(DVec3::ZERO, &back, 10.0).unwrap().topology_counts(), (6, 12, 8));

    // A board with rounded corners, its fillets as radii on the sharp corners.
    let board = with_fillets(&polygon(&[v(0.0, 0.0), v(600.0, 0.0), v(600.0, 300.0), v(0.0, 300.0)]), 20.0);
    let s = Solid::new_prism(DVec3::new(0.0, 0.0, 5.0), &board, 18.0).unwrap();
    assert_eq!(s.topology_counts(), (10, 24, 16));
    let (lo, hi) = s.vertex_bounds().unwrap();
    assert!((lo - DVec3::new(0.0, 0.0, 5.0)).length() < 1e-6 && (hi - DVec3::new(600.0, 300.0, 23.0)).length() < 1e-6, "{lo} {hi}");

    // A disc as two half circles, either way round: a cylinder of one side, as one drawn.
    let disc = [Corner::arc(v(-5.0, 0.0), 1.0), Corner::arc(v(5.0, 0.0), 1.0)];
    assert_eq!(Solid::new_prism(DVec3::ZERO, &disc, 10.0).unwrap().topology_counts(), (3, 3, 2));
    let disc = skraft_kernel::profile::reversed(&disc);
    assert_eq!(Solid::new_prism(DVec3::ZERO, &disc, 10.0).unwrap().topology_counts(), (3, 3, 2));
    // A circle of three arcs: one side still.
    let three = [
        Corner::arc(v(5.0, 0.0), 0.5773502691896257),
        Corner::arc(v(-2.5, 4.330127018922193), 0.5773502691896257),
        Corner::arc(v(-2.5, -4.330127018922193), 0.5773502691896257),
    ];
    assert_eq!(Solid::new_prism(DVec3::ZERO, &three, 10.0).unwrap().topology_counts(), (3, 3, 2));
}

#[test]
fn only_a_box_fills_its_box() {
    let v = DVec2::new;
    let b = Solid::new_box(DVec3::new(5.0, -3.0, 2.0), DVec3::new(600.0, 300.0, 18.0)).unwrap();
    assert!(b.fills_its_box());
    // A square prism is a box too.
    let square = polygon(&[v(0.0, 0.0), v(40.0, 0.0), v(40.0, 20.0), v(0.0, 20.0)]);
    assert!(Solid::new_prism(DVec3::ZERO, &square, 10.0).unwrap().fills_its_box());
    // Not a box: rounded corners, a slanted side (six faces, eight vertices), a cylinder.
    assert!(!Solid::new_prism(DVec3::ZERO, &with_fillets(&square, 2.0), 10.0).unwrap().fills_its_box());
    let slanted = polygon(&[v(0.0, 0.0), v(40.0, 0.0), v(30.0, 20.0), v(0.0, 20.0)]);
    assert!(!Solid::new_prism(DVec3::ZERO, &slanted, 10.0).unwrap().fills_its_box());
    assert!(!Solid::new_cylinder(DVec3::ZERO, 10.0, 30.0).unwrap().fills_its_box());
    // A box turned off its axes no longer fills its axis-aligned box.
    let turned = b.transformed(&glam::DAffine3::from_rotation_z(0.3)).unwrap();
    assert!(!turned.fills_its_box());
}

#[test]
fn a_prism_with_an_ogee_of_two_fillets_meeting_is_built() {
    let v = DVec2::new;
    // Two fillets of opposite turns on a zigzag, too big for the side between them: reduced,
    // that side used up, the arcs meeting tangent (docs/tools/prism.md, fillets are radii).
    let mut ogee = polygon(&[v(0.0, 0.0), v(96.0, 0.0), v(96.0, 14.0), v(64.0, 14.0), v(44.0, 38.0), v(0.0, 38.0)]);
    ogee[2].fillet = 3.0;
    ogee[3].fillet = 34.0;
    ogee[4].fillet = 34.0;
    let s = Solid::new_prism(DVec3::ZERO, &ogee, 20.0).unwrap();
    // Eight sides (five lines, three arcs), two caps; 24 edges; 16 vertices.
    assert_eq!(s.topology_counts(), (10, 24, 16));
    let (lo, hi) = s.vertex_bounds().unwrap();
    assert!((lo - DVec3::ZERO).length() < 1e-6 && (hi - DVec3::new(96.0, 38.0, 20.0)).length() < 1e-6, "{lo} {hi}");
}

/// A display tier halves the chord the reference mesh is made to, each tier finer than the one
/// before: its mesh alone, no snaps (docs/decisions/0088-display-meshes-refined-by-the-view.md).
#[test]
fn display_tiers_are_finer_and_within_their_chord() {
    use skraft_kernel::{DISPLAY_TIERS, Quality, tier_chord};
    let disc = [Corner::arc(DVec2::new(-150.0, 0.0), 1.0), Corner::arc(DVec2::new(150.0, 0.0), 1.0)];
    let s = Solid::new_prism(DVec3::ZERO, &disc, 18.0).unwrap();
    let reference = s.display().unwrap();
    let mut before = reference.mesh.indices.len();
    for k in 1..=DISPLAY_TIERS {
        let d = s.display_at(Quality::Tier(k)).unwrap();
        assert!(d.mesh.indices.len() > before, "tier {k}: {} triangles, not more than {before}", d.mesh.indices.len() / 3);
        before = d.mesh.indices.len();
        // Every vertex on the cylinder's side within the tier's chord of the circle, inside it.
        let worst = d
            .mesh
            .edges
            .iter()
            .flat_map(|e| e.windows(2))
            .map(|w| {
                let m = (DVec3::from_array(w[0].map(f64::from)) + DVec3::from_array(w[1].map(f64::from))) * 0.5 + d.mesh.origin;
                150.0 - DVec2::new(m.x, m.y).length()
            })
            .fold(0.0, f64::max);
        assert!(worst <= tier_chord(k) * 1.01, "tier {k}: a chord {worst} mm off, past {}", tier_chord(k));
        assert!(d.snaps.edges.is_empty() && d.snaps.vertices.is_empty() && d.bounds.is_none(), "tier {k}: the mesh alone");
    }
}
