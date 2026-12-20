//! What the display mesh costs at its tolerance, 0.1 mm whatever the solid's size, beside the
//! one before (1/1000 of each solid's box diagonal) and a few others (docs/render/display.md#tessellation;
//! ignored; `BENCH_FILES`: `.skraft` and `.step` paths, `:` between them):
//! `BENCH_FILES=… cargo nextest run --workspace --run-ignored only -E 'test(bench_mesh_chord)' --no-capture`.

use std::sync::Arc;
use std::time::Instant;

use skraft_kernel::{Job, Output, Solid, Task, run};
use skraft_model::Document;
use solidcore_tess::MeshTolerance;

fn size(s: &Solid) -> f64 {
    s.bounds().map(|(lo, hi)| (hi - lo).length()).ok().filter(|s| *s > 1e-6).unwrap_or(100.0)
}

const DEG: f64 = std::f64::consts::PI / 180.0;

type Rule = (&'static str, fn(f64) -> MeshTolerance);

const RULES: [Rule; 6] = [
    ("before: size/1000, 20°", MeshTolerance::display_of),
    ("now: 0.1 mm, 20°", |_| MeshTolerance::display(0.1)),
    ("0.1 mm, 10°", |_| MeshTolerance { chord: 0.1, angle: Some(10.0 * DEG) }),
    ("0.05 mm, 15°", |_| MeshTolerance { chord: 0.05, angle: Some(15.0 * DEG) }),
    ("0.2 mm, 15°", |_| MeshTolerance { chord: 0.2, angle: Some(15.0 * DEG) }),
    ("min(size/1000, 0.1), 20°", |s| MeshTolerance::display((s * 1e-3).clamp(1e-3, 0.1))),
];

/// Triangles, edge points and the time (s) of `s` meshed at `tol`.
fn mesh(s: &Solid, tol: &MeshTolerance) -> (usize, usize, f64) {
    let sz = size(s);
    let t = Instant::now();
    let Ok((plan, _)) = solidcore_tess::plan(s.record(), tol, sz) else { return (0, 0, 0.0) };
    let (m, _) = plan.evaluate();
    let pts = m.edges.iter().map(|e| e.len()).sum();
    (m.triangles.len(), pts, t.elapsed().as_secs_f64())
}

fn solids(path: &str) -> (Vec<Arc<Solid>>, Vec<Arc<Solid>>) {
    let bytes = std::fs::read(path).unwrap();
    if path.to_lowercase().ends_with(".step") {
        let job = Job { inputs: Vec::new(), tasks: vec![Task::ImportStep { bytes }] };
        let Some(Output::Step(s)) = run(&job).unwrap().pop() else { panic!("no STEP output") };
        let all: Vec<Arc<Solid>> = s.products.iter().flat_map(|p| p.bodies.iter().map(|b| Arc::new(b.solid.clone()))).collect();
        return (all, Vec::new());
    }
    let Ok(doc) = Document::from_file(&bytes) else { return (Vec::new(), Vec::new()) };
    let (mut shapes, mut bodies) = (Vec::new(), Vec::new());
    for c in doc.components() {
        let Some(p) = c.as_part() else { continue };
        shapes.push(p.shape().clone());
        for b in p.descendants() {
            let s = p.solid_of(b);
            if !Arc::ptr_eq(s, p.shape()) {
                bodies.push(s.clone());
            }
        }
    }
    (shapes, bodies)
}

fn report(what: &str, list: &[Arc<Solid>]) {
    if list.is_empty() {
        return;
    }
    let sizes: Vec<f64> = list.iter().map(|s| size(s)).collect();
    let max = sizes.iter().copied().fold(0.0, f64::max);
    eprintln!("  {what}: {} solids, largest {max:.0} mm", list.len());
    eprintln!("    {:<26} {:>12} {:>12} {:>10} {:>12} {:>12}", "rule", "triangles", "edge pts", "cpu s", "max tris", "slowest ms");
    for (name, rule) in RULES {
        let rows = skraft_kernel::parallel_map(list, |s| mesh(s, &rule(size(s))));
        let tris: usize = rows.iter().map(|r| r.0).sum();
        let pts: usize = rows.iter().map(|r| r.1).sum();
        let cpu: f64 = rows.iter().map(|r| r.2).sum();
        let most = rows.iter().map(|r| r.0).max().unwrap_or(0);
        let slow = rows.iter().map(|r| r.2).fold(0.0, f64::max);
        eprintln!("    {name:<26} {tris:>12} {pts:>12} {cpu:>10.2} {most:>12} {:>12.0}", slow * 1e3);
    }
}

#[test]
#[ignore]
fn bench_mesh_chord() {
    let Ok(files) = std::env::var("BENCH_FILES") else { return };
    for path in files.split(':') {
        let (shapes, bodies) = solids(path);
        eprintln!("\n{}", std::path::Path::new(path).file_name().unwrap().to_string_lossy());
        report("parts (drawn)", &shapes);
        report("bodies of combined parts (ghosts)", &bodies);
    }
}
