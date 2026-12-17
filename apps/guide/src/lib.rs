//! The user guide's scenarios (docs/guide.md): what a page of `guide/` shows, played over the
//! control protocol. A scenario is a JSON file of `guide/scenarios/`: calls of the protocol
//! (`tool.input` at exact world points, `view.camera`…), each maybe checking its answer, and
//! the places where the guide takes an image. The same file is played headless by the tests,
//! so that a page whose steps no longer work fails like any test, and against the app for
//! the images.

pub mod app;
pub mod clip;
pub mod frame;
pub mod pages;
pub mod scenario;
pub mod segments;

pub use app::App;
pub use scenario::{ClipFrame, Headless, Mark, Pointer, Press, Scenario, Step, Target, UiShot, play};

use std::path::PathBuf;

/// The guide's folder, `guide/` at the repository's root.
pub fn guide_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../guide")
}

/// Every scenario of `guide/scenarios`, by name.
pub fn scenarios() -> Result<Vec<Scenario>, String> {
    let dir = guide_dir().join("scenarios");
    let mut paths: Vec<PathBuf> = std::fs::read_dir(&dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    paths.sort();
    paths.iter().map(|p| Scenario::read(p)).collect()
}
