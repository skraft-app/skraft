//! What the tools making a body node share — « Arrondir » and « Chanfreiner » (`blend.rs`),
//! « Effiler » (`taper.rs`), docs/decisions/0042-body-nodes-operators.md: what they pick, the
//! linked bodies they leave, the node open they edit again, and how Enter applies it. Each tool
//! keeps what it picks (edges, faces) and the operation it makes.

use glam::DAffine3;
use skraft_model::kernel::names::NodeOp;
use skraft_model::{EntityPath, Id, Operation};

use crate::scene::{Owner, Piece};
use crate::tools::{Command, Cx, Preview, TipKind, ToolKind};

/// What the preview of a node tool shows (a round's, a chamfer's, a taper's) (the editor has the kernel compute it,
/// docs/tools/rounds.md): the operation, and what its result is drawn instead of.
#[derive(Clone, Debug, PartialEq)]
pub struct BlendPreview {
    pub op: Operation,
    /// The closed part's occurrence drawn otherwise, at `world`; or, in the open part, the body.
    pub path: EntityPath,
    pub body: Option<Id>,
    pub world: DAffine3,
}

/// What a node tool picks on: a body of the open part, else a closed part's shape.
pub(in crate::tools) fn keeps(cx: &Cx<'_>, o: &Owner<'_>) -> bool {
    match cx.open_part_path() {
        Some(open) => {
            matches!(o.piece, Piece::Blank(_) | Piece::Tool(_)) && o.path.occurrences == open.occurrences && o.path.entity == open.entity
        }
        None => o.piece == Piece::Shape,
    }
}

/// The source's name, if `piece` is a linked body of the open part: what it shows follows its
/// source, never changed by a node (docs/model/bodies.md#links).
pub(in crate::tools) fn linked(cx: &Cx<'_>, piece: Piece) -> Option<String> {
    match piece {
        Piece::Blank(id) | Piece::Tool(id) => cx.linked_body(id),
        _ => None,
    }
}

/// The body node open (the composition open is one) when `of` reads its operation (a round's,
/// a taper's): the path to what holds it, its id, its operation. The tool then picks again on
/// its children's result rather than wrapping a body.
pub(in crate::tools) fn open_node<T: Clone>(cx: &Cx<'_>, of: impl FnOnce(&NodeOp) -> Option<&T>) -> Option<(EntityPath, Id, T)> {
    let (&node, above) = cx.open_composition.split_last()?;
    let parent = cx.open_part_path()?.in_composition(above.to_vec());
    let (_, p, _) = cx.doc.resolve_container(&parent).ok()?;
    let op = of(p.body(node).and_then(|b| p.def_of(b).op())?)?.clone();
    Some((parent, node, op))
}

/// What a node tool's preview shows besides its picks: its result as the kernel makes it
/// (`blend`), what refuses it by the cursor, as an error (`refused`).
pub(in crate::tools) fn previewed(preview: &mut Preview, blend: Option<BlendPreview>, refused: Option<&String>) {
    preview.blend = blend;
    if let Some(say) = refused {
        preview.tip = Some(say.clone());
        preview.tip_kind = TipKind::Error;
    }
}

/// The node open validated by `op`: applied, then closed — back in its parent, it selected, the
/// selection tool on (where « Choisir les arêtes », « Choisir les faces » was asked). A node
/// dissolved is closed first: undone, what it held is selected, not the node gone.
pub(in crate::tools) fn validated(op: Operation) -> Vec<Command> {
    if matches!(op, Operation::DissolveNode { .. }) {
        return vec![Command::Exit, Command::Start(ToolKind::Select), Command::Apply(op)];
    }
    vec![Command::Apply(op), Command::Exit, Command::Start(ToolKind::Select)]
}
