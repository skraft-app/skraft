//! A body node's menu (docs/model/bodies.md#nodes): Select's double-click on a round, a chamfer
//! or a draft lists its two ways in — its tool started on it (« Modifier la dépouille »), or
//! the node opened to reach its children (« Éditer le corps <Dépouille#1> »); on a generated body
//! (docs/decisions/0078-generators-parts-made-from-a-source.md), its generator opened
//! (« Modifier le tranchage ») or its source (« Éditer la source <Plateau> »). A row clicked does
//! it; a click elsewhere in the view, or Esc, closes it.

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
    /// A generated body's menu: its first row opens its generator, its second its source (named
    /// in `own`, `def`, `auto`).
    pub generated: bool,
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
        // A generated body: its generator, or its source.
        if def.source == skraft_model::BodySource::Generated {
            let doc = self.document();
            let Some((_, g)) = doc.generators().find(|(_, g)| g.outputs.iter().any(|o| o.def == def.id)) else { return };
            let (tool, edit) = (crate::tools::generator_tool(&g.kind), crate::tools::generator_edit_label(&g.kind));
            let (def, auto) = (g.name.clone(), !g.named);
            self.node_menu = Some(NodeMenu { node, at, tool, edit, own: String::new(), def, auto, generated: true });
            return;
        }
        let (tool, edit) = match def.op() {
            Some(NodeOp::Blend(b)) if b.kind == Blend::Round => (ToolKind::Round, t!("node_menu.edit_round")),
            Some(NodeOp::Blend(_)) => (ToolKind::Chamfer, t!("node_menu.edit_chamfer")),
            Some(NodeOp::Draft(_)) => (ToolKind::Draft, t!("node_menu.edit_draft")),
            None => return,
        };
        let own = p.body(node).map(|b| b.name.clone()).unwrap_or_default();
        self.node_menu = Some(NodeMenu { node, at, tool, edit, own, def: def.name.clone(), auto: !def.named, generated: false });
    }

    /// A row of the menu clicked: its tool on the node (`edit`), else the node opened.
    pub fn pick_node_menu(&mut self, edit: bool) {
        let Some(menu) = self.node_menu.take() else { return };
        match (edit, menu.generated) {
            // Its generator opened: the part left, the generator open in its stead.
            (true, true) => {
                let Some(part) = self.open_part() else { return };
                while self.open_part().is_some() {
                    self.exit();
                }
                self.edit_generator(part);
            }
            (true, false) => self.edit_blend(menu.node),
            // Its source opened, as a composition is (the node, or the generated body).
            (false, _) => self.enter(menu.node),
        }
    }

    /// « Modifier le tranchage » on the occurrence `id` of the active context — a part a generator
    /// made, or the module holding it: « Trancher » started on that generator, its planes as they
    /// are (docs/decisions/0078-generators-parts-made-from-a-source.md).
    pub fn edit_generator(&mut self, id: Id) {
        let doc = self.document();
        let Ok(here) = doc.context_of(&self.context) else { return };
        let Some(o) = doc.module(here).ok().and_then(|m| m.occurrence(id)) else { return };
        let Some((module, g)) =
            doc.generators().find(|(_, g)| g.outputs.iter().any(|x| x.part == o.component)).map(|(m, g)| (m, g.clone()))
        else {
            return;
        };
        let Ok(to_here) = doc.transform_of(&self.context) else { return };
        // Its source drawn in the stead of the part made clicked, where that part is.
        let edit = crate::tools::GeneratorEdit {
            module,
            generator: g.id,
            source: skraft_model::EntityPath::new(self.context.clone(), id),
            source_world: to_here * o.transform,
            kind: g.kind.clone(),
        };
        // Its kind's tool, its options as it makes its parts now.
        let tool = crate::tools::generator_tool(&g.kind);
        let options = crate::tools::generator_options(&g.kind);
        self.note(super::journal::Event::Tool(tool), Some(super::journal::Step::Tool(tool)));
        self.generator_edit = Some(edit);
        // The parts made, selected, would be drawn by their marks: let go.
        self.clear_selection();
        self.inside(|e| e.switch_tool(tool));
        for (key, value) in options {
            self.set_tool_option(key, value);
        }
        self.update_slab_preview();
    }

    /// The generator open left — `apply`: validated (a click off its source, Enter), what it
    /// makes pending applied in one step; else (Esc at its tool's first step) given up —: Select
    /// on, its source hidden again, the parts it made shown.
    pub fn leave_generator(&mut self, apply: bool) {
        let Some(e) = self.generator_edit.clone() else { return };
        let now =
            self.document().module(e.module).ok().and_then(|m| m.generators().iter().find(|g| g.id == e.generator)).map(|g| g.kind.clone());
        let changed = apply && now.as_ref() != Some(&e.kind);
        // What its tool shows it will make (its source in the stead of the part made, the parts it
        // made hidden, what it previews of the new ones): held while the kernel makes them, the
        // old parts never shown meanwhile.
        let shown = changed.then(|| self.tool.preview(&self.cx()).outcome());
        self.generator_edit = None;
        if changed {
            self.run(crate::tools::Command::Apply(skraft_model::Operation::SetGenerator {
                module: e.module,
                generator: e.generator,
                kind: e.kind.clone(),
            }));
            if let (Some(shown), Some(job)) = (shown, self.pending.as_ref().map(|p| p.job)) {
                self.held = Some((job, shown));
                self.held_generator = Some((job, e));
            }
        }
        self.inside(|e| e.switch_tool(ToolKind::Select));
        self.update_slab_preview();
    }

    /// The generator open, if any (docs/decisions/0078-generators-parts-made-from-a-source.md).
    pub fn open_generator(&self) -> Option<&crate::tools::GeneratorEdit> {
        self.generator_edit.as_ref()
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
