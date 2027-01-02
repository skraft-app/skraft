//! Skraft's geometry engine: SolidCore behind a small, safe API.
//!
//! A [`Solid`] is a SolidCore B-rep **record** (`solidcore_record::brep::Brep`): plain data,
//! cloneable and serialisable, that the model can store, copy (undo) and save as is.
//!
//! The kernel runs **off the UI thread** (docs/model/kernel.md): the model describes
//! what it needs as a [`Job`] (records in, [`Task`]s), a [`KernelService`] runs it — on a
//! thread, in a web worker, or inline for tests — and hands back the records produced with
//! their display meshes. Without the `engine` feature this crate is only those types (and
//! `solidcore-record`): the web UI is built so, the kernel living in its own worker.
//!
//! With `engine`, every call runs on a fresh SolidCore `Kernel` and catches the kernel's
//! panics (on native targets), so a kernel bug fails one task instead of taking the
//! application down.
//!
//! Units are millimetres, Z up, right-handed.

use glam::{DVec2, DVec3};
use serde::{Deserialize, Serialize};
use skraft_i18n::t;
use solidcore_record::brep::Brep as Record;

mod bent;
mod bounds;
mod clip;
mod congruent;
mod disjoint;

/// How far a solid's reference display mesh may stand off its exact surfaces, mm: the same for
/// every solid, whatever its size, so a body drawn alone (a combined part's body being edited)
/// and the part it ends in are faceted alike (docs/render/display.md#tessellation).
pub const DISPLAY_CHORD: f64 = 0.1;

/// The display tiers past the reference mesh, for a solid seen closely ([`Quality::Tier`],
/// docs/decisions/0088-display-meshes-refined-by-the-view.md): each halves the chord.
pub const DISPLAY_TIERS: u8 = 4;

/// The chord of display tier `k` (0: the reference mesh's, [`DISPLAY_CHORD`]), mm.
pub fn tier_chord(k: u8) -> f64 {
    DISPLAY_CHORD / f64::from(1u32 << k.min(DISPLAY_TIERS))
}

/// Whether a placement leaves a body where it is (to 10⁻¹²): no move to ask the kernel for,
/// none to write in a file.
pub fn is_identity(t: &glam::DAffine3) -> bool {
    t.abs_diff_eq(glam::DAffine3::IDENTITY, 1e-12)
}
#[cfg(feature = "engine")]
pub mod drawing;
#[cfg(feature = "engine")]
mod engine;
mod export;
mod fast_hash;
pub mod flat_file;
pub mod hollows;
mod imprint;
mod job;
mod measures;
mod mesh_export;
pub mod names;
#[cfg(feature = "engine")]
mod node;
pub mod orient;
pub mod paneling;
mod polyhedron;
pub mod profile;
pub mod projection;
mod ray;
mod shared;
mod skins;
mod skp;
mod skp_export;
mod slab;
pub use bent::{Bent, Flat, Lie};
pub use ray::{ray_box_entry, ray_triangle};
mod snaps;
mod step;
mod step_export;
mod stretch;
pub mod topo;
mod units;
mod weight;
mod xml;

#[cfg(all(feature = "engine", not(target_arch = "wasm32")))]
pub use engine::Pool;
#[cfg(feature = "engine")]
pub use engine::{Context, Held, Inline, parallel_map, run, run_with};

