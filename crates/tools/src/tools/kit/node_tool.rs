//! What the tools making a body node share — « Arrondir » and « Chanfreiner » (`blend.rs`),
//! « Effiler » (`taper.rs`), docs/decisions/0042-body-nodes-operators.md: what they pick, the
//! linked bodies they leave, the node open they edit again, and how Enter applies it. Each tool
//! keeps what it picks (edges, faces) and the operation it makes.

use glam::DAffine3;
use skraft_i18n::t;
use skraft_model::kernel::names::{Blend, NodeOp};
use skraft_model::{EntityPath, Id, Operation, Scope};

use crate::scene::{Owner, Piece};
use crate::tools::kit::scope;
use crate::tools::{Command, Cx, OptionValue, Preview, TipKind, Tool, ToolKind, ToolOption, alt_key};

/// What the interface knows a modifier by — a body node's operation (docs/model/bodies.md#body-nodes)
/// —: the one place naming each kind. A new one gives all of it here, and has the entries of the
/// menus, the double-click's and the undo label.
pub struct Modifier {
    /// The tool it is made and edited with.
    pub tool: ToolKind,
    /// Its menus' entry starting that tool on it (« Modifier l'arrondi »).
    pub edit: String,
    /// The one taking it away (« Retirer l'arrondi »).
    pub remove: String,
}

impl Modifier {
    pub fn of(op: &NodeOp) -> Modifier {
        let (tool, edit, remove) = match op {
            NodeOp::Blend(b) => match b.kind {
                Blend::Round => (ToolKind::Round, t!("node_menu.edit_round"), t!("node_menu.remove_round")),
                Blend::Chamfer => (ToolKind::Chamfer, t!("node_menu.edit_chamfer"), t!("node_menu.remove_chamfer")),
            },
            NodeOp::Taper(_) => (ToolKind::Taper, t!("node_menu.edit_taper"), t!("node_menu.remove_taper")),
        };
        Modifier { tool, edit, remove }
    }
}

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

impl BlendPreview {
    /// The node open changed by `op`: its result previewed in the stead of its first child.
    pub(in crate::tools) fn in_node(cx: &Cx<'_>, op: Operation) -> Option<BlendPreview> {
        let body = cx.scene.recipe().and_then(|r| r.bodies().next()).map(|b| b.body);
        Some(BlendPreview { op, path: cx.open_part_path()?, body, world: DAffine3::IDENTITY })
    }
}

/// Where a node tool's new node goes, from what was picked first: a body of the open part,
/// wrapped alone, in the part's axes; or a closed part's shape, all its bodies, in the part's
/// own axes.
pub(in crate::tools) struct NodeTarget {
    pub target: EntityPath,
    pub bodies: Vec<Id>,
    /// The body its preview is drawn instead of (in the open part).
    pub body: Option<Id>,
    /// From the world to the target's axes, and the target's placement in the world.
    pub to_target: DAffine3,
    pub world: DAffine3,
}

impl NodeTarget {
    /// For the first pick, `piece` of what `path` leads to, placed by `transform` in the world.
    pub(in crate::tools) fn of(cx: &Cx<'_>, piece: Piece, path: &EntityPath, transform: DAffine3) -> Option<NodeTarget> {
        Some(match (piece, cx.open_part_path()) {
            (Piece::Blank(id) | Piece::Tool(id), Some(open)) => {
                NodeTarget { target: open, bodies: vec![id], body: Some(id), to_target: cx.axes().inverse(), world: DAffine3::IDENTITY }
            }
            (Piece::Shape, None) => {
                let (_, part, _) = cx.doc.resolve_part(path).ok()?;
                let bodies: Vec<Id> = part.children.iter().map(|b| b.id).collect();
                NodeTarget { target: path.clone(), bodies, body: None, to_target: transform.inverse(), world: transform }
            }
            _ => return None,
        })
    }

    /// The preview of `op`, the node it makes.
    pub(in crate::tools) fn preview(self, op: Operation) -> BlendPreview {
        BlendPreview { op, path: self.target, body: self.body, world: self.world }
    }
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
    let op = of(p.child(node).and_then(|b| p.body_of(b).op())?)?.clone();
    Some((parent, node, op))
}

/// What a node tool's preview shows besides its picks: its result as the kernel makes it
/// (`blend`), the other occurrences of the closed part `picked` it changes too, what refuses it
/// by the cursor, as an error (`refused`).
pub(in crate::tools) fn previewed(
    cx: &Cx<'_>,
    preview: &mut Preview,
    blend: Option<BlendPreview>,
    picked: Option<&EntityPath>,
    refused: Option<&String>,
) {
    preview.blend = blend;
    preview.propagate = picked.filter(|_| cx.open_part.is_none() && scope::part_scope(cx) == Scope::All).cloned();
    if let Some(say) = refused {
        preview.tip = Some(say.clone());
        preview.tip_kind = TipKind::Error;
    }
}

