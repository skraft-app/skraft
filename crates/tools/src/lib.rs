//! Skraft's interaction layer: the camera, the display scene (mesh caches, placements,
//! picking), the editing context and selection, and the interactive tools, all gathered in an
//! [`Editor`]. No UI and no GPU here: the app forwards input and draws the [`View`].
//! See docs/tools/interaction.md, docs/README.md, docs/render/display.md.

mod bvh;
pub mod camera;
pub mod display_lod;
pub mod draw;
mod editor;
pub mod grid;
pub mod guides;
pub mod hidden_lines;
pub mod infer;
mod measured;
pub mod navigation;
pub mod scene;
pub mod search;
pub mod section_cut;
pub mod segment;
pub mod texture;
pub mod tools;
pub mod vcb;

#[cfg(test)]
mod bench;
#[cfg(test)]
mod tests;

pub use camera::{Camera, Projection, Ray, StandardView, ViewArea};
pub use editor::journal;
pub use editor::{
    BodyTag, Clip, Content, Editor, FilePart, FlatArea, FlatPart, FlatShaped, LinkAct, LoadEnd, LoadKind, Loading, Look, Mark, MenuTarget,
    ModifierRemoval, NameTarget, Naming, NodeMenu, Notice, NoticeAction, NoticeKind, ObjectMenu, OrientedBox, SectionCut, Tree, TreeRow,
    View, ViewHighlight, ViewPlacement, cap_histories,
};
pub use infer::{Curve, EdgeRef, InferKind, Inference, LineKind, PilotPoint};
pub use scene::{DefinitionMesh, DisplayScene, Hit, Owner, PartMesh, Piece, Placement, RecipeMeshes, RecipeTool, SceneGuide};
pub use tools::export_flat::flat_layout;
pub use tools::{
    Cursor, Key, Marquee, Modifiers, OptionChoice, OptionValue, OptionValues, PART_TOOLS, PointMarker, PointShape, PreviewLabel, StepBadge,
    Steps, TipKind, ToolInput, ToolKind, ToolOption, generator_edit_label, generator_remove_entry, generator_tool,
};
