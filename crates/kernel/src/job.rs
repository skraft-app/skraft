//! What crosses to the kernel and back (docs/model/kernel.md): a [`Job`] of pure tasks,
//! records in, records and display meshes out, and the [`KernelService`] that runs it.

use std::sync::Arc;

use glam::DAffine3;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

use crate::{BooleanOp, Error, Mesh, Primitive, Snaps, Solid, Stretch};

/// Names a job to its service; results come back with it.
pub type JobId = u64;

/// A task input `EARLIER | k` is the solid task `k` of the same job produced.
pub const EARLIER: u32 = 1 << 31;

/// Records in, tasks to run in order. Tasks name their input solids by index in `inputs`, so
/// a record many tasks read (an array of copies) crosses once — or, the index ORed with
/// [`EARLIER`], the solid an earlier task of the job produced (a primitive then cut by a
/// recipe).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Job {
    pub inputs: Vec<Arc<Solid>>,
    pub tasks: Vec<Task>,
}

/// One kernel call. Every task but `Display` produces a solid, which comes back with its
/// display (and, for a recipe, the tools that failed).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Task {
    /// A primitive built in its own frame, then placed by the rigid `placement`.
    Primitive { primitive: Primitive, placement: DAffine3 },
    /// `inputs[solid]` moved by the rigid (or uniformly scaled) `transform`.
    Transform { solid: u32, transform: DAffine3 },
    /// `inputs[target] op inputs[tool]`, the tool first moved by `tool_transform` into the
    /// target's coordinates.
    Boolean { target: u32, tool: u32, tool_transform: Option<DAffine3>, op: BooleanOp },
    /// A part's recipe (docs/model/data-model.md, docs/model/bodies.md): the union of the `positives`, minus
    /// each of the `negatives`, intersected with each of the `intersects` (the intersections) — every one `inputs[k]`
    /// placed by its transform —, then joined to `inputs[base]` when given (a positive body
    /// added to a part as it is). A boolean that fails is skipped and reported (by its index in
    /// `positives`, `negatives` then `intersects`, one list), the others still done: the task itself
    /// fails only when no positive is left.
    Recipe {
        #[serde(default, skip_serializing_if = "Option::is_none")]
        base: Option<u32>,
        positives: Vec<(u32, DAffine3)>,
        negatives: Vec<(u32, DAffine3)>,
        /// The ∩ bodies, each limiting the result (docs/decisions/0045-intersection-a-third-sign.md).
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        intersects: Vec<(u32, DAffine3)>,
        /// A group's: its inputs named, for its result's face map
        /// (docs/decisions/0042-body-nodes-operators.md).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        names: Option<crate::names::RecipeNames>,
    },
    /// `inputs[solid]` stretched (docs/tools/stretch.md), read back by the kernel.
    Stretch { solid: u32, stretch: Stretch },
    /// The tool `inputs[source]`, placed by `placed` in the axes of `inputs[receiver]`, cuts in it:
    /// the whole source, in its axes, its walls inside the receiver moved by `clearance`;
    /// `inputs[previous]` when they no longer meet
    /// (docs/decisions/0055-linked-bodies-through-imprints.md).
    Imprint {
        source: u32,
        receiver: u32,
        placed: DAffine3,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        previous: Option<u32>,
        clearance: crate::Clearance,
    },
    /// What of `inputs[solid]` lies between `lower` and `upper` along the Z of `frame` (its axes
    /// in the solid's), the solid's extent read here
    /// (docs/decisions/0078-generators-parts-made-from-a-source.md).
    Slab {
        solid: u32,
        frame: DAffine3,
        lower: crate::Bound,
        upper: crate::Bound,
        /// The solid's faces named: the slab's face map given with it, an [`Output::Recipe`]
        /// (its faces as [`Solid::slab_named`] names them).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        names: Option<crate::SlabNames>,
    },
    /// A panel of `inputs[solid]` (« Panneauter », docs/tools/paneling.md): the paneling
    /// computed on its faces by their names (`names`, as a slab's), the panel of `panel.key`
    /// built in its own axes; an [`Output::Panel`].
    Panel { solid: u32, names: crate::SlabNames, panel: Box<crate::paneling::PanelTask> },
    /// What [`Task::Panel`] would tell of that panel besides its solid, the panel not built:
    /// its solid known already (a preview's, docs/decisions/0078-generators-parts-made-from-a-source.md),
    /// which of its candidates it is equal to is still to be found; an [`Output::PanelMade`].
    PanelMade { solid: u32, names: crate::SlabNames, panel: Box<crate::paneling::PanelTask> },
    /// Do `inputs[source]`, placed by `placed`, and `inputs[receiver]` share material?
    Contact { source: u32, receiver: u32, placed: DAffine3 },
    /// `inputs[solid]` seen flat along the Z of a frame: its outline, its depths and its
    /// machinings (docs/model/projection.md); an [`Output::Projection`].
    Project { solid: u32, projection: Box<crate::projection::ProjectionTask> },
    /// What `inputs[solid]` measures: its volume, its faces' areas and its edges' lengths
    /// (docs/model/kernel.md#measures); an [`Output::Measures`].
    Measure { solid: u32 },
    /// Which of `inputs[candidates]` is equal to `inputs[solid]` (« Réutiliser les pièces » of
    /// « Trancher », docs/tools/slice.md), the first one, and the motion taking it onto it
    /// ([`Solid::congruent_to`](crate::Solid::congruent_to)); an [`Output::Congruent`].
    Congruent { solid: u32, candidates: Vec<u32> },
    /// A body node (docs/decisions/0042-body-nodes-operators.md): its `children` computed from
    /// their leaves in one session, then `op` applied to the edges its names match — or, with
    /// `picks` (points in the node's axes, the tool's), to the edges nearest them, named.
    Node {
        children: Vec<crate::names::TreeBody>,
        op: crate::names::NodeOp,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        picks: Vec<[f64; 3]>,
    },
    /// The steepest angle a taper node builds at, whatever its own (docs/tools/taper.md): its
    /// `children` and `op` (`picks`) as [`Task::Node`]'s, the kernel's word or found by halving
    /// — apart from the node's own task, which refuses at once. An [`Output::Steepest`].
    Steepest {
        children: Vec<crate::names::TreeBody>,
        op: crate::names::NodeOp,
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        picks: Vec<[f64; 3]>,
    },
    /// The display mesh and snap features of `inputs[solid]`, at `quality`.
    Display {
        solid: u32,
        #[serde(default)]
        quality: Quality,
    },
    /// Reads a STEP file (its bytes): bodies built, product structure, colours
    /// (docs/io/step-import.md). Produces no solid of the job's: an [`Output::Step`].
    ImportStep {
        #[serde(with = "serde_bytes_compat")]
        bytes: Vec<u8>,
    },
    /// Reads a SketchUp file (its bytes): definitions at their scales, their faces built as
    /// solids (docs/io/skp-import.md). Produces no solid of the job's: an
    /// [`Output::Skp`].
    ImportSkp {
        #[serde(with = "serde_bytes_compat")]
        bytes: Vec<u8>,
    },
    /// Writes a STEP file of products whose bodies are the job's inputs
    /// (docs/io/export.md). Produces no solid of the job's: an [`Output::StepFile`].
    ExportStep { export: Box<crate::StepExport> },
    /// Writes a SketchUp file of products whose bodies are the job's inputs
    /// (docs/io/export.md). Produces no solid of the job's: an [`Output::SkpFile`].
    ExportSkp { export: Box<crate::SkpExport> },
    /// Writes an STL or a 3MF file — triangles for a printer's slicer — of products whose
    /// bodies are the job's inputs (docs/io/export.md). Produces no solid of the job's: an
    /// [`Output::MeshFile`].
    ExportMesh { export: Box<crate::MeshExport> },
    /// Panics with `message`, on purpose: tests how a kernel crash is recovered from (the
    /// app's Debug menu). Natively the panic is caught: an error. In the web
    /// worker it aborts the wasm: the worker is replaced.
    Panic { message: String },
}