/// The stack every thread running SolidCore gets: it recurses legitimately, and a stack
/// overflow aborts (it is no panic).
pub const KERNEL_STACK: usize = 256 << 20;
pub use bounds::{PositionKey, box_corners, placed_bounds};
pub use export::{ExportBody, ExportProduct, Facets, MIRROR, Paint, PaintTexture, as_file_name};
pub use fast_hash::{FastBuild, FastHasher, FastMap, FastSet};
pub use imprint::Clearance;
pub use job::{Display, EARLIER, Job, JobId, JobResult, KernelService, Output, Progress, Quality, Task, Waker, decode, encode};
pub use measures::Measures;
pub use mesh_export::{MeshExport, MeshFormat};
pub use names::STEEPEST;
pub use polyhedron::{PolyFace, Polyhedron};
pub use shared::{KernelHandle, SharedKernel};
pub use skp::{SkpChild, SkpDefinition, SkpImport, SkpMaterial, SkpNode, SkpPart, SkpTexture, ocl_flag};
pub use skp_export::{SkpExport, SkpImage, SkpRelease, SkpUnits};
pub use slab::{Bound, SLAB_CUT, SLAB_SOURCE, SlabNames};
pub use snaps::{Join, Plane, SnapCurve, SnapEdge, Snaps};
/// SolidCore's record (the B-rep as data), for what reads a solid's edges and faces.
pub use solidcore_record as record;
pub use step::{StepBody, StepExcluded, StepImport, StepInstance, StepProduct};
pub use step_export::StepExport;
pub use stretch::{MeshMoves, Stretch, StretchError, points_canonical};
pub use units::LengthUnit;

/// Why a kernel call failed. SolidCore's own messages stay as it words them (English).
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Error {
    /// SolidCore reported an error.
    Kernel { call: String, message: String },
    /// The record could not go to the kernel, or the kernel's body back to the record.
    Convert { call: String, message: String },
    /// The mesher refused the body.
    Mesh(String),
    /// The operation produced nothing (e.g. the intersection of disjoint solids).
    Empty(String),
    /// SolidCore panicked; the guard caught it.
    Panic { call: String, message: String },
    /// What runs the kernel stopped while running the job (the web worker crashed).
    Crashed(String),
    /// A stretch that cannot be applied to this solid.
    Stretch(StretchError),
    /// A panel left thinner than asked all over: the source, or another panel, takes a whole side
    /// of it (docs/tools/paneling.md#beyond-its-neighbours).
    ThinPanel,
    /// The job was cancelled ([`KernelService::cancel`]).
    Cancelled,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = match self {
            Error::Kernel { call, message } => t!("error.kernel.failed", call = call, message = message),
            Error::Convert { call, message } => t!("error.kernel.conversion", call = call, message = message),
            Error::Mesh(message) => t!("error.kernel.mesh", message = message),
            Error::Empty(call) => t!("error.kernel.empty", call = call),
            Error::Panic { call, message } => t!("error.kernel.panic", call = call, message = message),
            Error::Crashed(why) => t!("error.kernel.crashed", why = why),
            Error::Stretch(e) => return std::fmt::Display::fmt(e, f),
            Error::ThinPanel => t!("error.kernel.thin_panel"),
            Error::Cancelled => t!("error.kernel.cancelled"),
        };
        f.write_str(&text)
    }
}

impl std::error::Error for Error {}

impl From<StretchError> for Error {
    fn from(e: StretchError) -> Self {
        Error::Stretch(e)
    }
}

pub type Result<T> = std::result::Result<T, Error>;

/// A boolean operation between two solids.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum BooleanOp {
    Union,
    Difference,
    Intersection,
}

impl BooleanOp {
    #[cfg(feature = "engine")]
    pub(crate) fn call(self) -> &'static str {
        match self {
            BooleanOp::Union => "union",
            BooleanOp::Difference => "difference",
            BooleanOp::Intersection => "intersection",
        }
    }
}

/// A primitive solid, by its parameters (mm).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Primitive {
    /// One corner at `origin`, extents along X, Y, Z.
    Box {
        origin: DVec3,
        size: DVec3,
    },
    /// Standing on Z = `origin.z`, along +Z.
    Cylinder {
        origin: DVec3,
        radius: f64,
        height: f64,
    },
    Sphere {
        center: DVec3,
        radius: f64,
    },
    Cone {
        origin: DVec3,
        base_radius: f64,
        top_radius: f64,
        height: f64,
    },
    Torus {
        center: DVec3,
        major_radius: f64,
        minor_radius: f64,
    },
    /// The outline `profile` (its corners in the XY plane through `origin`, relative to it, with
    /// the bulge of the side leaving each and their fillets: [`profile`], a simple outline either
    /// way round)
    /// extruded along +Z by `height` (docs/tools/prism.md).
    Prism {
        origin: DVec3,
        profile: Vec<profile::Corner>,
        height: f64,
    },
    /// The half profile `profile` (its corners `(x, z)` in the XZ plane through `origin`,
    /// relative to it, `x` the radius, never negative: [`profile::is_turnable`]) turned a whole
    /// turn about the Z axis through `origin` (docs/tools/turned-bodies.md).
    Revolution {
        origin: DVec3,
        profile: Vec<profile::Corner>,
    },
}

