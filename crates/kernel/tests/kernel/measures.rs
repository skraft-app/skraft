//! `Task::Measure`: a solid's volume, its faces' areas and its edges' lengths, exact on curved ones.

use std::f64::consts::PI;
use std::sync::Arc;

use glam::DVec3;
use skraft_kernel::{BooleanOp, Job, Measures, Output, Primitive, Solid, Task, decode, encode, run};

fn measured(s: &Solid) -> Measures {
    let job = Job { inputs: vec![Arc::new(s.clone())], tasks: vec![Task::Measure { solid: 0 }] };
    // As the web worker gets and gives them.
    let job: Job = decode(&encode(&job).unwrap()).unwrap();
    match decode::<Vec<Output>>(&encode(&run(&job).unwrap()).unwrap()).unwrap().remove(0) {
        Output::Measures(m) => m.unwrap(),
        o => panic!("{o:?}"),
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-5 * b.abs().max(1.0)
}

/// Has `s` `n` faces of that area, their edges that long?
fn has(s: &Solid, m: &Measures, n: usize, area: f64, perimeter: f64) -> bool {
    let around = |f: usize| s.face_contour(f as u32).into_iter().map(|e| m.edges[e as usize].unwrap()).sum::<f64>();
    m.faces.iter().enumerate().filter(|(f, a)| near(a.unwrap(), area) && near(around(*f), perimeter)).count() == n
}

#[test]
fn a_board_bored_through() {
    let board = Primitive::Box { origin: DVec3::ZERO, size: DVec3::new(600.0, 400.0, 18.0) }.build().unwrap();
    let m = measured(&board);
    assert!(near(m.volume.unwrap(), 600.0 * 400.0 * 18.0), "{m:?}");
    assert!(
        m.faces.len() == 6
            && has(&board, &m, 2, 240_000.0, 2000.0)
            && has(&board, &m, 2, 10_800.0, 1236.0)
            && has(&board, &m, 2, 7200.0, 836.0),
        "{m:?}"
    );

    let bit = Primitive::Cylinder { origin: DVec3::new(300.0, 200.0, -10.0), radius: 20.0, height: 50.0 }.build().unwrap();
    let bored = board.boolean(&bit, BooleanOp::Difference).unwrap();
    let m = measured(&bored);
    assert!(near(m.volume.unwrap(), (240_000.0 - 400.0 * PI) * 18.0), "{m:?}");
    // The hole's edge is the face's too; the bore's seam is not its.
    assert!(has(&bored, &m, 2, 240_000.0 - 400.0 * PI, 2000.0 + 40.0 * PI), "{m:?}");
    let bore: f64 = m.faces.iter().flatten().sum::<f64>() - 2.0 * (240_000.0 - 400.0 * PI + 10_800.0 + 7200.0);
    assert!(near(bore, 40.0 * PI * 18.0), "{bore}");
}

#[test]
fn round_solids() {
    let cylinder = Primitive::Cylinder { origin: DVec3::ZERO, radius: 50.0, height: 100.0 }.build().unwrap();
    let m = measured(&cylinder);
    assert!(near(m.volume.unwrap(), PI * 250_000.0) && has(&cylinder, &m, 2, 2500.0 * PI, 100.0 * PI), "{m:?}");
    let sphere = Primitive::Sphere { center: DVec3::new(10.0, 0.0, 0.0), radius: 30.0 }.build().unwrap();
    let m = measured(&sphere);
    let area: f64 = m.faces.iter().map(|f| f.unwrap()).sum();
    assert!(near(area, 3600.0 * PI) && near(m.volume.unwrap(), 36_000.0 * PI), "{m:?}");
}

#[test]
fn an_empty_part_holds_nothing() {
    assert_eq!(measured(&Solid::empty()), Measures { volume: Some(0.0), ..Default::default() });
}