/// « Portée » of a node tool on a closed part, `aimed` the one picked, else under the cursor:
/// which occurrences the new node goes to.
pub(in crate::tools) fn scope_option(cx: &Cx<'_>, aimed: Option<&EntityPath>) -> Option<ToolOption> {
    scope::part_scope_option(cx, aimed, t!("tool.blend.option.scope_tip", alt_key = alt_key()), t!("tool.boolean.option.this_tip"))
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

/// A tool making a body node, as it edits the node open: « Arrondir », « Chanfreiner »,
/// « Effiler ».
pub(in crate::tools) trait NodeTool: Tool {
    /// Its edit of the node open.
    fn edit(&mut self) -> &mut NodeEdit;
    /// What validating the node open applies: none when nothing is to apply, refused with what
    /// is said.
    fn node_validated(&self, cx: &Cx<'_>) -> Result<Option<Operation>, String>;
}

/// Enter on `tool`'s node open: once changed, what validates it applied, then closed
/// ([`validated`]), the tool reset; refused, said. None while no node is open: Enter is the
/// tool's.
pub(in crate::tools) fn entered<T: NodeTool>(tool: &mut T, cx: &Cx<'_>) -> Option<Vec<Command>> {
    if !tool.edit().on() {
        return None;
    }
    if !tool.edit().changed() {
        return Some(Vec::new());
    }
    Some(match tool.node_validated(cx) {
        Ok(Some(op)) => {
            tool.reset();
            validated(op)
        }
        Ok(None) => Vec::new(),
        Err(refused) => vec![crate::tools::refuse(refused)],
    })
}

/// A node tool's edit of the node open (docs/tools/rounds.md): the node its picks were loaded
/// from, whether they (or its size, its angle) were changed since, and whether its children's
/// result was there to load them from (it may come after the node is opened).
#[derive(Default)]
pub(in crate::tools) struct NodeEdit {
    loaded: Option<Id>,
    changed: bool,
    raw_loaded: bool,
}

/// What a node tool does with its picks as the node open goes ([`NodeEdit::sync`]).
pub(in crate::tools) enum NodeSync {
    /// A node opened (another one): its picks loaded, the tool's values its.
    Opened,
    /// Its children's result came since it was opened: its picks known only now, what was
    /// typed for it kept.
    RawCame,
    /// The node closed: its picks let go.
    Closed,
    Kept,
}

impl NodeEdit {
    /// Follows the node open, `node` (none: none is), its children's result there or not
    /// (`raw`).
    pub(in crate::tools) fn sync(&mut self, node: Option<Id>, raw: bool) -> NodeSync {
        match node {
            Some(id) if self.loaded != Some(id) => {
                self.loaded = Some(id);
                self.changed = false;
                self.raw_loaded = raw;
                NodeSync::Opened
            }
            Some(_) if self.awaits_raw(raw) => {
                self.raw_loaded = true;
                NodeSync::RawCame
            }
            None if self.loaded.is_some() => {
                self.loaded = None;
                self.changed = false;
                NodeSync::Closed
            }
            _ => NodeSync::Kept,
        }
    }

    /// Has the node's children's result (`raw`: there now) come since its picks were loaded?
    pub(in crate::tools) fn awaits_raw(&self, raw: bool) -> bool {
        !self.raw_loaded && raw
    }

    /// Is a node edited?
    pub(in crate::tools) fn on(&self) -> bool {
        self.loaded.is_some()
    }

    /// Is `node` the one the picks were loaded from?
    pub(in crate::tools) fn is(&self, node: Id) -> bool {
        self.loaded == Some(node)
    }

    /// A value typed for the tool's option `key` (the tool keeping it already): the node
    /// open's own, changed, to validate; else the tool's option, the next operation's.
    pub(in crate::tools) fn typed(&mut self, key: &'static str, value: OptionValue) -> Vec<Command> {
        if self.on() {
            self.change();
            return Vec::new();
        }
        vec![Command::SetOption { key, value }]
    }

    /// The node's picks or value changed: to validate.
    pub(in crate::tools) fn change(&mut self) {
        self.changed = true;
    }

    pub(in crate::tools) fn changed(&self) -> bool {
        self.changed
    }

    /// What waits for Enter: a node once changed; else what the tool `picked`.
    pub(in crate::tools) fn busy(&self, picked: bool) -> bool {
        if self.on() { self.changed } else { picked }
    }

    /// The node's own taken again (its changes undone): it stays the one loaded, its picks read
    /// again from its children's result.
    pub(in crate::tools) fn back(&mut self) {
        self.raw_loaded = false;
        self.changed = false;
    }

    /// No node edited: the next one open is loaded afresh.
    pub(in crate::tools) fn reset(&mut self) {
        *self = NodeEdit::default();
    }
}
