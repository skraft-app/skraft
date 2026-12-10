//! OpenCutList's paneling corpus (`test/TC_Ladb_Worker_PanelingCompute.rb`), ported: its shapes,
//! its named cases with their volumes, and a seeded random corpus over every shape. Each panel
//! must come out, closed, manifold and orientable ([`Polyhedron::oriented`]); the volumes are
//! OCL's, recorded from its verified runs (the cube's checked by hand).

use std::collections::HashMap;
use std::f64::consts::PI;

use glam::{DAffine3, DVec3};

use super::*;

const THICKNESS: f64 = 18.0;
const VOLUME_TOLERANCE: f64 = 0.01; // litres

fn star() -> Vec<[f64; 2]> {
    (0..10)
        .map(|i| {
            let r = if i % 2 == 0 { 300.0 } else { 120.0 };
            let a = PI / 2.0 + i as f64 * PI / 5.0;
            [300.0 + r * a.cos(), 300.0 + r * a.sin()]
        })
        .collect()
}

fn prism_outline(shape: &str) -> Option<Vec<[f64; 2]>> {
    Some(match shape {
        "cube" => vec![[0., 0.], [500., 0.], [500., 500.], [0., 500.]],
        "L" => vec![[0., 0.], [500., 0.], [500., 200.], [200., 200.], [200., 500.], [0., 500.]],
        "U" => vec![[0., 0.], [600., 0.], [600., 500.], [400., 500.], [400., 150.], [200., 150.], [200., 500.], [0., 500.]],
        "T" => vec![[0., 0.], [600., 0.], [600., 150.], [400., 150.], [400., 500.], [200., 500.], [200., 150.], [0., 150.]],
        "star" => star(),
        _ => return None,
    })
}

const PRISM_HEIGHT: f64 = 300.0;

/// Loops counter-clockwise seen from outside.
const VALLEY_FACES: [(&str, &[[f64; 3]]); 7] = [
    ("front", &[[500., 0., 0.], [500., 0., 500.], [0., 0., 250.], [0., 0., 0.]]),
    ("right", &[[500., 0., 500.], [500., 0., 0.], [500., 500., 0.], [500., 500., 250.]]),
    ("slope_a", &[[0., 500., 500.], [0., 0., 250.], [500., 500., 250.]]),
    ("left", &[[0., 0., 0.], [0., 0., 250.], [0., 500., 500.], [0., 500., 0.]]),
    ("back", &[[0., 500., 0.], [0., 500., 500.], [500., 500., 250.], [500., 500., 0.]]),
    ("slope_b", &[[500., 0., 500.], [500., 500., 250.], [0., 0., 250.]]),
    ("bottom", &[[500., 0., 0.], [0., 0., 0.], [0., 500., 0.], [500., 500., 0.]]),
];

fn valley_transform(shape: &str) -> Option<DAffine3> {
    Some(match shape {
        "valley" => DAffine3::IDENTITY,
        "ridge" => DAffine3::from_scale(DVec3::new(1., 1., -1.)),
        "vtilt" => DAffine3::from_axis_angle(DVec3::new(1., 2., 3.).normalize(), 0.7),
        _ => return None,
    })
}

const APEX5_POINTS: [[f64; 3]; 11] = [
    [700.32, 0.0, -213.85],
    [0.0, 0.0, -213.85],
    [-152.42, 671.32, -213.85],
    [310.91, 992.16, -213.85],
    [780.69, 497.55, -213.85],
    [310.91, 992.16, -43.03],
    [-152.42, 671.32, -43.03],
    [332.78, 408.02, 292.02],
    [780.69, 497.55, -43.03],
    [700.32, 0.0, -43.03],
    [0.0, 0.0, -43.03],
];
const APEX5_LOOPS: [&[usize]; 11] = [
    &[0, 1, 2, 3, 4],
    &[5, 6, 7],
    &[8, 7, 9],
    &[5, 7, 8],
    &[9, 7, 10],
    &[6, 10, 7],
    &[1, 0, 9, 10],
    &[5, 8, 4, 3],
    &[4, 8, 9, 0],
    &[2, 6, 5, 3],
    &[1, 10, 6, 2],
];
const APEX5_NAMES: [&str; 11] = ["bottom", "roof1", "roof2", "roof3", "roof4", "roof5", "wall1", "wall2", "wall3", "wall4", "wall5"];

const SHAPES: [&str; 9] = ["cube", "L", "U", "T", "star", "valley", "ridge", "vtilt", "apex5"];

fn signed_volume(points: &[DVec3], rings: &[Vec<usize>]) -> f64 {
    rings.iter().map(|r| points[r[0]].dot(newell_usize(points, r)) / 6.0).sum()
}

fn newell_usize(points: &[DVec3], ring: &[usize]) -> DVec3 {
    let r: Vec<u32> = ring.iter().map(|&i| i as u32).collect();
    newell(points, &r)
}

