//! Interactive tools (docs/tools/interaction.md): each is a state machine fed with pointer and key
//! input; it previews without touching the document and, when done, emits an `Operation`.

mod blend;
mod boolean;
pub mod capture;
mod copy_grid;
mod copy_line;
mod distribute;
mod erase;
pub mod export_flat;
mod flip;
pub mod imprint;
pub(crate) mod kit;
mod measure;
mod measure_angle;
mod measure_length;
mod measure_size;
mod mover;
mod paint;
mod paneling;
pub(crate) mod profile;
pub(crate) mod reorient;
mod rotate;
mod sample;
mod section;
mod select;
mod shapes;
mod slice;
mod stretch;
pub(crate) mod taper;
mod trim;

pub use blend::{BlendTool, SIZE_OPTION, option_default as blend_option_default};
pub use boolean::BooleanTool;
pub use capture::{CaptureFrame, CaptureRequest, CaptureTool};
pub use copy_grid::CopyGridTool;
pub use copy_line::CopyLineTool;
pub use distribute::DistributeTool;
pub use erase::EraseTool;
pub use export_flat::ExportFlatTool;
pub use flip::FlipTool;
pub use kit::body_ghost::BodyGhost;
pub use kit::generator::{GeneratorEdit, generator_edit_label, generator_remove_entry, generator_tool};
pub use kit::node_tool::{BlendPreview, Modifier};
pub use kit::protractor::SNAP_STEP;
pub use measure::MeasureTool;
pub use measure_angle::MeasureAngleTool;
pub use measure_length::MeasureLengthTool;
pub use measure_size::{HOVERED, MEASURED, MeasureSizeTool};
pub use mover::MoveTool;
pub use paint::PaintTool;
pub use paneling::PanelingTool;
pub use profile::ProfileTool;
pub use reorient::ReorientTool;
pub use rotate::RotateTool;
pub use sample::SampleTool;
pub use section::SectionTool;
pub use select::SelectTool;
pub use shapes::{CuboidTool, CylinderTool, PART_TOOLS, PrismTool, RegularPrismTool, sign_of, synced_with};
pub use slice::SliceTool;
pub use stretch::StretchTool;
pub use taper::{
    ANGLE_OPTION as TAPER_ANGLE_OPTION, INSET_OPTION as TAPER_INSET_OPTION, TaperTool, option_default as taper_option_default,
};
pub use trim::TrimTool;

use std::collections::BTreeMap;

use glam::{DAffine3, DVec2, DVec3};
use serde::{Deserialize, Serialize};
use skraft_i18n::t;
use skraft_kernel::Snaps;
use skraft_kernel::flat_file::{FlatFormat, FlatLayout};
use skraft_model::{Boolean, Document, EntityPath, GuidePath, Id, Operation, Primitive, Scope, Section, Sign, Units};

use crate::camera::{Camera, Ray};
use crate::infer::{self, Curve, EdgeRef, InferKind, Inference, LineKind, Lock, Query};
use crate::scene::{DisplayScene, Hit, Owner, Piece, RecipeMeshes};
use crate::vcb::{Repeat, Vcb, VcbValue};

/// Keyboard modifiers, as the app maps them. `copy` is SketchUp's copy toggle (Ctrl on
/// Windows/Linux, Option on macOS); `toggle` adds to / removes from the selection (Shift).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers {
    pub toggle: bool,
    pub copy: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Escape,
    Delete,
    Enter,
    Left,
    Right,
    Up,
    Down,
    /// The copy modifier tapped alone (Option on macOS, Ctrl elsewhere): toggles copying.
    Copy,
    /// Shift tapped alone (with the copy modifier held, a shape tool takes the whole face).
    Shift,
    /// The other modifier tapped alone (Command on macOS, Alt elsewhere): a shape tool measures
    /// its first point from a corner.
    Alt,
    /// Turns the tool's first choice over to its next value (the booleans' scope).
    Tab,
    /// Shift with `+`: one copy more (the copy tools, OCL's SmartHandle), when the tool
    /// [takes counts](Tool::takes_counts).
    More,
    /// Shift with `−`: one copy fewer, never below one.
    Fewer,
}

/// Primary-button and keyboard input for the active tool (navigation is the editor's). Pixel
/// positions are in the viewport, origin top left.
#[derive(Clone, Debug, PartialEq)]
pub enum ToolInput {
    Hover {
        px: DVec2,
    },
    Click {
        px: DVec2,
        mods: Modifiers,
    },
    DoubleClick {
        px: DVec2,
        mods: Modifiers,
    },
    /// The primary button pressed at `px` and dragged away (past the click distance).
    DragStart {
        px: DVec2,
        mods: Modifiers,
    },
    /// The cursor moved while dragging.
    Drag {
        px: DVec2,
    },
    /// The primary button released at `px`, ending a drag.
    DragEnd {
        px: DVec2,
        mods: Modifiers,
    },
    Key {
        key: Key,
        mods: Modifiers,
    },
    /// A value typed in the measurements box and validated with Enter (the editor reads it
    /// for the tool's [`Tool::vcb`] and gives it a [`ToolInput::Value`]).
    Vcb(String),
    /// What was typed, read for the tool's [`Tool::vcb`].
    Value(VcbValue),
}

/// A side's bend as a profile's diamond sets it (docs/tools/prism.md): its sagitta, positive
/// outwards, and its radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bend {
    pub sagitta: f64,
    pub radius: f64,
}

/// What a tool asks the editor to do.
#[derive(Clone, Debug, PartialEq)]
#[allow(clippy::large_enum_variant)] // Transient: made and taken at once, an operation most often.
pub enum Command {
    Apply(Operation),
    /// Replaces the selection (entities of the active context).
    Select(Vec<Id>),
    /// Replaces the selection by parts and guides at any depth under the active context
    /// (« Parts », docs/tools/selection.md).
    SelectPaths(Vec<EntityPath>, Vec<GuidePath>),
    /// Enters the module the occurrence `Id` of the active context places, or opens its
    /// part.
    Enter(Id),
    /// Selects the entity a path from the model names, editing the context it is in, as a click
    /// on its navigator's row does.
    SelectPath(EntityPath),
    /// Edits the profile of the open part's body `Id` (its double-click, docs/model/bodies.md): the Profile
    /// tool on it.
    EditProfile(Id),
    /// Opens the menu of the body node `Id` (a round, a chamfer, a taper) at the pixel: its
    /// tool on it, or the node opened (its double-click, docs/model/bodies.md#nodes).
    NodeMenu(Id, DVec2),
    /// Closes the open part, else leaves the active context for its parent.
    Exit,
    /// The generator open validated and left (docs/decisions/0078-generators-parts-made-from-a-source.md):
    /// its slicing pending applied, Select on, its source hidden again, the parts it made shown.
    /// With a pixel, a click on nothing there: only off its source's grey box.
    LeaveGenerator(Option<DVec2>),
    /// What the generator open makes, pending (applied when it is left validated).
    PendGenerator(skraft_model::GeneratorKind),
    /// A click on nothing of the active context, at this pixel: off the grey box of the part
    /// open or the module being edited, it leaves it ([`Command::Exit`]); inside, it clears
    /// the selection.
    ClickOff(DVec2),
    /// A click on nothing, at this pixel, while a node's tool edits it (docs/tools/rounds.md,
    /// docs/tools/taper.md): off the grey box, its change validated (as Enter), then the node
    /// left for Select; inside, nothing.
    LeaveNode(DVec2),
    /// A message for the app's toasts (docs/ui/interface.md#toasts), after OpenCutList's
    /// `notify` and `notify_errors`: why a gesture or a value is refused (an error), what it
    /// warns of, what to do next. The status bar keeps the tools' hints.
    Notify(crate::editor::NoticeKind, String),
    /// The height (whole) of the shape just drawn: the next one can take it again (Shift,
    /// double-click).
    RememberHeight(f64),
    /// The radius of the fillet just set: the next one can take it again (Shift, double-click),
    /// whatever the part, for the document's session.
    RememberFillet(f64),
    /// The bend of the side just bent (by its diamond): the next can take it again
    /// (double-click), whatever the part, for the document's session.
    RememberBend(Bend),
    /// Sets an option of the active tool, as a click in the bar does (a key that toggles it).
    SetOption {
        key: &'static str,
        value: OptionValue,
    },
    /// Drops the arrow keys' and Shift's locks (a step of the gesture done: the prism tool's
    /// corner placed); the points tracked stay. The tool is then given the cursor again.
    ClearLocks,
    /// Keeps only the latest point tracked, so that neither the older one nor their middle stays
    /// on screen (a rotation's preview starting).
    KeepLastTracked,
    /// Drops the points tracked (a rotation's preview starting: they were on what turns).
    DropTracked,
    /// The material the paint tool paints with from now on (none: the paint removed).
    PaintWith(Option<Id>),
    /// Holds the tool `ToolKind` over the active one, which waits under it as it is, for as long
    /// as the other modifier is held (the tool stack, docs/tools/interaction.md#tool-stack).
    Hold(ToolKind),
    /// Starts the tool `ToolKind`, as choosing it does.
    Start(ToolKind),
    /// Undoes the last step, which must be `previous`, and applies `op` instead (a copy
    /// turned into an array by a typed `x5`).
    Replace {
        previous: Box<Operation>,
        op: Box<Operation>,
    },
    /// Undoes the last step, which must be `previous`: a tool's operation done again with a value
    /// typed after it, back to where it started (docs/tools/interaction.md#the-previous-tool).
    Revert(Box<Operation>),
    /// The tool's operation is done: it is kept as it is, the previous tool, which takes the
    /// values typed while a new one of its kind starts (OCL's `_restart`,
    /// docs/tools/interaction.md#the-previous-tool).
    Restart,
    /// Asks the kernel what `sources` imprint in `receivers` and the copies placed alike (paths
    /// of occurrences from the model): « Empreindre »'s confirmation.
    Imprint {
        sources: Vec<Vec<Id>>,
        receivers: Vec<Vec<Id>>,
        /// The tool's marks as it sent this, kept drawn while the confirmation is open.
        shown: Box<Preview>,
    },
    /// Asks the app for an image of the view's frame (« Capturer », docs/ui/capture.md).
    Capture(CaptureRequest),
    /// Writes a part seen flat (« Exporter à plat »): the app saves the file.
    ExportFlat(Box<export_flat::FlatExport>),
    /// How the flat files are laid out, changed in the option bar: the app keeps it.
    LayFlatFiles(Box<FlatLayout>),
    /// « Capturer »'s free frame as just pulled (half size, points): it comes back so, for the
    /// document's session.
    RememberCaptureFrame(DVec2),
}

/// What a tooltip by the cursor says, for its colours (a toast's of the same level).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TipKind {
    #[default]
    Note,
    Warning,
    Error,
}

/// A length a tool writes by what it measures (a side being drawn): the side `a`–`b` (world),
/// written at its middle, or slid along it or off it to keep clear of what matters (the app
/// places it).
///
/// A length that measures one of the values the measurements box takes ([`Tool::vcb`]) says
/// which: while a value is typed, it shows what is typed for it instead (vcb.rs, [`crate::vcb::typed`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PreviewLabel {
    pub a: DVec3,
    pub b: DVec3,
    pub text: String,
    /// Its text and frame (linear RGBA): the axis it runs along.
    pub color: [f32; 4],
    /// While its value is typed (the editor sets it), `text` is what is typed, and this what it
    /// reads as when that says more: written after it, greyed, as `= <result>`.
    pub result: Option<String>,
    /// The index of the value of the measurements box it measures, if any.
    pub slot: Option<usize>,
    /// Shown only while its value is typed (too short to write otherwise).
    pub hidden: bool,
    /// Its value is being typed (the editor sets it): framed bolder, with a caret.
    pub active: bool,
    /// Its value is the one typing goes to, nothing typed yet (the editor sets it): framed
    /// bolder, without a caret.
    pub waits: bool,
    /// What it measures is detached from its generator (a slab, « Trancher » open): a hollow
    /// dot before its text, as « Panneauter » draws a detached face's
    /// (docs/model/generators.md#the-parts-made).
    pub detached: bool,
    /// Written where it is, whatever the cursor: a measure of a tool at rest, not of a
    /// drawing following the pointer (the planes of « Trancher »), which may be hovered.
    pub stays: bool,
    /// Said by the cursor while it is over it.
    pub tip: Option<String>,
}

