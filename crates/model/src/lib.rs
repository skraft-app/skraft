//! Skraft's document: components — parts (positive and negative bodies) and modules —
//! placed by occurrences, the operations that change it, its undo history and its file
//! format. See docs/model/data-model.md–docs/model/undo.md and docs/io/file-format.md.

mod axes;
mod boolean;
mod clipboard;
pub mod cutlist;
pub mod cutting;
mod dimensions;
mod document;
pub mod drawing;
pub mod expr;
mod generators;
mod history;
mod io;
mod links;
pub mod measure;
mod moves;
mod ops;
mod paint;
mod profile;
pub mod props;
mod settings;
mod stretch;
mod twins;
mod weld;

#[cfg(any(test, feature = "engine"))]
#[doc(hidden)]
pub mod testing;
#[cfg(test)]
mod tests;

pub use clipboard::BodyFragment;
pub use dimensions::{
    Anchor, DIM_TEXT_MM, DIM_TEXT_RANGE, DimArrows, DimAt, DimKind, DimPlace, Dimension, Entity, Found, Orient, Rise, TEXT_RANGE,
    part_names,
};
pub use document::{
    Allowance2, Allowance3, AtStd, Behavior, BlendMode, Body, BodyComposition, BodyOccurrence, BodySource, Catalog, Component,
    ComponentKind, ComponentOccurrence, Core, CoveringSpec, Density, Document, EntityPath, Family, FinishSpec, Fit, Guide, GuidePath,
    GuideShape, Id, Listed, MAX_DEPTH, MAX_LAYERS, MassUnit, Material, MaterialKind, MaterialSpec, Module, Nature, Part, Per, PlacedGuide,
    PlacedPart, Price, Rated, Rates, RawCache, RawCell, Seen, Sign, Source, Spec, Std, StdDim, StretchMask, Texture, TypeSpec,
    listed_within, name_base,
};
pub use drawing::{
    Border, Container, Crop, Direction, Drawing, DrawnElement, DrawnSheet, EXPLODE_MAX, Element, ElementComposition, ElementKind, FieldOn,
    Frame, GroupPick, Look, MARK_TEXT_MM, Marks, MovedMark, Paper, PaperAnchor, PartMark, PartsGroup, PartsTable, Perspective, Place,
    Placed, Presentation, Projection, Resolved, Sheet, Shown, Side, Subject, TABLE_TEXT_MM, TableColumn, VIEW_MARGIN, View, ViewKind,
    ViewStyle, field_key, text_fields,
};
pub use generators::{
    Generator, GeneratorKind, GeneratorOutput, MadeTurn, OutputKey, Paneling, Slice, SourceStretched, frame_across, own_names, slab_names,
    source_face_tags,
};
pub use history::{History, Mark};
pub use io::assets::{Asset, ImageKind};
pub use io::export::{ExportFormat, ExportPlan};
pub use io::file::{Content, EXTENSION, FORMAT, FileView, SeenBoard, SeenCamera, SeenProjection, VERSION, zipped_files};
pub use io::import::{ImportError, Imported};
pub use io::skp::ImportReport;
pub use io::step::StepReport;
pub use links::imprints::{ImprintPair, ImprintPlan, ImprintProbe, ImprintRecipe, LinkSeat, MadeImprint};
pub use links::overlaps::{LinkOverlap, LinkOverlaps, OverlapMemo, OverlapProbe};
pub use links::{Followed, Link, LinkMap, LinkSource, LinkState, LinkStatus};
pub use ops::{
    Applied, BodiesTo, Boolean, FirstPass, MAX_ARRAY, NodeRaw, Operation, Outcome, Prepared, ProfileRange, RawAsk, Scope, SlabOf,
    StretchWarnings, Warning, remember_panel, remember_slab,
};
pub use paint::{Coat, compose};
pub use profile::BodyProfile;
pub use props::{EntityKind, PropDef, PropTarget, Props, Value, ValueKind};
pub use settings::{APPROX, Display, LengthUnit, Money, Section, Settings, TangentEdges, Units};
use skraft_i18n::t;
pub use skraft_kernel as kernel;
pub use skraft_kernel::Primitive;
pub use skraft_kernel::topo::ChamferSize;
pub use skraft_kernel::{FastBuild, FastHasher, FastMap, FastSet};
pub use stretch::{BodyChange, BodyStretch, ProfileRebuild};
pub use stretch::{StretchPlan, StretchedPart};
pub use weld::{WELD, Weld};