/// The shape as data, and its faces by name.
fn shape(name: &str) -> (PanelMesh, HashMap<String, usize>) {
    if let Some(mut outline) = prism_outline(name) {
        let area: f64 = (0..outline.len())
            .map(|i| {
                let ([x1, y1], [x2, y2]) = (outline[i], outline[(i + 1) % outline.len()]);
                x1 * y2 - x2 * y1
            })
            .sum();
        if area < 0.0 {
            outline.reverse();
        }
        let n = outline.len();
        let points: Vec<DVec3> = outline
            .iter()
            .map(|[x, y]| DVec3::new(*x, *y, 0.0))
            .chain(outline.iter().map(|[x, y]| DVec3::new(*x, *y, PRISM_HEIGHT)))
            .collect();
        let mut faces: Vec<Vec<usize>> = vec![(0..n).rev().collect(), (n..2 * n).collect()];
        faces.extend((0..n).map(|i| vec![i, (i + 1) % n, n + (i + 1) % n, n + i]));
        let mut names: HashMap<String, usize> = HashMap::from([("bottom".into(), 0), ("top".into(), 1)]);
        for i in 0..n {
            // The side names follow the outline AS WRITTEN
            let index = if area < 0.0 { 2 + (2 * n - 2 - i) % n } else { 2 + i };
            names.insert(format!("side{i}"), index);
        }
        return (PanelMesh { points, faces, ..Default::default() }, names);
    }
    if name == "apex5" {
        let points = APEX5_POINTS.iter().map(|p| DVec3::from_array(*p)).collect();
        let faces = APEX5_LOOPS.iter().map(|l| l.to_vec()).collect();
        let names = APEX5_NAMES.iter().enumerate().map(|(i, n)| (n.to_string(), i)).collect();
        return (PanelMesh { points, faces, ..Default::default() }, names);
    }
    let t = valley_transform(name).expect("a shape");
    let mut points: Vec<DVec3> = Vec::new();
    let mut faces: Vec<Vec<usize>> = Vec::new();
    let mut names = HashMap::new();
    for (face, corners) in VALLEY_FACES {
        let ring = corners
            .iter()
            .map(|c| {
                let p = t.transform_point3(DVec3::from_array(*c));
                match points.iter().position(|o| o.distance(p) < 0.0254) {
                    Some(i) => i,
                    None => {
                        points.push(p);
                        points.len() - 1
                    }
                }
            })
            .collect();
        faces.push(ring);
        names.insert(face.to_string(), faces.len() - 1);
    }
    if signed_volume(&points, &faces) < 0.0 {
        faces.iter_mut().for_each(|f| f.reverse()); // Mirrored
    }
    (PanelMesh { points, faces, ..Default::default() }, names)
}