/// What a tool shows while it works.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Preview {
    /// The entity of the active context under the cursor.
    pub hover: Option<Id>,
    /// A solid anywhere in the scene under the cursor (tools that reach across contexts).
    pub hover_solid: Option<EntityPath>,
    /// The guide at any depth under the cursor (« Parts », docs/tools/selection.md).
    pub hover_guide: Option<GuidePath>,
    /// The selection is what the tool measures: its solids marked so, without its boxes
    /// (docs/tools/measure-size.md).
    pub measures_selection: Option<crate::editor::Mark>,
    /// The parts picked that a two-step tool changes (the solid tools' targets, « Empreindre »'s
    /// destinations), marked as a selection (docs/tools/solid-tools.md).
    pub picked_solids: Vec<EntityPath>,
    /// The parts picked that make the change (the solid tools' tools, « Empreindre »'s
    /// sources), drawn see-through as the bodies they become, of sign `picked_sign`.
    pub picked_tools: Vec<EntityPath>,
    /// The sign of the bodies `picked_tools` become; set by the tools that pick so, whose
    /// targets' other occurrences are marked as theirs (`Mark::PickedRelated`).
    pub picked_sign: Option<Sign>,
    /// The step numbers drawn on the parts picked (docs/ui/interface.md#steps-bar).
    pub badges: Vec<StepBadge>,
    /// The selection drawn moved by this world transform (the move tool's ghost).
    pub ghost: Option<DAffine3>,
    /// The selection carried, off the view: drawn neither where it is nor moved (a component
    /// placed from the library while the pointer is not over the view,
    /// docs/ui/components-library.md#placing).
    pub away: bool,
    /// The selection drawn copied at each of these world transforms, the original staying (the
    /// copy tools' ghosts, docs/tools/copy-array.md).
    pub copies: Vec<DAffine3>,
    /// The point the tool infers under the cursor (marker and tooltip).
    pub inference: Option<Inference>,
    /// More lines for the inference's tooltip (the tape: the length of the edge hovered); with
    /// no inference, the tooltip by the cursor (the pipette: the material under it).
    pub tip: Option<String>,
    /// What the tooltip says, for its look: a note, a warning (a stretch losing a profile), or
    /// why the tool refuses (a refusal, a panel the kernel cannot make).
    pub tip_kind: TipKind,
    /// The selection rectangle being dragged.
    pub marquee: Option<Marquee>,
    /// The occurrence a change is aimed at, when it reaches every occurrence of its part: the
    /// others are marked too (docs/model/data-model.md).
    pub propagate: Option<EntityPath>,
    /// A section being placed, drawn instead of the document's (docs/render/look.md).
    pub section: Option<Section>,
    /// A part drawn stretched (docs/tools/stretch.md).
    pub stretch: Option<StretchPreview>,
    /// The round or chamfer to preview: the editor has the kernel compute it
    /// (docs/tools/rounds.md).
    pub blend: Option<BlendPreview>,
    /// The slabs « Trancher » keeps, drawn in their parts' stead: the editor has the kernel
    /// compute them (docs/decisions/0078-generators-parts-made-from-a-source.md).
    pub slab: Option<Vec<SlabPreview>>,
    /// The panels « Panneauter » previews along an arc: the editor has the kernel make them
    /// (docs/decisions/0079-paneling-exact-curved-edges.md), the tool draws them when known.
    pub panels: Option<PanelsPreview>,
    /// The part « Exporter à plat » shows seen flat: the editor has the kernel project it, the
    /// tool draws it when known ([`Cx::projections`]).
    pub projection: Option<export_flat::ProjectionPreview>,
    /// The body a drawing tool makes in an open part, drawn as the ghost it will show, in its
    /// sign's hue (docs/model/bodies.md#the-interface-of-bodies): set through [`Cx::body_ghost`].
    pub body: Option<BodyGhost>,
    /// Occurrences drawn though hidden, and occurrences not drawn, by path: a generator edited
    /// shows its source, not the parts it made (docs/decisions/0078-generators-parts-made-from-a-source.md).
    pub shows: Vec<EntityPath>,
    pub hides: Vec<EntityPath>,
    /// Occurrences not drawn, by path (at any depth under them): the parts made a stretch
    /// reaches, which follow their source, drawn stretched in wireframe
    /// (docs/decisions/0078-generators-parts-made-from-a-source.md).
    pub hides_deep: Vec<EntityPath>,
    /// The generator open's source, standing in the stead of a part made, not drawn as a solid:
    /// the tool draws it its own way (« Panneauter »'s wireframe, OCL's faces hidden).
    pub hide_stand_in: bool,
    /// The selected occurrences drawn as any others: the tool shows what it took its own way
    /// (the stretch tool's grips and cutters, whose colours the selection's would blur).
    pub hide_selection: bool,
    /// What the tool draws, through a [`crate::draw::Drawer`] (docs/render/drawer.md): its lines, fills,
    /// boxes, grips, marks and lengths.
    pub drawing: crate::draw::Drawing,
    /// Entities of the active context drawn as ghosts: what the eraser would take.
    pub erasing: Vec<Id>,
    /// The parts at any depth the eraser would take (« Parts », docs/tools/selection.md).
    pub erasing_paths: Vec<EntityPath>,
    /// The guides at any depth the eraser would take (« Parts »).
    pub erasing_guides: Vec<GuidePath>,
    /// What the eraser takes would be shown again (Shift on a hidden one first): drawn whole,
    /// as it will be, rather than as a ghost.
    pub erasing_shows: bool,
    /// What the paint tool would paint, drawn in the colour it would take (docs/render/look.md).
    pub paint: Option<PaintPreview>,
    /// What the view leaves out of the editing state (« Capturer »'s options): it shows what
    /// the image will.
    pub left_out: LeftOut,
    /// The capture frame over the view (docs/ui/capture.md).
    pub capture: Option<CaptureFrame>,
}

impl Preview {
    /// What it shows of what its tool will make — the shapes it previews, what it shows in the
    /// stead of what it hides —, without its gestures (lines, grips, inference, hover, tip): what
    /// stays drawn while the kernel makes it (a generator left validated,
    /// docs/decisions/0078-generators-parts-made-from-a-source.md). A tool's new kind of
    /// preview of its result joins here. Not `hide_stand_in`: what the tool draws in the
    /// stand-in's stead (« Panneauter »'s panels) is its drawing, left out, so the stand-in is
    /// drawn meanwhile.
    pub fn outcome(self) -> Preview {
        Preview {
            ghost: self.ghost,
            copies: self.copies,
            stretch: self.stretch,
            blend: self.blend,
            slab: self.slab,
            shows: self.shows,
            hides: self.hides,
            hides_deep: self.hides_deep,
            hide_selection: self.hide_selection,
            ..Preview::default()
        }
    }
}

/// What of the editing state the view leaves out: the selection's marks and boxes (and the box
/// of what is open), the guides, the axes and the grid (docs/ui/capture.md).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LeftOut {
    pub selection: bool,
    pub guides: bool,
    pub axes: bool,
}

/// A part « Trancher » cuts, drawn as the slab it keeps: its occurrence (path, its axes to world),
/// the slab's frame in those axes and its bounds along the frame's Z.
#[derive(Clone, Debug, PartialEq)]
pub struct SlabPreview {
    pub path: EntityPath,
    /// The generator whose source is cut (a generator open), else the part `path` places.
    pub source: Option<Id>,
    pub world: DAffine3,
    pub frame: DAffine3,
    pub lower: skraft_kernel::Bound,
    pub upper: skraft_kernel::Bound,
}

/// The panels the kernel makes for « Panneauter »'s preview: its source, how its faces are
/// named, a task per panel (docs/decisions/0079-paneling-exact-curved-edges.md).
#[derive(Clone, Debug)]
pub struct PanelsPreview {
    pub shape: std::sync::Arc<skraft_kernel::Solid>,
    pub names: skraft_kernel::SlabNames,
    pub tasks: Vec<skraft_kernel::paneling::PanelTask>,
}

impl PartialEq for PanelsPreview {
    fn eq(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.shape, &other.shape) && self.names == other.names && self.tasks == other.tasks
    }
}

/// A panel the kernel made for the preview: its task over its source, its mesh in its axes, its
/// axes in the source's.
#[derive(Clone, Debug)]
pub struct KnownPanel {
    pub shape: std::sync::Arc<skraft_kernel::Solid>,
    pub task: skraft_kernel::paneling::PanelTask,
    pub mesh: std::sync::Arc<skraft_kernel::Mesh>,
    pub frame: DAffine3,
}

/// A panel of the preview the kernel failed to make.
#[derive(Clone, Debug, PartialEq)]
pub struct FailedPanel {
    pub task: skraft_kernel::paneling::PanelTask,
    /// It would be thinner than asked all over (`skraft_kernel::Error::ThinPanel`).
    pub thin: bool,
}

/// What the paint tool would paint, and with what (docs/render/look.md).
#[derive(Clone, Debug, PartialEq)]
pub struct PaintPreview {
    /// The material it paints with (none: the paint removed).
    pub material: Option<Id>,
    pub target: PaintTarget,
}

/// What a click of the paint tool paints.
#[derive(Clone, Debug, PartialEq)]
pub enum PaintTarget {
    /// Parts or modules (every part below them), by their paths from the root, their
    /// material or their finish (`layer`), and whether the parts' other copies take it too.
    Parts { paths: Vec<EntityPath>, layer: skraft_model::Family, scope: skraft_model::Scope },
    /// One face of a part, by the path of the occurrence it is seen on, its covering or its
    /// finish (`layer`): every occurrence of the part shows it.
    Face { path: EntityPath, face: u32, layer: skraft_model::Family },
}

/// A point a tool draws over everything (world; its radius in pixels), filled and / or ringed
/// (linear RGBA).
#[derive(Clone, Debug, PartialEq)]
pub struct PreviewPoint {
    pub at: DVec3,
    pub radius: f32,
    pub fill: Option<[f32; 4]>,
    pub stroke: Option<[f32; 4]>,
    pub shape: PointShape,
}

/// A point a tool marks as the inferences mark theirs: what the point is, not a grip (the app
/// draws the kit's marker, docs/tools/inferences.md#visual-feedback).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PreviewMarker {
    /// Where (world).
    pub at: DVec3,
    pub marker: PointMarker,
}

/// What a [`PreviewMarker`] tells of its point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PointMarker {
    /// A point, in the colour (linear RGBA) of what it is on: a disc.
    Point([f32; 4]),
    /// Where two things cross, in the colour (linear RGBA) of what it is on: an ×.
    Cross([f32; 4]),
    /// A temporary point the cursor is aligned on (a tracked point's ring), with the dashed
    /// line of the tracked points to `to` (world).
    Tracked { to: Option<DVec3> },
}

/// How a [`PreviewPoint`] is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PointShape {
    Round,
    /// A half moon, a disc its lower half filled with its ring's colour: a value made other
    /// than the one recorded (a fillet made smaller than its radius,
    /// docs/tools/prism.md#fillet-grip). Hovered, it grows but keeps its white: the pick
    /// colour next to the ring's magenta would not tell the halves apart.
    Half,
    /// A square on the screen, its radius half its side (a corner kept on its sides' lines).
    Square,
    /// A rectangle along the world direction `along` as the screen shows it, its radius half
    /// its width (a side moved across itself); a square where `along` is seen end on.
    Bar {
        along: DVec3,
    },
    /// An arc's grip (the profile's arcs' middles, its radius). Never a point's: the diamond is
    /// the marker of a point on a face (docs/tools/inferences.md#visual-feedback).
    Diamond,
    /// A closed padlock: something locked, a click unlocks it (the stretch's locked axes).
    Padlock,
    /// The mirror's badge (OpenCutList's): a square in `fill`, two triangles facing a dashed
    /// axis in `stroke` (the copy tools' mirror, docs/tools/copy-array.md).
    Mirror,
}

/// What a tool previews stretched: the occurrences `occurrences` of the context `context`, and
/// with them every occurrence of what they place when `all` (the scope); the stretch in the
/// axes `frame` places in the context's, as `Operation::Stretch` takes it.
#[derive(Clone, Debug, PartialEq)]
pub struct StretchPreview {
    pub context: Vec<Id>,
    pub occurrences: Vec<Id>,
    /// Body occurrences of the part the one occurrence places, its children, stretched alone
    /// (`frame` then in the part's axes, docs/model/bodies.md).
    pub children: Option<Vec<Id>>,
    pub frame: DAffine3,
    pub all: bool,
    pub axis: DVec3,
    pub cuts: Vec<f64>,
    pub moves: Vec<f64>,
}

// ---- options (docs/ui/interface.md, the tool's option bar) ---------------------------------

/// The value of a tool option.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OptionValue {
    /// One of a choice's values.
    Choice(String),
    Toggle(bool),
    /// A length (mm), shown in the document's units and typed in place (or `<length>x` in the
    /// measurements box, docs/ui/interface.md).
    Length(f64),
    /// An angle (degrees), typed in place.
    Angle(f64),
    /// A whole number (the regular prism's sides), typed in place (or with the tool's suffix in
    /// the measurements box, `6s`).
    Count(u32),
}

/// One of a choice's values, as the bar shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct OptionChoice {
    pub value: &'static str,
    pub label: String,
    pub tip: String,
    /// The name of its icon, which the app draws instead of the label (then in the tip).
    pub icon: Option<&'static str>,
}

/// The steps a tool goes through, as the steps bar at the bottom of the view shows them
/// (docs/ui/interface.md#steps-bar, OpenCutList's `SmartTool#set_steps_bar`): `count` steps,
/// the one at `index` (from 0) the current, then what to do at it; no step when `count` is 0.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Steps {
    pub count: usize,
    pub index: usize,
    /// The step's main sentence, without the keys (the status bar keeps them).
    pub text: String,
    /// The steps' names, when the tool's texts call them so (the solid tools' A and B); else
    /// their numbers.
    pub names: Vec<String>,
}

impl Steps {
    /// The name of step `k` (from 0): its own, else its number.
    pub fn name(&self, k: usize) -> String {
        self.names.get(k).cloned().unwrap_or_else(|| (k + 1).to_string())
    }
}

/// A step's name drawn at a world point of the view, over everything: on a part the step took,
/// where it was clicked (docs/ui/interface.md#steps-bar).
#[derive(Clone, Debug, PartialEq)]
pub struct StepBadge {
    pub at: DVec3,
    /// As the steps bar names the step ([`Steps::name`]).
    pub name: String,
}

/// An option of the active tool, as the bar shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolOption {
    pub key: &'static str,
    /// The option's name (the boolean's scope), shown before a choice, on a toggle.
    pub label: String,
    pub tip: String,
    pub value: OptionValue,
    /// A choice's values; empty for a toggle.
    pub choices: Vec<OptionChoice>,
    /// A setting, kept per tool in the user's preferences (read back in [`Cx::options`]); else
    /// the gesture's own state (copying), which the tool keeps.
    pub saved: bool,
    /// A toggle's icon, by name, which the app draws instead of the label (then in the tip).
    pub icon: Option<&'static str>,
    /// A colour (sRGB) filling the toggle's button while it is on: « Pipette »'s material
    /// (docs/tools/draw-options.md).
    pub swatch: Option<[u8; 3]>,
    /// Does the choice apply now? Not: shown greyed, kept in its place (the bar keeps its size),
    /// and passed over by Tab.
    pub enabled: bool,
}

