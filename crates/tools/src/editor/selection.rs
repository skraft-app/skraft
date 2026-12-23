//! Selection and the context being edited: select, enter and leave modules, open and close
//! a part (docs/model/opening-a-part.md), erase, group, ungroup, make a part on its own.

use skraft_i18n::t;
use skraft_model::{EntityPath, GuidePath, Id, Operation, Scope};

use super::{After, Editor};
use crate::ToolKind;
use crate::tools::Command;

impl Editor {
    /// Selects `ids`, entities of the active context: the parts selected at any depth let go.
    pub(super) fn set_selection(&mut self, ids: Vec<Id>) {
        self.deep.clear();
        self.deep_guides.clear();
        self.selection = ids;
    }

    /// Nothing selected, at any depth.
    pub(super) fn clear_selection(&mut self) {
        self.deep.clear();
        self.deep_guides.clear();
        self.selection.clear();
    }

    /// Selects the parts `paths` name, at any depth under the active context (« Parts »,
    /// docs/tools/selection.md): the ids' selection let go.
    pub fn select_paths(&mut self, paths: Vec<EntityPath>) {
        self.select_parts_and_guides(paths, Vec::new());
    }

    /// Selects the parts `paths` and the guides `guides` name, at any depth under the active
    /// context (« Parts », docs/tools/selection.md): the ids' selection let go.
    pub(super) fn select_parts_and_guides(&mut self, paths: Vec<EntityPath>, guides: Vec<GuidePath>) {
        self.selection.clear();
        self.deep = paths;
        self.deep_guides = guides;
    }

    /// The guides selected at any depth (« Parts »), by their paths from the root.
    pub fn deep_guides(&self) -> &[GuidePath] {
        &self.deep_guides
    }

    /// The parts selected at any depth (« Parts »), by their paths from the root; empty
    /// while the selection is the active context's.
    pub fn deep_selection(&self) -> &[EntityPath] {
        &self.deep
    }

    /// Is anything selected, here or at any depth?
    pub fn anything_selected(&self) -> bool {
        !self.selection.is_empty() || !self.deep.is_empty() || !self.deep_guides.is_empty()
    }

    /// Does the selection at any depth go through a module placed more than once (a change
    /// to it reaches the other copies, unless made unique: the scope, docs/tools/selection.md)?
    pub fn deep_shared(&self) -> bool {
        let doc = self.document();
        self.deep.iter().any(|p| doc.shared_along(&p.occurrences))
            || self
                .deep_guides
                .iter()
                .any(|g| doc.component_at(&g.occurrences).is_ok_and(|(c, _)| doc.module(c).is_ok()) && doc.shared_along(&g.occurrences))
    }

    pub fn select(&mut self, ids: Vec<Id>) {
        self.set_selection(ids);
    }

    pub fn select_all(&mut self) {
        if self.open_part.is_none() {
            self.deep.clear();
            self.deep_guides.clear();
        }
        self.selection = self.selectable_here();
    }

    /// What can be selected at the level open (Select all's, the control's `model.context.select`):
    /// the bodies of the part open while its machinings are shown, else the occurrences of the
    /// module edited — not those hidden, unless the hidden are shown —; its guides shown.
    pub fn selectable_here(&self) -> Vec<Id> {
        let mut ids: Vec<Id> = if self.open_part.is_some() {
            self.scene.recipe().filter(|_| self.showing_machinings()).map(|r| r.bodies().map(|t| t.body).collect()).unwrap_or_default()
        } else {
            let show_hidden = self.document().settings().display.show_hidden;
            self.document()
                .module(self.context_definition())
                .map(|a| a.children().iter().filter(|o| show_hidden || !o.hidden).map(|o| o.id).collect())
                .unwrap_or_default()
        };
        ids.extend(self.shown_guides());
        ids
    }

    /// The component guides are drawn in now (docs/tools/tape-measure.md): the open part's, else the
    /// context's.
    pub fn guide_component(&self) -> Id {
        let doc = self.document();
        self.open_part_path().and_then(|p| doc.resolve(&p).ok()).map_or_else(|| self.context_definition(), |o| o.component)
    }