/// How fine a display mesh is: a coarse one first, to show a model being opened at once (a
/// hundredth of the body, `solidcore_tess::preview`), then the one to work with (the reference
/// mesh); finer ones drawn instead where the solid is seen closely.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Quality {
    Preview,
    #[default]
    Final,
    /// Display tier `k` (1 to [`crate::DISPLAY_TIERS`]): the reference's chord halved `k`
    /// times, its facet angle divided by √2 `k` times — the mesh alone, no snaps nor exact box
    /// (docs/decisions/0088-display-meshes-refined-by-the-view.md).
    Tier(u8),
}

/// How far a long task is (docs/ui/loading.md), reported while it runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Progress {
    /// A file being parsed and its structure read (STEP, SketchUp).
    Reading,
    /// A file's bodies: `done` of `total` read (STEP) or built (SketchUp).
    Bodies { done: u32, total: u32 },
}

/// What the viewport draws of a solid and what the tools infer on, from one tessellation;
/// with the solid's exact bounding box (what dimensions are read on: the mesh's lies inside
/// curved faces, the vertices' misses them).
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Display {
    pub mesh: Mesh,
    pub snaps: Snaps,
    #[serde(default)]
    pub bounds: Option<(glam::DVec3, glam::DVec3)>,
    /// The bent sheet it is ([`Mesh::bent`]), read on the final mesh.
    #[serde(default)]
    pub bent: Option<crate::Bent>,
}

