//! An object's menu, from a navigator row's right click and from one on the object in the view
//! (docs/ui/interface.md#object-menu): « Zoom sélection » (the navigator's), « Masquer » /
//! « Afficher »; « Renommer » (the navigator's: the field its row opens, or two entries where the
//! object has a name of its own); a node's or a generator's ways in (« Modifier le tranchage »,
//! « Éditer la source »: docs/model/generators.md#in-the-editor); « Sortir de… » and the links'
//! entries; then « Grouper » (from
//! two things), « Aplatir », « Dégrouper », « Effacer ». Its commands act on the selection when
//! the object is in it, else on the object alone, chosen first as a click would.

use std::cell::Cell;

use skraft_i18n::t;
use skraft_model::{EntityPath, Id, Operation, Scope};
use skraft_tools::{Editor, MenuTarget};

use crate::commands::Action;
use crate::kit::widgets::MenuEntry;

/// « Renommer » chosen: the navigator's row of `target` opens its field — the own name's
/// (`own`) or the definition's —, in the frames that follow (it may be drawn before the menu).
#[derive(Clone)]
pub(crate) struct RenameRequest {
    pub target: MenuTarget,
    pub own: bool,
    frame: u64,
}

fn rename_key() -> egui::Id {
    egui::Id::unique("object_menu_rename")
}

/// Frames a request waits for its row, then dropped.
const RENAME_WAIT: u64 = 5;

impl RenameRequest {
    /// The request for `target`'s row, taken; none for another row, or one gone stale (its row
    /// no longer drawn).
    pub fn take(ctx: &egui::Context, target: &MenuTarget) -> Option<bool> {
        let r: RenameRequest = ctx.data(|d| d.get_temp(rename_key()))?;
        let now = ctx.cumulative_frame_nr();
        if now > r.frame + RENAME_WAIT {
            ctx.data_mut(|d| d.remove::<RenameRequest>(rename_key()));
            return None;
        }
        if &r.target != target {
            return None;
        }
        ctx.data_mut(|d| d.remove::<RenameRequest>(rename_key()));
        Some(r.own)
    }
}

/// Whether a change to `path` (a part, or a composition of it) reaches the part's other
/// occurrences: the open part's scope, else all.
pub(crate) fn scope_in(editor: &Editor, path: &EntityPath) -> Scope {
    let part_open = editor.open_part_path().is_some_and(|o| o.part_path() == path.part_path());
    if part_open { editor.part_scope() } else { Scope::All }
}

/// Where the menu opens: the view's leaves out what the navigator's row does better
/// (« Zoom sélection », « Renommer »).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    Navigator,
    View,
}

impl Place {
    /// Its entries' handles' prefix.
    fn prefix(self) -> &'static str {
        match self {
            Place::Navigator => "navigator:menu",
            Place::View => "view:menu",
        }
    }
}