/// The creation tools' toggle « Nommage des pièces » (OCL's `ask_name`): the part's name asked
/// as soon as it is made (docs/tools/quick-tools.md).
pub const ASK_NAME: &str = "ask_name";

/// The part creation tools' toggles « Dessiner dans » and « Pipette » (OCL's `draw_in` and
/// `pick_material`, docs/tools/draw-options.md): the part made goes into the module of
/// the part picked before the first click, takes its material.
pub const DRAW_IN: &str = "draw_in";
pub const PICK_MATERIAL: &str = "pick_material";

/// The drawing tools' « Solide » in an open part (docs/model/bodies.md#the-interface-of-bodies):
/// the sign of the body the shape drawn makes, a choice shared by the tools that draw and kept
/// as their other settings.
pub const BODY_SIGN: &str = "body_sign";

/// The selection's scope (docs/tools/selection.md), shared by Select and every tool's
/// picking: what a click takes, the active context's child or the part at any depth. Saved
/// once for all the tools, under [`SELECTION_SETTINGS`].
pub const PICK_SCOPE: &str = "pick_scope";
/// The values of [`PICK_SCOPE`].
pub const PICK_CONTEXT: &str = "context";
pub const PICK_PARTS: &str = "parts";
/// A third value of [`PICK_SCOPE`], for a tool that takes faces too ([`Tool::faces`]): that tool's
/// alone, saved with its settings, the others keeping theirs.
pub const PICK_FACES: &str = "faces";
/// Where the settings shared by the tools are kept, as a tool's are under its id.
pub const SELECTION_SETTINGS: &str = "selection";

/// One tool's saved settings, by option key.
pub type OptionValues = BTreeMap<String, OptionValue>;

/// A selection rectangle (pixels, origin top left), as the select tool drags it.
#[derive(Clone, Debug, PartialEq)]
pub struct Marquee {
    pub from: DVec2,
    pub to: DVec2,
    /// Drawn right to left (SketchUp): what it touches is taken, not only what it encloses.
    pub crossing: bool,
    /// The entities of the active context it would take now.
    pub hits: Vec<Id>,
    /// The parts at any depth it would take now (« Parts », docs/tools/selection.md).
    pub paths: Vec<EntityPath>,
    /// The guides at any depth it would take now (« Parts »).
    pub guides: Vec<GuidePath>,
    /// What it takes becomes the selection (Select, picking): the view shows the selection it
    /// would leave. Not the paint tool's, which paints what it takes.
    pub selects: bool,
}

impl Marquee {
    pub fn new(from: DVec2, to: DVec2) -> Self {
        Marquee { from, to, crossing: to.x < from.x, hits: Vec::new(), paths: Vec::new(), guides: Vec::new(), selects: true }
    }
}

/// Which tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolKind {
    Select,
    /// Draws a rectangular base, then pulls it into a cuboid.
    Cuboid,
    Cylinder,
    /// Draws a regular polygon from its centre, then pulls it into a prism (docs/tools/regular-prism.md).
    RegularPrism,
    /// Draws an outline, then pulls it into a prism (docs/tools/prism.md).
    Prism,
    /// Sets an axis, draws a half profile, then turns it about the axis (docs/tools/turned-bodies.md).
    Turn,
    Move,
    Rotate,
    Boolean(Boolean),
    /// Erases (or hides) what it is clicked or dragged over.
    Erase,
    /// Paints occurrences or faces (docs/render/look.md).
    Paint,
    /// Takes the material under the cursor for the paint tool (« Prélever », docs/render/look.md).
    Sample,
    /// Places the section plane (docs/render/look.md).
    Section,
    /// Measures, and draws guides (docs/tools/tape-measure.md).
    Measure,
    /// Measures an angle; one typed lays a guide (docs/tools/measure-angle.md).
    MeasureAngle,
    /// Measure edges' lengths, faces' areas, parts' volumes (docs/tools/measure-size.md).
    MeasureLength,
    MeasureSurface,
    MeasureVolume,
    /// Stretches a part along one of its axes (docs/tools/stretch.md).
    Stretch,
    /// Turns occurrences over in place (docs/tools/flip.md).
    Flip,
    /// Copies along a line (docs/tools/copy-array.md).
    CopyLine,
    /// Copies along a grid (docs/tools/copy-array.md).
    CopyGrid,
    /// Spreads copies between two points (docs/tools/copy-array.md).
    Distribute,
    /// Edits the profile of a body of the open part (docs/tools/prism.md, docs/model/bodies.md).
    Profile,
    /// Rounds edges (docs/tools/rounds.md).
    Round,
    /// Chamfers edges (docs/tools/rounds.md).
    Chamfer,
    /// Tapers faces (docs/tools/taper.md).
    Taper,
    /// Gives a part or a module new axes (docs/tools/reorient.md).
    Reorient,
    /// Imprints a part in the parts it goes into (docs/decisions/0055-linked-bodies-through-imprints.md).
    Imprint,
    /// Slices parts into parts that follow them (docs/decisions/0078-generators-parts-made-from-a-source.md).
    Slice,
    /// Trims parts by a plane, one side kept (docs/tools/trim.md).
    Trim,
    /// Lines faces of a part with panels that follow it (docs/tools/paneling.md).
    Paneling,
    /// Saves an image of a frame of the view (docs/ui/capture.md).
    Capture,
    /// Write a part seen flat, in one format or the other (docs/tools/export-flat.md).
    ExportDxf,
    ExportSvg,
}

impl ToolKind {
    /// Does the tool take whole parts (a generator's: « Trancher », « Rogner », « Panneauter »;
    /// the solid tools; « Empreindre »)? It is then not offered in a part open, whose bodies are
    /// what tools take there, and gives way to Select when a part opens
    /// (docs/model/opening-a-part.md#tools-taking-whole-parts).
    pub fn whole_parts(self) -> bool {
        matches!(self, ToolKind::Slice | ToolKind::Trim | ToolKind::Paneling | ToolKind::Boolean(_) | ToolKind::Imprint)
    }

    /// Every tool.
    pub const ALL: [ToolKind; 37] = [
        ToolKind::Select,
        ToolKind::Cuboid,
        ToolKind::Cylinder,
        ToolKind::RegularPrism,
        ToolKind::Prism,
        ToolKind::Turn,
        ToolKind::Move,
        ToolKind::Rotate,
        ToolKind::Flip,
        ToolKind::Boolean(Boolean::Union),
        ToolKind::Boolean(Boolean::Difference),
        ToolKind::Boolean(Boolean::Intersection),
        ToolKind::Erase,
        ToolKind::Paint,
        ToolKind::Sample,
        ToolKind::Section,
        ToolKind::Measure,
        ToolKind::MeasureAngle,
        ToolKind::MeasureLength,
        ToolKind::MeasureSurface,
        ToolKind::MeasureVolume,
        ToolKind::Stretch,
        ToolKind::CopyLine,
        ToolKind::CopyGrid,
        ToolKind::Distribute,
        ToolKind::Profile,
        ToolKind::Round,
        ToolKind::Chamfer,
        ToolKind::Taper,
        ToolKind::Reorient,
        ToolKind::Imprint,
        ToolKind::Slice,
        ToolKind::Trim,
        ToolKind::Paneling,
        ToolKind::Capture,
        ToolKind::ExportDxf,
        ToolKind::ExportSvg,
    ];

    /// The format of the files the tool writes, when it writes a part seen flat.
    pub fn flat_format(self) -> Option<FlatFormat> {
        match self {
            ToolKind::ExportDxf => Some(FlatFormat::Dxf),
            ToolKind::ExportSvg => Some(FlatFormat::Svg),
            _ => None,
        }
    }

    /// The tool named `id` ([`ToolKind::id`]).
    pub fn from_id(id: &str) -> Option<ToolKind> {
        ToolKind::ALL.into_iter().find(|k| k.id() == id)
    }

    /// A stable name, for the settings kept per tool.
    pub fn id(self) -> &'static str {
        match self {
            ToolKind::Select => "select",
            ToolKind::Cuboid => "cuboid",
            ToolKind::Cylinder => "cylinder",
            ToolKind::RegularPrism => "regular_prism",
            ToolKind::Prism => "prism",
            ToolKind::Turn => "turn",
            ToolKind::Move => "move",
            ToolKind::Rotate => "rotate",
            ToolKind::Flip => "flip",
            ToolKind::Boolean(Boolean::Union) => "union",
            ToolKind::Boolean(Boolean::Difference) => "difference",
            ToolKind::Boolean(Boolean::Intersection) => "intersection",
            ToolKind::Erase => "erase",
            ToolKind::Paint => "paint",
            ToolKind::Sample => "sample",
            ToolKind::Section => "section",
            ToolKind::Measure => "measure",
            ToolKind::MeasureAngle => "measure_angle",
            ToolKind::MeasureLength => "measure_length",
            ToolKind::MeasureSurface => "measure_surface",
            ToolKind::MeasureVolume => "measure_volume",
            ToolKind::Stretch => "stretch",
            ToolKind::CopyLine => "copy_line",
            ToolKind::CopyGrid => "copy_grid",
            ToolKind::Distribute => "distribute",
            ToolKind::Profile => "profile",
            ToolKind::Round => "round",
            ToolKind::Chamfer => "chamfer",
            ToolKind::Taper => "taper",
            ToolKind::Reorient => "reorient",
            ToolKind::Imprint => "imprint",
            ToolKind::Slice => "slice",
            ToolKind::Trim => "trim",
            ToolKind::Paneling => "paneling",
            ToolKind::Capture => "capture",
            ToolKind::ExportDxf => "export_dxf",
            ToolKind::ExportSvg => "export_svg",
        }
    }

    /// Its name in the option bar and the menus.
    pub fn label(self) -> String {
        match self {
            ToolKind::Select => t!("tool.select.name"),
            ToolKind::Cuboid => t!("tool.cuboid.name"),
            ToolKind::Cylinder => t!("tool.cylinder.name"),
            ToolKind::RegularPrism => t!("tool.regular_prism.name"),
            ToolKind::Prism => t!("tool.prism.name"),
            ToolKind::Turn => t!("tool.turn.name"),
            ToolKind::Move => t!("tool.move.name"),
            ToolKind::Rotate => t!("tool.rotate.name"),
            ToolKind::Flip => t!("tool.flip.name"),
            ToolKind::Boolean(Boolean::Union) => t!("tool.boolean.union.name"),
            ToolKind::Boolean(Boolean::Difference) => t!("tool.boolean.difference.name"),
            ToolKind::Boolean(Boolean::Intersection) => t!("tool.boolean.intersection.name"),
            ToolKind::Erase => t!("tool.erase.name"),
            ToolKind::Paint => t!("tool.paint.name"),
            ToolKind::Sample => t!("tool.sample.name"),
            ToolKind::Section => t!("tool.section.name"),
            ToolKind::Measure => t!("tool.measure.name"),
            ToolKind::MeasureAngle => t!("tool.measure_angle.name"),
            ToolKind::MeasureLength => t!("tool.measure_length.name"),
            ToolKind::MeasureSurface => t!("tool.measure_surface.name"),
            ToolKind::MeasureVolume => t!("tool.measure_volume.name"),
            ToolKind::Stretch => t!("tool.stretch.name"),
            ToolKind::CopyLine => t!("tool.copy_line.name"),
            ToolKind::CopyGrid => t!("tool.copy_grid.name"),
            ToolKind::Distribute => t!("tool.distribute.name"),
            ToolKind::Profile => t!("tool.profile.name"),
            ToolKind::Round => t!("tool.round.name"),
            ToolKind::Chamfer => t!("tool.chamfer.name"),
            ToolKind::Taper => t!("tool.taper.name"),
            ToolKind::Reorient => t!("tool.reorient.name"),
            ToolKind::Imprint => t!("tool.imprint.name"),
            ToolKind::Slice => t!("tool.slice.name"),
            ToolKind::Trim => t!("tool.trim.name"),
            ToolKind::Paneling => t!("tool.paneling.name"),
            ToolKind::Capture => t!("tool.capture.name"),
            ToolKind::ExportDxf => t!("tool.export_dxf.name"),
            ToolKind::ExportSvg => t!("tool.export_svg.name"),
        }
    }
}

