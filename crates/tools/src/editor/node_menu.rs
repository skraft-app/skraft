//! A body node's menu (docs/model/bodies.md#nodes): Select's double-click on a round, a chamfer
//! or a taper lists its two ways in — its tool started on it (« Modifier l'effilement »), or
//! the node opened to reach its children (« Éditer le corps <Effilement#1> »); on a generated body
//! (docs/decisions/0078-generators-parts-made-from-a-source.md), its generator opened
//! (« Modifier le tranchage ») or its source (« Éditer la source <Plateau> »). A row clicked does
//! it; a click elsewhere in the view, or Esc, closes it. An object's menu offers the same two
//! ways in, from a navigator row or the view, wherever the node or the part made lies
//! ([`Editor::node_menu_at`], [`Editor::edit_node_at`], [`Editor::edit_generator_at`]).

use glam::DVec2;
use skraft_i18n::tp;
use skraft_model::{Document, EntityPath, Generator, Id, Operation, Scope};

use super::Editor;
use crate::tools::{Key, Modifier, Modifiers, ToolInput, ToolKind};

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
    /// Its second row, the node opened: the node's own name (empty: none), its body's,
    /// that one automatic (written as the navigator writes them).
    pub own: String,
    pub def: String,
    pub auto: bool,
    /// A generated body's menu: its first row opens its generator, its second its source (named
    /// in `own`, `def`, `auto`).
    pub generated: bool,
    /// That generator (a generated body's).
    pub generator: Option<Id>,
}

/// The entry of an object's menu taking a modifier away (docs/model/bodies.md#body-nodes).
#[derive(Clone, Debug, PartialEq)]
pub struct ModifierRemoval {
    /// « Retirer l'arrondi ».
    pub label: String,
    pub tip: String,
    /// Why the model refuses it, if so.
    pub refusal: Option<String>,
    pub op: Operation,
}

/// `op`'s label done on `before`: a modifier taken away named by its kind (« Retirer
/// l'arrondi »), which the operation alone does not tell.
fn label_on(before: &Document, op: &Operation) -> String {
    let removed = |op: &Operation| {
        let Operation::DissolveNode { target, occurrence, .. } = op else { return None };
        let (_, p, _) = before.resolve_container(target).ok()?;
        p.child(*occurrence).and_then(|b| p.body_of(b).op()).map(|op| Modifier::of(op).remove)
    };
    let first = match op {
        Operation::Batch(ops) => ops.first(),
        op => Some(op),
    };
    first.and_then(removed).unwrap_or_else(|| op.label())
}

impl Editor {
    /// What « Annuler » undoes, named.
    pub fn undo_label(&self) -> Option<String> {
        Some(label_on(self.history.previous()?, self.history.undo_op()?))
    }

    /// What « Rétablir » does again, named.
    pub fn redo_label(&self) -> Option<String> {
        Some(label_on(self.document(), self.history.redo_op()?))
    }

    /// `op`'s label, to be done on the document as it is.
    pub(super) fn op_label(&self, op: &Operation) -> String {
        label_on(self.document(), op)
    }

    /// Taking away the modifier `node` of the level `path` leads into, with the others among its
    /// siblings `with` (those selected with it): every copy of each in the part gives way to what
    /// it held ([`Operation::DissolveNode`]). None when `node` is no modifier.
    pub fn modifier_removal(&self, path: &EntityPath, node: Id, with: &[Id], scope: Scope) -> Option<ModifierRemoval> {
        let doc = self.document();
        let (_, level, _) = doc.resolve_container(path).ok()?;
        let label = Modifier::of(level.body_of(level.child(node)?).op()?).remove;
        // Copies of one modifier: undone once.
        let mut bodies: Vec<Id> = Vec::new();
        let mut ops: Vec<Operation> = Vec::new();
        for id in std::iter::once(node).chain(with.iter().copied()) {
            let Some(def) = level.child(id).map(|b| level.body_of(b)).filter(|d| d.op().is_some()) else { continue };
            if !bodies.contains(&def.id) {
                bodies.push(def.id);
                ops.push(Operation::DissolveNode { target: path.clone(), occurrence: id, scope });
            }
        }
        let refusal = ops.iter().find_map(|op| match op {
            Operation::DissolveNode { occurrence, .. } => doc.check_dissolve_node(path, *occurrence).err().map(|e| e.to_string()),
            _ => None,
        });
        let (_, part, _) = doc.resolve_part(path).ok()?;
        let tip = tp!("node_menu.remove_modifier_tip", bodies.iter().map(|b| part.copies_of(*b)).sum::<usize>());
        let op = if ops.len() == 1 { ops.remove(0) } else { Operation::Batch(ops) };
        Some(ModifierRemoval { label, tip, refusal, op })
    }

