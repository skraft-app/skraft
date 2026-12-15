//! The model's tests through its public API alone, as one test binary (each binary links the
//! whole kernel). A test that needs the crate's inside belongs to `crates/model/src/tests/`.

mod intersect;
mod mesh_chord;
mod moves;
mod skp_import;
mod step_import;