/// Why an operation (or a file) was refused. Shown to the user: each kind has its text in
/// the catalog (`error.model.*`, `error.file.*`).
#[derive(Clone, Debug)]
pub enum Error {
    NotFound(Id),
    NotAPart(Id),
    NotAModule(Id),
    /// A module would contain itself.
    Cycle,
    Invalid(Refusal),
    Kernel(kernel::Error),
    File(FileError),
    /// Refused in this part (by its name), of a module being changed.
    InPart {
        part: String,
        error: Box<Error>,
    },
    /// A round or a chamfer the kernel does not build (docs/decisions/0042-body-nodes-operators.md).
    Blend(kernel::names::NodeRefusal),
}

/// An operation that cannot be done as asked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// The kernel's outputs do not match the operation.
    OutOfStep,
    /// A placement is a move and a rotation.
    PlacementNotRigid,
    /// Only moves, rotations and mirrors place an occurrence.
    NotRigid,
    /// The model has no axes of its own to change.
    RootAxes,
    /// New axes are a move and a rotation, never a mirror.
    AxesNotDirect,
    ArrayCount,
    RootRenamed,
    /// The model is neither made nor bought: its parts are.
    RootSource,
    /// Another part or module has that name.
    NameTaken,
    /// A name is empty: a part's or a module's never is.
    NameEmpty,
    /// Nothing to put in the module.
    EmptyModule,
    /// Only a module or a composition is ungrouped.
    NotUngrouped,
    RootPlaced,
    RootDeleted,
    /// A part is not combined with itself.
    SelfBoolean,
    /// A boolean names no target or no tool.
    NoOperand,
    /// A union joins its tools to one target.
    UnionTargets,
    /// No tool of a difference or an intersection reaches a target.
    NothingReached,
    /// A face index past the part's faces (docs/render/look.md).
    NoSuchFace,
    /// A material laid where its kind does not go: a part's material on a face, a veneer on a
    /// part, a finish as what a part is made of (docs/render/look.md).
    MaterialLayer,
    /// A type's value that is not one: a standard length not positive, an allowance negative
    /// (docs/decisions/0064-material-standards-and-parts-list-groups.md).
    BadMaterialSpec,
    /// An allowance of a part that is not one: negative (docs/ui/parts-list.md#allowances).
    BadAllowance,
    /// A number of layers out of its range (docs/ui/parts-list.md#layers).
    BadLayers,
    /// A texture given to a finish, which has its colour alone
    /// (docs/decisions/0057-materials-on-the-definition-typed-sources.md).
    FinishTexture,
    /// A core given to a type that shows none (docs/render/look.md#cores).
    NoCore,
    /// A change to bodies names none.
    NoBodies,
    /// A guide with no length or direction, or not finite.
    BadGuide,
    /// A stretch names no occurrence.
    NothingStretched,
    /// A behavior with an unknown mask, or cutters not increasing inside ]0, 1[.
    BadBehavior,
    /// A body's profile that crosses itself or has no height, or a body without one.
    BadProfile,
    /// A paste with nothing in it.
    NothingPasted,
    /// A negative composition holding a negative body ungrouped: it would add material.
    UngroupNegative,
    /// Several ∩ bodies grouped (their union would limit, not each), or a ∩ composition of several
    /// bodies ungrouped (each would limit, not their union): the shape would change
    /// (docs/decisions/0045-intersection-a-third-sign.md).
    IntersectsRegrouped,
    /// A body or part flattened while it failed, or empty: its result is not what it should be.
    FlattenFailed,
    /// A turned body stretched across its axis, or across a half circle of its half profile (docs/tools/turned-bodies.md).
    TurnedAcross,
    /// Only an operation on occurrences of a context is applied at a path.
    NotAtPath,
    /// A property's key not `<namespace>.<name>` (docs/model/properties.md).
    BadPropKey,
    /// A property's value not well formed, or not as its definition says.
    BadPropValue,
    /// A property's definition not well formed.
    BadPropDef,
    /// A property's definition that values of it do not fit.
    PropDefContradicted,
    /// A texture without its image, or of a size not positive (docs/render/look.md#textures).
    BadTexture,
    /// A change to a body node's operation on a body that is none, or a size not positive.
    NotANode,
    /// A sheet's paper not between 1 mm and 10 m (docs/ui/drawing.md).
    BadPaper,
    /// An element of a sheet not well formed: not finite, a scale not positive, a view of a
    /// component gone, a change of its kind.
    BadElement,
    /// A view projected from itself, or from one projected from it.
    ProjectionLoop,
    /// A view projected from a view turned, isometric or in perspective.
    ProjectedFromTurned,
    /// A composition made to hold itself, at any depth (decision 0049).
    CompositionLoop,
    /// Nothing left to paste from another document: only views and dimensions were copied.
    NothingToPaste,
    /// A view, its projections and its dimensions parted: they stay in one container.
    SplitView,
    /// An occurrence turned, ungrouped over what has no rotation of its own.
    TurnedOccurrence,
    /// A link needs a path to each of its parts
    /// (docs/decisions/0055-linked-bodies-through-imprints.md).
    BadLink,
    /// A linked body edited: it follows its source.
    LinkedBody,
    /// A generated body edited, or its part stretched: it follows its generator's source
    /// (docs/decisions/0078-generators-parts-made-from-a-source.md).
    GeneratedBody,
    /// A generator's parameters not well formed (« Trancher » with no plane, a plane not finite,
    /// every slab dropped), of another kind than the generator changed, or on a part already a
    /// generator's source.
    BadGenerator,
    /// « Panneauter » given a face by a name another face carries too: its panel would be that
    /// other face's ([`Paneling::check_faces`]).
    SharedFaceName,
    /// « Détacher » a part no generator made.
    NotGenerated,
    /// A source's links ask one linked body for two places.
    LinkConflict,
    /// « Empreindre » with no body reaching into another part.
    NothingToImprint,
    /// A clearance not finite, or on a body that is not imprinted by a source seated in it.
    BadClearance,
}

