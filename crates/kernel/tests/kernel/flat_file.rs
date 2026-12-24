//! A part seen flat, written (docs/io/flat-export.md).

use std::f64::consts::{FRAC_PI_4, PI};

use glam::{DAffine2, DAffine3, DVec2, DVec3};
use skraft_kernel::flat_file::{Contour, FlatDrawing, FlatFormat, FlatLayout, Laid, LineStyle, Rgb, Sheet};
use skraft_kernel::projection::{Projection, ProjectionTask};
use skraft_kernel::{BooleanOp, LengthUnit, Solid};

fn layout(format: FlatFormat) -> FlatLayout {
    let line = |name: &str, stroke: Rgb| LineStyle { written: true, name: name.into(), stroke: Some(stroke), fill: None };
    FlatLayout {
        format,
        unit: LengthUnit::Millimeter,
        depth_to_z: false,
        outline: line("CONTOUR", [0, 0, 255]),
        through: line("DECOUPE", [255, 0, 255]),
        through_bore: line("PERCAGE_{diameter}_TRAVERSANT", [255, 0, 255]),
        bore: line("PERÇAGE_{diameter}_{depth}", [0, 191, 255]),
        pocket: line("POCHE_{depth}", [0, 191, 255]),
        shaped: line("RELIEF", [128, 128, 128]),
        text: LineStyle { written: false, ..line("TEXTE", [0, 160, 0]) },
        sheet: line("PANNEAU", [0, 104, 255]),
        offcut: line("CHUTE", [170, 170, 170]),
        cut: line("COUPE", [255, 0, 0]),
    }
}

fn drawn(p: &Projection, origin: DVec2) -> FlatDrawing {
    FlatDrawing::new(p, origin, &layout(FlatFormat::Dxf), "")
}

/// The board's file, from its corner.
fn written(layout: &FlatLayout, text: &str) -> String {
    let p = board();
    String::from_utf8(FlatDrawing::new(&p, p.bounds().unwrap().0, layout, text).to_file()).unwrap()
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
    let layers: Vec<(&str, usize)> = d.layers.iter().map(|l| (l.name.as_str(), l.areas.len())).collect();
    assert_eq!(layers, [("CONTOUR", 1), ("POCHE_5.25", 1), ("PERCAGE_15.0_11.0", 1), ("PERCAGE_10.0_TRAVERSANT", 1)]);
    // From the outline's corner; the bore over the edge whole.
    let Contour::Circle { centre, radius } = d.layers[2].areas[0].contours[0] else { panic!("{:?}", d.layers[2]) };
    assert!(centre.distance(DVec2::new(50.0, 2.0)) < 1e-6 && (radius - 7.5).abs() < 1e-9);
    assert!(d.bounds.0.distance(DVec2::new(0.0, -5.5)) < 1e-6 && d.bounds.1.distance(DVec2::new(100.0, 60.0)) < 1e-6, "{:?}", d.bounds);
    // The slot's ends are arcs, half a turn each.
    let Contour::Path(slot) = &d.layers[1].areas[0].contours[0] else { panic!() };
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
    let Contour::Path(path) = &d.layers[0].areas[0].contours[0] else { panic!() };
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
    let dxf = written(&layout(FlatFormat::Dxf), "");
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
    let svg = written(&layout(FlatFormat::Svg), "");
    assert!(svg.contains("width=\"100.2mm\" height=\"65.7mm\" viewBox=\"-0.1 -60.1 100.2 65.7\""), "{svg}");
    assert!(svg.contains("<g id=\"PERCAGE_15.0_11.0\"") && svg.contains("<circle cx=\"50\" cy=\"-2\" r=\"7.5\"/>"), "{svg}");
}