/// What a tool sees of the editor.
#[derive(Clone)]
pub struct Cx<'a> {
    /// The time now (seconds, the app's clock).
    pub now: f64,
    pub doc: &'a Document,
    pub scene: &'a DisplayScene,
    pub camera: &'a Camera,
    pub size: DVec2,
    /// The part of the view the floating panels leave visible (points, origin top left): what
    /// zoom extents frames, the whole view without panels.
    pub free_area: (DVec2, DVec2),
    /// Occurrence path of the context being edited (empty: the model).
    pub context: &'a [Id],
    /// The definition being edited.
    pub context_def: Id,
    /// Definition to world, for the context: operations are expressed in it.
    pub context_transform: DAffine3,
    /// The part open in the context, by its occurrence there (docs/model/opening-a-part.md).
    pub open_part: Option<Id>,
    /// The composition open in the open part (docs/model/bodies.md#compositions): the bodies leading
    /// to it; empty, the part itself.
    pub open_composition: &'a [Id],
    /// The open part's axes in the context's (identity without one): its guides' frame.
    pub part_in_context: DAffine3,
    /// The axes of what is open in the context's — the open part's, or its composition's (identity
    /// without one): tools draw and infer in these axes (docs/model/data-model.md), see [`Cx::axes`].
    pub axes_in_context: DAffine3,
    /// The open part's recipe, while its machinings are shown: the selection is machinings
    /// then, and the tools act on them (docs/model/opening-a-part.md).
    pub recipe: Option<&'a RecipeMeshes>,
    /// What a change to the open part reaches (docs/model/data-model.md).
    pub part_scope: Scope,
    pub selection: &'a [Id],
    /// The parts selected at any depth (« Parts », docs/tools/selection.md), by their paths from the root.
    pub deep: &'a [EntityPath],
    /// The guides selected at any depth with them (« Parts »), by their paths from the root.
    pub deep_guides: &'a [GuidePath],
    /// Does a click take parts at any depth (« Parts », no part open)?
    pub parts: bool,
    /// The context axis the arrow keys lock (→ 0 red, ← 1 green, ↑ 2 blue; ↓ frees it).
    pub axis_lock: Option<usize>,
    /// The normal ↓ locks for a tool that takes it ([`Tool::down_locks_face`]): the face's
    /// under the cursor when the key was pressed (world, unit, towards the eye).
    pub face_lock: Option<DVec3>,
    /// Shift held, and the copy modifier (Option on macOS, Ctrl elsewhere).
    pub shift_down: bool,
    pub copy_down: bool,
    /// The other modifier held (Command on macOS, Alt elsewhere).
    pub alt_down: bool,
    /// The active tool is held over another for as long as the other modifier is (the tool
    /// stack, docs/tools/interaction.md#tool-stack): it hands back when the key is released.
    pub held: bool,
    /// The height (whole) of the last shape drawn, if any.
    pub last_height: Option<f64>,
    /// The radius of the last fillet set in a profile, if any.
    pub last_fillet: Option<f64>,
    /// The bend of the last side bent in a profile, if any.
    pub last_bend: Option<Bend>,
    /// « Capturer »'s free frame, its half size (points) as last pulled, if ever, for the
    /// document's session (docs/ui/capture.md).
    pub capture_free: Option<DVec2>,
    /// The line Shift holds.
    pub shift_lock: Option<Lock>,
    /// Points tracked (hovered a while), world.
    pub tracked: &'a [DVec3],
    /// The last edge hovered, straight or arc (world).
    pub reference: Option<EdgeRef>,
    /// The active tool's saved settings.
    pub options: &'a OptionValues,
    /// The material the paint tool paints with (none: it removes paint).
    pub material: Option<Id>,
    /// The family it lays: the material's, else the one « Aucune » was chosen in
    /// (docs/render/look.md#palette-and-materials).
    pub family: skraft_model::Family,
    /// The occurrences the tool's preview draws otherwise — stretched or moved (docs/tools/stretch.md) —
    /// by path: not where they are drawn, so not to infer on.
    pub previewed: &'a std::collections::HashMap<EntityPath, (Id, DAffine3)>,
    /// Those of them drawn where they are, in wireframe only: still to infer on.
    pub in_place: &'a std::collections::HashSet<EntityPath>,
    /// A line the tool draws itself and infers on ([`Tool::infer_line`]), in the axes.
    pub tool_line: Option<(DVec3, DVec3)>,
    /// The world points a pilot meant at pixels ([`Editor::set_pilot_points`]): what is
    /// inferred there is them, exactly ([`Inference::piloted`]).
    ///
    /// [`Editor::set_pilot_points`]: crate::Editor::set_pilot_points
    pub pilot_points: &'a [crate::infer::PilotPoint],
    /// The generator open its kind's tool edits (« Modifier le tranchage »), if it was started so.
    pub generator_edit: Option<&'a GeneratorEdit>,
    /// The panels the kernel made for « Panneauter »'s preview ([`PanelsPreview`]).
    pub panels: &'a [KnownPanel],
    /// The panels of that preview the kernel failed to make: their dots red, the paneling
    /// refused while they are.
    pub panels_failed: &'a [FailedPanel],
    /// The parts seen flat the kernel projected lately ([`Preview::projection`]).
    pub projections: &'a [export_flat::KnownProjection],
    /// How the flat files are laid out, but for their format, the tool's option.
    pub flat_layout: &'a FlatLayout,
    /// Since when the one shown is computed ([`Cx::now`]'s clock), while it is.
    pub projecting_since: Option<f64>,
    /// Since when the solids asked for ([`Tool::measured`]) are measured, while they are; those
    /// the kernel could not measure.
    pub measuring_since: Option<f64>,
    pub unmeasured: &'a [std::sync::Arc<skraft_kernel::Solid>],
    /// The steepest taper of the faces the tool previews, once found (docs/tools/taper.md):
    /// where the slope grip stops.
    pub taper_limit: Option<skraft_kernel::names::TaperLimit>,
}

/// What the kernel computes for a tool taking longer than this shows that it is under way (seconds).
const PATIENCE: f64 = 0.15;

/// How near on screen, in pixels, a point inferred at a pilot's pixel must be to the world
/// point it meant to keep the inference (its kind, edge, lines), or a point to lie on the face
/// hit to be on it: far below what a screen tells apart, far above the rounding of the
/// pixel's round trip (docs/control-protocol.md).
const PILOT_PX: f64 = 1e-3;

