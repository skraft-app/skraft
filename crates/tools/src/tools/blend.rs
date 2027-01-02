//! « Arrondir » and « Chanfreiner » (docs/tools/rounds.md): edges of one body of the open part,
//! or of a closed part's shape, picked with those running on from them (Shift: alone), the
//! size typed; the kernel previews the result, Enter applies it — a body node wrapping that
//! body, or the part's bodies (docs/decisions/0042-body-nodes-operators.md).

use glam::DVec3;
use skraft_i18n::t;
use skraft_model::kernel::SnapEdge;
use skraft_model::kernel::names::{Blend, BlendOp, NodeOp, edges_named};
use skraft_model::{EntityPath, Id, Operation, RawCache};

use super::kit::node_tool::{NodeEdit, NodeSync, NodeTarget, NodeTool};
use super::kit::scope::{part_scope, switch_part_scope};
use super::{BlendPreview, Command, Cx, Key, OptionValue, Preview, Steps, Tool, ToolInput, ToolKind, ToolOption, kit::node_tool};
use crate::draw::{Color, Pen, ThemeColor};
use crate::infer::{EdgeHit, EdgesOn, edge_at, tangent_chain};
use crate::scene::{Owner, Piece};
use crate::vcb::{Vcb, VcbKind, VcbValue};

/// The round and chamfer tools.
pub struct BlendTool {
    blend: Blend,
    /// The radius or the distance (mm).
    size: f64,
    /// The edges a click would take or let go: the one under the cursor first, then its chain.
    hover: Vec<EdgeHit>,
    /// Why the edge under the cursor is not taken: a linked body's, its source named
    /// (docs/model/bodies.md#links).
    refused: Option<String>,
    /// The edges picked, all of one body or one part (in a node opened, of its children's
    /// result).
    picks: Vec<EdgeHit>,
    /// The node opened whose edges the picks were loaded from.
    node: NodeEdit,
    /// The node's size was typed here: `size` is what it will take. Else `size` follows the
    /// node's, which the entity info may change while the tool is on.
    size_typed: bool,
}

/// The size option (saved per tool): the radius, the distance.
pub const SIZE_OPTION: &str = "size";

/// The size a round or a chamfer starts with (mm).
const SIZE: f64 = 2.0;

/// What a round's or a chamfer's length option `key` starts with (mm): the size. The entity
/// info's field puts it back too.
pub fn option_default(key: &str) -> Option<f64> {
    (key == SIZE_OPTION).then_some(SIZE)
}

impl BlendTool {
    pub fn new(blend: Blend) -> Self {
        BlendTool { blend, size: SIZE, hover: Vec::new(), refused: None, picks: Vec::new(), node: NodeEdit::default(), size_typed: false }
    }

    /// The body node open (the composition open is one), a round's or a chamfer's: the path to what
    /// holds it, its id, its operation. The tool then picks its edges again rather than
    /// wrapping a body.
    pub(crate) fn node(cx: &Cx<'_>) -> Option<(EntityPath, Id, BlendOp)> {
        node_tool::open_node(cx, NodeOp::blend)
    }

