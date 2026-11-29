//! Skraft on the desktop.

// A release build on Windows is a GUI app: no console window opens with it (a debug build keeps
// one for the logs).
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result {
    skraft_app::system::crash::install();
    env_logger::init();
    skraft_app::system::opened::install();
    let run = eframe::run_native("Skraft", skraft_app::native_options(), Box::new(|cc| Ok(Box::new(skraft_app::SkraftApp::new(cc)))));
    // Without a console nobody would see why it ends.
    if let Err(error) = &run {
        skraft_app::system::crash::fatal(error);
    }
    run
}

#[cfg(target_arch = "wasm32")]
fn main() {}
