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
    /// The menu of a part a generator made, or of its module (docs/decisions/0078): `node` is its
    /// occurrence in the active context, the second row opens it.
    pub part: bool,
    /// That occurrence places a module (its icon).
    pub module: bool,
    /// A part made: its source's name, as the second row's (« Éditer la source <Plateau> »).
    pub source_own: String,
    pub source_def: String,
    pub source_auto: bool,
}

impl Editor {
    /// The node's menu, while it is open.
    pub fn node_menu(&self) -> Option<&NodeMenu> {
        self.node_menu.as_ref()
    }

    /// Select's double-click on the node `node` at `at`: its menu.
    pub(super) fn open_node_menu(&mut self, node: Id, at: DVec2) {
        // A part a generator made, or its module: « Modifier le tranchage », or it opened.
        if self.open_part().is_none() {
            let doc = self.document();
            let Some(o) = doc.module(doc.context_of(&self.context).unwrap_or(doc.root())).ok().and_then(|m| m.occurrence(node)) else {
                return;
            };
            let Ok(c) = doc.component(o.component) else { return };
            let (own, def, auto, module) = (o.name.clone(), c.name.clone(), !c.named, doc.module(c.id).is_ok());
            // Its source: the occurrence beside it placing the generator's source.
            let here = doc.context_of(&self.context).unwrap_or(doc.root());
            let source = doc.generator_of(c.id).and_then(|(g, _)| {
                let at = doc.module(here).ok()?.occurrences().iter().find(|x| x.component == g.source)?;
                let sc = doc.component(g.source).ok()?;
                Some((at.name.clone(), sc.name.clone(), !sc.named))
            });
            let (source_own, source_def, source_auto) = source.unwrap_or_default();
            let Some((g, _)) = doc.generator_of(c.id) else { return };
            let (tool, edit) = (crate::tools::generator_tool(&g.kind), crate::tools::generator_edit_label(&g.kind));
            self.node_menu =
                Some(NodeMenu { node, at, tool, edit, own, def, auto, part: true, module, source_own, source_def, source_auto });
            return;
        }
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
        self.node_menu = Some(NodeMenu {
            node,
            at,
            tool,
            edit,
            own,
            def: def.name.clone(),
            auto: !def.named,
            part: false,
            module: false,
            source_own: String::new(),
            source_def: String::new(),
            source_auto: false,
        });
    }

    /// « Éditer la source » chosen in the menu of a part a generator made (or its module): its
    /// source opened, as a part is (docs/decisions/0078-generators-parts-made-from-a-source.md).
    pub fn pick_node_menu_source(&mut self) {
        let Some(menu) = self.node_menu.take().filter(|m| m.part) else { return };
        let doc = self.document();
        let Ok(here) = doc.context_of(&self.context) else { return };
        let Some(o) = doc.module(here).ok().and_then(|m| m.occurrence(menu.node)).cloned() else { return };
        // The module holding the generator: this one, entered first, or the context.
        let module = match doc.module(o.component) {
            Ok(m) if !m.generators().is_empty() => Some(o.component),
            _ => None,
        };
        let holder = module.unwrap_or(here);
        let Some(g) = doc
            .module(holder)
            .ok()
            .and_then(|m| m.generators().iter().find(|g| module.is_some() || g.outputs.iter().any(|x| x.part == o.component)))
            .cloned()
        else {
            return;
        };
        let Some(source) = doc.module(holder).ok().and_then(|m| m.occurrences().iter().find(|x| x.component == g.source).map(|x| x.id))
        else {
            return;
        };
        if module.is_some() {
            self.enter(menu.node);
        }
        self.enter(source);
    }

    /// A row of the menu clicked: its tool on the node (`edit`), else the node opened.
    pub fn pick_node_menu(&mut self, edit: bool) {
        let Some(menu) = self.node_menu.take() else { return };
        match (edit, menu.part) {
            (true, true) => self.edit_generator(menu.node),
            (true, false) => self.edit_blend(menu.node),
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
        let (module, at, g) = match doc.module(o.component) {
            Ok(m) if !m.generators().is_empty() => {
                let at: Vec<Id> = self.context.iter().copied().chain([id]).collect();
                (o.component, at, m.generators()[0].clone())
            }
            _ => {
                let Some(g) =
                    doc.module(here).ok().and_then(|m| m.generators().iter().find(|g| g.outputs.iter().any(|x| x.part == o.component)))
                else {
                    return;
                };
                (here, self.context.clone(), g.clone())
            }
        };
        let Some(source) = doc.module(module).ok().and_then(|m| m.occurrences().iter().find(|x| x.component == g.source).cloned()) else {
            return;
        };
        let Ok(to_module) = doc.transform_of(&at) else { return };
        let edit = crate::tools::GeneratorEdit {
            module,
            generator: g.id,
            source: skraft_model::EntityPath::new(at, source.id),
            source_world: to_module * source.transform,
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
        let Some(e) = self.generator_edit.take() else { return };
        let now =
            self.document().module(e.module).ok().and_then(|m| m.generators().iter().find(|g| g.id == e.generator)).map(|g| g.kind.clone());
        if apply && now.as_ref() != Some(&e.kind) {
            self.run(crate::tools::Command::Apply(skraft_model::Operation::SetGenerator {
                module: e.module,
                generator: e.generator,
                kind: e.kind,
            }));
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