struct Case {
    shape: &'static str,
    /// Empty: every face, in the mesh's order.
    faces: Vec<&'static str>,
    joint: Joint,
    miters: Vec<[&'static str; 2]>,
    flats: Vec<[&'static str; 2]>,
    outward: bool,
    volume: Option<f64>,
}

fn case(shape: &'static str, faces: &[&'static str], joint: Joint, outward: bool) -> Case {
    Case { shape, faces: faces.to_vec(), joint, miters: Vec::new(), flats: Vec::new(), outward, volume: None }
}

fn cases() -> Vec<(String, Case)> {
    let mut out = Vec::new();
    for (shape, volume_in, volume_out) in [("valley", 21.48, 25.66), ("cube", 18.16, 21.53), ("L", 14.92, 18.29), ("U", 21.72, 26.25)] {
        for joint in [Joint::Flat, Joint::Mitre] {
            for (outward, volume) in [(false, volume_in), (true, volume_out)] {
                let mut c = case(shape, &[], joint, outward);
                c.volume = Some(volume);
                out.push((format!("{shape}_all_{joint:?}_{}", if outward { "out" } else { "in" }), c));
            }
        }
    }
    use Joint::{Flat, Mitre};
    // Reflex edge, flat: the second slope runs past the valley to the first's offset plane
    out.push(("valley_slopes_flat_in".into(), case("valley", &["slope_a", "slope_b"], Flat, false)));
    out.push(("valley_slopes_flat_out".into(), case("valley", &["slope_a", "slope_b"], Flat, true)));
    // Partial selection across the valley: topology change across the thickness
    out.push(("valley_slopes_front_right_in".into(), case("valley", &["front", "slope_a", "slope_b", "right"], Flat, false)));
    // Degree 4 vertex, mixed joints: slope_a stretched past the valley runs into right's
    // thickness, which it only meets at the valley end (500, 500)
    let mut c = case("ridge", &["slope_b", "slope_a", "right"], Flat, false);
    c.miters = vec![["right", "slope_b"]];
    out.push(("ridge_degree4_mixed_in".into(), c));
    // Reflex outline corner, mixed joints (the L inner corner)
    let mut c = case("L", &["bottom", "side2", "side3"], Flat, false);
    c.miters = vec![["bottom", "side2"]];
    out.push(("L_reflex_corner_mixed_in".into(), c));
    let mut c = case("L", &["side3", "bottom", "side2"], Mitre, true);
    c.flats = vec![["side2", "side3"]];
    out.push(("L_reflex_corner_mixed_out".into(), c));
    // U arm ends: coplanar faces, the sides must not pair across the arms
    out.push(("U_arm_ends_in".into(), case("U", &["top", "side2", "side6", "side4"], Mitre, false)));
    let mut c = case("star", &[], Mitre, true);
    c.flats = vec![["side0", "top"], ["side3", "bottom"], ["side6", "side7"]];
    out.push(("star_all_mixed_out".into(), c));
    // A fan trim triangle sharing the corner and running along the outline edges
    out.push(("vtilt_fan_trim_on_outline_out".into(), case("vtilt", &["right", "left", "back", "slope_a"], Flat, true)));
    // A section edge on two planes (the bisector of a zone and the first slope's offset plane)
    let mut c = case("valley", &["back", "right", "front", "bottom", "slope_a", "slope_b"], Flat, false);
    c.miters =
        vec![["front", "slope_b"], ["right", "back"], ["right", "slope_b"], ["slope_a", "left"], ["left", "back"], ["left", "bottom"]];
    out.push(("valley_edge_on_two_planes_mixed_in".into(), c));
    // Degree 4 vertex: the zone touches the later panel's up level at a point inside its
    // section — yielding it would pinch that panel, the other one yields
    let mut c = case("valley", &["slope_b", "back", "slope_a", "bottom", "left", "front"], Flat, true);
    c.miters = vec![
        ["front", "right"],
        ["front", "slope_b"],
        ["right", "back"],
        ["right", "slope_b"],
        ["slope_a", "back"],
        ["left", "back"],
        ["left", "bottom"],
    ];
    out.push(("valley_degree4_zone_pinch_mixed_out".into(), c));
    // Degree 4 vertex: the zone a tetrahedron standing on a corner of the up level
    let mut c = case("valley", &["bottom", "back", "slope_a", "front", "right", "left", "slope_b"], Flat, true);
    c.miters = vec![
        ["front", "slope_b"],
        ["front", "bottom"],
        ["right", "back"],
        ["slope_a", "slope_b"],
        ["slope_a", "back"],
        ["left", "back"],
        ["left", "bottom"],
        ["back", "bottom"],
    ];
    out.push(("valley_degree4_zone_on_corner_mixed_out".into(), c));
    // Degree 5 apex: two apexes between a side's ground and up edges
    out.push(("apex5_two_apexes_side_in".into(), case("apex5", &["roof4", "roof2", "roof3"], Flat, false)));
    out.push(("apex5_two_apexes_side_out".into(), case("apex5", &["roof4", "roof2", "roof3"], Flat, true)));
    // Degree 5 apex, roof3 mitred with its fan faces roof4 and roof5: wall1 tapers to an apex
    // 0.04 mm off its up level (a side OCL's SketchUp refuses to draw, kept here)
    let mut c = case("apex5", &["wall5", "roof5", "roof2", "roof3", "roof4", "wall1"], Flat, false);
    c.miters = vec![
        ["bottom", "wall1"],
        ["bottom", "wall2"],
        ["roof1", "wall4"],
        ["roof1", "roof5"],
        ["roof1", "roof3"],
        ["roof2", "roof4"],
        ["roof4", "roof5"],
        ["roof5", "wall5"],
    ];
    out.push(("apex5_fan_bisectors_corner_mixed_in".into(), c));
    out
}

fn paneling(mesh: &PanelMesh, names: &HashMap<String, usize>, c: &Case) -> Paneling {
    let faces = if c.faces.is_empty() { (0..mesh.faces.len()).collect() } else { c.faces.iter().map(|n| names[*n]).collect() };
    let mut joints = HashMap::new();
    for (joint, pairs) in [(Joint::Mitre, &c.miters), (Joint::Flat, &c.flats)] {
        for [a, b] in pairs {
            let edge = mesh.edge_between(names[*a], names[*b]).unwrap_or_else(|| panic!("no edge between {a} and {b}"));
            joints.insert(edge, joint);
        }
    }
    Paneling { faces, thickness: if c.outward { THICKNESS } else { -THICKNESS }, joint: c.joint, joints }
}

/// The failure of a run, or none: a panel per face, each a closed, manifold, orientable solid;
/// the volume when known.
fn failure(mesh: &PanelMesh, p: &Paneling, volume: Option<f64>) -> (Option<String>, f64) {
    let panels = panels(mesh, p);
    let mut litres = 0.0;
    let mut fail = None;
    if panels.len() != p.faces.len() {
        fail = Some(format!("{} panels for {} faces", panels.len(), p.faces.len()));
    }
    for panel in &panels {
        match panel.polyhedron().0.oriented() {
            Ok((_, v)) => litres += v / 1e6,
            Err(e) => {
                fail.get_or_insert(format!("panel of face {}: {e}", panel.face));
            }
        }
    }
    if fail.is_none()
        && let Some(v) = volume
        && (litres - v).abs() > VOLUME_TOLERANCE
    {
        fail = Some(format!("volume {litres:.2} L expected {v}"));
    }
    (fail, litres)
}

#[test]
fn the_named_cases_make_their_panels() {
    let mut failures = Vec::new();
    for (name, c) in cases() {
        let (mesh, names) = shape(c.shape);
        let (fail, _) = failure(&mesh, &paneling(&mesh, &names, &c), c.volume);
        if let Some(f) = fail {
            failures.push(format!("{name}: {f}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A small seeded generator (SplitMix64): OCL's random corpus, with its own draws.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }

    fn below(&mut self, n: usize) -> usize {
        ((self.next() * n as f64) as usize).min(n - 1)
    }
}

const SEEDS: u64 = 30;

/// Every shape, seeded random selections (order shuffled), joints uniform flat, uniform mitre
/// or mixed per edge, both directions.
#[test]
fn the_random_corpus_makes_its_panels() {
    let mut failures = Vec::new();
    let mut count = 0;
    for shape_name in SHAPES {
        let (mesh, _) = shape(shape_name);
        for seed in 0..SEEDS {
            for outward in [false, true] {
                let mut rng = Rng(seed * 31 + shape_name.len() as u64 + if outward { 7 } else { 0 });
                let mode = seed % 3;
                let all: Vec<usize> = (0..mesh.faces.len()).collect();
                let mut faces: Vec<usize> =
                    if seed == 0 { all.clone() } else { all.iter().copied().filter(|_| rng.next() < 0.6).collect() };
                if faces.len() < 2 {
                    let a = rng.below(all.len());
                    let b = (a + 1 + rng.below(all.len() - 1)) % all.len();
                    faces = vec![a, b];
                }
                for i in (1..faces.len()).rev() {
                    let j = rng.below(i + 1);
                    faces.swap(i, j);
                }
                let mut joints = HashMap::new();
                if mode == 2 {
                    let mut edges: Vec<Edge> = Vec::new();
                    for f in 0..mesh.faces.len() {
                        let ring = &mesh.faces[f];
                        for i in 0..ring.len() {
                            let e = mesh::edge_key(ring[i], ring[(i + 1) % ring.len()]);
                            if !edges.contains(&e) {
                                edges.push(e);
                            }
                        }
                    }
                    for e in edges {
                        if rng.next() < 0.5 {
                            joints.insert(e, Joint::Mitre);
                        }
                    }
                }
                let p = Paneling {
                    faces,
                    thickness: if outward { THICKNESS } else { -THICKNESS },
                    joint: if mode == 1 { Joint::Mitre } else { Joint::Flat },
                    joints,
                };
                count += 1;
                if let (Some(f), _) = failure(&mesh, &p, None) {
                    failures.push(format!(
                        "{shape_name} seed={seed} mode={mode} {}: {f} ({:?})",
                        if outward { "out" } else { "in" },
                        p.faces
                    ));
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}/{count} failed:\n{}", failures.len(), failures.join("\n"));
}

/// The cube's panels by hand: inward, its outside kept, 75 L less a cube of 464 × 464 × 264.
#[test]
fn a_cube_lined_inward_keeps_its_outside() {
    let (mesh, _) = shape("cube");
    let p = Paneling { faces: (0..6).collect(), thickness: -18.0, joint: Joint::Flat, joints: HashMap::new() };
    let panels = panels(&mesh, &p);
    assert_eq!(panels.len(), 6);
    let (min, max) = panels
        .iter()
        .flat_map(|p| p.faces.iter().flat_map(|(f, _)| f.iter().copied()))
        .fold((DVec3::splat(f64::MAX), DVec3::splat(f64::MIN)), |(lo, hi), q| (lo.min(q), hi.max(q)));
    assert!(min.distance(DVec3::ZERO) < 1e-6 && max.distance(DVec3::new(500., 500., 300.)) < 1e-6, "{min} {max}");
    // The bottom, first, runs through: its ground is the whole face.
    let bottom = &panels[0];
    let ground: Vec<&Vec<DVec3>> = bottom.faces.iter().filter(|(_, k)| *k == PanelFace::Ground).map(|(f, _)| f).collect();
    assert_eq!(ground.len(), 1);
    assert_eq!(ground[0].len(), 4);
    // Every side of the bottom is on a face of the source.
    assert!(bottom.faces.iter().all(|(_, k)| !matches!(k, PanelFace::Side(None))));
}

/// The oriented triangles of a polyhedron (a fan per loop: a planar polygon's solid angle is
/// its fan's, concave too).
fn triangles(poly: &Polyhedron) -> Vec<[DVec3; 3]> {
    let (poly, _) = poly.oriented().expect("a solid");
    let v = |i: u32| poly.vertices[i as usize];
    poly.faces.iter().flat_map(|f| f.loops.iter()).flat_map(|l| (1..l.len() - 1).map(move |k| [v(l[0]), v(l[k]), v(l[k + 1])])).collect()
}

/// The winding number of `p` (Van Oosterom and Strackee's solid angles): 1 inside, 0 outside.
fn winding(triangles: &[[DVec3; 3]], p: DVec3) -> f64 {
    let mut total = 0.0;
    for [a, b, c] in triangles {
        let (a, b, c) = (*a - p, *b - p, *c - p);
        let (la, lb, lc) = (a.length(), b.length(), c.length());
        let num = a.dot(b.cross(c));
        let den = la * lb * lc + a.dot(b) * lc + b.dot(c) * la + c.dot(a) * lb;
        total += 2.0 * num.atan2(den);
    }
    total / (4.0 * PI)
}

/// The volume two panels share (mm³), sampled on a grid of `step` across their common box, off
/// any round coordinate so that no sample lies on a face they share.
fn overlap(a: &Polyhedron, b: &Polyhedron, step: f64) -> f64 {
    let bounds =
        |p: &Polyhedron| p.vertices.iter().fold((DVec3::splat(f64::MAX), DVec3::splat(f64::MIN)), |(lo, hi), q| (lo.min(*q), hi.max(*q)));
    let ((a0, a1), (b0, b1)) = (bounds(a), bounds(b));
    let (lo, hi) = (a0.max(b0), a1.min(b1));
    if (hi - lo).min_element() <= 0.0 {
        return 0.0;
    }
    let (ta, tb) = (triangles(a), triangles(b));
    let phase = DVec3::new(0.3271, 0.2843, 0.1529) * step;
    let mut inside = 0usize;
    let mut z = lo.z + phase.z;
    while z < hi.z {
        let mut y = lo.y + phase.y;
        while y < hi.y {
            let mut x = lo.x + phase.x;
            while x < hi.x {
                let p = DVec3::new(x, y, z);
                if winding(&ta, p) > 0.5 && winding(&tb, p) > 0.5 {
                    inside += 1;
                }
                x += step;
            }
            y += step;
        }
        z += step;
    }
    inside as f64 * step.powi(3)
}

/// No two panels of a named case overlap (OCL's check, by Meshy: under 0.05 cm³), sampled every
/// 4 mm: one sample inside both (64 mm³) is already too much. The sampling itself checked on a
/// panel against itself, its volume found again (to a quarter: 18 mm sampled every 4).
#[test]
fn the_named_cases_panels_do_not_overlap() {
    // A case per thread: the sampling is the test's cost.
    let failures: Vec<String> = std::thread::scope(|scope| {
        let runs: Vec<_> = cases()
            .into_iter()
            .map(|(name, c)| {
                scope.spawn(move || {
                    let (mesh, names) = shape(c.shape);
                    let polys: Vec<(usize, Polyhedron)> =
                        panels(&mesh, &paneling(&mesh, &names, &c)).iter().map(|p| (p.face, p.polyhedron().0)).collect();
                    let mut failures = Vec::new();
                    if let Some((_, first)) = polys.first() {
                        let (_, volume) = first.oriented().expect("a solid");
                        let sampled = overlap(first, first, 4.0);
                        if (sampled - volume).abs() > 0.25 * volume {
                            failures.push(format!("{name}: sampled {sampled} against {volume}"));
                        }
                    }
                    for i in 0..polys.len() {
                        for j in i + 1..polys.len() {
                            let v = overlap(&polys[i].1, &polys[j].1, 4.0);
                            if v > 50.0 {
                                failures.push(format!("{name}: {}/{} overlap {:.2} cm³", polys[i].0, polys[j].0, v / 1000.0));
                            }
                        }
                    }
                    failures
                })
            })
            .collect();
        runs.into_iter().flat_map(|r| r.join().expect("a run")).collect()
    });
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// The named cases' panels as SolidCore makes them: each an exact solid of the volume its
/// polyhedron has.
#[cfg(feature = "engine")]
#[test]
fn the_named_cases_are_exact_solids() {
    use crate::Solid;
    let mut failures = Vec::new();
    for (name, c) in cases() {
        let (mesh, names) = shape(c.shape);
        for panel in panels(&mesh, &paneling(&mesh, &names, &c)) {
            let (poly, _) = panel.polyhedron();
            let (_, volume) = poly.oriented().expect("a solid");
            match Solid::from_polyhedron(&poly) {
                Ok(s) => {
                    let v = s.volume().unwrap_or(0.0);
                    if (v - volume).abs() > 1e-3 * volume.max(1.0) {
                        failures.push(format!("{name}: face {} volume {v} against {volume}", panel.face));
                    }
                }
                Err(e) => failures.push(format!("{name}: face {}: {e:?}", panel.face)),
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A box drawn in Skraft, its faces named by its record index (a free shape's).
#[cfg(feature = "engine")]
fn drawn_box() -> crate::Solid {
    crate::Solid::new_box(DVec3::ZERO, DVec3::new(500.0, 500.0, 300.0)).expect("a box")
}

#[cfg(feature = "engine")]
#[test]
fn a_solid_reads_as_its_faces_outward() {
    let solid = drawn_box();
    let (mesh, records) = PanelMesh::from_record(solid.record()).expect("a polyhedral solid");
    assert_eq!(mesh.faces.len(), 6);
    assert_eq!(records.len(), 6);
    let center = DVec3::new(250.0, 250.0, 150.0);
    for ring in &mesh.faces {
        assert_eq!(ring.len(), 4);
        let n = newell_usize(&mesh.points, ring);
        let c = ring.iter().map(|&i| mesh.points[i]).sum::<DVec3>() / 4.0;
        assert!(n.dot(c - center) > 0.0, "a face turned inward");
    }
}

/// Is every edge of `mesh` between exactly two of its faces, run once each way?
#[cfg(feature = "engine")]
fn closed(mesh: &PanelMesh) -> bool {
    let mut runs: HashMap<(usize, usize), i32> = HashMap::new();
    for ring in &mesh.faces {
        for i in 0..ring.len() {
            *runs.entry((ring[i], ring[(i + 1) % ring.len()])).or_default() += 1;
        }
    }
    runs.iter().all(|(&(a, b), &n)| n == 1 && runs.get(&(b, a)) == Some(&1))
}

/// A cylinder: its caps planar, its side cut in facets; closed. A cap lined inward is a disc of
/// the thickness, its outline the facets' chords: its volume a cylinder's to a hundredth.
#[cfg(feature = "engine")]
#[test]
fn a_cylinder_s_side_is_cut_in_facets() {
    let cylinder = crate::Solid::new_cylinder(DVec3::ZERO, 100.0, 300.0).expect("a cylinder");
    let (mesh, records) = cylinder.panel_mesh().expect("a source");
    assert_eq!(records.len(), mesh.faces.len());
    assert_eq!((0..mesh.faces.len()).filter(|&f| !mesh.is_facet(f)).count(), 2);
    assert!(closed(&mesh), "open or non-manifold");
    let caps: Vec<usize> = (0..mesh.faces.len()).filter(|&f| !mesh.is_facet(f)).collect();
    for thickness in [-18.0, 18.0] {
        let p = Paneling { faces: caps.clone(), thickness, joint: Joint::Flat, joints: HashMap::new() };
        let panels = panels(&mesh, &p);
        assert_eq!(panels.len(), 2);
        let (poly, _) = panels[0].polyhedron();
        let (_, volume) = poly.oriented().expect("a solid");
        // Bounded square by the side's facets: a disc of the cylinder's radius either way.
        let expected = std::f64::consts::PI * 100.0 * 100.0 * 18.0;
        assert!((volume - expected).abs() < 0.01 * expected, "{thickness}: {volume} against {expected}");
        crate::Solid::from_polyhedron(&poly).expect("an exact solid");
    }
}

/// A board with a rounded corner (a prism, one corner filleted): its planar faces lined, the
/// caps' outlines following the round's facets, the sides stopping square where the round
/// leaves them; every panel a solid, none overlapping.
#[cfg(feature = "engine")]
#[test]
fn a_rounded_corner_bounds_its_neighbours_by_its_facets() {
    use crate::profile::Corner;
    let corner = |x: f64, y: f64, fillet: f64, id: u32| Corner { p: glam::DVec2::new(x, y), bulge: 0.0, fillet, id };
    let profile = vec![corner(0.0, 0.0, 0.0, 1), corner(600.0, 0.0, 0.0, 2), corner(600.0, 400.0, 80.0, 3), corner(0.0, 400.0, 0.0, 4)];
    let prism = crate::Solid::new_prism(DVec3::ZERO, &profile, 300.0).expect("a prism");
    let (mesh, _) = prism.panel_mesh().expect("a source");
    assert!(closed(&mesh), "open or non-manifold");
    let planar: Vec<usize> = (0..mesh.faces.len()).filter(|&f| !mesh.is_facet(f)).collect();
    assert_eq!(planar.len(), 6, "two caps and four sides");
    for joint in [Joint::Flat, Joint::Mitre] {
        for thickness in [-18.0, 18.0] {
            let p = Paneling { faces: planar.clone(), thickness, joint, joints: HashMap::new() };
            let panels = panels(&mesh, &p);
            assert_eq!(panels.len(), 6, "{joint:?} {thickness}");
            let polys: Vec<Polyhedron> = panels.iter().map(|q| q.polyhedron().0).collect();
            // The back (y = 400) stops square where the round leaves it, at x = 520.
            let back = panels.iter().find(|q| q.frame.matrix3.z_axis.distance(DVec3::Y) < 1e-9).expect("the back");
            let reach = back.faces.iter().flat_map(|(f, _)| f.iter()).map(|p| p.x).fold(f64::MIN, f64::max);
            assert!((reach - 520.0).abs() < 1e-6, "{joint:?} {thickness}: the back reaches {reach}");
            for poly in &polys {
                poly.oriented().expect("a solid");
                crate::Solid::from_polyhedron(poly).expect("an exact solid");
            }
            for i in 0..polys.len() {
                for j in i + 1..polys.len() {
                    let v = overlap(&polys[i], &polys[j], 4.0);
                    assert!(v <= 50.0, "{joint:?} {thickness}: {i}/{j} overlap {v} mm³");
                }
            }
        }
    }
}

/// Each panel of a drawn box made by the kernel task's way: the faces by name, the panel built
/// in its axes; the volumes the corpus's, its faces named — the face lined, the face across, the
/// sides by the source's faces.
#[cfg(feature = "engine")]
#[test]
fn a_drawn_box_is_panelled_by_its_face_names() {
    use crate::names::{FaceName, InputNames};
    let solid = drawn_box();
    let names = InputNames::Recipe(None);
    let tags = source_tags(solid.record(), &names);
    let (mesh, records) = PanelMesh::from_record(solid.record()).unwrap();
    let order: Vec<_> = records.iter().map(|&r| tags[r as usize][0].clone()).collect();
    let mut litres = 0.0;
    let plain = Paneling { faces: (0..6).collect(), thickness: -18.0, joint: Joint::Flat, joints: HashMap::new() };
    let computed = panels(&mesh, &plain);
    for (i, key) in order.iter().enumerate() {
        let task = PanelTask {
            faces: order.clone(),
            thickness: -18.0,
            joint: Joint::Flat,
            joints: Vec::new(),
            key: key.clone(),
            candidates: Vec::new(),
            mirrored: false,
        };
        let (panel, map, made) = solid.panel_named(&names, &task).expect("a panel");
        // Its axes the panel's own.
        let frame = computed.iter().find(|p| p.face == i).unwrap().frame;
        assert!(made.frame.abs_diff_eq(frame, 1e-9));
        assert!(made.equal.is_none());
        litres += panel.volume().unwrap() / 1e6;
        // Built in its axes: its thickness along blue.
        let (lo, hi) = panel.bounds().unwrap();
        assert!(((hi - lo).z - 18.0).abs() < 1e-6, "{i}: {lo} {hi}");
        let map = map.expect("a face map");
        assert_eq!(map.len(), panel.record().faces.len());
        assert!(map.iter().all(|t| t.len() == 1), "{i}: a face unnamed or twice: {map:?}");
        let levels = map.iter().filter(|t| t[0].path == vec![PANEL_LEVEL]).count();
        assert_eq!(levels, 2);
        assert!(map.iter().any(|t| t[0].face == FaceName::Bottom) && map.iter().any(|t| t[0].face == FaceName::Top));
        assert!(map.iter().filter(|t| t[0].path.first() == Some(&PANEL_SOURCE)).count() == 4);
    }
    assert!((litres - 18.16).abs() < 0.01, "{litres}");
}

/// A box's bottom and top, lined first, are equal: mirrored when a mirror may be used (OCL's
/// « Pose en miroir », the placement nearest the identity), else turned half round; a side is
/// not equal to them.
#[test]
fn equal_panels_lie_on_one_another() {
    let (mesh, names) = shape("cube");
    let p = Paneling { faces: (0..6).collect(), thickness: -18.0, joint: Joint::Flat, joints: HashMap::new() };
    let panels = panels(&mesh, &p);
    let of = |n: &str| panels.iter().find(|q| q.face == names[n]).unwrap();
    let (bottom, top, side) = (of("bottom"), of("top"), of("side0"));
    let mirrored = top.congruent(bottom, true).expect("equal");
    assert!(mirrored.matrix3.determinant() < 0.0);
    let turned = top.congruent(bottom, false).expect("equal");
    assert!(turned.matrix3.determinant() > 0.0);
    for t in [mirrored, turned] {
        // The bottom's front face, outside, onto the top's.
        assert!(t.transform_point3(bottom.front).distance(top.front) < 1e-6);
    }
    assert!(side.congruent(bottom, true).is_none());
}

/// A panel's axes: blue on the outward normal of its face, red along its longest edge.
#[test]
fn a_panel_has_its_face_s_axes() {
    let (mesh, names) = shape("L");
    let p = Paneling { faces: vec![names["bottom"]], thickness: -18.0, joint: Joint::Flat, joints: HashMap::new() };
    let panel = &panels(&mesh, &p)[0];
    assert!(panel.frame.matrix3.z_axis.distance(DVec3::NEG_Z) < 1e-9);
    let x = panel.frame.matrix3.x_axis;
    assert!((x.x.abs() - 1.0).abs() < 1e-9 || (x.y.abs() - 1.0).abs() < 1e-9, "{x}");
    assert!((panel.frame.matrix3.determinant() - 1.0).abs() < 1e-9);
}

/// [`crate::Task::Panel`] in a job, through its messages (as the web worker gets it): the panel
/// with its face map.
#[cfg(feature = "engine")]
#[test]
fn a_panel_task_makes_its_panel() {
    use std::sync::Arc;

    use crate::names::InputNames;
    use crate::{Job, Output, SlabNames, Task};
    let solid = drawn_box();
    let names = InputNames::Recipe(None);
    let tags = source_tags(solid.record(), &names);
    let (mesh, records) = PanelMesh::from_record(solid.record()).unwrap();
    // The first face and the one across from it lined first: both run through, equal.
    let normal = |f: usize| newell_usize(&mesh.points, &mesh.faces[f]).normalize();
    let across = (1..6).find(|&f| normal(f).dot(normal(0)) < -0.99).expect("the face across");
    let mut faces = vec![0, across];
    faces.extend((1..6).filter(|&f| f != across));
    let order: Vec<_> = faces.iter().map(|&f| tags[records[f] as usize][0].clone()).collect();
    let panel = PanelTask {
        faces: order.clone(),
        thickness: -18.0,
        joint: Joint::Flat,
        joints: Vec::new(),
        key: order[1].clone(),
        candidates: vec![order[2].clone(), order[0].clone()],
        mirrored: true,
    };
    let job = Job {
        inputs: vec![Arc::new(solid)],
        tasks: vec![Task::Panel { solid: 0, names: SlabNames::Given(names), panel: Box::new(panel) }],
    };
    let job: Job = crate::decode(&crate::encode(&job).unwrap()).unwrap();
    let result = crate::run(&job);
    match result.as_deref() {
        Ok([Output::Panel { solid, faces: Some(faces), made, .. }]) => {
            // It runs through: its face's area by the thickness, in its own axes.
            let area = newell_usize(&mesh.points, &mesh.faces[across]).length() / 2.0;
            assert!((solid.volume().unwrap() - area * 18.0).abs() < 1e-3);
            assert_eq!(faces.len(), 6);
            assert!(made.frame.matrix3.z_axis.distance(normal(across)) < 1e-9);
            // Equal to the second candidate (the first face), mirrored onto it.
            let (which, t) = made.equal.expect("equal");
            assert_eq!(which, 1);
            assert!(t.matrix3.determinant() < 0.0);
        }
        other => panic!("{other:?}"),
    }
}

/// A panel's triangles cover its faces, no more: each within its box.
#[test]
fn a_panel_s_triangles_lie_on_it() {
    let (mesh, _) = shape("L");
    let p = Paneling { faces: (0..mesh.faces.len()).collect(), thickness: -18.0, joint: Joint::Flat, joints: HashMap::new() };
    for panel in panels(&mesh, &p) {
        let corners: Vec<DVec3> = panel.faces.iter().flat_map(|(f, _)| f.iter().copied()).collect();
        let (lo, hi) = corners.iter().fold((DVec3::splat(f64::MAX), DVec3::splat(f64::MIN)), |(l, h), c| (l.min(*c), h.max(*c)));
        let tris = panel.triangles();
        assert!(!tris.is_empty());
        for t in &tris {
            for c in t {
                assert!(c.cmpge(lo - 1e-3).all() && c.cmple(hi + 1e-3).all(), "face {}: {c} out of {lo} {hi}", panel.face);
            }
        }
        // Their area, the faces' own.
        let area: f64 = tris.iter().map(|[a, b, c]| (*b - *a).cross(*c - *a).length() / 2.0).sum();
        let faces: f64 = panel.faces.iter().map(|(f, _)| newell(f, &(0..f.len() as u32).collect::<Vec<_>>()).length() / 2.0).sum();
        assert!((area - faces).abs() < 1e-3 * faces, "face {}: {area} against {faces}", panel.face);
    }
}

/// Timings of a curved source (ignored; run with `cargo nextest run --workspace
/// bench_curved_source --run-ignored only --no-capture`): its mesh, its panels computed, their
/// solids — a cylinder's facets, long and thin, once cost most of it.
#[cfg(feature = "engine")]
#[test]
#[ignore]
fn bench_curved_source() {
    use crate::profile::Corner;
    use std::time::Instant;
    let ms = |t: Instant| t.elapsed().as_secs_f64() * 1e3;
    let corner = |x: f64, y: f64, id: u32| Corner { p: glam::DVec2::new(x, y), bulge: 0.0, fillet: 80.0, id };
    let profile = vec![corner(0.0, 0.0, 1), corner(600.0, 0.0, 2), corner(600.0, 400.0, 3), corner(0.0, 400.0, 4)];
    let sources = [
        ("box, 4 rounded corners", crate::Solid::new_prism(DVec3::ZERO, &profile, 300.0).expect("a prism")),
        ("cylinder Ø 600", crate::Solid::new_cylinder(DVec3::ZERO, 300.0, 300.0).expect("a cylinder")),
    ];
    for (name, solid) in sources {
        let t = Instant::now();
        let display = solid.display().expect("a display");
        let display_ms = ms(t);
        let t = Instant::now();
        let (mesh, _) = PanelMesh::from_faceted(solid.record(), &display.mesh).expect("a source");
        let mesh_ms = ms(t);
        let planar: Vec<usize> = (0..mesh.faces.len()).filter(|&f| !mesh.is_facet(f)).collect();
        let facets = mesh.faces.len() - planar.len();
        let p = Paneling { faces: planar, thickness: -18.0, joint: Joint::Flat, joints: HashMap::new() };
        let t = Instant::now();
        let all = panels(&mesh, &p);
        let panels_ms = ms(t);
        let t = Instant::now();
        for q in &all {
            crate::Solid::from_polyhedron(&q.polyhedron().0).expect("a solid");
        }
        let solids_ms = ms(t);
        eprintln!(
            "{name:<24} {facets:>4} facets  display {display_ms:>7.1} ms  mesh {mesh_ms:>7.1} ms  panels {panels_ms:>6.1} ms  solids {solids_ms:>6.1} ms"
        );
    }
}