/// The menu's entries for `target`, in `ui` (a popup's), each under the handle
/// `<prefix>:<entry>`, a separator between groups. Did one get chosen?
pub(crate) fn entries(ui: &mut egui::Ui, editor: &Editor, target: &MenuTarget, place: Place, actions: &mut Vec<Action>) -> bool {
    let doc = editor.document();
    let in_selection = editor.menu_in_selection(target);
    // What a click would do first, when the object is not in the selection.
    let mut select = (!in_selection).then(|| match target {
        MenuTarget::ComponentOccurrence(p) => Action::SelectPath(p.clone(), false),
        MenuTarget::BodyOccurrence(p, b) => Action::SelectBody(p.clone(), *b, false),
    });
    let (chosen, drawn, parted) = (Cell::new(false), Cell::new(0), Cell::new(0));
    let entry = |ui: &mut egui::Ui, name: &str, label: String| {
        let clicked = MenuEntry::new(label).handle(format!("{}:{name}", place.prefix())).show(ui);
        chosen.set(chosen.get() | clicked);
        drawn.set(drawn.get() + 1);
        clicked
    };
    // A separator, when entries came since the last one.
    let separator = |ui: &mut egui::Ui| {
        if drawn.get() > parted.get() {
            ui.separator();
            parted.set(drawn.get());
        }
    };
    // An entry whose label is laid out (a name in it, weak where automatic).
    let laid_out = |ui: &mut egui::Ui, name: &str, entry: MenuEntry| {
        let clicked = entry.handle(format!("{}:{name}", place.prefix())).show(ui);
        chosen.set(chosen.get() | clicked);
        drawn.set(drawn.get() + 1);
        clicked
    };
    // « Retirer le panneautage », its source back where the part at the path says.
    let remove_generator = |ui: &mut egui::Ui, g: &skraft_model::Generator, at: &EntityPath| {
        let (label, tip) = skraft_tools::generator_remove_entry(doc, g);
        let (generator, at) = (g.id, Some(at.clone()));
        laid_out(ui, "remove_generator", MenuEntry::new(label).tip(tip))
            .then_some(Action::Apply(Operation::RemoveGenerator { generator, at }))
    };
    let navigator = place == Place::Navigator;
    let facts = Facts::of(editor, target);
    let Some(facts) = facts else { return false };

    if navigator && entry(ui, "zoom_selection", t!("menu.view.zoom_selection")) {
        actions.extend(select.take());
        actions.push(Action::Command("view.zoom_selection"));
    }
    // « Masquer » while one of them shows, « Afficher » while one is hidden: both on a mix.
    let occurrences = editor.menu_occurrences(target);
    let hidden = |p: &EntityPath| doc.resolve(p).is_ok_and(|o| o.hidden);
    if occurrences.iter().any(|p| !hidden(p)) && entry(ui, "hide", t!("common.hide")) {
        actions.push(Action::SetHidden(occurrences.clone(), true));
    }
    if occurrences.iter().any(hidden) && entry(ui, "show", t!("common.show")) {
        actions.push(Action::SetHidden(occurrences.clone(), false));
    }

    separator(ui);
    let names = match facts.own_name {
        true => vec![
            (t!("panel.navigator.rename_occurrence"), true, "rename_occurrence"),
            (t!("panel.navigator.rename_definition"), false, "rename"),
        ],
        false => vec![(t!("panel.navigator.rename"), facts.linked, "rename")],
    };
    for (label, own, name) in names.into_iter().filter(|_| navigator) {
        if entry(ui, name, label) {
            let frame = ui.ctx().cumulative_frame_nr();
            ui.data_mut(|d| d.insert_temp(rename_key(), RenameRequest { target: target.clone(), own, frame }));
        }
    }

    // Its ways in: a node's (« Modifier l'arrondi », « Éditer le corps »), a generator's
    // (« Modifier le tranchage », « Éditer la source »), wherever it lies — the only way to a
    // generator whose part made is empty (docs/model/generators.md#in-the-editor).
    match target {
        MenuTarget::ComponentOccurrence(path) => {
            if let Some(g) = editor.generator_at(path) {
                separator(ui);
                if entry(ui, "edit_generator", skraft_tools::generator_edit_label(&g.kind)) {
                    actions.push(Action::EditGenerator(path.clone()));
                }
                actions.extend(remove_generator(ui, g, path));
                // Its source too, through the generated body its part made has (chained: deeper).
                if let Some((container, body)) = editor.source_entry_at(path)
                    && let Some(menu) = editor.node_menu_at(&container, body)
                    && laid_out(ui, "edit_source", crate::workspaces::common::viewport::node_menu::open_entry(ui, &menu))
                {
                    actions.push(Action::EditNode(container, body, false));
                }
            }
        }
        MenuTarget::BodyOccurrence(path, body) => {
            if let Some(menu) = editor.node_menu_at(path, *body) {
                separator(ui);
                if entry(ui, "edit_node", menu.edit.clone()) {
                    actions.push(Action::EditNode(path.clone(), *body, true));
                }
                if let Some(g) = menu.generator.and_then(|g| doc.generator(g)) {
                    actions.extend(remove_generator(ui, g, &path.part_path()));
                }
                if let Some(m) = editor.modifier_removal(path, *body, &facts.bodies, scope_in(editor, path))
                    && laid_out(ui, "remove_modifier", MenuEntry::new(m.label).tip(m.tip).refused(m.refusal))
                {
                    actions.push(Action::Apply(m.op));
                }
                if laid_out(ui, "open_node", crate::workspaces::common::viewport::node_menu::open_entry(ui, &menu)) {
                    actions.push(Action::EditNode(path.clone(), *body, false));
                }
            }
        }
    }

    // Out of its module or composition, and the links' (docs/model/bodies.md#links).
    match target {
        MenuTarget::ComponentOccurrence(_) => {
            // A part a generator made (docs/decisions/0078-generators-parts-made-from-a-source.md):
            // « Détacher », for it and the parts made selected with it.
            if facts.generated {
                separator(ui);
                if entry(ui, "detach", t!("operation.detach")) {
                    let parts: Vec<Id> = match in_selection {
                        true => occurrences
                            .iter()
                            .filter_map(|q| doc.resolve(q).ok().map(|o| o.component))
                            .filter(|c| doc.generator_of(*c).is_some())
                            .collect(),
                        false => vec![facts.part],
                    };
                    let mut parts = parts;
                    parts.dedup();
                    actions.push(Action::Apply(Operation::Detach { parts }));
                }
            }
            // A part shaping others: its links all broken, with those of the sources selected with it.
            if facts.shapes.is_some() {
                separator(ui);
                if entry(ui, "unlink_sources", t!("operation.unlink_sources")) {
                    let sources = match in_selection {
                        true => occurrences.iter().filter_map(|q| shaping(editor, q)).collect(),
                        false => facts.shapes.into_iter().collect(),
                    };
                    actions.push(Action::Apply(Operation::UnlinkSources { sources }));
                }
            }
            if let Some(source) = facts.off {
                separator(ui);
                let ops = [
                    ("reseat", t!("operation.reseat_sources"), Operation::ReseatSources { sources: vec![source] }),
                    ("bring", t!("operation.bring_linked_body"), Operation::BringLinkedBody { source }),
                    ("separate", t!("operation.separate_receivers"), Operation::SeparateReceivers { sources: vec![source] }),
                ];
                for (name, label, op) in ops {
                    if entry(ui, name, label) {
                        actions.push(Action::Apply(op));
                    }
                }
            }
        }
        MenuTarget::BodyOccurrence(path, body) => {
            separator(ui);
            let with = facts.bodies.clone();
            // A generated body never leaves its part (docs/model/generators.md#the-parts-made).
            if !facts.linked && !facts.generated {
                let (label, to) = match path.composition.split_last() {
                    Some((_, up)) => (t!("menu.edit.move_out"), skraft_model::BodiesTo::Level(up.to_vec())),
                    None => (t!("menu.edit.move_out_of_part"), skraft_model::BodiesTo::NewPart(path.occurrences.clone())),
                };
                if entry(ui, "move_out", label) {
                    let scope = scope_in(editor, path);
                    actions.push(Action::Apply(Operation::MoveBodies { from: path.clone(), occurrences: with, to, copy: false, scope }));
                }
            } else if facts.generated {
                // Its part's « Détacher »: its generator told too. Deeper, in a source, no part to detach.
                let made = editor.node_menu_at(path, *body).and_then(|m| m.generator);
                if made.is_some() && made == doc.generator_of(facts.part).map(|(g, _)| g.id) && entry(ui, "detach", t!("operation.detach"))
                {
                    actions.push(Action::Apply(Operation::Detach { parts: vec![facts.part] }));
                }
            } else if path.composition.is_empty() && entry(ui, "unlink", t!("operation.unlink")) {
                actions.push(Action::Apply(Operation::Unlink { part: facts.part, occurrences: vec![*body] }));
            }
        }
    }

    separator(ui);
    if editor.menu_count(target) >= 2 && entry(ui, "group", t!("menu.edit.group")) {
        actions.push(Action::Command("edit.group"));
    }
    if facts.flattens && entry(ui, "flatten", t!("common.flatten")) {
        let op = match target {
            MenuTarget::ComponentOccurrence(path) => {
                let targets: Vec<EntityPath> = match in_selection {
                    true => occurrences.iter().filter(|q| doc.resolve_part(q).is_ok_and(|(_, p, _)| p.has_tree())).cloned().collect(),
                    false => vec![path.clone()],
                };
                let scope = scope_in(editor, path);
                Operation::Batch(targets.into_iter().map(|target| Operation::FlattenPart { target, scope }).collect())
            }
            MenuTarget::BodyOccurrence(path, _) => {
                Operation::FlattenBodies { target: path.clone(), occurrences: facts.bodies.clone(), scope: scope_in(editor, path) }
            }
        };
        actions.push(Action::Apply(op));
    }
    // Refused by the model, greyed with why (docs/model/bodies.md).
    if facts.ungroups && laid_out(ui, "ungroup", MenuEntry::new(t!("menu.edit.ungroup")).refused(facts.ungroup_refusal.clone())) {
        actions.extend(select.take());
        actions.push(Action::Command("edit.ungroup"));
    }
    // In the tree, what goes with a body holding others is said.
    let erase = if navigator && facts.holds { t!("node_menu.erase_branch") } else { t!("menu.edit.erase") };
    if entry(ui, "delete", erase) {
        actions.extend(select.take());
        actions.push(Action::Command("edit.erase"));
    }
    chosen.get()
}

