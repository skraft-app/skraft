//! The kernel's tests through its public API, as one test binary (each binary links the whole
//! kernel, docs/tests.md). A test that needs the crate's inside belongs to its `src/`.

mod bounds;
mod common;
mod flat_file;
mod imprint;
mod measures;
mod mesh_budget;
mod node;
mod part_model;
mod polyhedron;
mod prism;
mod projection;
mod revolution;
mod rounds;
mod solidcore_quirks;
mod step;
mod stretch;
mod stretch_fuzz;
mod taper;