impl Cx<'_> {
    /// The world point a pilot means exactly at `px`, if it does: a tool's own snap (a square
    /// base, an axis, a foot) leaves it alone, as [`Cx::query`]'s inferences do.
    pub fn exact_at(&self, px: DVec2) -> Option<DVec3> {
        self.pilot_points.iter().find(|p| p.px == px && !p.snap).map(|p| p.at)
    }

    /// How far on screen (pixels) the point `p` (axes) is from `px`, if within `reach`. For a
    /// point a pilot means exactly, only when it is `p` itself, in space: near it on screen, or
    /// before it, is another point.
    pub fn within(&self, px: DVec2, p: DVec3, reach: f64) -> Option<f64> {
        let p = self.to_world(p);
        let d = match self.exact_at(px) {
            Some(at) if at.distance(p) > self.camera.world_per_pixel(self.size, at) * PILOT_PX => return None,
            _ => self.camera.project(p, self.size)?.distance(px),
        };
        (d <= reach).then_some(d)
    }

    /// Is `p` (world) seen in the part of the view the panels leave, `margin` pixels off its sides?
    pub fn in_free_area(&self, p: DVec3, margin: DVec2) -> bool {
        let (lo, hi) = (self.free_area.0 + margin, self.free_area.1 - margin);
        self.camera.project(p, self.size).is_some_and(|p| p.cmpge(lo).all() && p.cmple(hi).all())
    }

    pub fn ray(&self, px: DVec2) -> Ray {
        self.camera.ray(px, self.size)
    }

    /// The frame tools draw and infer in, to world: the open part's axes, else the context's.
    pub fn axes(&self) -> DAffine3 {
        self.context_transform * self.axes_in_context
    }

    /// The ghost of the body a drawing tool makes, its outline `outline` in the plane placed in
    /// the axes by `plane`, pulled along that plane's Z over `span` (none: flat): only in an open
    /// part, where what is drawn is a body (docs/model/bodies.md#the-interface-of-bodies) — not
    /// for a new part.
    pub fn body_ghost(&self, plane: DAffine3, outline: impl FnOnce() -> Vec<DVec2>, span: Option<(f64, f64)>) -> Option<BodyGhost> {
        self.open_part.is_some().then(|| BodyGhost { placement: self.axes() * plane, outline: outline(), span })
    }

    /// The ray in the axes' coordinates.
    pub fn axes_ray(&self, px: DVec2) -> Ray {
        let r = self.ray(px);
        let inv = self.axes().inverse();
        Ray { origin: inv.transform_point3(r.origin), dir: inv.transform_vector3(r.dir).normalize(), t_min: r.t_min }
    }

    /// The shape the occurrence `o` of the module `context` leads to places, when it places a
    /// part: its own, or what stands in its stead in the scene (a generator open's source,
    /// [`crate::scene::Scene::stand_in_at`]) — what a tool measures it by.
    pub fn placed_shape(
        &self,
        context: &[Id],
        o: &skraft_model::ComponentOccurrence,
    ) -> Option<&std::sync::Arc<skraft_model::kernel::Solid>> {
        let part = self.doc.part(o.component).ok()?;
        let chain: Vec<Id> = context.iter().copied().chain([o.id]).collect();
        Some(self.scene.stand_in_at(&chain).unwrap_or(part.shape()))
    }

    /// The open part's occurrence path ([`open_part_path`]).
    pub fn open_part_path(&self) -> Option<EntityPath> {
        open_part_path(self.context, self.open_part, self.open_composition)
    }

    /// Are the open part's blanks and machinings shown (the selection being its bodies)?
    pub fn machinings_shown(&self) -> bool {
        self.recipe.is_some() && self.open_part.is_some()
    }

    /// The body of the open part under `px` (a machining before a blank), while they are shown.
    pub fn pick_body(&self, px: DVec2) -> Option<Id> {
        if !self.machinings_shown() {
            return None;
        }
        self.scene.pick_body(&self.ray(px)).map(|(id, _)| id)
    }

    /// The source's name, if `id` is a linked body of the open part (docs/model/bodies.md#links):
    /// the tools that change a body's shape or place do not take it.
    pub fn linked_body(&self, id: Id) -> Option<String> {
        if !self.machinings_shown() {
            return None;
        }
        let (_, part, _) = self.doc.resolve_container(&self.open_part_path()?).ok()?;
        let b = part.child(id)?;
        let d = part.body_of(b);
        (d.source == skraft_model::BodySource::Linked).then(|| d.name.clone())
    }

    /// The source of the open part's linked body under `px`, by its path from the model: what a
    /// double-click selects (docs/model/bodies.md#links).
    pub fn linked_source_at(&self, px: DVec2) -> Option<EntityPath> {
        let id = self.pick_body(px)?;
        self.linked_body(id)?;
        let receiver: Vec<Id> = self.context.iter().copied().chain(self.open_part).collect();
        self.doc.link_source_path(&receiver, id)
    }

    /// The body of the open part under `px` that has a profile to edit, while they are shown.
    pub fn profiled_body_at(&self, px: DVec2) -> Option<Id> {
        let id = self.pick_body(px)?;
        let (_, part, _) = self.doc.resolve_container(&self.open_part_path()?).ok()?;
        part.child(id).filter(|b| part.profile_of(b).is_some()).map(|b| b.id)
    }

    /// The composition of the open part (or composition) under `px`, while they are shown: what a
    /// double-click opens (docs/model/bodies.md#compositions).
    pub fn composition_body_at(&self, px: DVec2) -> Option<Id> {
        let id = self.pick_body(px)?;
        let (_, part, _) = self.doc.resolve_container(&self.open_part_path()?).ok()?;
        part.child(id).filter(|b| part.body_of(b).is_composition()).map(|b| b.id)
    }

    /// The generated body of the open part (or composition) under `px`, while they are shown:
    /// what Select's double-click opens its generator's menu on (docs/decisions/0078-generators-parts-made-from-a-source.md).
    pub fn generated_body_at(&self, px: DVec2) -> Option<Id> {
        let id = self.pick_body(px)?;
        let (_, part, _) = self.doc.resolve_container(&self.open_part_path()?).ok()?;
        part.child(id).filter(|b| part.body_of(b).source == skraft_model::BodySource::Generated).map(|b| b.id)
    }

    /// Is the body `id` of the open part (or composition) a node (a round, a chamfer, a taper)?
    pub fn is_node(&self, id: Id) -> bool {
        let Some(path) = self.open_part_path() else { return false };
        let Ok((_, part, _)) = self.doc.resolve_container(&path) else { return false };
        part.child(id).is_some_and(|b| part.body_of(b).op().is_some())
    }

    /// The occurrences from the root to the component guides are drawn in now: the open
    /// part's, else the context's (docs/tools/tape-measure.md).
    pub fn guide_path(&self) -> Vec<Id> {
        self.context.iter().copied().chain(self.open_part).collect()
    }

    /// The guide of the active context under `px` (within [`GUIDE_PICK_PX`], not hidden by the
    /// model), the nearest on screen.
    pub fn pick_guide(&self, px: DVec2) -> Option<Id> {
        let path = self.guide_path();
        self.nearest_guide(px, |g| g.path == path).map(|g| g.id)
    }

    /// The guide at any depth under the active context near `px` (« Parts »,
    /// docs/tools/selection.md), by its path from the root; none in an open part.
    pub fn guide_at(&self, px: DVec2) -> Option<GuidePath> {
        if self.open_part.is_some() {
            return None;
        }
        self.nearest_guide(px, |g| g.is_under(self.context)).map(|g| GuidePath::new(g.path.clone(), g.id))
    }

    /// Is `p`, a point under the cursor's ray `ray`, behind the model there (a few pixels of
    /// slack)? What is drawn depth-tested, a guide or an axis, is then hidden.
    fn hides(&self, ray: &Ray, p: DVec3) -> bool {
        let depth = (p - ray.origin).dot(ray.dir);
        let slack = self.camera.world_per_pixel(self.size, p) * 3.0;
        self.scene.pick(ray, |_| true).is_some_and(|h| h.t < depth - slack)
    }

    /// The guide `keep` keeps near `px` (within [`GUIDE_PICK_PX`], not hidden by the model),
    /// the nearest on screen.
    fn nearest_guide(&self, px: DVec2, keep: impl Fn(&crate::scene::SceneGuide) -> bool) -> Option<&crate::scene::SceneGuide> {
        let ray = self.ray(px);
        let mut best: Option<(f64, &crate::scene::SceneGuide)> = None;
        for g in self.scene.guides().iter().filter(|g| keep(g)) {
            let Some((dist, p)) = crate::guides::distance(self.camera, self.size, &g.shape, px) else { continue };
            if dist > GUIDE_PICK_PX || best.is_some_and(|b| dist >= b.0) {
                continue;
            }
            if self.hides(&ray, p) {
                continue;
            }
            best = Some((dist, g));
        }
        best.map(|b| b.1)
    }

    /// The straight line under `px` for a tool that takes a direction, with no point inferred
    /// (no vertex, no tracked point): a straight edge seen within the aperture, else a guide
    /// line, else an axis as drawn, where it is not hidden ([`Curve::Segment`], [`Curve::Guide`], [`Curve::Axis`]).
    pub fn straight_at(&self, px: DVec2) -> Option<Curve> {
        if let Some(e) = infer::edge_at(self.scene, self.camera, self.size, px, &|_| true, &|_| true, &|_| true) {
            return (e.drawn.len() == 2).then(|| Curve::Segment(e.drawn[0], e.drawn[1]));
        }
        if let Some(g) = self.nearest_guide(px, |_| true) {
            return matches!(g.shape, skraft_model::GuideShape::Line { .. }).then_some(Curve::Guide(g.shape));
        }
        if !(self.doc.settings().display.axes || self.open_part.is_some()) {
            return None;
        }
        let (ray, origin) = (self.ray(px), self.to_world(DVec3::ZERO));
        (0..3)
            .filter_map(|k| {
                let p = ray.closest_on_line(origin, self.axis(k));
                let d = self.camera.project(p, self.size)?.distance(px);
                (d <= infer::APERTURE_PX && !self.hides(&ray, p)).then_some((d, Curve::Axis { origin, dir: self.axis(k) }))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, c)| c)
    }

    /// The entity of the active context a click of Select takes at `px`: a guide near it,
    /// else the blank or machining under it while they are shown, else the context's occurrence that
    /// leads to the solid under it.
    pub fn entity_at(&self, px: DVec2) -> Option<Id> {
        self.pick_guide(px)
            .or_else(|| if self.machinings_shown() { self.pick_body(px) } else { self.pick(px).and_then(|h| self.selectable(&h.path)) })
    }

    /// The part under `px` at any depth under the active context (« Parts », docs/tools/selection.md), by
    /// its path from the root; none in an open part.
    pub fn part_at(&self, px: DVec2) -> Option<EntityPath> {
        if self.open_part.is_some() {
            return None;
        }
        self.pick(px).map(|h| h.path).filter(|p| p.occurrences.starts_with(self.context))
    }

    /// Is `id` an occurrence of the context (not a guide, nor a machining)?
    pub fn is_occurrence(&self, id: Id) -> bool {
        self.open_part.is_none() && self.doc.module(self.context_def).is_ok_and(|a| a.child(id).is_some())
    }

    /// The operation erasing entities of the active context: in an open part, its machinings
    /// and guides; else the context's occurrences and guides.
    pub fn erase(&self, entities: Vec<Id>) -> Operation {
        match self.open_part_path() {
            Some(target) => Operation::DeleteBodies { target, occurrences: entities, scope: self.part_scope },
            None => Operation::Delete { context: self.context_def, entities },
        }
    }

    /// What moving the selection changes, and in which frame: in an open part, its
    /// machinings and guides; else the context's occurrences and guides.
    pub fn moved(&self) -> Moved {
        match self.open_part_path() {
            Some(target) => Moved::Machinings { target, scope: self.part_scope, frame: self.axes() },
            None => Moved::Occurrences { context: self.context_def, frame: self.context_transform },
        }
    }

    /// What moving the parts `paths` and the guides `guides` at any depth changes (« Parts »,
    /// docs/tools/selection.md): grouped per parent module — a guide of a module with its
    /// occurrences, a part's guides per part —, each in its axes; under « only this one », the
    /// modules along made unique when they are placed more than once (not for a part's
    /// guides, which ignore the scope: docs/tools/tape-measure.md). A guide reached twice (two
    /// occurrences of its component) moves once, unless made unique.
    pub fn moved_deep(&self, paths: &[EntityPath], guides: &[GuidePath]) -> Moved {
        let unique = self.part_scope == Scope::This
            && (paths.iter().any(|p| self.doc.shared_along(&p.occurrences))
                || guides.iter().any(|g| !self.is_part_guide(g) && self.doc.shared_along(&g.occurrences)));
        let mut groups: Vec<DeepGroup> = Vec::new();
        let mut add = |parent: &[Id], id: Id, part: Option<EntityPath>, frame: &dyn Fn() -> DAffine3| match groups
            .iter_mut()
            .find(|g| g.parent == parent)
        {
            Some(g) if !g.entities.contains(&id) => g.entities.push(id),
            Some(_) => {}
            None => groups.push(DeepGroup { parent: parent.to_vec(), frame: frame(), entities: vec![id], part }),
        };
        for p in paths {
            add(&p.occurrences, p.entity, None, &|| self.doc.transform_of(&p.occurrences).unwrap_or(DAffine3::IDENTITY));
        }
        let mut seen: Vec<(Id, Id)> = Vec::new();
        for g in guides {
            let Ok((component, frame)) = self.doc.component_at(&g.occurrences) else { continue };
            let part = self.is_part_guide(g);
            // The same guide through another occurrence of its component: once.
            if (part || !unique) && seen.contains(&(component, g.guide)) {
                continue;
            }
            seen.push((component, g.guide));
            let target = g.occurrences.split_last().filter(|_| part).map(|(&last, parents)| EntityPath::new(parents.to_vec(), last));
            add(&g.occurrences, g.guide, target, &|| frame);
        }
        Moved::Deep { groups, unique }
    }

    /// Does the guide `g` belong to a part (else to a module)?
    fn is_part_guide(&self, g: &GuidePath) -> bool {
        self.doc.component_at(&g.occurrences).is_ok_and(|(c, _)| self.doc.part(c).is_ok())
    }

    /// The operation erasing the parts `paths` and the guides `guides` at any depth (« Parts »,
    /// docs/tools/selection.md): one at each parent module (and part), in one step.
    pub fn erase_deep(&self, paths: &[EntityPath], guides: &[GuidePath]) -> Operation {
        let Moved::Deep { groups, unique } = self.moved_deep(paths, guides) else { unreachable!() };
        Moved::at_each(&groups, unique, |_, entities| Operation::Delete { context: Id(0), entities })
    }

    /// Every guide of the active context and under it, shown or not, by its path from the
    /// root, each once (a component reached through several occurrences: its first): what
    /// « Supprimer les guides » erases (docs/tools/tape-measure.md#guides-in-the-document).
    pub fn guides_under(&self) -> Vec<GuidePath> {
        let mut seen = skraft_model::FastSet::default();
        self.doc
            .placed_guides_under(&self.guide_path())
            .into_iter()
            .filter(|g| seen.insert((g.component, g.guide.id)))
            .map(|g| GuidePath::new(g.path, g.guide.id))
            .collect()
    }

    /// The operation erasing the guides `guides` (from [`Self::guides_under`]) in their
    /// components, in one step: a guide changes no geometry, so the scope is ignored and no
    /// module or part is made separate for it.
    pub fn erase_guides(&self, guides: &[GuidePath]) -> Operation {
        let Moved::Deep { groups, .. } = self.moved_deep(&[], guides) else { unreachable!() };
        Moved::at_each(&groups, false, |_, entities| Operation::Delete { context: Id(0), entities })
    }

    /// `op` of the occurrences selected in each parent module of the parts `paths`, applied
    /// at it (« Parts », docs/tools/selection.md), in one step.
    pub fn deep_op(&self, paths: &[EntityPath], op: impl Fn(Vec<Id>) -> Operation) -> Operation {
        let Moved::Deep { groups, unique } = self.moved_deep(paths, &[]) else { unreachable!() };
        Moved::at_each(&groups, unique, |_, entities| op(entities))
    }

    /// Is `o` under one of the parts `paths` at any depth (« Parts »)? What a move or a
    /// rotation of them leaves out of inferences.
    pub fn is_moving_deep(&self, o: &Owner<'_>, paths: &[EntityPath]) -> bool {
        let chain = |p: &EntityPath| p.chain().collect::<Vec<Id>>();
        let under = chain(o.path);
        paths.iter().any(|p| under.starts_with(&chain(p)))
    }

    /// Is `o` one of the guides `guides` at any depth (« Parts »)?
    pub fn is_moving_guide(&self, o: &Owner<'_>, guides: &[GuidePath]) -> bool {
        matches!(o.piece, Piece::Guide(id) if guides.iter().any(|g| g.guide == id && g.occurrences == o.path.occurrences))
    }

    /// The operation making `primitive`, drawn in the axes and placed by `placement` there:
    /// in an open part, a body of it — a machining, or material added, as the bar says (docs/model/opening-a-part.md,
    /// docs/model/bodies.md); else a new part of the context.
    pub fn add_primitive(&self, primitive: Primitive, placement: DAffine3) -> Operation {
        match self.open_part_path() {
            Some(target) => Operation::AddBody { target, primitive, placement, sign: sign_of(self.options), scope: self.part_scope },
            None => Operation::DrawPrimitive {
                context: self.context_def,
                primitive,
                placement: self.axes_in_context * placement,
                material: None,
            },
        }
    }

    /// The part a creation tool's first click picks (docs/tools/draw-options.md): the one under `px`, at
    /// any depth under the context, while « Dessiner dans » or « Pipette » is on.
    pub fn creation_pick(&self, px: DVec2) -> Option<EntityPath> {
        (self.toggle(DRAW_IN) || self.toggle(PICK_MATERIAL)).then(|| self.part_at(px).map(|p| p.part_path())).flatten()
    }

    /// The module « Dessiner dans » makes a part in, for the part `picked`: the one holding
    /// it, by its occurrences from the root, unless it is the context (or the option is off).
    pub fn draw_in<'p>(&self, picked: Option<&'p EntityPath>) -> Option<&'p [Id]> {
        let parent = picked.filter(|_| self.open_part.is_none() && self.toggle(DRAW_IN))?.occurrences.as_slice();
        (parent != self.context && self.doc.context_of(parent).is_ok()).then_some(parent)
    }

    /// The material « Pipette » gives a part made, from the part `picked`: that part's.
    pub fn picked_material(&self, picked: Option<&EntityPath>) -> Option<Id> {
        let p = picked.filter(|_| self.open_part.is_none() && self.toggle(PICK_MATERIAL))?;
        self.part_material(p)
    }

    /// The item on top of what the part `path` (from the root) leads to shows: its finish,
    /// else its material, if it is a known one.
    pub fn part_material(&self, path: &EntityPath) -> Option<Id> {
        let (_, part, _) = self.doc.resolve_part(path).ok()?;
        let seen = part.shown();
        seen.top().filter(|m| self.doc.material(*m).is_ok())
    }

    /// The item on top of what `face` of the part `path` leads to shows (« Prélever »): its
    /// finish (the face's, else the part's), else its covering, else the part's material
    /// (docs/render/look.md).
    pub fn material_shown(&self, path: &EntityPath, face: u32) -> Option<Id> {
        let (_, part, _) = self.doc.resolve_part(path).ok()?;
        let seen = part.faces_shown().get(&face).copied().unwrap_or(part.shown());
        seen.top().filter(|m| self.doc.material(*m).is_ok())
    }

    /// The operation a part creation tool applies (as [`Cx::add_primitive`]), « Dessiner dans »
    /// and « Pipette » taken from the part `picked` before the first click (docs/tools/draw-options.md):
    /// in another module than the context, placed in its axes, its copies made unique first
    /// under « only this one » when it is placed more than once (as parts moved at any depth).
    pub fn add_part(&self, primitive: Primitive, placement: DAffine3, picked: Option<&EntityPath>) -> Operation {
        if self.open_part.is_some() {
            return self.add_primitive(primitive, placement);
        }
        let material = self.picked_material(picked);
        match self.draw_in(picked) {
            Some(parent) => {
                let frame = self.doc.transform_of(parent).unwrap_or(DAffine3::IDENTITY);
                let placement = frame.inverse() * self.context_transform * self.axes_in_context * placement;
                let unique = self.part_scope == Scope::This && self.doc.shared_along(parent);
                let op = Operation::DrawPrimitive { context: self.context_def, primitive, placement, material };
                Operation::At { parent: parent.to_vec(), unique, op: Box::new(op) }
            }
            None => {
                Operation::DrawPrimitive { context: self.context_def, primitive, placement: self.axes_in_context * placement, material }
            }
        }
    }

    /// The component a guide drawn now belongs to (docs/tools/tape-measure.md) — the open part, else the
    /// context — and its axes to world.
    pub fn guide_owner(&self) -> (Id, DAffine3) {
        let part = self.open_part_path().and_then(|p| self.doc.resolve(&p).ok()).map(|o| o.component);
        // Its guides stay the part's, in its axes, a composition open or not.
        match part {
            Some(part) => (part, self.context_transform * self.part_in_context),
            None => (self.context_def, self.axes()),
        }
    }

    /// Is `o` one of `moving` (occurrences of the context, or machinings of the open part, and
    /// their guides)?
    /// What a move or a rotation leaves out of inferences.
    pub fn is_moving(&self, o: &Owner<'_>, moving: &[Id]) -> bool {
        match o.piece {
            Piece::Tool(id) | Piece::Blank(id) => moving.contains(&id),
            Piece::Shape => self.selectable(o.path).is_some_and(|id| moving.contains(&id)),
            Piece::Guide(id) => moving.contains(&id) && o.path.occurrences == self.guide_path(),
            // Around the composition open: never moved from inside it.
            Piece::Around(_) => false,
        }
    }

    /// The nearest solid under `px`, anywhere.
    pub fn pick(&self, px: DVec2) -> Option<Hit> {
        self.scene.pick(&self.ray(px), |_| true)
    }

    /// The entity of the active context a hit belongs to: the solid itself if it is in the
    /// context, else the context's occurrence that leads to it; `None` outside the context,
    /// and while a part is open (its machinings are picked otherwise).
    pub fn selectable(&self, path: &EntityPath) -> Option<Id> {
        if self.open_part.is_some() {
            return None;
        }
        let rest = path.occurrences.strip_prefix(self.context)?;
        Some(rest.first().copied().unwrap_or(path.entity))
    }

    /// Is `path` under one of the selected entities?
    pub fn in_selection(&self, path: &EntityPath) -> bool {
        let chain = |p: &EntityPath| p.chain().collect::<Vec<Id>>();
        self.selectable(path).is_some_and(|id| self.selection.contains(&id))
            || (!self.deep.is_empty() && {
                let under = chain(path);
                self.deep.iter().any(|p| under.starts_with(&chain(p)))
            })
    }

    /// A drawer into `out` for this view (docs/render/drawer.md), in the world's axes.
    pub fn drawer<'d>(&'d self, out: &'d mut crate::draw::Drawing) -> crate::draw::Drawer<'d> {
        crate::draw::Drawer::new(self.camera, self.size, self.units(), out)
    }

    /// The same, in the axes' coordinates (those of the context, [`Self::to_world`]).
    pub fn axes_drawer<'d>(&'d self, out: &'d mut crate::draw::Drawing) -> crate::draw::Drawer<'d> {
        self.drawer(out).with_frame(self.axes())
    }

    /// The document's units (lengths typed in the measurements box).
    pub fn units(&self) -> &Units {
        &self.doc.settings().units
    }

    /// A point of the axes' coordinates, in the world.
    pub fn to_world(&self, p: DVec3) -> DVec3 {
        self.axes().transform_point3(p)
    }

    /// A world point, in the axes' coordinates.
    pub fn to_axes(&self, p: DVec3) -> DVec3 {
        self.axes().inverse().transform_point3(p)
    }

    /// The axis `k` (0 red X, 1 green Y, 2 blue Z) of the axes, in the world.
    pub fn axis(&self, k: usize) -> DVec3 {
        self.axes().matrix3.col(k).normalize()
    }

    /// The ink of the axis (of the axes) the world direction `d` runs along ([`ink_along`]).
    pub(crate) fn ink_along(&self, d: DVec3, tolerance: f64) -> Option<[f32; 4]> {
        ink_along([self.axis(0), self.axis(1), self.axis(2)], d, tolerance)
    }

    /// The ground of the axes: their origin and Z axis, in the world.
    pub fn ground(&self) -> (DVec3, DVec3) {
        (self.to_world(DVec3::ZERO), self.axis(2))
    }

    /// The point inferred under `px` (docs/tools/inferences.md), on the solids `keep` accepts; `plane` (world
    /// point and normal) when nothing is under the cursor, by default the context's ground.
    pub fn infer(&self, px: DVec2, keep: impl Fn(&Owner<'_>) -> bool, plane: Option<(DVec3, DVec3)>) -> Option<Inference> {
        self.query(px, &keep, plane, None, false, None, &[], &[], None)
    }

    /// The same on everything, the `corners` of the box of what the tool takes among the
    /// points (docs/tools/inferences.md#selection-box).
    pub fn infer_on_box(&self, px: DVec2, corners: &[DVec3]) -> Option<Inference> {
        self.query(px, &|_| true, None, None, false, None, corners, &[], None)
    }

    /// The same, with lines inferred through the start point `from` (world), kept on `lock`.
    pub fn infer_from(
        &self,
        px: DVec2,
        keep: impl Fn(&Owner<'_>) -> bool,
        plane: Option<(DVec3, DVec3)>,
        from: DVec3,
        lock: Option<Lock>,
    ) -> Option<Inference> {
        self.query(px, &keep, plane, Some(from), false, lock, &[], &[], None)
    }

    /// `inf`, inferred under `px`, on the plane through `o` of normal `n` (axes' coordinates):
    /// a feature brought along the normal onto it; a point of a face or of the fallback plane
    /// replaced by where the cursor's ray meets the plane — brought along the normal, a face's
    /// point off the plane would leave the cursor (docs/tools/inferences.md). The inference
    /// is kept for a feature only.
    pub fn onto_plane(&self, px: DVec2, inf: Inference, o: DVec3, n: DVec3) -> (DVec3, Option<Inference>) {
        let q = self.to_axes(inf.point);
        let flat = q - n * (q - o).dot(n);
        if inf.kind.is_feature() {
            return (flat, Some(inf));
        }
        (self.axes_ray(px).hit_plane(o, n).unwrap_or(flat), None)
    }

    /// The same, with `points` the tool placed itself (world) as endpoints, their axes
    /// inferred (the Prism's corners).
    pub fn infer_from_points(
        &self,
        px: DVec2,
        keep: impl Fn(&Owner<'_>) -> bool,
        plane: Option<(DVec3, DVec3)>,
        from: DVec3,
        lock: Option<Lock>,
        points: &[DVec3],
    ) -> Option<Inference> {
        self.query(px, &keep, plane, Some(from), false, lock, &[], points, None)
    }

    /// The same, with `snaps` the geometry the tool draws itself (world) inferred on as a
    /// solid's, its points tracked only when hovered a while (a profile edited).
    pub fn infer_from_geometry(
        &self,
        px: DVec2,
        keep: impl Fn(&Owner<'_>) -> bool,
        plane: Option<(DVec3, DVec3)>,
        from: DVec3,
        lock: Option<Lock>,
        snaps: &Snaps,
    ) -> Option<Inference> {
        self.query(px, &keep, plane, Some(from), false, lock, &[], &[], Some(snaps))
    }

    /// Lines through `from` that lie in `plane` only (a protractor's), never locked.
    pub fn infer_in_plane(&self, px: DVec2, keep: impl Fn(&Owner<'_>) -> bool, plane: (DVec3, DVec3), from: DVec3) -> Option<Inference> {
        self.query(px, &keep, Some(plane), Some(from), true, None, &[], &[], None)
    }

    #[allow(clippy::too_many_arguments)]
    fn query(
        &self,
        px: DVec2,
        keep: &dyn Fn(&Owner<'_>) -> bool,
        plane: Option<(DVec3, DVec3)>,
        from: Option<DVec3>,
        in_plane: bool,
        lock: Option<Lock>,
        box_corners: &[DVec3],
        tool_points: &[DVec3],
        tool_snaps: Option<&Snaps>,
    ) -> Option<Inference> {
        let q = Query {
            keep,
            plane: plane.unwrap_or_else(|| self.ground()),
            origin: Some(self.to_world(DVec3::ZERO)),
            // As the app draws them: shown, or an open part's.
            model_axes: self.doc.settings().display.axes || self.open_part.is_some(),
            from,
            tracked: self.tracked,
            in_plane,
            axes: [self.axis(0), self.axis(1), self.axis(2)],
            reference: self.reference,
            lock,
            tool_line: self.tool_line.map(|(o, d)| (self.to_world(o), self.axes().matrix3.mul_vec3(d).normalize())),
            box_corners,
            tool_points,
            tool_snaps,
            grid: crate::grid::Grid::shown(self.doc.settings(), self.axes()),
        };
        let inferred = infer::infer(self.scene, self.camera, self.size, px, &q)?;
        Some(match self.pilot_points.iter().find(|p| p.px == px) {
            Some(pilot) => {
                let tol = self.camera.world_per_pixel(self.size, pilot.at) * PILOT_PX;
                inferred.piloted(pilot, tol, lock.is_some() || in_plane)
            }
            None => inferred,
        })
    }

    /// The saved value of the toggle `key` (off when never set).
    pub fn toggle(&self, key: &str) -> bool {
        matches!(self.options.get(key), Some(OptionValue::Toggle(true)))
    }

    /// The saved value of the choice `key`, if any.
    pub fn choice(&self, key: &str) -> Option<&str> {
        match self.options.get(key) {
            Some(OptionValue::Choice(v)) => Some(v),
            _ => None,
        }
    }

    /// The saved value of the length `key` (mm; zero when never set).
    pub fn length(&self, key: &str) -> f64 {
        match self.options.get(key) {
            Some(OptionValue::Length(v)) => *v,
            _ => 0.0,
        }
    }

    /// The count option `key` saved, if any.
    pub fn count(&self, key: &str) -> Option<u32> {
        match self.options.get(key) {
            Some(OptionValue::Count(n)) => Some(*n),
            _ => None,
        }
    }

    /// The angle option `key` saved (degrees), 0 when there is none.
    pub fn angle(&self, key: &str) -> f64 {
        match self.options.get(key) {
            Some(OptionValue::Angle(v)) => *v,
            _ => 0.0,
        }
    }

    /// How many occurrences of the part or module `path` names the scene shows (through
    /// copies of modules too).
    pub fn copies_shown(&self, path: &EntityPath) -> usize {
        let Ok(o) = self.doc.resolve(path) else { return 0 };
        if self.doc.module(o.component).is_ok() {
            return self.doc.counts_in_model().get(&o.component).map_or(0, |n| *n as usize);
        }
        let Ok((part, _, _)) = self.doc.resolve_part(path) else { return 0 };
        self.scene.placements().find(|(p, _)| *p == part).map_or(0, |(_, places)| places.len())
    }

    /// The line a lock holds, if any: Shift's, else the arrow keys' axis.
    pub fn lock(&self) -> Option<Lock> {
        self.shift_lock.or_else(|| self.axis_lock.map(|k| Lock { origin: None, dir: self.axis(k), line: LineKind::Axis(k) }))
    }
}

/// A curve aimed at, as drawn and highlighted: an edge bolder in magenta, a guide in magenta
/// (its dashes where they are), an axis bolder in its own colour along all it shows (hidden
/// behind faces as drawn).
pub(super) fn draw_aimed(d: &mut crate::draw::Drawer<'_>, curve: &Curve, cx: &Cx<'_>) {
    use crate::draw::Pen;
    match curve {
        Curve::Segment(a, b) => {
            d.pen(Pen::new(MAGENTA).over().bold()).line(*a, *b);
        }
        Curve::Arc(points) => {
            d.pen(Pen::new(MAGENTA).over().bold()).curve(points, false);
        }
        Curve::Guide(shape) => {
            d.pen(Pen::guide(MAGENTA)).guide(shape);
        }
        Curve::Axis { origin, dir } => {
            let range = (f64::NEG_INFINITY, f64::INFINITY);
            if let Some((a, b)) = crate::guides::visible_line(cx.camera, cx.size, *origin, *dir, range) {
                d.pen(Pen::new(cx.ink_along(*dir, ALONG).unwrap_or(INK)).bold()).line(a, b);
            }
        }
    }
}

/// The colour of a guide for `kind`: an axis's own, magenta for an edge's parallel or
/// perpendicular, else ink (a guide of the document too).
pub fn guide_color(kind: InferKind) -> [f32; 4] {
    if kind == InferKind::OnGuide || kind.line() == Some(LineKind::Guide) {
        return INK;
    }
    match kind.line().map(|l| l.axis()) {
        Some(Some(0)) => RED,
        Some(Some(1)) => GREEN,
        Some(Some(_)) => BLUE,
        Some(None) => MAGENTA,
        None => INK,
    }
}

/// The path of the part `open_part` open in `context`, into its composition open `composition`
/// (docs/model/bodies.md#compositions): the tools' and the editor's.
pub(crate) fn open_part_path(context: &[Id], open_part: Option<Id>, composition: &[Id]) -> Option<EntityPath> {
    open_part.map(|id| EntityPath::new(context.to_vec(), id).in_composition(composition.to_vec()))
}

/// `c` at opacity `a`: a fill seen through (a face picked, a plane, an arrow).
pub(crate) fn translucent(c: [f32; 4], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], a]
}

/// What a drag of the primary button is to a tool (docs/tools/interaction.md, OpenCutList's SmartDraw).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DragClicks {
    /// A drag: [`ToolInput::DragStart`], [`ToolInput::Drag`], [`ToolInput::DragEnd`].
    No,
    /// Hovers, then a click where the button is released.
    Release,
    /// A click where the button went down, hovers, then a click where it is released (unless
    /// released near the press).
    PressAndRelease,
}

/// Declares [`Cursor`] and its [`Cursor::ALL`] from one list: a cursor left out of `ALL` would
/// have no web style rule (apps/skraft/src/kit/cursors.rs).
macro_rules! cursors {
    ($($(#[$doc:meta])* $variant:ident,)*) => {
        /// A mouse cursor of the app, drawn by it (docs/ui/cursors.md): the pointer and a badge
        /// telling the tool, or an instrument's tip (pencil, brush, pipette). None: the system's.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Cursor {
            $($(#[$doc])* $variant,)*
        }

        impl Cursor {
            /// Every cursor.
            pub const ALL: [Cursor; [$(Cursor::$variant),*].len()] = [$(Cursor::$variant),*];
        }
    };
}

cursors! {
    /// The arrow alone (Select).
    Select,
    /// Shift held while picking: adding or removing (OCL's `STATE_SELECT_MULTIPLE`).
    SelectPlusMinus,
    /// A selection rectangle dragged (`STATE_SELECT_RECT`).
    SelectRect,
    /// What is under the pointer is not taken by the tool (a linked body, docs/model/bodies.md#links).
    Refused,
    /// The booleans, OpenCutList's badges: the target (a), then the tool part (b).
    SelectUniteA,
    SelectUniteB,
    SelectSubtractA,
    SelectSubtractB,
    SelectIntersectA,
    SelectIntersectB,
    /// The pointer and the tool's ribbon icon; `…Copy` with the copy toggle.
    CopyLine,
    CopyGrid,
    Distribute,
    Stretch,
    Move,
    MoveCopy,
    Rotate,
    RotateCopy,
    Flip,
    Erase,
    Measure,
    MeasureAngle,
    MeasureLength,
    MeasureSurface,
    MeasureVolume,
    Section,
    Profile,
    Round,
    Chamfer,
    Taper,
    Reorient,
    Imprint,
    Slice,
    Trim,
    Paneling,
    Capture,
    ExportDxf,
    ExportSvg,
    /// The shape tools' height (OCL's `STATE_PULL`).
    Pull,
    /// The drawing sheet's tools (docs/ui/drawing.md): dimensions, views placed, texts.
    DimLinear,
    DimRadius,
    DimDiameter,
    DimRise,
    DimAngle,
    DimChamfer,
    DimRun,
    DimNote,
    PlaceView,
    ProjectView,
    /// Over a view of a sheet oriented by the mouse.
    Orbit,
    PartsTable,
    Text,
    /// Instruments: the shape tools' and the sheet's pencils, each with its tool's icon, Paint's
    /// brush (occurrences, faces), its pipette (docs/render/look.md).
    PencilCuboid,
    PencilCylinder,
    PencilRegularPrism,
    PencilPrism,
    PencilTurn,
    PencilSheetRect,
    PencilSheetCircle,
    PencilSheetLine,
    PaintPart,
    PaintFace,
    Picker,
}

/// An interactive tool.
pub trait Tool {
    fn kind(&self) -> ToolKind;
    fn input(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command>;
    fn preview(&self, cx: &Cx<'_>) -> Preview;
    /// A hint for the status bar.
    fn status(&self, cx: &Cx<'_>) -> String;
    /// What the measurements box takes now, with the current values, if anything.
    fn vcb(&self) -> Option<Vcb> {
        None
    }
    /// Does the tool copy rather than move (the cursor shows a « + »)?
    fn copying(&self) -> bool {
        false
    }
    /// The cursor at the tool's step now (docs/ui/cursors.md); none: the system's.
    fn cursor(&self, _cx: &Cx<'_>) -> Option<Cursor> {
        None
    }
    /// Is an operation under way (Esc cancels it rather than clearing the selection)?
    fn busy(&self) -> bool;
    /// Does Esc step back in the tool ([`Tool::back`])? While something made before is edited (a
    /// generator, a body node), only a gesture under way is: past it, Esc gives the changes up
    /// and leaves (docs/tools/interaction.md#editing-what-was-made).
    fn steps_back(&self) -> bool {
        self.busy()
    }
    /// Does the tool edit the body node open (docs/tools/rounds.md#editing-a-node)?
    fn edits_node(&self) -> bool {
        false
    }
    /// Is a gesture under way — more than something aimed at, as Stretch's part clicked? Then
    /// the previous tool takes nothing more (docs/tools/interaction.md#the-previous-tool).
    fn under_way(&self) -> bool {
        self.busy()
    }
    /// The tool that starts in its place once its operation is done (`Command::Restart`), this
    /// one kept as the previous tool: a new one of its kind, which may take what it keeps across
    /// operations (OCL's handler reading its `previous_action_handler`).
    fn restarted(&self) -> Box<dyn Tool> {
        make(self.kind())
    }
    /// Where its operation done again with a value typed after it is, in the world: the turning
    /// arc drawn there while the kernel computes it (docs/tools/interaction.md#the-previous-tool).
    fn working_at(&self, _cx: &Cx<'_>) -> Option<DVec3> {
        None
    }
    /// The body of the part (or composition) open whose profile the tool edits, if any.
    fn profile_body(&self, _cx: &Cx<'_>) -> Option<Id> {
        None
    }
    /// The frame that profile is edited in, in the axes of the part (or composition) open:
    /// its XY the profile's plane.
    fn profile_frame(&self, _cx: &Cx<'_>) -> Option<DAffine3> {
        None
    }
    /// The options the bar shows (docs/ui/interface.md), labels as they read now.
    fn options(&self, _cx: &Cx<'_>) -> Vec<ToolOption> {
        Vec::new()
    }
    /// An option of the gesture changed (a saved one is stored by the editor, read in
    /// [`Cx::options`]).
    fn set_option(&mut self, _key: &str, _value: &OptionValue) {}
    /// The option `key` changed to `value` by the user (the bar, a key, the measurements box),
    /// after [`Tool::set_option`]: what follows from it at once, in the context it changed in —
    /// a generator open's change pending (docs/model/generators.md#in-the-editor). Not when the
    /// saved options are read as the tool starts.
    fn option_changed(&mut self, _key: &str, _value: &OptionValue, _cx: &Cx<'_>) -> Vec<Command> {
        Vec::new()
    }
    /// The toggle Tab turns, for a tool without a choice.
    fn tab_toggle(&self) -> Option<&'static str> {
        None
    }
    /// Made the active tool, its saved options read: what it takes from where it starts.
    fn started(&mut self, _cx: &Cx<'_>) {}
    /// Does ↓ lock the normal of the face under the cursor now, rather than free the axis
    /// (the shape tools' drawing plane)?
    fn down_locks_face(&self) -> bool {
        false
    }
    /// A line the tool draws and infers on, as the axes as drawn, its origin as an endpoint
    /// (the « Tournage » axis): origin and unit direction, in the axes.
    fn infer_line(&self) -> Option<(DVec3, DVec3)> {
        None
    }
    /// What a drag starting now is to the tool: a drag, or clicks (the shape tools).
    fn drag_clicks(&self) -> DragClicks {
        DragClicks::No
    }
    /// The cursor left the view (off it, or over a panel): what follows it is hidden.
    fn leave(&mut self) {}
    /// Does Delete go to the tool now rather than erase the selection (the profile's corner
    /// under the cursor)?
    fn takes_delete(&self) -> bool {
        false
    }
    /// Do Shift with `+` / `−` change the count of copies now ([`Key::More`], [`Key::Fewer`])
    /// rather than start a typed value?
    fn takes_counts(&self) -> bool {
        false
    }
    /// Do the arrow keys go to the tool (its own choice of axis, « Retourner »'s direction)
    /// rather than lock an axis?
    fn takes_arrows(&self) -> bool {
        false
    }
    /// The length or count option a value typed with this suffix sets (the prism tool's `r`, its
    /// fillet; the regular prism's `s`, its sides); `x` is the first length option's otherwise
    /// (the offset).
    fn length_suffix(&self, _suffix: char) -> Option<&'static str> {
        None
    }
    /// The commands for the level `path` chosen in the tree drop-up (docs/tools/selection.md), if the tool
    /// takes it its own way (Paint paints it); none: it is selected.
    fn tree_pick(&self, _path: &EntityPath, _cx: &Cx<'_>) -> Option<Vec<Command>> {
        None
    }
    /// Does the tool take parts at any depth under « Parts » (docs/tools/selection.md)?
    /// Its bar then shows the selection's scope.
    fn picks_parts(&self) -> bool {
        false
    }
    /// Does a click take faces now, for a tool that takes faces as well as parts (« Mesurer une
    /// surface », « Peindre » laying a finish)? The selection's scope then offers them too ([`PICK_FACES`]). None: no choice, for now.
    fn faces(&self, _cx: &Cx<'_>) -> Option<bool> {
        None
    }
    /// Its clicks take faces from now, or what the scope says.
    fn take_faces(&mut self, _faces: bool) {}
    /// Does the tool take parts alone, never a module, at any depth whatever the selection's
    /// scope (« Panneauter »: a module has no faces to line)? Its bar then shows no scope.
    fn parts_only(&self) -> bool {
        false
    }
    /// Does the tool pick what it acts on first (docs/tools/selection.md)? Esc at its
    /// first step then lets the selection go, the tool picking again.
    fn picks_first(&self) -> bool {
        false
    }
    /// Left now, does it let the selection go (« Mesurer un volume »: what was selected in it)?
    fn lets_go(&self, _cx: &Cx<'_>) -> bool {
        false
    }
    /// Does a click always take another, whatever is selected (« Mesurer un volume »)? The tree
    /// drop-up then opens with a selection too.
    fn keeps_picking(&self) -> bool {
        false
    }
    /// Is the tool at its pick step now (what it acts on not taken yet, or a click taking
    /// another, a part clicked by a boolean)? The cursor is then the arrow, as Select's.
    fn picking(&self) -> bool {
        false
    }
    /// The solids whose measures it shows: the editor has the kernel take those not known yet
    /// (docs/model/kernel.md#measures).
    fn measured(&self, _: &Cx<'_>) -> Vec<std::sync::Arc<skraft_kernel::Solid>> {
        vec![]
    }
    /// When the cursor resting where it is does something (s, [`Cx::now`]; Stretch's active axis,
    /// its grip rested on): the tool is given its hover again then.
    fn rests_until(&self) -> Option<f64> {
        None
    }
    /// Has its last step back dropped what it acts on (the copy tools' target)? Esc then lets
    /// the selection go too, the tool picking again (docs/tools/selection.md).
    fn dropped(&self) -> bool {
        false
    }
    /// The value its length or angle option `key` starts with, which the field's « × » puts back
    /// (none: 0, docs/ui/interface.md#widgets).
    fn option_default(&self, _key: &str) -> Option<f64> {
        None
    }
    /// Why its option `key` cannot take `value`, if it cannot: said, the option left as it was.
    fn option_refused(&self, _key: &str, _value: &OptionValue) -> Option<String> {
        None
    }
    /// Does the bar show its choices as drop-down lists rather than segmented (« Capturer »'s:
    /// its values are many and long, docs/ui/capture.md)?
    fn lists_choices(&self) -> bool {
        false
    }
    /// Its steps, for the steps bar (none: no bar).
    fn steps(&self) -> Option<Steps> {
        None
    }
    /// Does it wait for a validation now (Enter goes on, Esc steps back)? The validation
    /// buttons then show (docs/ui/interface.md#steps-bar, OpenCutList's `show_validation`).
    fn awaits_validation(&self) -> bool {
        false
    }
    /// One step back (Esc while [`Tool::steps_back`]); by default, back to the first.
    fn back(&mut self) {
        self.reset();
    }
    /// Back to the first step.
    fn reset(&mut self);
}

/// How a copy was moved, in the world, as a function of a fraction of the way (for arrays).
#[derive(Clone, Copy, Debug)]
pub enum Motion {
    Translate(DVec3),
    /// A rotation about the line through `center` along `axis`.
    Rotate {
        center: DVec3,
        axis: DVec3,
        angle: f64,
    },
}

impl Motion {
    /// `fraction` of the motion, in the world.
    pub fn part(&self, fraction: f64) -> DAffine3 {
        match *self {
            Motion::Translate(v) => DAffine3::from_translation(v * fraction),
            Motion::Rotate { center, axis, angle } => kit::handle::rotation_about(center, axis, angle * fraction),
        }
    }
}

/// What the move and rotate tools change: occurrences of the context, or machinings of the
/// open part (docs/model/opening-a-part.md); each in its own frame (to world), which operations are expressed in.
#[derive(Clone, Debug)]
pub enum Moved {
    Occurrences {
        context: Id,
        frame: DAffine3,
    },
    Machinings {
        target: EntityPath,
        scope: Scope,
        frame: DAffine3,
    },
    /// Parts at any depth (« Parts », docs/tools/selection.md), per parent module; with
    /// `unique`, the modules along each parent's path made unique first (« only this
    /// one »). The entities given to the methods are left out: the groups hold them. One
    /// operation at each parent, in one step.
    Deep {
        groups: Vec<DeepGroup>,
        unique: bool,
    },
}

/// The parts selected at any depth in one module (docs/tools/selection.md).
#[derive(Clone, Debug)]
pub struct DeepGroup {
    /// The occurrences from the root to the module.
    pub parent: Vec<Id>,
    /// The module's axes to world.
    pub frame: DAffine3,
    /// Its occurrences (and guides) selected.
    pub entities: Vec<Id>,
    /// A part's guides instead: the part `parent` leads into, placed by this path; `frame` its
    /// axes to world, `entities` its guides.
    pub part: Option<EntityPath>,
}

/// `op` on occurrences of a context made on the bodies (here, guides) of the part `target`
/// places, in its axes; none for an operation that has no such form.
fn on_bodies(op: Operation, target: EntityPath) -> Option<Operation> {
    let scope = Scope::All;
    Some(match op {
        Operation::Transform { entities, transform, .. } => Operation::TransformBodies { target, occurrences: entities, transform, scope },
        Operation::Duplicate { entities, transform, .. } => Operation::DuplicateBodies { target, occurrences: entities, transform, scope },
        Operation::Array { entities, step, count, .. } => Operation::ArrayBodies { target, occurrences: entities, step, count, scope },
        Operation::Copies { entities, moved, placements, .. } => {
            Operation::CopyBodies { target, occurrences: entities, moved, placements, scope }
        }
        Operation::Delete { entities, .. } => Operation::DeleteBodies { target, occurrences: entities, scope },
        _ => return None,
    })
}

/// The world motion `world`, in the frame `frame` (to world).
fn local_in(frame: &DAffine3, world: DAffine3) -> DAffine3 {
    if world.matrix3 == glam::DMat3::IDENTITY {
        // A translation stays one exactly.
        return DAffine3::from_translation(frame.matrix3.inverse().mul_vec3(world.translation));
    }
    frame.inverse() * world * *frame
}

impl Moved {
    /// The world motion `world`, in the frame (the root's for parts at any depth: each group
    /// takes its own, [`Moved::at_each`]).
    fn local(&self, world: DAffine3) -> DAffine3 {
        match self {
            Moved::Occurrences { frame, .. } | Moved::Machinings { frame, .. } => local_in(frame, world),
            Moved::Deep { .. } => world,
        }
    }

    /// Parts at any depth: `op` made at each group from its frame and occurrences, applied
    /// at its parent, all in one step.
    /// A part's guides take the operation on its bodies instead, at the part (the scope
    /// ignored); those that have none (hiding, painting) leave them.
    fn at_each(groups: &[DeepGroup], unique: bool, op: impl Fn(&DAffine3, Vec<Id>) -> Operation) -> Operation {
        Operation::Batch(
            groups
                .iter()
                .filter_map(|g| {
                    let o = op(&g.frame, g.entities.clone());
                    match &g.part {
                        Some(target) => on_bodies(o, target.clone()),
                        None => Some(Operation::At { parent: g.parent.clone(), unique, op: Box::new(o) }),
                    }
                })
                .collect(),
        )
    }

    pub fn transform(&self, entities: Vec<Id>, world: DAffine3) -> Operation {
        if let Moved::Deep { groups, unique } = self {
            return Self::at_each(groups, *unique, |f, entities| Operation::Transform {
                context: Id(0),
                entities,
                transform: local_in(f, world),
            });
        }
        let transform = self.local(world);
        match self {
            Moved::Occurrences { context, .. } => Operation::Transform { context: *context, entities, transform },
            Moved::Machinings { target, scope, .. } => {
                Operation::TransformBodies { target: target.clone(), occurrences: entities, transform, scope: *scope }
            }
            Moved::Deep { .. } => unreachable!(),
        }
    }

    /// A paste (docs/tools/copy-paste.md) placed `world` further: its transformation, from what was copied
    /// to the frame, moved by `world` in the frame. Any other operation is kept as it is.
    pub fn paste(&self, op: &Operation, world: DAffine3) -> Operation {
        let local = self.local(world);
        match op.clone() {
            Operation::Paste { context, fragment, transform, reuse } => {
                Operation::Paste { context, fragment, transform: local * transform, reuse }
            }
            Operation::PasteBodies { target, fragment, transform, scope } => {
                Operation::PasteBodies { target, fragment, transform: local * transform, scope }
            }
            Operation::PasteParts { target, fragment, transform, scope } => {
                Operation::PasteParts { target, fragment, transform: local * transform, scope }
            }
            Operation::PasteAsPart { context, fragment, transform } => {
                Operation::PasteAsPart { context, fragment, transform: local * transform }
            }
            // A component placed from the library (docs/ui/components-library.md#placing).
            Operation::PlaceOccurrence { context, component, transform } => {
                Operation::PlaceOccurrence { context, component, transform: local * transform }
            }
            other => other,
        }
    }

    pub fn duplicate(&self, entities: Vec<Id>, world: DAffine3) -> Operation {
        let transform = self.local(world);
        match self {
            Moved::Occurrences { context, .. } => Operation::Duplicate { context: *context, entities, transform },
            Moved::Machinings { target, scope, .. } => {
                Operation::DuplicateBodies { target: target.clone(), occurrences: entities, transform, scope: *scope }
            }
            Moved::Deep { groups, unique } => Self::at_each(groups, *unique, |f, entities| Operation::Duplicate {
                context: Id(0),
                entities,
                transform: local_in(f, world),
            }),
        }
    }

    /// Copies at the world transforms `placements`, the sources moved by `moved` (world): the
    /// copy tools' operation (docs/tools/copy-array.md).
    pub fn copies(&self, entities: Vec<Id>, moved: DAffine3, placements: &[DAffine3]) -> Operation {
        let moved = self.local(moved);
        let placements = placements.iter().map(|w| self.local(*w)).collect();
        match self {
            Moved::Occurrences { context, .. } => Operation::Copies { context: *context, entities, moved, placements },
            Moved::Machinings { target, scope, .. } => {
                Operation::CopyBodies { target: target.clone(), occurrences: entities, moved, placements, scope: *scope }
            }
            Moved::Deep { groups, unique } => Self::at_each(groups, *unique, |f, entities| Operation::Copies {
                context: Id(0),
                entities,
                moved: local_in(f, moved),
                placements: placements.iter().map(|w| local_in(f, *w)).collect(),
            }),
        }
    }

    pub fn array(&self, entities: Vec<Id>, world_step: DAffine3, count: u32) -> Operation {
        let step = self.local(world_step);
        match self {
            Moved::Occurrences { context, .. } => Operation::Array { context: *context, entities, step, count },
            Moved::Machinings { target, scope, .. } => {
                Operation::ArrayBodies { target: target.clone(), occurrences: entities, step, count, scope: *scope }
            }
            Moved::Deep { groups, unique } => Self::at_each(groups, *unique, |f, entities| Operation::Array {
                context: Id(0),
                entities,
                step: local_in(f, world_step),
                count,
            }),
        }
    }
}

/// A move or a turn done (docs/tools/interaction.md#the-previous-tool), the step a value typed
/// after it does again (kept in a `Made`, `kit/again.rs`): what was carried, by which motion,
/// moved or copied, the count typed after a copy. Another motion does it again; copied, `x5`
/// (or `*5`) makes an array of 5 at the same step, `/5` 5 copies spread over it (SketchUp's).
/// Not played through the tool's steps (`Replays`): the motion is the one done, not read again
/// from the locks and the cursor, and a count is no step of the tool.
#[derive(Clone, Debug)]
pub(in crate::tools) struct MotionStep {
    pub moved: Moved,
    pub entities: Vec<Id>,
    pub motion: Motion,
    pub copy: bool,
    /// The count typed after a copy.
    pub repeat: Option<Repeat>,
    /// The sense the cursor turned in, a typed angle's (±1, about the axis; Rotate's).
    pub sense: f64,
}

impl MotionStep {
    /// The operation it applies.
    pub(in crate::tools) fn operation(&self) -> Operation {
        let (moved, entities, motion) = (&self.moved, self.entities.clone(), self.motion);
        match (self.copy, self.repeat) {
            (false, _) => moved.transform(entities, motion.part(1.0)),
            (true, None) => moved.duplicate(entities, motion.part(1.0)),
            (true, Some(Repeat::Times(n))) => moved.array(entities, motion.part(1.0), n),
            (true, Some(Repeat::Divide(n))) => moved.array(entities, motion.part(1.0 / n as f64), n),
        }
    }

    /// Done again with `input`, a value typed after it: a count (alone, or with lengths or an
    /// angle) makes a copy an array, the count kept; else the motion `motion` reads from the
    /// value (another distance, another angle). None when it takes none (a count after a move).
    pub(in crate::tools) fn again(&self, input: &ToolInput, motion: impl FnOnce(&MotionStep) -> Option<Motion>) -> Option<MotionStep> {
        let repeat = match input {
            ToolInput::Value(VcbValue::Count(r)) => Some(Some(*r)),
            ToolInput::Value(VcbValue::Counts(c)) => c.first().copied(),
            _ => None,
        };
        if let Some(repeat) = repeat {
            return Some(MotionStep { repeat: Some(repeat?), ..self.clone() }).filter(|s| s.copy);
        }
        Some(MotionStep { motion: motion(self)?, ..self.clone() })
    }
}

pub fn make(kind: ToolKind) -> Box<dyn Tool> {
    match kind {
        ToolKind::Select => Box::new(SelectTool::default()),
        ToolKind::Cuboid => Box::new(CuboidTool::default()),
        ToolKind::Cylinder => Box::new(CylinderTool::default()),
        ToolKind::RegularPrism => Box::new(RegularPrismTool::default()),
        ToolKind::Prism => Box::new(PrismTool::default()),
        ToolKind::Turn => Box::new(PrismTool::turning()),
        ToolKind::Move => Box::new(MoveTool::default()),
        ToolKind::Rotate => Box::new(RotateTool::default()),
        ToolKind::Flip => Box::new(FlipTool::default()),
        ToolKind::Boolean(op) => Box::new(BooleanTool::new(op)),
        ToolKind::Erase => Box::new(EraseTool::default()),
        ToolKind::Paint => Box::new(PaintTool::default()),
        ToolKind::Sample => Box::new(SampleTool::default()),
        ToolKind::Section => Box::new(SectionTool::default()),
        ToolKind::Measure => Box::new(MeasureTool::default()),
        ToolKind::MeasureAngle => Box::new(MeasureAngleTool::default()),
        ToolKind::MeasureLength => Box::new(MeasureLengthTool::default()),
        ToolKind::MeasureSurface => Box::new(MeasureSizeTool::surface()),
        ToolKind::MeasureVolume => Box::new(MeasureSizeTool::volume()),
        ToolKind::Stretch => Box::new(StretchTool::default()),
        ToolKind::Reorient => Box::new(ReorientTool::default()),
        ToolKind::Imprint => Box::new(imprint::ImprintTool::default()),
        ToolKind::Slice => Box::new(SliceTool::default()),
        ToolKind::Trim => Box::new(TrimTool::default()),
        ToolKind::Paneling => Box::new(PanelingTool::default()),
        ToolKind::Capture => Box::new(CaptureTool::default()),
        ToolKind::ExportDxf => Box::new(ExportFlatTool::new(FlatFormat::Dxf)),
        ToolKind::ExportSvg => Box::new(ExportFlatTool::new(FlatFormat::Svg)),
        ToolKind::CopyLine => Box::new(CopyLineTool::default()),
        ToolKind::CopyGrid => Box::new(CopyGridTool::default()),
        ToolKind::Distribute => Box::new(DistributeTool::default()),
        ToolKind::Profile => Box::new(ProfileTool::default()),
        ToolKind::Round => Box::new(BlendTool::new(skraft_model::kernel::names::Blend::Round)),
        ToolKind::Chamfer => Box::new(BlendTool::new(skraft_model::kernel::names::Blend::Chamfer)),
        ToolKind::Taper => Box::new(TaperTool::default()),
    }
}

/// How near a guide the cursor picks it (pixels).
pub const GUIDE_PICK_PX: f64 = 5.0;

/// The copy modifier's name for hints (SketchUp: Option on macOS, Ctrl elsewhere).
pub fn copy_key() -> String {
    if skraft_i18n::mac() { t!("key.option") } else { t!("key.ctrl") }
}

/// The other modifier's name for hints (Command on macOS, Alt elsewhere).
pub fn alt_key() -> String {
    if skraft_i18n::mac() { t!("key.command") } else { t!("key.alt") }
}

/// The list separator for hints (`600;400`, or `600,400` on a system writing `12.5`): the one
/// the measurements box shows its lists with (`skraft_model::measure::join`).
pub fn list_separator() -> String {
    skraft_i18n::list_separator().to_string()
}

/// `hint`, said to be copying when it is.
fn with_copying(hint: String, copying: bool) -> String {
    if copying { format!("{hint} {}", t!("tool.copying")) } else { hint }
}

// The tools' inks, named by the light mode's: the app draws each in the mode's
// (`Theme::ink`, docs/render/look.md#view-background).
/// Neutral colour of construction lines.
pub const INK: [f32; 4] = skraft_theme::GUIDE_INK;
/// Axis colours (SketchUp's red, green, blue).
pub const RED: [f32; 4] = skraft_theme::AXIS_X;
pub const GREEN: [f32; 4] = skraft_theme::AXIS_Y;
pub const BLUE: [f32; 4] = skraft_theme::AXIS_Z;
/// Parallel and perpendicular guides (SketchUp's magenta).
pub const MAGENTA: [f32; 4] = skraft_theme::FREE_LINE;
/// The highlight colour of picked things.
pub const PICK: [f32; 4] = skraft_theme::PICK;
/// What is selected or picked, as the view marks it: the outline a tool edits.
pub const SELECTION: [f32; 4] = skraft_theme::SELECTION;
// The same in either mode.
pub const WHITE: [f32; 4] = [1.0, 1.0, 1.0, 1.0];
pub const BLACK: [f32; 4] = [0.0, 0.0, 0.0, 1.0];
/// What is inactive or about to go: an axis, a cutter, the legs of a distribute.
pub const GREY: [f32; 4] = [0.45, 0.45, 0.45, 1.0];
/// How far from 1 the cosine of a direction and an axis it runs along exactly may be.
pub(crate) const ALONG: f64 = 1e-9;

/// The ink of the axis `k` (0 red X, 1 green Y, 2 blue Z).
pub fn axis_ink(k: usize) -> [f32; 4] {
    [RED, GREEN, BLUE][k]
}

/// The ink of the one of `axes` (unit) that `d` runs along, either way, within `tolerance` of
/// the cosine; none along no axis, or for no direction.
pub(crate) fn ink_along(axes: [DVec3; 3], d: DVec3, tolerance: f64) -> Option<[f32; 4]> {
    let d = d.try_normalize()?;
    (0..3).find(|&k| axes[k].dot(d).abs() > 1.0 - tolerance).map(axis_ink)
}

/// A toast saying why a gesture or a value is refused ([`Command::Notify`], OpenCutList's
/// `notify_errors`).
pub(crate) fn refuse(text: impl Into<String>) -> Command {
    Command::Notify(crate::editor::NoticeKind::Error, text.into())
}

/// A toast warning of what a gesture will do ([`Command::Notify`]).
pub(crate) fn warn(text: impl Into<String>) -> Command {
    Command::Notify(crate::editor::NoticeKind::Warning, text.into())
}

/// A toast saying what to do next ([`Command::Notify`], OpenCutList's `notify`).
pub(crate) fn inform(text: impl Into<String>) -> Command {
    Command::Notify(crate::editor::NoticeKind::Info, text.into())
}