/// The occurrence `path` as a link's source, when it shapes other parts.
fn shaping(editor: &Editor, path: &EntityPath) -> Option<skraft_model::LinkSource> {
    let doc = editor.document();
    let module = doc.context_of(&path.occurrences).ok()?;
    let source = skraft_model::LinkSource { module, occurrence: path.entity };
    editor.link_map().receivers_of(source).map(|_| source)
}

/// What the menu reads of its object.
struct Facts {
    /// It has a name of its own (an occurrence's, a body's): two « Renommer ».
    own_name: bool,
    /// A linked body: only its own name is its, nor can it leave its part.
    linked: bool,
    /// The part (a body's), for « Rompre le lien ».
    part: Id,
    /// The bodies it acts on: the selected siblings when it is selected, else itself.
    bodies: Vec<Id>,
    /// A source off its seat: put back from here.
    off: Option<skraft_model::LinkSource>,
    /// A source shaping other parts: « Rompre les liens ».
    shapes: Option<skraft_model::LinkSource>,
    /// « Aplatir »: a part with a tree, a composition.
    flattens: bool,
    /// « Dégrouper »: a module, a composition.
    ungroups: bool,
    /// A body holding others (a composition, a modifier): erased with them.
    holds: bool,
    /// Why the model refuses to ungroup it (a negative composition sparing material).
    ungroup_refusal: Option<String>,
    /// A part a generator made: « Détacher »; a generated body: never out of its part.
    generated: bool,
}

