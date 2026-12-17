//! The document's files and the ones it exchanges: its own format (docs/io/file-format.md), the
//! images it holds, SketchUp and STEP files read (docs/io/skp-import.md,
//! docs/io/step-import.md) and written (docs/io/export.md).

pub(crate) mod assets;
pub mod catch_up;
pub(crate) mod export;
pub(crate) mod file;
pub(crate) mod import;
pub(crate) mod skp;
pub(crate) mod step;

/// The program a file written names as its maker: « Skraft » and its version.
pub(crate) const PROGRAM: &str = concat!("Skraft ", env!("CARGO_PKG_VERSION"));