/// One task's result. A display the mesher refused does not fail the task: the solid is
/// still the operation's result, it is only not drawn.
// One per task, moved once from the kernel to the app: its size does not matter.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum Output {
    Solid {
        solid: Solid,
        display: Result<Display, String>,
    },
    Display(Result<Display, String>),
    /// A recipe's final solid, and the bodies (by index in the task's lists) that failed.
    Recipe {
        solid: Solid,
        display: Result<Display, String>,
        failed: Vec<u32>,
        /// Its faces' names, when the task named its inputs and the session gave them.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        faces: Option<crate::names::FaceMap>,
    },
    /// A node's solid, the edges it took (by name), its children whose boolean failed (by
    /// path of body ids), and why it left its children's result as it was.
    Node {
        solid: Solid,
        display: Result<Display, String>,
        /// Its result's face map (relative to it).
        #[serde(default)]
        faces: crate::names::FaceMap,
        /// Its operation, as it named what it took (a round's edges, a taper's faces).
        op: crate::names::NodeOp,
        failed: Vec<Vec<u64>>,
        refusal: Option<crate::names::NodeRefusal>,
        /// The nodes inside it computed with it that left their children's result as it was
        /// (by path of body ids), and why: theirs to show.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        inner: Vec<(Vec<u64>, crate::names::NodeRefusal)>,
        /// Its children's result before its operation, and its face map (for the node to start
        /// from next time: [`crate::names::TreeNode::Base`]).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        raw: Option<(Solid, crate::names::FaceMap)>,
    },
    /// The steepest taper of the node's sign that builds, whatever its angle, and the inset it
    /// gives; none when the steepest typed builds, or none does ([`Task::Steepest`]).
    Steepest(Option<crate::names::TaperLimit>),
    /// A panel ([`Task::Panel`]): its solid, display and face map, as a recipe's, and where it
    /// lies in its source, which of its candidates it is equal to.
    Panel {
        solid: Solid,
        display: Result<Display, String>,
        faces: Option<crate::names::FaceMap>,
        made: crate::paneling::PanelMade,
    },
    /// Where a panel lies and which of its candidates it is equal to ([`Task::PanelMade`]).
    PanelMade(crate::paneling::PanelMade),
    /// Whether two solids share material ([`Task::Contact`]).
    Contact(bool),
    /// A solid seen flat ([`Task::Project`]), or why it could not be: the job's other tasks
    /// stand.
    Projection(Result<Box<crate::projection::Projection>, String>),
    /// What a solid measures ([`Task::Measure`]), or why not: the job's other tasks stand.
    Measures(Result<crate::Measures, String>),
    /// The first candidate equal to the solid, by its rank, and the motion taking it onto the
    /// solid ([`Task::Congruent`]).
    Congruent(Option<(u32, DAffine3)>),
    /// A STEP file read (boxed: far larger than the others).
    Step(Box<crate::StepImport>),
    /// A SketchUp file read (boxed: far larger than the others).
    Skp(Box<crate::SkpImport>),
    /// A STEP file written: its text ([`Task::ExportStep`]).
    StepFile(String),
    /// A SketchUp file written, and what its release could not hold ([`Task::ExportSkp`]).
    SkpFile {
        bytes: Vec<u8>,
        notes: Vec<String>,
    },
    /// An STL or a 3MF file written ([`Task::ExportMesh`]).
    MeshFile(Vec<u8>),
}