impl Primitive {
    /// The same primitive at the origin of its own axes, and where that origin was: a part's
    /// blank is built in the part's axes and placed by its occurrence (docs/model/data-model.md
    /// ). A box's origin is its lowest corner (its extents made positive), a cylinder's or
    /// a cone's the centre of its base, a sphere's or a torus's its centre, a prism's the lowest
    /// corner of its profile's box, on its base, a revolution's its axis at the lowest height of
    /// its profile.
    pub fn at_origin(&self) -> (Primitive, DVec3) {
        match *self {
            Primitive::Revolution { origin, ref profile } => {
                let lo = profile::bounds(&profile::rounded(profile)).map_or(0.0, |b| b.0.y);
                let profile = profile.iter().map(|c| profile::Corner { p: c.p - DVec2::Y * lo, ..*c }).collect();
                (Primitive::Revolution { origin: DVec3::ZERO, profile }, origin + DVec3::Z * lo)
            }
            Primitive::Prism { origin, ref profile, height } => {
                let lo = profile::bounds(&profile::rounded(profile)).map_or(DVec2::ZERO, |b| b.0);
                let profile = profile.iter().map(|c| profile::Corner { p: c.p - lo, ..*c }).collect();
                (Primitive::Prism { origin: DVec3::ZERO, profile, height }, origin + lo.extend(0.0))
            }
            Primitive::Box { origin, size } => {
                let lo = origin.min(origin + size);
                (Primitive::Box { origin: DVec3::ZERO, size: size.abs() }, lo)
            }
            Primitive::Cylinder { origin, radius, height } => (Primitive::Cylinder { origin: DVec3::ZERO, radius, height }, origin),
            Primitive::Sphere { center, radius } => (Primitive::Sphere { center: DVec3::ZERO, radius }, center),
            Primitive::Cone { origin, base_radius, top_radius, height } => {
                (Primitive::Cone { origin: DVec3::ZERO, base_radius, top_radius, height }, origin)
            }
            Primitive::Torus { center, major_radius, minor_radius } => {
                (Primitive::Torus { center: DVec3::ZERO, major_radius, minor_radius }, center)
            }
        }
    }
}

/// An exact solid: a SolidCore B-rep record. Serialises as the record itself.
#[derive(Clone, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Solid {
    record: Record,
    /// What the kernel measured on it, kept: the record never changes.
    #[serde(skip)]
    #[cfg_attr(not(feature = "engine"), allow(dead_code))]
    measured: Measured,
}

/// A solid's measures, each taken once (engine): its volume, its exact box, the bent sheet it is,
/// its volume with its faces' areas and its edges' lengths ([`Measures`]). **Why:** the
/// control protocol's `model.geometry` asks them again at every call, on the thread that
/// answers it (docs/control-protocol.md#methods).
#[derive(Clone, Default)]
#[cfg_attr(not(feature = "engine"), allow(dead_code))]
struct Measured {
    volume: std::sync::OnceLock<f64>,
    bounds: std::sync::OnceLock<(DVec3, DVec3)>,
    bent: std::sync::OnceLock<Option<Bent>>,
    all: std::sync::OnceLock<std::sync::Arc<Measures>>,
}

/// The record alone: what is measured on it follows from it.
impl PartialEq for Solid {
    fn eq(&self, other: &Self) -> bool {
        self.record == other.record
    }
}

impl std::fmt::Debug for Solid {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Solid").field("record", &self.record).finish()
    }
}