    /// The guides of the active context, while guides are shown.
    pub fn shown_guides(&self) -> Vec<Id> {
        if !self.document().settings().display.guides {
            return Vec::new();
        }
        self.document().component(self.guide_component()).map(|c| c.guides.iter().map(|g| g.id).collect()).unwrap_or_default()
    }

    /// Selects the entity `path` names, editing the context it is in (the navigator's click).
    pub fn select_path(&mut self, path: &EntityPath) {
        if self.document().resolve(path).is_err() {
            return;
        }
        if self.context != path.occurrences || self.open_part.is_some() {
            self.tool.reset();
            self.context = path.occurrences.clone();
            self.open_part = None;
            self.open_composition.clear();
            self.drop_empty_modules(false);
            self.sync_scene();
        }
        if self.document().resolve(path).is_ok() {
            self.set_selection(vec![path.entity]);
        }
    }

    /// The model chosen (the navigator's first row clicked): every module left and the part
    /// closed (its profile's editing with it), nothing selected — the model is, until anything
    /// else is.
    pub fn select_model(&mut self) {
        if !self.context.is_empty() || self.open_part.is_some() {
            self.tool.reset();
            if self.tool.kind() == ToolKind::Profile {
                self.set_tool(ToolKind::Select);
            }
            self.context.clear();
            self.open_part = None;
            self.open_composition.clear();
            self.listed_hover = None;
            self.drop_empty_modules(false);
            self.sync_scene();
        }
        self.clear_selection();
        self.model_selected = true;
        self.chosen = None;
        self.chosen_material = None;
    }

    /// Whether the model is what is chosen (the navigator's first row highlighted, the entity
    /// info showing the model): its row clicked, nothing chosen since.
    pub fn model_chosen(&self) -> bool {
        self.model_selected && self.at_model_level_with_nothing_selected()
    }

    pub(crate) fn at_model_level_with_nothing_selected(&self) -> bool {
        self.context.is_empty() && self.open_part.is_none() && !self.anything_selected()
    }

    /// The navigator's Cmd-click (Ctrl elsewhere) on the occurrence `path` leads to
    /// (docs/ui/interface.md#selecting-in-a-list): in the active context (no part open), taken
    /// out of the selection when selected, else added to it; elsewhere selected alone, as
    /// [`Editor::select_path`] does.
    pub fn toggle_path(&mut self, path: &EntityPath) {
        let here = self.context == path.occurrences && self.open_part.is_none();
        if here && self.selection.contains(&path.entity) {
            self.selection.retain(|id| *id != path.entity);
        } else if here && self.document().resolve(path).is_ok() {
            self.selection.push(path.entity);
        } else {
            self.select_path(path);
        }
    }

    /// The navigator's range of occurrences `paths`, all in one module
    /// (docs/ui/interface.md#selecting-in-a-list): selected in its context, in place of the
    /// selection, or `add`ed to it when that context is the active one.
    pub fn select_path_range(&mut self, paths: &[EntityPath], add: bool) {
        let Some(first) = paths.first() else { return };
        let here = self.context == first.occurrences && self.open_part.is_none();
        if !(here && add) {
            self.select_path(first);
        }
        if self.context != first.occurrences || self.open_part.is_some() {
            return;
        }
        for p in paths.iter().filter(|p| p.occurrences == first.occurrences) {
            if !self.selection.contains(&p.entity) && self.document().resolve(p).is_ok() {
                self.selection.push(p.entity);
            }
        }
    }

    /// The navigator's click on the body `body` of the part — or composition — `path`
    /// leads to (docs/model/bodies.md#compositions): the part, then the composition, opened first when
    /// they are not; the body then selected alone, or with `toggle` (Cmd, Ctrl elsewhere) taken
    /// out of the selection when selected, else added to it.
    pub fn toggle_body(&mut self, path: &EntityPath, body: Id, toggle: bool) {
        if !self.open_container(path, body) {
            return;
        }
        if !toggle {
            self.set_selection(vec![body]);
        } else if self.selection.contains(&body) {
            self.selection.retain(|id| *id != body);
        } else {
            self.selection.push(body);
        }
    }