    /// The node's menu, while it is open.
    pub fn node_menu(&self) -> Option<&NodeMenu> {
        self.node_menu.as_ref()
    }

    /// Select's double-click on the node `node` at `at`: its menu.
    pub(super) fn open_node_menu(&mut self, node: Id, at: DVec2) {
        let Some(path) = self.open_part_path() else { return };
        self.node_menu = self.node_menu_at(&path, node).map(|m| NodeMenu { at, ..m });
    }

    /// The menu of the body `node` of the part or composition `path` leads into, when it is a
    /// node or a generated body (its `at` nowhere): its rows, as an object's menu lists them.
    pub fn node_menu_at(&self, path: &EntityPath, node: Id) -> Option<NodeMenu> {
        let (_, p, _) = self.document().resolve_container(path).ok()?;
        let def = p.child(node).map(|b| p.body_of(b))?;
        let at = DVec2::ZERO;
        // A generated body: its generator, or its source.
        if def.is_generated() {
            let g = self.document().generator_of_body(def.id)?;
            let (tool, edit) = (crate::tools::generator_tool(&g.kind), crate::tools::generator_edit_label(&g.kind));
            let (def, auto) = (g.name.clone(), !g.named);
            let generator = Some(g.id);
            return Some(NodeMenu { node, at, tool, edit, own: String::new(), def, auto, generated: true, generator });
        }
        let Modifier { tool, edit, .. } = Modifier::of(def.op()?);
        let own = p.child(node).map(|b| b.name.clone()).unwrap_or_default();
        Some(NodeMenu { node, at, tool, edit, own, def: def.name.clone(), auto: !def.named, generated: false, generator: None })
    }

    /// An object's menu on the node or generated body `node` of the part or composition `path`
    /// leads into: its tool on it, or its generator opened (`edit`), else the node, or the
    /// source, opened — as its menu's rows do, the part opened first wherever it lies.
    pub fn edit_node_at(&mut self, path: &EntityPath, node: Id, edit: bool) {
        let Some(menu) = self.node_menu_at(path, node) else { return };
        self.node_menu = None;
        if let (true, Some(g)) = (edit, menu.generator) {
            self.edit_generator_for(g, &path.part_path());
            return;
        }
        if self.generator_edit.is_some() {
            self.leave_generator(false);
        }
        if !self.open_container(path, node) {
            return;
        }
        match edit {
            true => self.edit_blend(node),
            // Opened as its menu's row opens it, Select on (another tool, a node's, may be).
            false => {
                self.enter(node);
                if self.tool.kind() != ToolKind::Select {
                    self.set_tool(ToolKind::Select);
                }
            }
        }
    }

    /// The generator an object's menu on the occurrence `path` opens: that of the part made it
    /// places, or, for a module, the one every occurrence in it stands for a key of
    /// ([`skraft_model::Document::module_generator`]: the module « Trancher » made, its parts
    /// sliced again or not, not one gathering parts of several).
    pub fn generator_at(&self, path: &EntityPath) -> Option<&Generator> {
        let doc = self.document();
        let o = doc.resolve(path).ok()?;
        if let Some((g, _)) = doc.generator_of(o.component) {
            return Some(g);
        }
        doc.generator(doc.module_generator(o.component)?)
    }