    /// The open node's children's result and its edges, in the node's axes, once they are there.
    fn raw_edges<'a>(cx: &'a Cx<'_>, path: &'a EntityPath) -> Option<(&'a RawCache, EdgesOn<'a>)> {
        let (raw, snaps) = cx.scene.node_raw()?;
        Some((raw, EdgesOn { snaps, path, transform: cx.axes() }))
    }

    /// The node's edges as they are, on its children's result: an edge between two children
    /// lies on neither of them as shown.
    pub(crate) fn load(cx: &Cx<'_>, op: &BlendOp) -> Vec<EdgeHit> {
        let Some(path) = cx.open_part_path() else { return Vec::new() };
        let Some((raw, on)) = Self::raw_edges(cx, &path) else { return Vec::new() };
        let to_world = cx.axes();
        let mut out: Vec<EdgeHit> = Vec::new();
        for e in &op.edges {
            let hits = on.with_ids(&edges_named(raw.solid.record(), &raw.faces, &e.name));
            if e.near.is_empty() {
                out.extend(hits);
            } else {
                for q in &e.near {
                    let q = to_world.transform_point3(DVec3::from_array(*q));
                    if let Some(h) = hits.iter().min_by(|x, y| x.middle.distance(q).total_cmp(&y.middle.distance(q))) {
                        out.push(h.clone());
                    }
                }
            }
        }
        out
    }

    /// The picks follow the node opened: its edges loaded when it is, let go when it closes.
    fn sync(&mut self, cx: &Cx<'_>) {
        let node = Self::node(cx);
        match (self.node.sync(node.as_ref().map(|(_, id, _)| *id), cx.scene.node_raw().is_some()), &node) {
            // Its edges, as they are.
            (NodeSync::Opened, Some((_, _, op))) => {
                self.picks = Self::load(cx, op);
                self.size_typed = false;
            }
            // Its children's result come since it was opened: its edges known only now.
            (NodeSync::RawCame, Some((_, _, op))) => self.picks = Self::load(cx, op),
            (NodeSync::Closed, _) => {
                self.picks.clear();
                self.size_typed = false;
            }
            _ => {}
        }
        if let Some((_, _, op)) = &node {
            self.size = self.node_size(op);
        }
    }

    /// The size the node `op` is edited to: the one typed here, else its own.
    fn node_size(&self, op: &BlendOp) -> f64 {
        if self.size_typed { self.size } else { op.size }
    }

    /// The edge under the cursor with something to round (a round's border has nothing): in a node opened, of its children's result; else, once one
    /// is picked, only of its body or part — the others still hiding what lies behind them.
    fn edge(&self, cx: &Cx<'_>, px: glam::DVec2) -> Option<EdgeHit> {
        if Self::node(cx).is_some() {
            let path = cx.open_part_path()?;
            let (_, on) = Self::raw_edges(cx, &path)?;
            return on.at(cx.scene, cx.camera, cx.size, px, &|o| node_tool::keeps(cx, o));
        }
        let first = self.picks.first().filter(|_| !self.node.on());
        let keep = |o: &Owner<'_>| {
            node_tool::keeps(cx, o)
                && node_tool::linked(cx, o.piece).is_none()
                && first.is_none_or(|f| *o.path == f.path && o.piece == f.piece)
        };
        edge_at(cx.scene, cx.camera, cx.size, px, &keep, &SnapEdge::blendable, &|o| node_tool::keeps(cx, o))
    }

    /// Why no edge is taken at `px`: the linked body whose edge is there, its source named.
    fn refusal(cx: &Cx<'_>, px: glam::DVec2) -> Option<String> {
        if Self::node(cx).is_some() {
            return None;
        }
        let mut name = None;
        let keep = |o: &Owner<'_>| node_tool::keeps(cx, o) && node_tool::linked(cx, o.piece).is_some();
        let hit = edge_at(cx.scene, cx.camera, cx.size, px, &keep, &SnapEdge::blendable, &|o| node_tool::keeps(cx, o))?;
        if let Piece::Blank(id) | Piece::Tool(id) = hit.piece {
            name = cx.linked_body(id);
        }
        Some(t!("tool.blend.linked_body", source = name?))
    }

    /// The edges running on from `e` tangentially, among those it was picked from.
    fn chain(cx: &Cx<'_>, e: &EdgeHit) -> Vec<EdgeHit> {
        if Self::node(cx).is_some()
            && let Some((_, on)) = Self::raw_edges(cx, &e.path)
        {
            return on.chain(e);
        }
        tangent_chain(cx.scene, e, &SnapEdge::blendable)
    }

    /// The part a round would change: the picks', else the one under the cursor.
    fn aimed(&self) -> Option<&EntityPath> {
        self.picks.first().or(self.hover.first()).map(|p| &p.path)
    }

    /// The edges a click on `e` takes or lets go, `e` first: its chain, or with Shift
    /// held it alone.
    fn taken(cx: &Cx<'_>, e: EdgeHit) -> Vec<EdgeHit> {
        if cx.shift_down { vec![e] } else { Self::chain(cx, &e) }
    }

    /// The size saved, or the first one's.
    fn size(cx: &Cx<'_>) -> f64 {
        Some(cx.length(SIZE_OPTION)).filter(|s| *s > 0.0).unwrap_or(SIZE)
    }

    fn same_owner(a: &EdgeHit, b: &EdgeHit) -> bool {
        a.path == b.path && a.piece == b.piece
    }

    /// `edges` picked or, all picked already, let go; another body or part's starts again.
    fn toggle(&mut self, edges: Vec<EdgeHit>) {
        let Some(first) = edges.first() else { return };
        self.node.change();
        // Only the first's body or part is picked from ([`BlendTool::edge`]); a node's edges may
        // be of several of its children.
        if !self.node.on() && self.picks.first().is_some_and(|p| !Self::same_owner(p, first)) {
            return;
        }
        let picked = |e: &EdgeHit, picks: &[EdgeHit]| picks.iter().any(|p| p.edge == e.edge && Self::same_owner(p, e));
        if edges.iter().all(|e| picked(e, &self.picks)) {
            self.picks.retain(|p| !edges.iter().any(|e| e.edge == p.edge));
        } else {
            for e in edges {
                if !picked(&e, &self.picks) {
                    self.picks.push(e);
                }
            }
        }
    }

    /// The operation the picks make, with what its preview is drawn instead of.
    fn operation(&self, cx: &Cx<'_>) -> Option<BlendPreview> {
        let first = self.picks.first()?;
        // In a node opened: its edges picked again, in its axes (the composition open's).
        if let Some((parent, node, now)) = Self::node(cx) {
            let to_node = cx.axes().inverse();
            let picks: Vec<DVec3> = self.picks.iter().map(|p| to_node.transform_point3(p.middle)).collect();
            let size = self.node_size(&now);
            let op = Operation::SetBlend { target: parent, occurrence: node, blend: self.blend, size, picks, scope: part_scope(cx) };
            return BlendPreview::in_node(cx, op);
        }
        let t = NodeTarget::of(cx, first.piece, &first.path, first.transform)?;
        let picks: Vec<DVec3> = self.picks.iter().map(|p| t.to_target.transform_point3(p.middle)).collect();
        let (target, bodies) = (t.target.clone(), t.bodies.clone());
        let op = Operation::Blend { target, occurrences: bodies, blend: self.blend, size: Self::size(cx), picks, scope: part_scope(cx) };
        Some(t.preview(op))
    }
}