impl Solid {
    /// Wraps a record (e.g. read from a file). It is validated when first used by the kernel.
    pub fn from_record(record: Record) -> Self {
        Solid { record, measured: Measured::default() }
    }

    /// A body with nothing in it: a stand-in while the kernel has not answered, or what is left
    /// of a part without material (docs/model/bodies.md#empty-parts).
    pub fn empty() -> Self {
        Solid {
            record: Record {
                version: 1,
                tolerance: 0.0,
                regions: Vec::new(),
                shells: Vec::new(),
                faces: Vec::new(),
                edges: Vec::new(),
                vertices: Vec::new(),
            },
            measured: Measured::default(),
        }
    }

    /// The B-rep record.
    pub fn record(&self) -> &Record {
        &self.record
    }

    /// The exact planes of its planar faces, in its coordinates (read from the record: no
    /// tessellation, so anywhere).
    pub fn planes(&self) -> impl Iterator<Item = Plane> + '_ {
        self.record.faces.iter().filter_map(|f| snaps::plane_of(&f.surface))
    }

    /// Axis-aligned bounds of the solid's vertices (`None` for a body without vertices).
    pub fn vertex_bounds(&self) -> Option<(DVec3, DVec3)> {
        let mut it = self.record.vertices.iter().map(|v| DVec3::from_array(v.point));
        let first = it.next()?;
        Some(it.fold((first, first), |(lo, hi), p| (lo.min(p), hi.max(p))))
    }

    /// Its exact box if the kernel has measured it, here or in a worker ([`Solid::keep_bounds`]);
    /// else its vertices'. Never computes.
    pub fn known_bounds(&self) -> Option<(DVec3, DVec3)> {
        self.measured.bounds.get().copied().or_else(|| self.vertex_bounds())
    }

    /// Keeps the exact box a worker measured on this solid.
    pub fn keep_bounds(&self, exact: (DVec3, DVec3)) {
        self.measured.bounds.get_or_init(|| exact);
    }

    /// The bent sheet it is, read with its display ([`Mesh::bent`]); none too while that has not
    /// come ([`Solid::bent_read`]). Never computes.
    pub fn known_bent(&self) -> Option<Bent> {
        self.measured.bent.get().copied().flatten()
    }

    /// Is it known whether it is a bent sheet?
    pub fn bent_read(&self) -> bool {
        self.measured.bent.get().is_some()
    }

    /// Keeps what its display tells: a bent sheet, or none.
    pub fn keep_bent(&self, bent: Option<Bent>) {
        self.measured.bent.get_or_init(|| bent);
    }

    /// Is it exactly its axis-aligned box ([`Solid::vertex_bounds`]): one piece, six planar
    /// faces square to its axes on the box's sides, its eight vertices the box's corners? Read
    /// from the record (a box drawn around it adds nothing: docs/tools/copy-array.md).
    pub fn fills_its_box(&self) -> bool {
        let r = &self.record;
        let Some((lo, hi)) = self.vertex_bounds() else { return false };
        if r.faces.len() != 6 || r.vertices.len() != 8 || self.pieces() != 1 {
            return false;
        }
        let tol = (hi - lo).max_element() * 1e-9 + r.tolerance;
        let on_side = |x: f64, k: usize| (x - lo[k]).abs() <= tol || (x - hi[k]).abs() <= tol;
        let corners = r.vertices.iter().all(|v| (0..3).all(|k| on_side(v.point[k], k)));
        let planes: Vec<Plane> = self.planes().collect();
        let sides = planes.len() == 6
            && planes.iter().all(|p| (0..3).find(|k| (p.normal[*k].abs() - 1.0).abs() <= 1e-9).is_some_and(|k| on_side(p.point[k], k)));
        corners && sides
    }

    /// Checks a record that came from outside: SolidCore's own validation of a portable B-rep —
    /// its numbers finite and within 1e12, its items within a budget, its tolerances, ranges and
    /// references (docs/io/file-format.md#untrusted-files). Read from a file's entry of `bytes`,
    /// the budget is what that size pays for; else (`None`, a record inline in a JSON) SolidCore's
    /// floor. An empty body, which SolidCore does not record, passes. SolidCore's message when it
    /// is refused.
    pub fn check_read(&self, bytes: Option<u64>) -> std::result::Result<(), String> {
        if self.is_empty() {
            return Ok(());
        }
        match bytes {
            Some(bytes) => self.record.validate_file(bytes),
            None => self.record.validate().map_err(|e| e.to_string()),
        }
    }

    /// Does it hold nothing (no face)?
    pub fn is_empty(&self) -> bool {
        self.record.faces.is_empty()
    }

    /// How many separate lumps of material it holds: its bounded regions that are not voids.
    pub fn pieces(&self) -> usize {
        self.record.regions.iter().skip(1).filter(|r| !r.void).count()
    }

    /// Counts of faces, edges and vertices.
    pub fn topology_counts(&self) -> (usize, usize, usize) {
        (self.record.faces.len(), self.record.edges.len(), self.record.vertices.len())
    }
}