    /// Where « Éditer la pièce source » enters from an object's menu on the occurrence `path` (a
    /// part made, or the module of a generator's parts): the container, and the generated body to
    /// open in it — a part made's, or, its part consumed since (generators chained), the one in
    /// the source of the generator that consumed it, reached through one of that one's parts
    /// (docs/model/generators.md#reaching-the-source).
    pub fn source_entry_at(&self, path: &EntityPath) -> Option<(EntityPath, Id)> {
        let g = self.generator_at(path)?.id;
        self.source_entry(path, g, &[])
    }

    /// The path `path` leads to a generator's source by, or into, seen where that source lies: the
    /// same, unless a part on the way was moved aside; then through one beside it that was not
    /// (docs/model/generators.md#where-the-source-lies).
    pub(super) fn seated(&self, path: &EntityPath) -> EntityPath {
        let doc = self.document();
        let seated = || {
            let (g, k, _) = doc.sources_through(path).pop()?;
            let chain: Vec<Id> = path.chain().collect();
            let n = self.standing_on(&chain, g)?;
            let on = EntityPath::new(chain[..n - 1].to_vec(), chain[n - 1]);
            let seat = EntityPath::new(on.occurrences.clone(), doc.source_seat(&on, g));
            let (container, body) = self.source_entry(&seat, g, &chain)?;
            let mut composition = container.composition.clone();
            composition.push(body);
            composition.extend(&path.composition[k + 1..]);
            let to = container.in_composition(composition);
            let (_, _, here) = doc.resolve_container(path).ok()?;
            let (_, _, there) = doc.resolve_container(&to).ok()?;
            (!there.abs_diff_eq(here, 1e-6)).then_some(to)
        };
        seated().unwrap_or_else(|| path.clone())
    }

    /// [`Editor::source_entry_at`] for the generator `g`: through the parts on the occurrences
    /// `by` where it goes, else the first, one not moved aside in their stead.
    fn source_entry(&self, path: &EntityPath, g: Id, by: &[Id]) -> Option<(EntityPath, Id)> {
        let doc = self.document();
        let o = doc.resolve(path).ok()?;
        let inside = |id: Id| EntityPath::new(path.chain().collect(), id);
        let standing = |c: Id, g: Id| doc.standing_for(c).is_some_and(|(x, _)| x.id == g);
        let through = |g: Id| {
            let chain: Vec<Id> = path.chain().collect();
            let next = by.strip_prefix(&chain[..]).and_then(|rest| rest.first());
            let pieces = || doc.module(o.component).ok().into_iter().flat_map(|m| m.children()).filter(|x| standing(x.component, g));
            let first = pieces().find(|x| Some(&x.id) == next).or_else(|| pieces().next())?.id;
            Some(inside(doc.source_seat(&inside(first), g)))
        };
        let Some((made, first)) = doc.standing_for(o.component).filter(|(x, _)| x.id == g) else {
            // A module of the generator's parts: through one standing for it.
            return self.source_entry(&through(g)?, g, by);
        };
        let key = o.key.clone().unwrap_or(first.key.clone());
        let out = made.outputs.iter().find(|x| x.part == first.part && x.key == key).unwrap_or(&first);
        if let Ok(p) = doc.part(o.component) {
            return Some((path.clone(), p.children.iter().find(|b| b.body == out.body)?.id));
        }
        // A module standing for a part consumed by the generator `out.part`: its source holds
        // the body, reached through one of that generator's parts.
        let (container, through) = self.source_entry(&through(out.part)?, out.part, by)?;
        let body = doc.generator(out.part)?.source.children.iter().find(|b| b.body == out.body)?.id;
        let mut composition = container.composition.clone();
        composition.push(through);
        Some((container.in_composition(composition), body))
    }