/// A file that cannot be opened.
#[derive(Clone, Debug, PartialEq)]
pub enum FileError {
    /// Not JSON, or not the document's shape: the parser's message.
    Unreadable(String),
    /// Not a ZIP (docs/io/file-format.md).
    NotZip,
    /// A `.zip` that is not a ZIP archive.
    BadArchive,
    /// A `.zip` without any Skraft file (docs/io/file-format.md#zip-archives).
    EmptyArchive,
    /// An entry the file must have, missing (its path in the ZIP).
    MissingEntry(String),
    /// Expanding past what a file of its size may (docs/io/file-format.md#untrusted-files).
    TooLarge,
    /// Another `format` than Skraft's.
    NotSkraft(String),
    TooNew(u32),
    /// A revision of the format newer than this build's (docs/io/file-format.md#revisions).
    TooNewRevision(u32),
    RootNotModule,
    BadComponentId(Id),
    BadBodyId(Id),
    BadOccurrenceId(Id),
    /// A guide's id taken twice in its component, past the counter, or a guide not well formed.
    BadGuide(Id),
    /// A component filed under another id than its own.
    Misfiled {
        id: Id,
        key: Id,
    },
    /// A part without a body, whose shape is missing when needed, or failed bodies unknown.
    ShapeOutOfStep(Id),
    DuplicateOccurrence {
        occurrence: Id,
        module: Id,
    },
    BadMaterialId(Id),
    /// Something painted with a material the document does not have.
    UnknownMaterial(Id),
    /// A component's behavior not well formed.
    BadBehavior(Id),
    /// A link with an id taken or past the counter, a path empty, or a seat not rigid.
    BadLink(Id),
    /// A generator with an id taken or past the counter, its source or a part it made not a
    /// part, a generated body not there, or its slice malformed
    /// (docs/decisions/0078-generators-parts-made-from-a-source.md).
    BadGenerator(Id),
    /// A property, or its definition, not well formed, or a value not as its definition says
    /// (its key).
    BadProp(String),
    /// A material's texture without its image, or not well formed.
    BadTexture(Id),
    /// A B-rep entry that SolidCore's validation refuses (docs/io/file-format.md#untrusted-files):
    /// its path in the ZIP and SolidCore's reason.
    BadSolid {
        entry: String,
        reason: String,
    },
    /// A presentation, sheet, composition or element of the drawing whose id is taken, or naming what
    /// is not there or is not beside it (docs/ui/drawing.md).
    BadDrawing(Id),
    /// Materials alone (a `.skraftmat`): imported into a model, not opened as one.
    MaterialsOnly,
    /// A sheet template (a `.skrafttpl`): new sheets are made from it, it is not opened.
    TemplateOnly,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = match self {
            Error::NotFound(id) => t!("error.model.not_found", id = id),
            Error::NotAPart(id) => t!("error.model.not_a_part", id = id),
            Error::NotAModule(id) => t!("error.model.not_a_module", id = id),
            Error::Cycle => t!("error.model.cycle"),
            Error::Invalid(r) => r.to_string(),
            Error::Kernel(e) => e.to_string(),
            Error::File(e) => e.to_string(),
            Error::InPart { part, error } => t!("error.model.in_part", part = part, error = error),
            Error::Blend(r) => blend_refusal(r),
        };
        f.write_str(&text)
    }
}

