//! Builds in the documents the server reads out (src/docs.rs): the user guide's pages, in
//! every language it has, and the agent skills (`skills/`), so that an installed app serves
//! those of its own version.

use std::fmt::Write;
use std::path::{Path, PathBuf};

fn main() {
    let root = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("../..");
    let guide = root.join("guide");
    let skills = root.join("skills");
    println!("cargo::rerun-if-changed={}", guide.display());
    println!("cargo::rerun-if-changed={}", skills.display());
    let mut out = String::from("/// The guide's pages: language, page, text.\npub static GUIDE: &[(&str, &str, &str)] = &[\n");
    for language in skraft_guide_files::languages(&guide).unwrap() {
        for page in skraft_guide_files::files(&guide.join(&language), "md").unwrap() {
            entry(&mut out, &language, &stem(&page), &page);
        }
    }
    out.push_str("];\n\n/// The skills' files: skill, file, text.\npub static SKILLS: &[(&str, &str, &str)] = &[\n");
    for skill in dirs(&skills) {
        for file in skraft_guide_files::files(&skill, "md").unwrap() {
            entry(&mut out, &name(&skill), &name(&file), &file);
        }
    }
    out.push_str("];\n");
    std::fs::write(PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("embedded.rs"), out).unwrap();
}

fn entry(out: &mut String, a: &str, b: &str, path: &Path) {
    let path = path.canonicalize().unwrap();
    writeln!(out, "    ({a:?}, {b:?}, include_str!({:?})),", path.display().to_string()).unwrap();
}

/// The folders in `dir` (the skills), sorted.
fn dirs(dir: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir).unwrap().filter_map(|e| e.ok().map(|e| e.path())).filter(|p| p.is_dir()).collect();
    found.sort();
    found
}

fn name(p: &Path) -> String {
    p.file_name().unwrap().to_string_lossy().into_owned()
}

fn stem(p: &Path) -> String {
    p.file_stem().unwrap().to_string_lossy().into_owned()
}