impl Tool for BlendTool {
    fn option_default(&self, key: &str) -> Option<f64> {
        option_default(key)
    }

    fn kind(&self) -> ToolKind {
        match self.blend {
            Blend::Round => ToolKind::Round,
            Blend::Chamfer => ToolKind::Chamfer,
        }
    }

    /// On a node open: its edges and its size at once, for the bar and the measurements box.
    fn started(&mut self, cx: &Cx<'_>) {
        self.sync(cx);
    }

    fn input(&mut self, input: &ToolInput, cx: &Cx<'_>) -> Vec<Command> {
        self.sync(cx);
        if let Some(out) = switch_part_scope(input, cx, || self.aimed().cloned()) {
            return out;
        }
        match input {
            ToolInput::Hover { px } => {
                // A node's own size while it is edited; else the tool's.
                if !self.node.on() {
                    self.size = Self::size(cx);
                }
                self.hover = self.edge(cx, *px).map_or_else(Vec::new, |e| Self::taken(cx, e));
                self.refused = if self.hover.is_empty() { Self::refusal(cx, *px) } else { None };
            }
            ToolInput::Click { px, .. } => {
                if let Some(e) = self.edge(cx, *px) {
                    self.toggle(Self::taken(cx, e));
                } else if self.node.on() && cx.pick(*px).is_none() {
                    // A node edited, a click on nothing: off its box, validated and left.
                    return vec![Command::LeaveNode(*px)];
                }
            }
            // Kept as the tool's option: the next round takes it again.
            ToolInput::Value(VcbValue::Lengths(v)) => {
                if let Some(s) = v.first().map(|s| s.abs()).filter(|s| *s > 0.0) {
                    self.size = s;
                    // A node's size changed: its own, not the tool's.
                    if self.node.on() {
                        self.size_typed = true;
                    }
                    return self.node.typed(SIZE_OPTION, OptionValue::Length(s));
                }
            }
            ToolInput::Key { key: Key::Enter, .. } => {
                // A node edited: applied, then closed.
                if let Some(out) = node_tool::entered(self, cx) {
                    return out;
                }
                if let Some(p) = self.operation(cx) {
                    self.picks.clear();
                    return vec![Command::Apply(p.op)];
                }
            }
            _ => {}
        }
        Vec::new()
    }

    fn preview(&self, cx: &Cx<'_>) -> Preview {
        let mut preview = Preview::default();
        {
            let mut d = cx.drawer(&mut preview.drawing);
            // A node just opened, before any input: its edges lit already.
            let loading = Self::node(cx)
                .filter(|(_, node, _)| !self.node.is(*node) || self.node.awaits_raw(cx.scene.node_raw().is_some()))
                .map(|(_, _, op)| Self::load(cx, &op));
            for p in loading.as_ref().unwrap_or(&self.picks) {
                d.pen(Pen::new(Color::Theme(ThemeColor::Selected)).bold().over()).polyline(&p.drawn);
            }
            for h in &self.hover {
                d.pen(Pen::new(Color::Theme(ThemeColor::Hover)).bold().over()).polyline(&h.drawn);
            }
        }
        node_tool::previewed(cx, &mut preview, self.operation(cx), self.picks.first().map(|p| &p.path), self.refused.as_ref());
        preview
    }

