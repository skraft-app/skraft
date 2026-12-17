//! What the system opens for the app: a file shown in its folder, a file in its application, a
//! link in the browser — each by the platform's own command (`open` on macOS, the Explorer or
//! `rundll32` on Windows, `xdg-open` elsewhere), a failure logged.

/// Shows the file at `path` in the Finder, the Explorer or the file manager.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn reveal(path: &str) {
    if cfg!(target_os = "macos") {
        spawn("open", ["-R", path], "show", path);
    } else if cfg!(windows) {
        spawn("explorer", [format!("/select,{path}")], "show", path);
    } else {
        let folder = std::path::Path::new(path).parent().map_or_else(|| ".".into(), |p| p.to_path_buf());
        spawn("xdg-open", [folder], "show", path);
    }
}

/// Opens the file at `path` with the system's application for its kind.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn file(path: &str) {
    let program = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    spawn(program, [path], "open", path);
}

/// Opens `url` in the system's browser, by its own command: egui's `open_url` needs eframe's
/// `links` feature on the desktop, and the 22 crates it brings. On Windows, no `cmd /c start`,
/// whose shell would read the `&` of a URL.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn url(_ctx: &egui::Context, url: String) {
    if cfg!(target_os = "macos") {
        spawn("open", [&url], "open", &url);
    } else if cfg!(windows) {
        spawn("rundll32", ["url.dll,FileProtocolHandler", &url], "open", &url);
    } else {
        spawn("xdg-open", [&url], "open", &url);
    }
}

/// Opens `url` in a new tab: the page holds the unsaved work.
#[cfg(target_arch = "wasm32")]
pub(crate) fn url(ctx: &egui::Context, url: String) {
    ctx.open_url(egui::OpenUrl::new_tab(url));
}

/// Starts `program` with `args`, without waiting for it; a failure is logged as « cannot `verb`
/// `target` ».
#[cfg(not(target_arch = "wasm32"))]
fn spawn<S: AsRef<std::ffi::OsStr>>(program: &str, args: impl IntoIterator<Item = S>, verb: &str, target: &str) {
    if let Err(e) = std::process::Command::new(program).args(args).spawn() {
        log::warn!("cannot {verb} {target}: {e}");
    }
}