    /// The navigator's range of bodies `bodies` of the part or composition `path` leads into: opened as
    /// for a click, they are selected in place of the selection, or `add`ed to it.
    pub fn select_body_range(&mut self, path: &EntityPath, bodies: &[Id], add: bool) {
        let Some(first) = bodies.first() else { return };
        let was_open = self.open_part_path() == Some(self.seated(path));
        if !self.open_container(path, *first) {
            return;
        }
        if !(add && was_open) {
            self.set_selection(Vec::new());
        }
        let Ok((_, p, _)) = self.document().resolve_container(path) else { return };
        let bodies: Vec<Id> = bodies.iter().copied().filter(|b| p.child(*b).is_some()).collect();
        for b in bodies {
            if !self.selection.contains(&b) {
                self.selection.push(b);
            }
        }
    }

    /// Edits the profile of the body `body` of the part or composition `path` leads into (the
    /// navigator's « Profil » row): opened as for a click on the body's row, the tool « Profil »
    /// started on it.
    pub fn edit_body_profile(&mut self, path: &EntityPath, body: Id) {
        if self.open_container(path, body) {
            self.run(Command::EditProfile(body));
        }
    }

    /// Opens the part and the composition `path` leads into, if it holds `body`: is it there? A
    /// generator's source, where it lies ([`Editor::seated`]).
    pub(super) fn open_container(&mut self, path: &EntityPath, body: Id) -> bool {
        let Ok((_, p, _)) = self.document().resolve_container(path) else { return false };
        if p.child(body).is_none() {
            return false;
        }
        self.open_level(&self.seated(path));
        true
    }

    /// The part and the composition `path` leads into open, those open before left.
    fn open_level(&mut self, path: &EntityPath) {
        let part = path.part_path();
        if self.open_part_path().map(|p| p.part_path()).as_ref() != Some(&part) {
            self.select_path(&part);
            self.enter(part.entity);
        }
        if self.open_composition != path.composition {
            self.open_composition = path.composition.clone();
            self.tool.reset();
            self.clear_selection();
            self.listed_hover = None;
            self.sync_scene();
        }
    }

    /// Starts the tool of the body node `node`, of the part (or composition) open or open itself
    /// (opened first if it is not), its edges picked as they are: picked again there, they
    /// replace them (docs/tools/rounds.md).
    pub fn edit_blend(&mut self, node: Id) {
        let Some(path) = self.open_part_path() else { return };
        let open = self.open_composition.last() == Some(&node);
        // What holds it: the level open, or the one above when it is open.
        let holder =
            if open { path.part_path().in_composition(self.open_composition[..self.open_composition.len() - 1].to_vec()) } else { path };
        let Ok((_, p, _)) = self.document().resolve_container(&holder) else { return };
        let Some(op) = p.child(node).and_then(|b| p.body_of(b).op()) else { return };
        let kind = match op {
            skraft_model::kernel::names::NodeOp::Blend(b) => match b.kind {
                skraft_model::kernel::names::Blend::Round => ToolKind::Round,
                skraft_model::kernel::names::Blend::Chamfer => ToolKind::Chamfer,
            },
            skraft_model::kernel::names::NodeOp::Taper(_) => ToolKind::Taper,
        };
        if !open {
            self.enter(node);
        }
        if self.open_composition.last() == Some(&node) {
            self.set_tool(kind);
        }
    }

