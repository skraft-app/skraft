//! A body node's menu (docs/model/bodies.md#nodes): Select's double-click on a round, a chamfer
//! or a draft lists its two ways in — its tool started on it (« Modifier la dépouille »), or
//! the node opened to reach its children (« Éditer le corps <Dépouille#1> »). A row clicked does it; a
//! click elsewhere in the view, or Esc, closes it.

use glam::DVec2;
use skraft_i18n::t;
use skraft_model::Id;
use skraft_model::kernel::names::{Blend, NodeOp};

use super::Editor;
use crate::tools::{Key, Modifiers, ToolInput, ToolKind};

/// The menu open.
#[derive(Clone, Debug, PartialEq)]
pub struct NodeMenu {
    /// The node, a body of the open part (or composition).
    pub node: Id,
    /// Where it was opened (pixels in the view): the list stands above it.
    pub at: DVec2,
    /// Its tool (its first row's icon).
    pub tool: ToolKind,
    /// Its first row: its tool started on it.
    pub edit: String,
    /// Its second row, the node opened: the node's own name (empty: none), its definition's,
    /// that one automatic (written as the navigator writes them).
    pub own: String,
    pub def: String,
    pub auto: bool,
}

impl Editor {
    /// The node's menu, while it is open.
    pub fn node_menu(&self) -> Option<&NodeMenu> {
        self.node_menu.as_ref()
    }

    /// Select's double-click on the node `node` at `at`: its menu.
    pub(super) fn open_node_menu(&mut self, node: Id, at: DVec2) {
        let Some(path) = self.open_part_path() else { return };
        let Ok((_, p, _)) = self.document().resolve_container(&path) else { return };
        let Some(def) = p.body(node).map(|b| p.def_of(b)) else { return };
        let (tool, edit) = match def.op() {
            Some(NodeOp::Blend(b)) if b.kind == Blend::Round => (ToolKind::Round, t!("node_menu.edit_round")),
            Some(NodeOp::Blend(_)) => (ToolKind::Chamfer, t!("node_menu.edit_chamfer")),
            Some(NodeOp::Draft(_)) => (ToolKind::Draft, t!("node_menu.edit_draft")),
            None => return,
        };
        let own = p.body(node).map(|b| b.name.clone()).unwrap_or_default();
        self.node_menu = Some(NodeMenu { node, at, tool, edit, own, def: def.name.clone(), auto: !def.named });
    }

    /// A row of the menu clicked: its tool on the node (`edit`), else the node opened.
    pub fn pick_node_menu(&mut self, edit: bool) {
        let Some(menu) = self.node_menu.take() else { return };
        match edit {
            true => self.edit_blend(menu.node),
            false => self.enter(menu.node),
        }
    }

    /// A node's tool clicked on nothing at `px`: off the grey box, the change validated as
    /// Enter validates it, then — unchanged, or refused (told) — the node left all the same,
    /// Select on.
    pub(super) fn leave_node(&mut self, px: DVec2) {
        let Some(&node) = self.open_composition.last() else { return };
        if self.context_bounds().is_none_or(|b| b.hit_by(&self.camera.ray(px, self.size))) {
            return;
        }
        let mut tool = std::mem::replace(&mut self.tool, crate::tools::make(ToolKind::Select));
        let cx = self.cx_for(&*tool);
        let commands = tool.input(&ToolInput::Key { key: Key::Enter, mods: Modifiers::default() }, &cx);
        self.tool = tool;
        for c in commands {
            self.run(c);
        }
        if self.open_composition.last() == Some(&node) {
            self.exit();
            self.switch_tool(ToolKind::Select);
        }
    }

    /// Closes the menu (a click elsewhere, Esc).
    pub fn close_node_menu(&mut self) {
        self.node_menu = None;
    }
}