/// A file's bytes crossing to the web worker as one MessagePack binary, not one number per
/// byte.
pub(crate) mod serde_bytes_compat {
    use serde::{Deserializer, Serializer};

    pub fn serialize<S: Serializer>(bytes: &[u8], s: S) -> Result<S::Ok, S::Error> {
        s.serialize_bytes(bytes)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
        struct V;
        impl<'de> serde::de::Visitor<'de> for V {
            type Value = Vec<u8>;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("bytes")
            }
            fn visit_bytes<E>(self, v: &[u8]) -> Result<Vec<u8>, E> {
                Ok(v.to_vec())
            }
            fn visit_byte_buf<E>(self, v: Vec<u8>) -> Result<Vec<u8>, E> {
                Ok(v)
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(self, mut seq: A) -> Result<Vec<u8>, A::Error> {
                let mut out = Vec::new();
                while let Some(b) = seq.next_element()? {
                    out.push(b);
                }
                Ok(out)
            }
        }
        d.deserialize_byte_buf(V)
    }
}

/// The outputs of a job's tasks, in order; or why a task producing a solid failed (the whole
/// job fails then: an operation is applied entirely or not at all).
pub type JobResult = Result<Vec<Output>, Error>;

/// Wakes the UI when a result is ready (e.g. `egui::Context::request_repaint`).
pub type Waker = Arc<dyn Fn() + Send + Sync>;

/// Runs jobs away from the caller. Results come back through [`KernelService::poll`], in any
/// order, each with the id it was submitted with.
pub trait KernelService {
    fn submit(&mut self, id: JobId, job: Job);
    /// The results ready now.
    fn poll(&mut self) -> Vec<(JobId, JobResult)>;
    /// The progress jobs reported since the last call, the latest per job.
    fn progress(&mut self) -> Vec<(JobId, Progress)> {
        Vec::new()
    }
    /// Stops a job: it is dropped if not started, else stopped at the kernel's next check; its
    /// result comes back as [`Error::Cancelled`] (or as it ended, when it had already). A
    /// service that runs jobs as they are submitted has nothing to stop.
    fn cancel(&mut self, _id: JobId) {}
}

/// The bytes sent between the UI and the web worker: MessagePack with named fields (the
/// record has internally tagged enums, which need a self-describing format).
pub fn encode<T: Serialize>(value: &T) -> Result<Vec<u8>, String> {
    rmp_serde::to_vec_named(value).map_err(|e| e.to_string())
}

pub fn decode<T: DeserializeOwned>(bytes: &[u8]) -> Result<T, String> {
    rmp_serde::from_slice(bytes).map_err(|e| e.to_string())
}