    /// Edits the module the occurrence `id` of the active context places, or opens the part
    /// it places.
    pub fn enter(&mut self, id: Id) {
        // In an open part: a composition of its bodies opened (docs/model/bodies.md#compositions).
        if self.open_part.is_some() {
            let Some(path) = self.open_part_path() else { return };
            let Ok((_, p, _)) = self.document().resolve_container(&path) else { return };
            // A composition, or a generated body: its generator's source (docs/decisions/0078).
            let opens = |b: &skraft_model::BodyOccurrence| {
                p.body_of(b).is_composition() || p.body_of(b).source == skraft_model::BodySource::Generated
            };
            if !p.child(id).is_some_and(opens) {
                return;
            }
            let mut composition = path.composition.clone();
            composition.push(id);
            self.open_level(&self.seated(&path.part_path().in_composition(composition)));
            return;
        }
        let doc = self.document();
        let ctx = self.context_definition();
        let is_part = doc.module(ctx).ok().and_then(|a| a.child(id)).is_some_and(|o| doc.part(o.component).is_ok());
        if doc.is_module_occurrence(ctx, id) {
            self.context.push(id);
        } else if is_part {
            self.open_part = Some(id);
            self.part_scope = skraft_model::Scope::All;
        } else {
            return;
        }
        self.tool.reset();
        self.clear_selection();
        self.listed_hover = None;
        self.sync_scene();
        // A tool taking whole parts has nothing to take among bodies: Select instead.
        if self.open_part.is_some() && self.tool.kind().whole_parts() {
            self.set_tool(ToolKind::Select);
        }
    }

    /// Leaves the body open, else closes the composition or part open, else goes back to the parent
    /// context; nothing selected, as entering selects nothing
    /// (docs/model/opening-a-part.md#opening-and-closing).
    pub fn exit(&mut self) {
        // A body open first (docs/model/bodies.md#edit-levels).
        if self.leave_body() {
            return;
        }
        let left = match self.open_composition.pop() {
            Some(id) => Some(id),
            None => self.open_part.take().or_else(|| self.context.pop()),
        };
        if left.is_some() {
            self.tool.reset();
            // The profile's editing goes with the part (docs/tools/prism.md, step 3).
            if self.tool.kind() == ToolKind::Profile {
                self.set_tool(ToolKind::Select);
            }
            self.clear_selection();
            self.listed_hover = None;
            self.drop_empty_modules(false);
            self.sync_scene();
        }
    }

    pub fn delete_selection(&mut self) {
        if (!self.deep.is_empty() || !self.deep_guides.is_empty()) && !self.busy() {
            let paths = std::mem::take(&mut self.deep);
            let guides = std::mem::take(&mut self.deep_guides);
            let op = self.cx().erase_deep(&paths, &guides);
            let _ = self.start(op, After::Nothing, false);
            return;
        }
        if self.selection.is_empty() || self.busy() {
            return;
        }
        let entities = std::mem::take(&mut self.selection);
        self.erase(entities);
    }

    /// Erases entities of the active context: occurrences and guides, or, in an open part,
    /// its machinings and guides.
    fn erase(&mut self, entities: Vec<Id>) {
        let op = self.cx().erase(entities);
        let _ = self.start(op, After::Nothing, false);
    }

    /// Hides the occurrence `path` names, or shows it again (the navigator's eye).
    pub fn set_hidden(&mut self, path: &EntityPath, hidden: bool) {
        self.set_hidden_all(std::slice::from_ref(path), hidden);
    }

    /// Hides the occurrences `paths` name, or shows them again, in one operation (an object's
    /// menu on the selection). Hidden, each leaves the selection, unless the hidden are shown —
    /// with what is selected under it at any depth (« Parts »), unless it is on the way to the
    /// context edited (shown then).
    pub fn set_hidden_all(&mut self, paths: &[EntityPath], hidden: bool) {
        if self.busy() || paths.is_empty() {
            return;
        }
        // One `SetHidden` per module they lie in, in the order first met.
        let mut by_context: Vec<(Id, Vec<Id>)> = Vec::new();
        for path in paths {
            let Ok(context) = self.document().context_of(&path.occurrences) else { return };
            match by_context.iter_mut().find(|(c, _)| *c == context) {
                Some((_, entities)) => entities.push(path.entity),
                None => by_context.push((context, vec![path.entity])),
            }
        }
        let mut ops: Vec<Operation> =
            by_context.into_iter().map(|(context, entities)| Operation::SetHidden { context, entities, hidden }).collect();
        let op = if ops.len() == 1 { ops.remove(0) } else { Operation::Batch(ops) };
        if self.start(op, After::Nothing, false).is_err() || !hidden || self.document().settings().display.show_hidden {
            return;
        }
        for path in paths {
            if self.context == path.occurrences {
                self.selection.retain(|id| *id != path.entity);
            }
            let gone: Vec<Id> = path.chain().collect();
            if !self.context.starts_with(&gone) {
                self.deep.retain(|p| p != path && !p.occurrences.starts_with(&gone));
                self.deep_guides.retain(|g| !g.occurrences.starts_with(&gone));
            }
        }
    }