/// An origin chosen is marked for a Shaper Origin, in an SVG only; the view covers the mark.
#[test]
fn an_origin_is_marked_in_an_svg() {
    let p = board();
    let file = |l: &FlatLayout| String::from_utf8(FlatDrawing::new(&p, DVec2::ZERO, l, "").anchored().to_file()).unwrap();
    let mut l = layout(FlatFormat::Svg);
    let svg = file(&l);
    assert!(svg.contains("<polygon points=\"0,0 5,0 0,-10\" fill=\"#ff0000\" stroke=\"none\"/>"), "{svg}");
    // The board ends at (110, 80), the mark starts at the origin.
    assert!(svg.contains("viewBox=\"-0.1 -80.1 110.2 80.2\""), "{svg}");
    l.unit = LengthUnit::Centimeter;
    assert!(file(&l).contains("points=\"0,0 0.5,0 0,-1\""));
    assert!(!written(&l, "").contains("<polygon"));
    l = layout(FlatFormat::Dxf);
    assert_eq!(file(&l), String::from_utf8(drawn(&p, DVec2::ZERO).to_file()).unwrap());
}

#[test]
fn a_line_is_written_as_its_row_says() {
    let mut l = layout(FlatFormat::Svg);
    l.outline.fill = Some([0, 0, 0]);
    l.outline.stroke = None;
    l.through_bore.fill = Some([255, 255, 255]);
    l.pocket.written = false;
    l.bore.name = "Tourillon".into();
    l.text.written = true;
    let svg = written(&l, "Côté <1>");
    assert!(svg.contains("<g id=\"CONTOUR\"") && svg.contains("fill=\"#000000\" fill-rule=\"evenodd\" stroke=\"none\""), "{svg}");
    assert!(svg.contains("<g id=\"Tourillon\"") && !svg.contains("POCHE") && svg.contains(">Côté &lt;1&gt;</text>"), "{svg}");
    // The hole over the outline it is in.
    assert!(svg.find("TRAVERSANT") > svg.find("CONTOUR"));
}

/// Two rows of one name keep each its colour.
#[test]
fn a_name_shared_keeps_both_colours() {
    let mut l = layout(FlatFormat::Svg);
    l.through_bore.name = "contour".into();
    l.pocket.name = "CONTOUR".into();
    let svg = written(&l, "");
    assert!(svg.contains("<g id=\"CONTOUR\"") && svg.contains("<g id=\"CONTOUR-2\""), "{svg}");
    l.format = FlatFormat::Dxf;
    let dxf = written(&l, "");
    let layers = values(&dxf, "2").iter().filter(|n| n.eq_ignore_ascii_case("contour")).count();
    assert_eq!(layers, 1);
    // The three layers' (0, CONTOUR, PERCAGE), then the entities that are not their layer's.
    assert_eq!(values(&dxf, "62"), ["7", "5", "140", "140", "6"]);
}

#[test]
fn a_dxf_goes_down_in_z_in_its_unit() {
    let mut l = layout(FlatFormat::Dxf);
    (l.depth_to_z, l.unit) = (true, LengthUnit::Inch);
    l.text.written = true;
    let dxf = written(&l, "Côté");
    // The slot's depth; the bore's and the hole's among the other heights.
    assert_eq!(values(&dxf, "38"), ["-0.20669291"]);
    let z = values(&dxf, "30");
    assert!(z.contains(&"-0.43307087") && z.contains(&"-0.70866142"), "{z:?}");
    assert!(dxf.contains("PERCAGE_0.59055_0.43307") && dxf.contains("C\\U+00F4t\\U+00E9") && dxf.is_ascii());
}

/// A pocket around an island: filled, one path.
#[test]
fn an_island_is_not_filled() {
    let ring = |x: f64, s: f64| Solid::new_box(DVec3::new(x, x, 5.0), DVec3::new(s, s, 20.0)).unwrap();
    let tool = ring(20.0, 60.0).boolean(&ring(40.0, 20.0), BooleanOp::Difference).unwrap();
    let s = Solid::new_box(DVec3::ZERO, DVec3::new(100.0, 100.0, 18.0)).unwrap().boolean(&tool, BooleanOp::Difference).unwrap();
    let p = s.project(&ProjectionTask { frame: DAffine3::IDENTITY, overflow: None, tools: vec![] }, &[]).unwrap();
    let mut l = layout(FlatFormat::Svg);
    let paths = |l: &FlatLayout| {
        let svg = String::from_utf8(FlatDrawing::new(&p, DVec2::ZERO, l, "").to_file()).unwrap();
        svg.matches("<path").count()
    };
    assert_eq!(paths(&l), 3);
    l.pocket.fill = Some([200, 200, 200]);
    assert_eq!(paths(&l), 2);
}