/// Why a body node was refused, for the user.
pub fn blend_refusal(r: &kernel::names::NodeRefusal) -> String {
    use kernel::names::NodeRefusal as R;
    match r {
        R::Lost(names) => skraft_i18n::tp!("error.model.blend_lost", names.len()),
        R::NoEdge => t!("error.model.blend_no_edge"),
        R::TooLarge { size: Some(size) } => t!("error.model.blend_too_large", size = props::plain(*size, 2)),
        R::TooLarge { size: None } => t!("error.model.blend_no_room"),
        R::Smooth => t!("error.model.blend_smooth"),
        R::Kernel(e) => t!("error.model.blend_failed", error = e),
        R::LostFaces(names) => skraft_i18n::tp!("error.model.taper_lost", names.len()),
        R::NoFace => t!("error.model.taper_no_face"),
        R::NotFlat => t!("error.model.taper_not_flat"),
        R::Inclined => t!("error.model.taper_inclined"),
        R::TooSteep { angle: Some(angle), inset, .. } => {
            let (angle, inset) = (props::plain(*angle, 1), props::plain(inset.unwrap_or(0.0), 1));
            t!("error.model.taper_too_steep", angle = angle, inset = inset)
        }
        R::TooSteep { angle: None, .. } => t!("error.model.taper_closes"),
    }
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&match self {
            Refusal::OutOfStep => t!("error.model.out_of_step"),
            Refusal::PlacementNotRigid => t!("error.model.placement_not_rigid"),
            Refusal::NotRigid => t!("error.model.not_rigid"),
            Refusal::RootAxes => t!("error.model.root_axes"),
            Refusal::AxesNotDirect => t!("error.model.axes_not_direct"),
            Refusal::ArrayCount => t!("error.model.array_count"),
            Refusal::RootRenamed => t!("error.model.root_renamed"),
            Refusal::RootSource => t!("error.model.root_source"),
            Refusal::NameTaken => t!("error.model.name_taken"),
            Refusal::NameEmpty => t!("error.model.name_empty"),
            Refusal::EmptyModule => t!("error.model.empty_module"),
            Refusal::NotUngrouped => t!("error.model.not_ungrouped"),
            Refusal::RootPlaced => t!("error.model.root_placed"),
            Refusal::RootDeleted => t!("error.model.root_deleted"),
            Refusal::SelfBoolean => t!("error.model.self_boolean"),
            Refusal::NoOperand => t!("error.model.no_operand"),
            Refusal::UnionTargets => t!("error.model.union_targets"),
            Refusal::NothingReached => t!("error.model.nothing_reached"),
            Refusal::NoSuchFace => t!("error.model.no_such_face"),
            Refusal::MaterialLayer => t!("error.model.material_layer"),
            Refusal::BadMaterialSpec => t!("error.model.bad_material_spec"),
            Refusal::BadAllowance => t!("error.model.bad_allowance"),
            Refusal::BadLayers => t!("error.model.bad_layers", max = MAX_LAYERS),
            Refusal::FinishTexture => t!("error.model.finish_texture"),
            Refusal::NoCore => t!("error.model.no_core"),
            Refusal::NoBodies => t!("error.model.no_bodies"),
            Refusal::BadGuide => t!("error.model.bad_guide"),
            Refusal::NothingStretched => t!("error.model.nothing_stretched"),
            Refusal::BadBehavior => t!("error.model.bad_behavior"),
            Refusal::BadProfile => t!("error.model.bad_profile"),
            Refusal::NothingPasted => t!("error.model.nothing_pasted"),
            Refusal::TurnedAcross => t!("error.model.turned_across"),
            Refusal::UngroupNegative => t!("error.model.ungroup_negative"),
            Refusal::IntersectsRegrouped => t!("error.model.intersects_regrouped"),
            Refusal::BadLink => t!("error.model.bad_link"),
            Refusal::LinkedBody => t!("error.model.linked_body"),
            Refusal::GeneratedBody => t!("error.model.generated_body"),
            Refusal::BadGenerator => t!("error.model.bad_generator"),
            Refusal::SharedFaceName => t!("error.model.shared_face_name"),
            Refusal::NotGenerated => t!("error.model.not_generated"),
            Refusal::LinkConflict => t!("error.model.link_conflict"),
            Refusal::NothingToImprint => t!("error.model.nothing_to_imprint"),
            Refusal::BadClearance => t!("error.model.bad_clearance"),
            Refusal::FlattenFailed => t!("error.model.flatten_failed"),
            Refusal::NotAtPath => t!("error.model.not_at_path"),
            Refusal::BadPropKey => t!("error.model.bad_prop_key"),
            Refusal::BadPropValue => t!("error.model.bad_prop_value"),
            Refusal::BadPropDef => t!("error.model.bad_prop_def"),
            Refusal::PropDefContradicted => t!("error.model.prop_def_contradicted"),
            Refusal::BadTexture => t!("error.model.bad_texture"),
            Refusal::NotANode => t!("error.model.not_a_node"),
            Refusal::BadPaper => t!("error.model.bad_paper"),
            Refusal::BadElement => t!("error.model.bad_element"),
            Refusal::ProjectionLoop => t!("error.model.projection_loop"),
            Refusal::ProjectedFromTurned => t!("error.model.projected_from_turned"),
            Refusal::CompositionLoop => t!("error.model.composition_loop"),
            Refusal::NothingToPaste => t!("error.model.nothing_to_paste"),
            Refusal::SplitView => t!("error.model.split_view"),
            Refusal::TurnedOccurrence => t!("error.model.turned_occurrence"),
        })
    }
}