    /// Shows every occurrence hidden (View › Show all).
    pub fn show_all(&mut self) {
        if self.busy() {
            return;
        }
        let _ = self.start(Operation::ShowAll, After::Nothing, false);
    }

    /// Is anything hidden, anywhere in the model? Worked out once per revision.
    pub fn has_hidden(&self) -> bool {
        let revision = self.history.revision();
        if let Some((r, any)) = self.has_hidden.get()
            && r == revision
        {
            return any;
        }
        let doc = self.document();
        let modules = doc.components().filter_map(|c| c.as_module()).chain([doc.root_module()]);
        let any = modules.flat_map(|a| a.children()).any(|o| o.hidden);
        self.has_hidden.set(Some((revision, any)));
        any
    }

    /// Erases every guide of the active context and under it, shown or not (Edit › Delete
    /// guides, docs/tools/tape-measure.md#guides-in-the-document), in one step.
    pub fn delete_guides(&mut self) {
        if self.busy() {
            return;
        }
        let (guides, op, here) = {
            let cx = self.cx();
            let guides = cx.guides_under();
            let op = cx.erase_guides(&guides);
            (guides, op, cx.guide_path())
        };
        if guides.is_empty() {
            self.notify(super::NoticeKind::Error, t!("status.no_guides"), None);
            return;
        }
        let own: Vec<Id> = guides.iter().filter(|g| g.occurrences == here).map(|g| g.guide).collect();
        self.selection.retain(|id| !own.contains(id));
        let _ = self.start(op, After::Nothing, false);
    }

    /// Are there guides in the active context or under it (« Supprimer les guides » greyed
    /// without)?
    pub fn has_guides_under(&self) -> bool {
        self.document().has_guides_under(&self.cx().guide_path())
    }

    /// Puts the selection in a new module; in an open part, groups its bodies selected.
    pub fn group(&mut self) {
        if self.busy() {
            return;
        }
        if self.open_part.is_some() {
            return self.group_bodies();
        }
        if self.selection.is_empty() && (!self.deep.is_empty() || !self.deep_guides.is_empty()) {
            return self.group_deep();
        }
        if self.selection.is_empty() {
            self.notify(super::NoticeKind::Error, t!("status.nothing_to_group"), None);
            return;
        }
        let op = Operation::Group { context: self.context_definition(), entities: self.selection.clone(), name: None };
        let _ = self.start(op, After::SelectNamed, false);
    }

    /// « Grouper » under « Pièces » (docs/tools/selection.md): the parts (and guides)
    /// selected at any depth, all in one module, put in a new one there; else refused, told.
    fn group_deep(&mut self) {
        let crate::tools::Moved::Deep { mut groups, unique } = self.cx().moved_deep(&self.deep, &self.deep_guides) else { return };
        let one = groups.len() == 1 && groups[0].part.is_none();
        let Some(g) = groups.pop().filter(|_| one) else {
            self.notify(super::NoticeKind::Error, t!("status.group_one_module"), None);
            return;
        };
        let make = Operation::Group { context: Id(0), entities: g.entities, name: None };
        let _ = self.start(Operation::At { parent: g.parent, unique, op: Box::new(make) }, After::SelectNamed, false);
    }