    /// « Modifier le tranchage » from an object's menu on the occurrence `path` — a part made, or
    /// the module holding the parts of one generator ([`Editor::generator_at`]) —, wherever it lies:
    /// its context edited, any part, node or generator open left, then that generator open on the
    /// part made (the module's first standing for it: a part made, or a module standing for a
    /// part made consumed since).
    pub fn edit_generator_at(&mut self, path: &EntityPath) {
        let Some(g) = self.generator_at(path).map(|g| g.id) else { return };
        let doc = self.document();
        let Ok(o) = doc.resolve(path) else { return };
        if doc.standing_for(o.component).is_some_and(|(x, _)| x.id == g) {
            self.open_generator_on(path, g);
            return;
        }
        let Some(inner) = doc
            .module(o.component)
            .ok()
            .and_then(|m| m.children().iter().find(|x| doc.standing_for(x.component).is_some_and(|(x, _)| x.id == g)).map(|x| x.id))
        else {
            return;
        };
        let mut inside = path.occurrences.clone();
        inside.push(path.entity);
        self.open_generator_on(&EntityPath::new(inside, inner), g);
    }

    /// A row of the menu clicked: its tool on the node (`edit`), else the node opened.
    pub fn pick_node_menu(&mut self, edit: bool) {
        let Some(menu) = self.node_menu.take() else { return };
        match (edit, menu.generator) {
            // Its generator opened: the part left, the generator open in its stead.
            (true, Some(g)) => {
                let Some(part) = self.open_part_path() else { return };
                self.edit_generator_for(g, &part.part_path());
            }
            (true, None) => self.edit_blend(menu.node),
            // Its source opened, as a composition is (the node, or the generated body).
            (false, _) => self.enter(menu.node),
        }
    }

    /// The generator `generator` opened from the part `path` leads to, whose generated body it
    /// made — on that part, or, its body in the source of another generator (generators chained:
    /// a panel panelled again), on the deepest occurrence on the way standing for one of its keys
    /// (the module standing where its part made was).
    fn edit_generator_for(&mut self, generator: Id, path: &EntityPath) {
        let chain: Vec<Id> = path.chain().collect();
        if let Some(n) = self.standing_on(&chain, generator) {
            self.open_generator_on(&EntityPath::new(chain[..n - 1].to_vec(), chain[n - 1]), generator);
        }
    }

    /// How deep along the occurrences `chain` (from the model) one stands for a key of the
    /// generator `generator`: the deepest standing for it directly (a part made, the module
    /// standing where its part consumed since was), else the deepest through generators made in
    /// place since ([`skraft_model::Document::source_for`]).
    pub(super) fn standing_on(&self, chain: &[Id], generator: Id) -> Option<usize> {
        let doc = self.document();
        let at = |n: usize| doc.resolve(&EntityPath::new(chain[..n - 1].to_vec(), chain[n - 1])).ok();
        let direct = |n: &usize| at(*n).is_some_and(|o| doc.standing_for(o.component).is_some_and(|(g, _)| g.id == generator));
        let through = |n: &usize| at(*n).is_some_and(|o| doc.source_for(o, generator).is_some());
        (1..=chain.len()).rev().find(direct).or_else(|| (1..=chain.len()).rev().find(through))
    }

    /// The generator `generator`, whose key the occurrence `path` stands for (directly, or
    /// through generators made in place since: [`skraft_model::Document::source_for`]), opened
    /// on it, wherever it lies: its context edited, any part, node or generator open left.
    fn open_generator_on(&mut self, path: &EntityPath, generator: Id) {
        if self.generator_edit.is_some() {
            self.leave_generator(false);
        }
        self.node_menu = None;
        self.select_path(path);
        self.edit_generator_of(path.entity, generator);
    }

    /// « Modifier le tranchage » on the occurrence `id` of the active context — a part a generator
    /// made, or the module holding it: « Trancher » started on that generator, its planes as they
    /// are (docs/decisions/0078-generators-parts-made-from-a-source.md).
    pub fn edit_generator(&mut self, id: Id) {
        let doc = self.document();
        let Ok(here) = doc.context_of(&self.context) else { return };
        let Some(o) = doc.module(here).ok().and_then(|m| m.child(id)) else { return };
        let Some(g) = doc.standing_for(o.component).map(|(g, _)| g.id) else { return };
        self.edit_generator_of(id, g);
    }