    fn cursor(&self, _: &Cx<'_>) -> Option<crate::tools::Cursor> {
        use crate::tools::Cursor;
        Some(match (&self.refused, self.blend) {
            (Some(_), _) => Cursor::Refused,
            (None, Blend::Round) => Cursor::Round,
            (None, Blend::Chamfer) => Cursor::Chamfer,
        })
    }

    fn status(&self, _: &Cx<'_>) -> String {
        match (self.picks.is_empty(), self.blend) {
            (true, Blend::Round) => t!("tool.round.hint.pick"),
            (true, Blend::Chamfer) => t!("tool.chamfer.hint.pick"),
            (false, _) if self.node.on() => t!("tool.blend.hint.edit"),
            (false, _) => t!("tool.blend.hint.validate"),
        }
    }

    fn vcb(&self) -> Option<Vcb> {
        let label = match self.blend {
            Blend::Round => t!("tool.round.vcb"),
            Blend::Chamfer => t!("tool.chamfer.vcb"),
        };
        Some(Vcb::new(label, VcbKind::Lengths(vec![self.size])))
    }

    fn busy(&self) -> bool {
        self.node.busy(!self.picks.is_empty())
    }

    /// A node's edges are taken or let go one click at a time: no gesture to step back from.
    fn steps_back(&self) -> bool {
        !self.node.on() && self.busy()
    }

    fn edits_node(&self) -> bool {
        self.node.on()
    }

    /// The size, in the bar: the tool's (saved: the next round takes it again), or on a node
    /// open the node's own (not saved).
    fn options(&self, cx: &Cx<'_>) -> Vec<ToolOption> {
        let (label, tip) = match self.blend {
            Blend::Round => (t!("tool.round.vcb"), t!("tool.round.option.size_tip")),
            Blend::Chamfer => (t!("tool.chamfer.vcb"), t!("tool.chamfer.option.size_tip")),
        };
        let node = Self::node(cx);
        let size = node.as_ref().map_or_else(|| Self::size(cx), |(_, _, op)| self.node_size(op));
        let mut options = vec![ToolOption {
            key: SIZE_OPTION,
            label,
            tip,
            value: OptionValue::Length(size),
            choices: Vec::new(),
            saved: node.is_none(),
            icon: None,
            swatch: None,
            enabled: true,
        }];
        options.extend(node_tool::scope_option(cx, self.aimed()));
        options
    }

    fn set_option(&mut self, key: &str, value: &OptionValue) {
        if key == SIZE_OPTION
            && let OptionValue::Length(v) = value
            && *v > 0.0
        {
            self.size = *v;
            // On a node: its own size changed, to validate.
            if self.node.on() {
                self.node.change();
                self.size_typed = true;
            }
        }
    }

    fn picking(&self) -> bool {
        true
    }

    /// The edges, then the validation (OCL's steps bar of the solid actions).
    fn steps(&self) -> Option<Steps> {
        Some(Steps { count: 1, index: 0, text: t!("tool.blend.step.edges"), names: Vec::new() })
    }

    /// A node open waits for it all along; new edges as soon as one is picked.
    fn awaits_validation(&self) -> bool {
        self.node.on() || !self.picks.is_empty()
    }

    fn leave(&mut self) {
        self.hover.clear();
        self.refused = None;
    }

    /// Every edge let go (a node open is left instead: [`Tool::steps_back`]).
    fn back(&mut self) {
        self.picks.clear();
    }

    fn reset(&mut self) {
        self.picks.clear();
        self.hover.clear();
        self.refused = None;
        self.node.reset();
        self.size_typed = false;
    }
}

impl NodeTool for BlendTool {
    fn edit(&mut self) -> &mut NodeEdit {
        &mut self.node
    }

    /// What validating the node open applies. No edge picked, its edges known: the user let go
    /// of its last one, the node is undone (every copy); its edges not known (its children's
    /// result still to come, names no longer matching), only a size typed is applied.
    fn node_validated(&self, cx: &Cx<'_>) -> Result<Option<Operation>, String> {
        if !self.picks.is_empty() {
            return Ok(self.operation(cx).map(|p| p.op));
        }
        let Some((target, body, now)) = Self::node(cx) else { return Ok(None) };
        if !Self::load(cx, &now).is_empty() {
            cx.doc.check_dissolve_node(&target, body).map_err(|e| e.to_string())?;
            return Ok(Some(Operation::DissolveNode { target, occurrence: body, scope: part_scope(cx) }));
        }
        Ok(self.size_typed.then(|| Operation::SetBlend {
            target,
            occurrence: body,
            blend: self.blend,
            size: self.size,
            picks: Vec::new(),
            scope: part_scope(cx),
        }))
    }
}