    /// The selected occurrences of modules, in the active context.
    pub(super) fn selected_modules(&self) -> Vec<Id> {
        let ctx = self.context_definition();
        self.selection.iter().copied().filter(|id| self.document().is_module_occurrence(ctx, *id)).collect()
    }

    /// The modules selected at any depth (« Parts », from the tree drop-up).
    fn deep_modules(&self) -> Vec<EntityPath> {
        let doc = self.document();
        self.deep.iter().filter(|p| doc.resolve(p).is_ok_and(|o| doc.module(o.component).is_ok())).cloned().collect()
    }

    /// Can the selection be ungrouped: a module among it, here or at any depth, or, in an
    /// open part, a composition, none the model refuses ([`Self::ungroup_refusal`])?
    pub fn can_ungroup(&self) -> bool {
        if self.open_part.is_none() {
            return !self.selected_modules().is_empty() || !self.deep_modules().is_empty();
        }
        let Some((target, bodies)) = self.selected_bodies() else { return false };
        let Ok((_, p, _)) = self.document().resolve_container(&target) else { return false };
        bodies.iter().any(|id| p.child(*id).is_some_and(|b| p.body_of(b).is_composition())) && self.ungroup_refusal().is_none()
    }

    /// Why the compositions selected in the open part cannot be ungrouped, if so: said on the
    /// greyed command (a negative composition sparing material, docs/model/bodies.md).
    pub fn ungroup_refusal(&self) -> Option<String> {
        self.open_part?;
        let (target, bodies) = self.selected_bodies()?;
        self.document().check_ungroup_bodies(&target, &bodies).err().map(|e| e.to_string())
    }

    /// « Dégrouper », by what is selected: the modules put in their context; in an open part,
    /// its compositions undone, what they held then selected.
    pub fn ungroup(&mut self) {
        if self.busy() {
            return;
        }
        if self.open_part.is_some() {
            let Some((target, bodies)) = self.selected_bodies().filter(|(_, b)| !b.is_empty()) else { return };
            let _ = self.start(Operation::UngroupBodies { target, occurrences: bodies, scope: self.part_scope }, After::Select, false);
            return;
        }
        if !self.deep.is_empty() {
            return self.ungroup_deep();
        }
        let context = self.context_definition();
        self.collected.clear();
        for occurrence in self.selected_modules() {
            self.queue.push_back((Operation::Ungroup { context, occurrence }, After::Collect));
        }
        self.pump();
    }

    /// « Dégrouper » under « Pièces » (docs/tools/selection.md): the modules selected, each at
    /// its parent, in one step; what they held then selected by its paths.
    fn ungroup_deep(&mut self) {
        let mut paths = self.deep_modules();
        let doc = self.document();
        let unique = self.part_scope == Scope::This && paths.iter().any(|p| doc.shared_along(&p.occurrences));
        // The deepest first: a module ungrouped takes those inside it out of their paths.
        paths.sort_by_key(|p| std::cmp::Reverse(p.occurrences.len()));
        // Reached through two copies of a parent changed for all: once.
        let mut seen = Vec::new();
        let ops: Vec<Operation> = paths
            .into_iter()
            .filter(|p| {
                let key = (doc.context_of(&p.occurrences).ok(), p.entity);
                let first = unique || !seen.contains(&key);
                seen.push(key);
                first
            })
            .map(|p| {
                let op = Operation::Ungroup { context: Id(0), occurrence: p.entity };
                Operation::At { parent: p.occurrences, unique, op: Box::new(op) }
            })
            .collect();
        if !ops.is_empty() {
            self.queue.push_back((Operation::Batch(ops), After::SelectDeep));
            self.pump();
        }
    }

    /// The bodies selected in the open part, with its path.
    pub(super) fn selected_bodies(&self) -> Option<(EntityPath, Vec<Id>)> {
        let target = self.open_part_path()?;
        let (_, p, _) = self.document().resolve_container(&target).ok()?;
        let bodies: Vec<Id> = self.selection.iter().copied().filter(|id| p.child(*id).is_some()).collect();
        Some((target, bodies))
    }