impl Facts {
    fn of(editor: &Editor, target: &MenuTarget) -> Option<Facts> {
        let doc = editor.document();
        match target {
            MenuTarget::ComponentOccurrence(path) => {
                let o = doc.resolve(path).ok()?;
                let here = doc.context_of(&path.occurrences).unwrap_or(doc.root());
                let off = editor.link_status().is_off(here, o.id).then_some(skraft_model::LinkSource { module: here, occurrence: o.id });
                Some(Facts {
                    own_name: !o.name.is_empty(),
                    linked: false,
                    part: o.component,
                    bodies: Vec::new(),
                    off,
                    shapes: shaping(editor, path),
                    flattens: doc.part(o.component).is_ok_and(|p| p.has_tree()),
                    ungroups: doc.module(o.component).is_ok(),
                    holds: false,
                    ungroup_refusal: None,
                    generated: doc.generator_of(o.component).is_some(),
                })
            }
            MenuTarget::BodyOccurrence(path, body) => {
                let (part, p, _) = doc.resolve_container(path).ok()?;
                let b = p.child(*body)?;
                let def = p.body_of(b);
                let linked = def.source == skraft_model::BodySource::Linked;
                let bodies = match editor.menu_in_selection(target) {
                    true => editor.selection().iter().copied().filter(|id| p.child(*id).is_some()).collect(),
                    false => vec![*body],
                };
                let ungroup_refusal = doc.check_ungroup_bodies(path, &bodies).err().map(|e| e.to_string());
                Some(Facts {
                    own_name: !linked && !b.name.is_empty(),
                    linked,
                    part,
                    bodies,
                    off: None,
                    shapes: None,
                    flattens: def.is_composition(),
                    // A modifier has « Retirer l'arrondi » instead.
                    ungroups: def.is_composition() && def.op().is_none(),
                    holds: def.is_composition(),
                    ungroup_refusal,
                    generated: def.is_generated(),
                })
            }
        }
    }
}

/// The menu open in the view, its top left corner on `at` (the cursor, screen points), kept
/// inside `view` (the kit's `drop_up`): its object drawn hovered, closed by a press elsewhere,
/// Esc (the editor's) or an entry chosen.
pub fn show(ctx: &egui::Context, view: egui::Rect, at: egui::Pos2, editor: &Editor, target: &MenuTarget, actions: &mut Vec<Action>) {
    let shown = crate::kit::widgets::drop_up(ctx, "object_menu", (view, at, egui::Align2::LEFT_TOP), None, |ui| {
        entries(ui, editor, target, Place::View, actions)
    });
    if shown.inner || shown.pressed_off {
        actions.push(Action::CloseObjectMenu);
    }
}
