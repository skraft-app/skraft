//! A part seen flat, written (docs/io/flat-export.md).

use std::f64::consts::{FRAC_PI_4, PI};

use glam::{DAffine3, DVec2, DVec3};
use skraft_kernel::flat_file::{Contour, FlatDrawing, FlatFormat, LayerNames};
use skraft_kernel::projection::{Projection, ProjectionTask};
use skraft_kernel::{BooleanOp, Solid};

fn names() -> LayerNames {
    LayerNames { outline: "Contour".into(), through: "Traversant".into(), pocket: "Poche é".into(), shaped: "Indicatif".into() }
}

fn drawn(p: &Projection, origin: DVec2) -> FlatDrawing {
    FlatDrawing::new(p, origin, &names())
}

/// A board 100 × 60 × 18, less a bore right through, one over its edge 11 deep and a slot with
/// round ends 5.25 deep; its lower corner at (10, 20).
fn board() -> Projection {
    let cylinder = |at: DVec3, r: f64| Solid::new_cylinder(at, r, 40.0).unwrap();
    let slot = |x: f64| cylinder(DVec3::new(x, 60.0, 12.75), 4.0);
    let mut s = Solid::new_box(DVec3::new(10.0, 20.0, 0.0), DVec3::new(100.0, 60.0, 18.0)).unwrap();
    let bar = Solid::new_box(DVec3::new(40.0, 56.0, 12.75), DVec3::new(30.0, 8.0, 40.0)).unwrap();
    for tool in [cylinder(DVec3::new(30.0, 40.0, -5.0), 5.0), cylinder(DVec3::new(60.0, 22.0, 7.0), 7.5), slot(40.0), bar, slot(70.0)] {
        s = s.boolean(&tool, BooleanOp::Difference).unwrap();
    }
    s.project(&ProjectionTask { frame: DAffine3::IDENTITY, overflow: None, tools: vec![] }, &[]).unwrap()
}

#[test]
fn each_depth_has_its_layer() {
    let p = board();
    let d = drawn(&p, p.bounds().unwrap().0);
    let layers: Vec<(&str, usize)> = d.layers.iter().map(|l| (l.name.as_str(), l.contours.len())).collect();
    assert_eq!(layers, [("CONTOUR", 1), ("TRAVERSANT", 1), ("POCHE___5.25", 1), ("POCHE___11.0", 1)]);
    // From the outline's corner; the bore over the edge whole.
    let Contour::Circle { centre, radius } = d.layers[3].contours[0] else { panic!("{:?}", d.layers[3]) };
    assert!(centre.distance(DVec2::new(50.0, 2.0)) < 1e-6 && (radius - 7.5).abs() < 1e-9);
    assert!(d.bounds.0.distance(DVec2::new(0.0, -5.5)) < 1e-6 && d.bounds.1.distance(DVec2::new(100.0, 60.0)) < 1e-6, "{:?}", d.bounds);
    // The slot's ends are arcs, half a turn each.
    let Contour::Path(slot) = &d.layers[2].contours[0] else { panic!() };
    assert_eq!((slot.len(), slot.iter().filter(|v| (v.bulge.abs() - 1.0).abs() < 1e-9).count()), (4, 2));
    // From the part's origin.
    assert!(drawn(&p, DVec2::ZERO).bounds.1.distance(DVec2::new(110.0, 80.0)) < 1e-6);
}

/// Three quarters of a disc: an arc over half a turn is cut in two.
#[test]
fn a_long_arc_is_cut_in_two() {
    let quarter = Solid::new_box(DVec3::new(0.0, 0.0, -1.0), DVec3::new(50.0, 50.0, 20.0)).unwrap();
    let s = Solid::new_cylinder(DVec3::ZERO, 20.0, 10.0).unwrap().boolean(&quarter, BooleanOp::Difference).unwrap();
    let p = s.project(&ProjectionTask { frame: DAffine3::IDENTITY, overflow: None, tools: vec![] }, &[]).unwrap();
    let d = drawn(&p, DVec2::ZERO);
    let Contour::Path(path) = &d.layers[0].contours[0] else { panic!() };
    let swept: f64 = path.iter().map(|v| 4.0 * v.bulge.atan()).sum();
    assert!((swept - 6.0 * FRAC_PI_4).abs() < 1e-6 && path.iter().all(|v| 4.0 * v.bulge.atan() <= PI), "{path:?}");
}

/// The values after the group `code` in a DXF.
fn values<'a>(dxf: &'a str, code: &str) -> Vec<&'a str> {
    let lines: Vec<&str> = dxf.lines().collect();
    lines.as_chunks::<2>().0.iter().filter(|p| p[0].trim() == code).map(|p| p[1]).collect()
}

#[test]
fn a_dxf_is_pairs_of_lines_with_handles_of_their_own() {
    let p = board();
    let dxf = String::from_utf8(drawn(&p, p.bounds().unwrap().0).to_file(FlatFormat::Dxf)).unwrap();
    assert!(dxf.is_ascii() && dxf.lines().count().is_multiple_of(2) && dxf.ends_with("EOF\n"));
    let kinds = values(&dxf, "0");
    let count = |k: &str| kinds.iter().filter(|x| **x == k).count();
    assert_eq!((count("CIRCLE"), count("LWPOLYLINE"), count("SECTION"), count("ENDSEC")), (2, 2, 6, 6));
    assert_eq!(count("TABLE"), count("ENDTAB"));
    let mut handles = values(&dxf, "5");
    let all = handles.len();
    handles.sort_unstable();
    handles.dedup();
    assert_eq!(handles.len(), all);
}

#[test]
fn an_svg_is_in_millimetres_y_down() {
    let p = board();
    let svg = String::from_utf8(drawn(&p, p.bounds().unwrap().0).to_file(FlatFormat::Svg)).unwrap();
    assert!(svg.contains("width=\"100.2mm\" height=\"65.7mm\" viewBox=\"-0.1 -60.1 100.2 65.7\""), "{svg}");
    assert!(svg.contains("<g id=\"POCHE___11.0\"") && svg.contains("<circle cx=\"50\" cy=\"-2\" r=\"7.5\"/>"), "{svg}");
}