/// A display mesh: what the viewport draws, never what the model measures.
///
/// Positions are `f32` **relative to `origin`** (the centre of the mesh's bounds, in `f64`), so
/// a solid far from the model's origin keeps its precision: the renderer folds `origin` into
/// the placement it computes in `f64` (docs/render/display.md).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Mesh {
    pub origin: DVec3,
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
    /// B-rep face index per triangle.
    pub tri_face: Vec<u32>,
    /// B-rep edges as polylines, relative to `origin` (seams between pieces of one smooth
    /// surface left out).
    pub edges: Vec<Vec<[f32; 3]>>,
    /// Per polyline of `edges`: the index of its edge in the record.
    pub edge_ids: Vec<u32>,
    /// Per polyline of `edges`: does its edge join two faces tangentially all along (drawn in
    /// a softer ink, docs/render/look.md#tangent-edges)? Missing: a sharp edge.
    #[serde(default)]
    pub edge_smooth: Vec<bool>,
    /// Per polyline of `edges`, a tangent join's: its faces' normal at its points (seen edge-on,
    /// it is an outline, docs/ui/drawing.md#tangent-edges); empty for the others.
    #[serde(default)]
    pub edge_normals: Vec<Vec<[f32; 3]>>,
}

impl Mesh {
    /// The twelve edges of the box `lo..hi`, no faces: what stands for a solid whose mesh is
    /// on its way (docs/model/kernel.md).
    pub fn outline(lo: DVec3, hi: DVec3) -> Self {
        let origin = (lo + hi) * 0.5;
        let positions: Vec<[f32; 3]> = box_corners(lo, hi).iter().map(|c| (*c - origin).as_vec3().to_array()).collect();
        // Corners differing by one bit are joined.
        let edges: Vec<Vec<[f32; 3]>> = (0..8)
            .flat_map(|i| [1, 2, 4].into_iter().filter(move |b| i & b == 0).map(move |b| (i, i | b)))
            .map(|(a, b)| vec![positions[a], positions[b]])
            .collect();
        let edge_ids = vec![u32::MAX; edges.len()];
        Mesh {
            origin,
            positions,
            normals: vec![[0.0, 0.0, 1.0]; 8],
            indices: Vec::new(),
            tri_face: Vec::new(),
            edges,
            edge_ids,
            edge_smooth: Vec::new(),
            edge_normals: Vec::new(),
        }
    }

    /// A point of the mesh — a vertex of `positions` or of `edges` —, in the solid's axes.
    pub fn point(&self, p: &[f32; 3]) -> DVec3 {
        self.origin + DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outline_has_twelve_edges() {
        let m = Mesh::outline(DVec3::ZERO, DVec3::new(1.0, 2.0, 3.0));
        assert_eq!(m.edges.len(), 12);
        assert!(m.indices.is_empty());
        assert_eq!(m.origin, DVec3::new(0.5, 1.0, 1.5));
    }
}
