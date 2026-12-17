//! A file the kernel read, STEP or SketchUp, as the fragment an import inserts
//! (docs/io/step-import.md#model): the app and `skraft-import` both go through here.

use skraft_kernel::Output;

use crate::document::Document;
use crate::io::skp::ImportReport;
use crate::io::step::StepReport;

/// What became of an imported file's content, by its kind.
#[derive(Clone, Debug)]
pub enum Imported {
    Step(StepReport),
    Skp(ImportReport),
}

impl Imported {
    /// Parts made.
    pub fn parts(&self) -> usize {
        match self {
            Imported::Step(r) => r.parts,
            Imported::Skp(r) => r.parts,
        }
    }

    /// Bodies (STEP) or definitions (SketchUp) left out.
    pub fn excluded(&self) -> usize {
        match self {
            Imported::Step(r) => r.excluded,
            Imported::Skp(r) => r.excluded.len(),
        }
    }

    /// Occurrences that come hidden (a STEP file hides none).
    pub fn hidden(&self) -> usize {
        match self {
            Imported::Step(_) => 0,
            Imported::Skp(r) => r.hidden,
        }
    }
}

/// Why an imported file brings nothing in.
#[derive(Debug)]
pub enum ImportError {
    /// The kernel answered with something else than a file read.
    Unexpected,
    /// The file read could not be made a document.
    Failed(crate::Error),
    /// It holds no solid: all of it was left out, as its report says.
    Empty(Box<Imported>),
}

impl Document {
    /// The fragment of a file the kernel read (`Output::Step` or `Output::Skp`), its root named
    /// `name`, and what became of its content; refused when it holds no solid.
    pub fn from_import(output: &Output, name: &str) -> Result<(Document, Imported), ImportError> {
        let (fragment, imported) = match output {
            Output::Step(step) => {
                let (fragment, report) = Document::from_step(step, name);
                (fragment, Imported::Step(report))
            }
            Output::Skp(skp) => {
                let (fragment, report) = Document::from_skp(skp, name).map_err(ImportError::Failed)?;
                (fragment, Imported::Skp(report))
            }
            _ => return Err(ImportError::Unexpected),
        };
        if fragment.root_module().occurrences().is_empty() {
            return Err(ImportError::Empty(Box::new(imported)));
        }
        Ok((fragment, imported))
    }
}