/// Two boards on a sheet, one turned a quarter, the other its other hand.
#[test]
fn a_sheet_lays_its_parts() {
    let p = board();
    let (lo, hi) = p.bounds().unwrap();
    let size = hi - lo;
    let turned = DAffine2::from_angle_translation(std::f64::consts::FRAC_PI_2, DVec2::new(size.y, 0.0) - DVec2::new(-lo.y, lo.x));
    let mirrored = DAffine2::from_scale_angle_translation(DVec2::new(1.0, -1.0), 0.0, DVec2::new(1000.0 - lo.x, hi.y));
    let sheet = Sheet {
        size: DVec2::new(3000.0, 2000.0),
        parts: vec![Laid { part: &p, at: turned, text: "A" }, Laid { part: &p, at: mirrored, text: "B" }],
        offcuts: vec![(DVec2::new(2000.0, 0.0), DVec2::new(1000.0, 2000.0))],
        cuts: vec![[DVec2::new(1990.0, 0.0), DVec2::new(1990.0, 2000.0)]],
    };
    let mut l = layout(FlatFormat::Dxf);
    l.text.written = true;
    let d = FlatDrawing::of_sheet(&sheet, &l);
    assert_eq!(d.bounds, (DVec2::ZERO, sheet.size));
    let names: Vec<&str> = d.layers.iter().map(|l| l.name.as_str()).collect();
    assert_eq!((names[0], names[1], names[2], names[names.len() - 1]), ("PANNEAU", "CHUTE", "CONTOUR", "COUPE"));
    let outlines = &d.layers[2].areas;
    let one = drawn(&p, DVec2::ZERO);
    assert_eq!(outlines.len(), 2 * one.layers[0].areas.len());
    let texts = &d.layers.iter().find(|l| l.name == "TEXTE").unwrap().texts;
    assert_eq!(texts.iter().map(|t| t.turned).collect::<Vec<_>>(), [true, false]);
    assert!(texts[0].at.abs_diff_eq(DVec2::new(size.y, size.x) / 2.0, 1e-9), "{:?}", texts[0].at);
    let dxf = String::from_utf8(d.to_file()).unwrap();
    assert_eq!(values(&dxf, "0").iter().filter(|k| **k == "LINE").count(), 1);
    // Mirrored, the arcs turn the other way; turned, as they did.
    let bulges = |d: &FlatDrawing| -> Vec<f64> {
        let paths = d.layers.iter().flat_map(|l| &l.areas).flat_map(|a| &a.contours);
        paths
            .filter_map(|c| if let Contour::Path(p) = c { Some(p) } else { None })
            .flatten()
            .map(|v| v.bulge)
            .filter(|b| *b != 0.0)
            .collect()
    };
    let cutter = Solid::new_box(DVec3::new(0.0, -20.0, -1.0), DVec3::new(20.0, 40.0, 12.0)).unwrap();
    let half = Solid::new_cylinder(DVec3::ZERO, 10.0, 10.0).unwrap().boolean(&cutter, BooleanOp::Difference).unwrap();
    let half = half.project(&ProjectionTask { frame: DAffine3::IDENTITY, overflow: None, tools: vec![] }, &[]).unwrap();
    let laid = |at| FlatDrawing::of_sheet(&Sheet { parts: vec![Laid { part: &half, at, text: "" }], ..Sheet::default() }, &l);
    let (plain, over) = (bulges(&laid(DAffine2::IDENTITY)), bulges(&laid(DAffine2::from_scale(DVec2::new(1.0, -1.0)))));
    assert!(!plain.is_empty());
    assert_eq!(over, plain.iter().map(|b| -b).collect::<Vec<_>>());
}