    /// The generator `generator` opened on the occurrence `id` of the active context, which
    /// stands for one of its keys, directly or through generators made in place since — or, that
    /// one moved aside, on one beside it that was not ([`skraft_model::Document::source_seat`]).
    fn edit_generator_of(&mut self, id: Id, generator: Id) {
        let doc = self.document();
        let id = doc.source_seat(&EntityPath::new(self.context.clone(), id), generator);
        let Ok(here) = doc.context_of(&self.context) else { return };
        let Some(o) = doc.module(here).ok().and_then(|m| m.child(id)) else { return };
        let Some(g) = doc.generator(generator).cloned() else { return };
        let Some(source) = doc.source_for(o, generator) else { return };
        let Ok(to_here) = doc.transform_of(&self.context) else { return };
        // Its source drawn in the stead of that part made, where that part is.
        let edit = crate::tools::GeneratorEdit {
            generator: g.id,
            source: skraft_model::EntityPath::new(self.context.clone(), id),
            source_world: to_here * o.transform * source,
            kind: g.kind.clone(),
        };
        // Its kind's tool.
        let tool = crate::tools::generator_tool(&g.kind);
        self.note(super::journal::Event::Tool(tool), Some(super::journal::Step::Tool(tool)));
        self.generator_edit = Some(edit);
        // The parts made, selected, would be drawn by their marks: let go.
        self.clear_selection();
        self.inside(|e| e.switch_tool(tool));
        self.update_slab_preview();
    }

    /// The generator open left — `apply`: validated (a click off its source, Enter), what it
    /// makes pending applied in one step; else (Esc at its tool's first step) given up —: Select
    /// on, its source hidden again, the parts it made shown.
    pub fn leave_generator(&mut self, apply: bool) {
        let Some(e) = self.generator_edit.clone() else { return };
        let now = self.document().generator(e.generator).map(|g| g.kind.clone());
        let changed = apply && now.as_ref() != Some(&e.kind);
        // What its tool shows it will make (its source in the stead of the part made, the parts it
        // made hidden, what it previews of the new ones): held while the kernel makes them, the
        // old parts never shown meanwhile.
        let shown = changed.then(|| self.tool.preview(&self.cx()).outcome());
        self.generator_edit = None;
        if changed {
            self.run(crate::tools::Command::Apply(skraft_model::Operation::SetGenerator { generator: e.generator, kind: e.kind.clone() }));
            if let (Some(shown), Some(job)) = (shown, self.pending.as_ref().map(|p| p.job)) {
                self.held = Some((job, shown));
                self.held_generator = Some((job, e));
            }
        }
        self.inside(|e| e.switch_tool(ToolKind::Select));
        self.update_slab_preview();
    }

    /// The generator open checked against the document after a change (an undo, a redo): left,
    /// its changes given up, when its generator, or the part made it was opened on standing for
    /// it, is no longer there; else its source placed where that part is now — and, `give_up`,
    /// its pending changes given up, its tool reading the generator as the document has it
    /// (docs/model/generators.md#in-the-editor).
    pub(super) fn settle_generator_edit(&mut self, give_up: bool) {
        let Some(e) = &self.generator_edit else { return };
        let doc = self.document();
        let now = doc.generator(e.generator).and_then(|g| {
            let o = doc.resolve(&e.source).ok()?;
            let world = doc.transform_of(&e.source.occurrences).ok()? * o.transform * doc.source_for(o, g.id)?;
            Some((world, g.kind.clone()))
        });
        let Some((world, kind)) = now else {
            self.leave_generator(false);
            return;
        };
        let Some(e) = self.generator_edit.as_mut() else { return };
        let changed = e.source_world != world || (give_up && e.kind != kind);
        e.source_world = world;
        if give_up {
            e.kind = kind;
        }
        if changed {
            self.update_slab_preview();
        }
    }

    /// Does the generator open hold changes not applied yet: what its tool made of it is no
    /// longer the document's?
    pub fn generator_pending(&self) -> bool {
        self.generator_edit.as_ref().is_some_and(|e| self.document().generator(e.generator).is_some_and(|g| g.kind != e.kind))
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
        if self.in_context_box(px).is_none_or(|hit| hit) {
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
