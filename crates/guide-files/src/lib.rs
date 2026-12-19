//! The user guide's files (docs/guide.md): its folder, its languages, its images' densities.
//! What its scenarios (`apps/guide`) and its site (`apps/guide-site`) share; no dependency, so
//! that the site does not build the app's editor to read Markdown.

use std::path::{Path, PathBuf};

/// The images' density: pixels per point (docs/guide.md#images).
pub const DENSITY: f32 = 2.0;
/// A clip's density, pixels per point: half the images', the clips staying light
/// (docs/guide.md#clips).
pub const CLIP_DENSITY: f32 = 1.0;

/// `guide/tools.txt`: every tool's command and its page (docs/guide.md#tool-pages), built in
/// so that the control protocol's `tool.list` names each tool's page.
pub const TOOLS: &str = include_str!("../../../guide/tools.txt");

/// A line of [`TOOLS`]: a tool's command, its page, whether that page waits for the template,
/// the catalog groups whose messages it also quotes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolPage {
    pub command: String,
    pub page: String,
    pub waiting: bool,
    pub shared: Vec<String>,
}

/// The lines of [`TOOLS`], in order.
pub fn tool_pages() -> Vec<ToolPage> {
    TOOLS
        .lines()
        .map(|l| l.split('#').next().unwrap_or_default().trim())
        .filter(|l| !l.is_empty())
        .map(|l| {
            let words: Vec<&str> = l.split_whitespace().collect();
            let shared = words.iter().skip_while(|w| **w != "say:").skip(1).map(|w| w.to_string()).collect();
            ToolPage { command: words[0].to_owned(), page: words[1].to_owned(), waiting: words.contains(&"waiting"), shared }
        })
        .collect()
}

/// The guide's folder, `guide/` at the repository's root.
pub fn guide_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../guide")
}

/// The files of the folder `dir` with the extension `extension` (`md`, `json`), sorted; a folder
/// that cannot be read said with its path.
pub fn files(dir: &Path, extension: &str) -> Result<Vec<PathBuf>, String> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == extension))
        .collect();
    paths.sort();
    Ok(paths)
}

/// The languages of the guide in its folder `guide`: French, then those translated (its
/// folders but `images` and `scenarios`), sorted.
pub fn languages(guide: &Path) -> std::io::Result<Vec<String>> {
    let mut found: Vec<String> = std::fs::read_dir(guide)?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().to_str().map(str::to_string))
        .filter(|n| !["fr", "images", "scenarios"].contains(&n.as_str()))
        .collect();
    found.sort();
    found.insert(0, "fr".into());
    Ok(found)
}