    /// Can the selection be grouped: bodies of the open part (docs/model/bodies.md#compositions)?
    pub fn can_group_bodies(&self) -> bool {
        self.selected_bodies().is_some_and(|(_, b)| !b.is_empty())
    }

    /// Groups the bodies selected in the open part; the composition then selected.
    pub fn group_bodies(&mut self) {
        if self.busy() {
            return;
        }
        let Some((target, bodies)) = self.selected_bodies().filter(|(_, b)| !b.is_empty()) else {
            self.notify(super::NoticeKind::Error, t!("status.nothing_to_group"), None);
            return;
        };
        let _ = self.start(Operation::GroupBodies { target, occurrences: bodies, scope: self.part_scope }, After::SelectNamed, false);
    }

    /// Can the bodies selected go one level up: bodies selected in the open part or composition
    /// (decision 0044)?
    pub fn can_move_out(&self) -> bool {
        self.selected_bodies().is_some_and(|(_, b)| !b.is_empty())
    }

    /// « Sortir de la composition »: the bodies selected one level up — out of the composition or node open,
    /// into its parent; at the part's root, out of the part, a new part beside it (decision
    /// 0044, docs/model/bodies.md#moving-bodies) —; that level then open, what moved selected.
    pub fn move_out(&mut self) {
        if self.busy() {
            return;
        }
        let Some((from, bodies)) = self.selected_bodies().filter(|(_, b)| !b.is_empty()) else { return };
        let to = match self.open_composition.split_last() {
            Some((_, up)) => skraft_model::BodiesTo::Level(up.to_vec()),
            None => skraft_model::BodiesTo::NewPart(from.occurrences.clone()),
        };
        let op = Operation::MoveBodies { from, occurrences: bodies, to, copy: false, scope: self.part_scope };
        let Ok(done) = self.start(op, After::Select, false) else { return };
        // Up a level (that selects the level left); what moved selected there, once it lands
        // — now, when the operation is done already.
        self.exit();
        if let Some(outcome) = done {
            let moved = if outcome.created.is_empty() { outcome.body_occurrences } else { outcome.created };
            self.set_selection(moved);
        }
    }

    /// Can the selection be made unique: something selected, here or at any depth?
    pub fn can_make_unique(&self) -> bool {
        !self.selection.is_empty() || !self.deep.is_empty()
    }

    pub fn make_unique(&mut self) {
        if self.busy() {
            return;
        }
        self.made_unique.clear();
        // In an open part: its occurrences selected, each given its own body (docs/model/bodies.md).
        if let Some(target) = self.open_part_path() {
            let Ok((_, p, _)) = self.document().resolve_container(&target) else { return };
            let bodies: Vec<Id> = self.selection.iter().copied().filter(|id| p.child(*id).is_some()).collect();
            if !bodies.is_empty() {
                let op = Operation::MakeBodiesUnique { target, occurrences: bodies, scope: self.part_scope };
                self.queue.push_back((op, After::Unique));
                self.pump();
            }
            return;
        }
        // Under « Pièces »: each part on its own, the modules along its path made unique
        // first, in one step (docs/tools/selection.md).
        if !self.deep.is_empty() {
            let ops = self
                .deep
                .iter()
                .map(|p| {
                    let op = Operation::MakeUnique { context: Id(0), occurrence: p.entity };
                    Operation::At { parent: p.occurrences.clone(), unique: true, op: Box::new(op) }
                })
                .collect();
            self.queue.push_back((Operation::Batch(ops), After::Unique));
            self.pump();
            return;
        }
        let context = self.context_definition();
        let Ok(a) = self.document().module(context) else { return };
        let occurrences: Vec<Id> = self.selection.iter().copied().filter(|id| a.child(*id).is_some()).collect();
        for occurrence in occurrences {
            self.queue.push_back((Operation::MakeUnique { context, occurrence }, After::Unique));
        }
        self.pump();
    }
}