impl std::fmt::Display for FileError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&match self {
            FileError::Unreadable(e) => t!("error.file.unreadable", error = e),
            FileError::NotZip => t!("error.file.not_zip"),
            FileError::BadArchive => t!("error.file.bad_archive"),
            FileError::EmptyArchive => t!("error.file.empty_archive"),
            FileError::MissingEntry(entry) => t!("error.file.missing_entry", entry = entry),
            FileError::BadSolid { entry, reason } => t!("error.file.bad_solid", entry = entry, reason = reason),
            FileError::TooLarge => t!("error.file.too_large"),
            FileError::NotSkraft(format) => t!("error.file.not_skraft", format = format),
            FileError::TooNew(version) => t!("error.file.too_new", version = version, supported = io::file::VERSION),
            FileError::TooNewRevision(revision) => {
                t!("error.file.too_new_revision", revision = revision, supported = io::catch_up::REVISION)
            }
            FileError::RootNotModule => t!("error.file.root_not_module"),
            FileError::BadComponentId(id) => t!("error.file.bad_component_id", id = id),
            FileError::BadBodyId(id) => t!("error.file.bad_body_id", id = id),
            FileError::BadOccurrenceId(id) => t!("error.file.bad_occurrence_id", id = id),
            FileError::BadGuide(id) => t!("error.file.bad_guide", id = id),
            FileError::Misfiled { id, key } => t!("error.file.misfiled", id = id, key = key),
            FileError::ShapeOutOfStep(id) => t!("error.file.shape_out_of_step", id = id),
            FileError::BadMaterialId(id) => t!("error.file.bad_material_id", id = id),
            FileError::UnknownMaterial(id) => t!("error.file.unknown_material", id = id),
            FileError::BadBehavior(id) => t!("error.file.bad_behavior", id = id),
            FileError::BadLink(id) => t!("error.file.bad_link", id = id),
            FileError::BadGenerator(id) => t!("error.file.bad_generator", id = id),
            FileError::BadProp(key) => t!("error.file.bad_prop", key = key),
            FileError::BadTexture(id) => t!("error.file.bad_texture", id = id),
            FileError::BadDrawing(id) => t!("error.file.bad_drawing", id = id),
            FileError::MaterialsOnly => t!("error.file.materials_only"),
            FileError::TemplateOnly => t!("error.file.template_only"),
            FileError::DuplicateOccurrence { occurrence, module } => {
                t!("error.file.duplicate_occurrence", occurrence = occurrence, module = module)
            }
        })
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Error::Kernel(e) => Some(e),
            _ => None,
        }
    }
}

impl From<kernel::Error> for Error {
    fn from(e: kernel::Error) -> Self {
        Error::Kernel(e)
    }
}

pub type Result<T> = std::result::Result<T, Error>;
