//! The entity info of what is selected in the model (docs/ui/interface.md#entity-info).

use super::*;
use crate::kit::widgets::{card_subhead, joined_fields, joined_least};
use crate::workspaces::common::object_menu;

/// A name, in a [`framed_field`] applied by a click away too. `width` is fixed by the caller:
/// an infinite one would widen the side panel at every relayout.
pub(crate) fn text_field(ui: &mut egui::Ui, key: (Id, u8), current: &str, width: f32) -> Option<String> {
    name_field(ui, key, current, width, false)
}

/// A [`text_field`], its text emptied applying too when `empty` (to clear a name).
fn name_field(ui: &mut egui::Ui, key: (Id, u8), current: &str, width: f32, empty: bool) -> Option<String> {
    let field = Field { empty_applies: empty, ..Field::text(width) };
    // The ui's id: the caller's, salted by its document, keeps fields of documents apart.
    let id = ui.make_persistent_id(("info_field", key));
    framed_field(ui, id, current, current, field)
}

/// The least width of a field beside another (points).
pub(crate) const PAIR_LEAST: f32 = 110.0;
/// The least width of a count beside the others (points).
const COUNT_LEAST: f32 = 60.0;

/// What is selected: an occurrence (a part, a module), a guide; a part open, a body or a
/// composition of its bodies, in it or in the composition open (docs/model/bodies.md) — nothing shown for the part itself,
/// the selection empty.
pub fn info(ui: &mut egui::Ui, editor: &Editor, name: &str, actions: &mut Vec<Action>) {
    card_form(ui);
    let doc = editor.document();
    let units = &doc.settings().units;
    // A component chosen in the library, its occurrence carried at the cursor too
    // (docs/ui/components-library.md#managing).
    if let Some(c) = editor.chosen_component() {
        return component_info(ui, editor, c, actions);
    }
    // A material chosen in its card, over the selection it keeps (docs/ui/catalog.md).
    if let Some(m) = editor.chosen_material() {
        return material_info(ui, doc, m, actions);
    }
    // A part or a guide of a module selected at any depth (« Parts », docs/tools/selection.md):
    // shown as in its own module; several, or a part's guide, counted.
    let (context, sel) = match (editor.deep_selection(), editor.deep_guides()) {
        ([], []) => (editor.context_definition(), editor.selection().to_vec()),
        ([p], []) => match doc.context_of(&p.occurrences) {
            Ok(c) => (c, vec![p.entity]),
            Err(_) => return,
        },
        ([], [g]) if let Ok(c) = doc.context_of(&g.occurrences) => (c, vec![g.guide]),
        (parts, guides) => {
            ui.label(tp!("panel.entity_info.selected", parts.len() + guides.len()));
            return;
        }
    };
    let sel = sel.as_slice();
    let Ok(asm) = doc.module(context) else { return };
    if let Some(open) = editor.open_part().and_then(|id| asm.child(id)) {
        let Some((part, p, _)) = editor.open_part_path().and_then(|path| doc.resolve_container(&path).ok()) else { return };
        // A body's profile edited: it is what is chosen (the navigator's « Profil » row).
        let edited = editor.profile_body().and_then(|id| p.children.iter().position(|b| b.id == id));
        match sel {
            [] => match edited {
                Some(k) => profile_info(ui, &p, k),
                None => {
                    ui.weak(t!("panel.entity_info.no_selection"));
                }
            },
            [id] => {
                if let Some(k) = p.children.iter().position(|b| b.id == *id) {
                    body_info(ui, editor, part, &p, k, actions);
                } else if let Some(g) = doc.component(open.component).ok().and_then(|c| c.guide(*id)) {
                    guide_info(ui, doc, open.component, g, actions);
                }
            }
            many => {
                ui.label(tp!("panel.entity_info.selected", many.len()));
            }
        }
        return;
    }
    match sel {
        [] => {
            if editor.model_chosen() {
                model_info(ui, doc, name, actions);
            } else if editor.context().is_empty() {
                ui.weak(t!("panel.entity_info.no_selection"));
            } else {
                let name = doc.component(context).map(|c| c.name.as_str()).unwrap_or("?");
                ui.label(t!("panel.entity_info.editing", name = name));
                ui.weak(t!("panel.entity_info.editing_exit"));
            }
        }
        [id] if doc.component(context).is_ok_and(|c| c.guide(*id).is_some()) => {
            let Some(g) = doc.component(context).ok().and_then(|c| c.guide(*id)) else { return };
            guide_info(ui, doc, context, g, actions);
        }
        [id] => {
            let Some(o) = asm.child(*id) else { return };
            let Ok(c) = doc.component(o.component) else { return };
            // Painted on this occurrence's part, every copy of it showing it
            // (docs/render/look.md#palette-and-materials).
            let paint = |layer, material| Operation::PaintParts {
                targets: vec![EntityPath::new(editor.context().to_vec(), o.id)],
                layer,
                material,
                scope: Scope::All,
            };
            component_rows(ui, editor, c, paint, actions);
            props::section(ui, doc, &PropTarget::Component(c.id), t!("panel.properties.title"), actions);
            size_row(ui, editor, c);
            occurrence_head(ui);
            card_label(ui, t!("panel.entity_info.occurrence_name"));
            // Emptied, cleared: the occurrence shown by its component's name alone.
            let width = ui.available_width();
            if let Some(name) = name_field(ui, (o.id, 0), &o.name, width, true) {
                actions.push(Action::apply(Operation::RenameComponentOccurrence { context, occurrence: o.id, name }));
            }
            card_label(ui, t!("panel.entity_info.position"));
            // Each after its axis' letter, in its colour. Typed like in the measurements
            // box: `@+19`, `600-2*19`, `2cm`; shown as everywhere (`~ 12` when rounded),
            // edited to the micron.
            let mut t = o.transform.translation;
            let before = t;
            // Their « × »: back to 0.
            let zero = units.exact(0.0);
            let axes = [("X", skraft_theme::AXIS_X), ("Y", skraft_theme::AXIS_Y), ("Z", skraft_theme::AXIS_Z)];
            let least = joined_least(ui, t.to_array().map(|v| units.format(v)));
            joined_fields::<3>(ui, least, |ui, k, width| {
                let (letter, axis) = axes[k];
                let v = t[k];
                let addon = Addon::Letter(letter, crate::kit::style::color(axis));
                let f = Field::joined(width, addon, &zero);
                let id = ui.make_persistent_id(("info_position", o.id, k));
                if let Some(text) = framed_field(ui, id, &units.format(v), &units.exact(v), f)
                    && let Ok(mm) = measure::coordinate(&text, units, v)
                {
                    t[k] = mm;
                }
            });
            if t != before {
                actions.push(Action::apply(Operation::Transform {
                    context,
                    entities: vec![o.id],
                    transform: DAffine3::from_translation(t - before),
                }));
            }
            let occurrence = PropTarget::ComponentOccurrence { context, occurrence: o.id };
            props::section(ui, doc, &occurrence, t!("panel.properties.title"), actions);
        }
        many => {
            ui.label(tp!("panel.entity_info.selected", many.len()));
        }
    }
}

/// Between what every copy of a component or a body shares, its properties too (above), and what
/// the occurrence selected has of its own (below).
fn occurrence_head(ui: &mut egui::Ui) {
    card_divider(ui);
    // No icon: the navigator gives the occurrence its component's, which the head above has.
    card_subhead(ui, t!("panel.entity_info.occurrence"));
}

/// A part's or a module's rows: what it is, a part's dimensions, « Modifier… » (its box, the
/// rest of it: docs/decisions/0069-resource-editors-in-modal-boxes.md); its name, a part's
/// material, its source, a part's finish. `paint` is the operation a material picked applies (on
/// an occurrence's part, on a library's).
fn component_rows(
    ui: &mut egui::Ui,
    editor: &Editor,
    c: &skraft_model::Component,
    paint: impl Fn(Family, Option<Id>) -> Operation,
    actions: &mut Vec<Action>,
) {
    let doc = editor.document();
    let kind = if c.is_part() { t!("panel.entity_info.type_part") } else { t!("panel.entity_info.type_module") };
    let mut head = CardHead::new(component_icon(c.is_part()), kind);
    // In the part's own axes: length, width, thickness as the part lies; the final shape's exact
    // box, once the kernel has given it (docs/model/bodies.md). None for a part in several
    // pieces, or empty: an error to correct.
    if let ComponentKind::Part(p) = &c.kind {
        if let Some(error) = pieces_error(p.pieces()) {
            head = head.error(ui, error);
        } else if let Some((lo, hi)) = editor.scene().bounds_of(p.shape()) {
            head = head.detail(doc.settings().units.size3(hi - lo), t!("panel.entity_info.dimensions"));
        }
    }
    // Counted as the library's: what is over the occurrence's own changes them all.
    if let Some(&n) = doc.counts_in_model().get(&c.id).filter(|n| **n > 1) {
        head = head.under(tp!("panel.components.count_tip", n as usize));
    }
    if head.edit(format!("{}…", t!("panel.entity_info.edit")), "", "info:component_edit").show(ui) {
        actions.push(Action::EditComponent(c.id));
    }
    let width = ui.available_width();
    card_label(ui, t!("panel.entity_info.name"));
    if let Some(name) = text_field(ui, (c.id, 1), &c.name, width) {
        actions.push(Action::apply(Operation::RenameComponent { component: c.id, name }));
    }
    let ComponentKind::Part(p) = &c.kind else { return source_row(ui, c, width, actions) };
    card_label(ui, t!("panel.entity_info.material"));
    let on_part = |m: &skraft_model::Material| m.family() == Family::Material;
    if let Some(m) = material_choice(ui, doc, ("part_material", c.id), p.material, width, on_part, t!("panel.materials.none_material")) {
        actions.push(Action::apply(paint(Family::Material, m)));
    }
    card_abreast::<2>(ui, PAIR_LEAST, |ui, k, width| {
        if k == 0 {
            return source_row(ui, c, width, actions);
        }
        card_label(ui, t!("panel.entity_info.finish"));
        let seen = |m: &skraft_model::Material| m.family() == Family::Finish;
        if let Some(m) = material_choice(ui, doc, ("part_finish", c.id), p.finish, width, seen, t!("panel.materials.none")) {
            actions.push(Action::apply(paint(Family::Finish, m)));
        }
    });
}

/// A part's or a module's volume, and its mass when the materials give their density: measured in
/// the background (docs/model/kernel.md#measures), a dash until then. Last of what the
/// definition says, as nothing of it is edited. Nothing of an empty one.
fn size_row(ui: &mut egui::Ui, editor: &Editor, c: &skraft_model::Component) {
    let size = editor.component_size(c.id);
    if size.empty {
        return;
    }
    let row = |ui: &mut egui::Ui, label: String, text: Option<String>, width: f32| {
        card_label(ui, label);
        cut_label(ui, text.unwrap_or_else(|| "–".to_owned()), width);
    };
    let volume = size.volume.map(|v| editor.document().settings().units.volume(v));
    if !size.weighs {
        let width = ui.available_width();
        return row(ui, t!("panel.entity_info.volume"), volume, width);
    }
    card_abreast::<2>(ui, PAIR_LEAST, |ui, k, width| match k {
        0 => row(ui, t!("panel.entity_info.volume"), volume.clone(), width),
        _ => row(ui, t!("panel.entity_info.mass"), size.mass.map(skraft_model::mass), width),
    });
}

/// A source's name: in the entity info, the component dialog, a navigator row's mark's tip.
pub(crate) fn source_label(s: Source) -> String {
    match s {
        Source::Made => t!("panel.entity_info.source_made"),
        Source::Bought => t!("panel.entity_info.source_bought"),
        Source::Existing => t!("panel.entity_info.source_existing"),
    }
}

/// Where a part or a module comes from, chosen: what the parts list counts of it
/// (docs/ui/parts-list.md#rows).
fn source_row(ui: &mut egui::Ui, c: &skraft_model::Component, width: f32, actions: &mut Vec<Action>) {
    card_label(ui, t!("panel.entity_info.source"));
    let labels = Source::ALL.map(source_label);
    let current = source_label(c.source);
    let id = ui.make_persistent_id(("info_source", c.id));
    let picked = ui.scope(|ui| crate::kit::widgets::choice_field(ui, id, Some(&current), &labels, width)).inner;
    if let Some(k) = picked.and_then(|p| labels.iter().position(|l| *l == p))
        && Source::ALL[k] != c.source
    {
        actions.push(Action::apply(Operation::SetSource { component: c.id, source: Source::ALL[k] }));
    }
}

/// A component chosen in the library (docs/ui/components-library.md#managing): its nature, its name
/// (edited there), its source, a part's material and finish (edited there too), its dimensions.
fn component_info(ui: &mut egui::Ui, editor: &Editor, id: Id, actions: &mut Vec<Action>) {
    let doc = editor.document();
    let Ok(c) = doc.component(id) else { return };
    // The part's own, placed or not: every occurrence of it shows them.
    let paint = |layer, material| Operation::PaintPart { part: c.id, layer, material };
    component_rows(ui, editor, c, paint, actions);
    size_row(ui, editor, c);
}

/// The model, chosen (the navigator's first row clicked): its name (`name`, its file's), its
/// parts and modules as placed, its materials; its properties and the definitions of all
/// (docs/model/properties.md).
fn model_info(ui: &mut egui::Ui, doc: &Document, name: &str, actions: &mut Vec<Action>) {
    let (parts, modules) = placed_counts(doc, doc.root(), &mut FastMap::default(), 0);
    CardHead::new(icons::MODEL, t!("panel.entity_info.type_model")).detail(name, t!("panel.entity_info.name")).show(ui);
    let counts = [
        (t!("panel.entity_info.parts"), parts),
        (t!("panel.entity_info.modules"), modules),
        (t!("panel.entity_info.materials"), doc.materials().count()),
    ];
    card_abreast::<3>(ui, COUNT_LEAST, |ui, k, _| {
        card_label(ui, &counts[k].0);
        ui.label(counts[k].1.to_string());
    });
    props::section(ui, doc, &PropTarget::Component(doc.root()), t!("panel.properties.title"), actions);
    props::definitions(ui, doc, actions);
}

/// How many parts and modules `module` places, one per occurrence at any depth; each
/// definition walked once (`memo`), so a model of many copies costs its definitions, not its
/// placements.
fn placed_counts(doc: &Document, module: Id, memo: &mut FastMap<Id, (usize, usize)>, depth: usize) -> (usize, usize) {
    if let Some(&counts) = memo.get(&module) {
        return counts;
    }
    let Ok(a) = doc.module(module) else { return (0, 0) };
    if depth > skraft_model::MAX_DEPTH {
        return (0, 0);
    }
    let mut counts = (0, 0);
    for o in a.children() {
        if doc.part(o.component).is_ok() {
            counts.0 += 1;
        } else if doc.module(o.component).is_ok() {
            let (parts, modules) = placed_counts(doc, o.component, memo, depth + 1);
            counts.0 += parts;
            counts.1 += modules + 1;
        }
    }
    memo.insert(module, counts);
    counts
}

/// What is wrong with a part of `pieces` lumps of material, if anything: a part is one piece,
/// in several or none (empty, docs/model/bodies.md#empty-parts) an error to correct.
fn pieces_error(pieces: usize) -> Option<String> {
    match pieces {
        0 => Some(t!("panel.entity_info.empty")),
        1 => None,
        _ => Some(t!("panel.entity_info.pieces", count = pieces)),
    }
}

/// A guide of `component`: its shape (a circle's radius), its properties.
fn guide_info(ui: &mut egui::Ui, doc: &Document, component: Id, g: &skraft_model::Guide, actions: &mut Vec<Action>) {
    let units = &doc.settings().units;
    let shape = match g.shape {
        GuideShape::Line { .. } => t!("panel.entity_info.guide_line"),
        GuideShape::Circle { radius, .. } => t!("panel.entity_info.guide_circle", radius = units.format(radius)),
        GuideShape::Point { .. } => t!("panel.entity_info.guide_point"),
    };
    CardHead::new(icons::GUIDES, t!("panel.entity_info.type_guide")).detail(shape, t!("panel.entity_info.shape")).show(ui);
    props::section(ui, doc, &PropTarget::Guide { component, guide: g.id }, t!("panel.properties.title"), actions);
}

/// The profile of the body `k` of `p` (the open part, or the composition open in it), being edited:
/// its body, how it is swept, its corners.
fn profile_info(ui: &mut egui::Ui, p: &skraft_model::Part, k: usize) {
    let b = &p.children[k];
    let Some(profile) = p.profile_of(b) else { return };
    CardHead::new(icons::PROFILE, t!("panel.entity_info.type_profile")).show(ui);
    card_abreast::<2>(ui, PAIR_LEAST, |ui, k, width| {
        if k == 0 {
            card_label(ui, t!("panel.entity_info.body"));
            cut_label(ui, body_label(p, b), width);
        } else {
            card_label(ui, t!("panel.entity_info.corners"));
            cut_label(ui, profile.profile.len().to_string(), width);
        }
    });
}

/// The occurrence `k` of `p` (the open part, or the composition open in it, docs/model/bodies.md): a body or a composition, its
/// name as the navigator gives it — its body's, edited here —, blank or machining (its
/// sign, chosen here or in the navigator), failed or not, its solid's size, how many occurrences share its
/// body.
fn body_info(ui: &mut egui::Ui, editor: &Editor, part: Id, p: &skraft_model::Part, k: usize, actions: &mut Vec<Action>) {
    let units = &editor.document().settings().units;
    let b = &p.children[k];
    let def = p.body_of(b);
    let kind = match def.nature() {
        Nature::Round => t!("default_name.round"),
        Nature::Chamfer => t!("default_name.chamfer"),
        Nature::Taper => t!("default_name.taper"),
        _ if def.is_composition() => t!("panel.entity_info.type_composition"),
        _ => t!("panel.entity_info.type_body"),
    };
    let mut head = CardHead::new(body_icon(editor.document(), def), kind);
    // Its solid's exact box, in its own axes, once the kernel has given it.
    if let Some((lo, hi)) = editor.scene().bounds_of(&def.solid) {
        head = head.detail(units.size3(hi - lo), t!("panel.entity_info.dimensions"));
    }
    // A node's: its tool started on it, the node opened, what it takes picked again on its
    // children (docs/tools/rounds.md, docs/tools/taper.md).
    if let Some(op) = def.op() {
        let tip = if op.taper().is_some() { t!("panel.entity_info.taper_faces_tip") } else { t!("panel.entity_info.blend_edges_tip") };
        head = head.edit(t!("panel.entity_info.edit"), tip, "info:edit_node");
    }
    let copies = p.copies_of(b.body);
    if copies > 1 {
        head = head.under(tp!("panel.entity_info.copies", copies));
    }
    if head.show(ui) {
        actions.push(Action::EditBlend(b.id));
    }
    let width = ui.available_width();
    if p.is_failed(b.id) {
        card_label(ui, t!("panel.entity_info.state"));
        // A taper too steep: how far it goes, once sought (docs/tools/taper.md).
        let limit = editor.node_limit(b.id).map(|l| l.refusal());
        let error = if let Some(r) = limit.as_ref().or(p.refusal_of(b.id)) {
            skraft_model::blend_refusal(r)
        } else if def.solid.is_empty() {
            t!("panel.entity_info.empty")
        } else {
            t!("panel.entity_info.failed")
        };
        ui.add(egui::Label::new(egui::RichText::new(error).color(ui.visuals().error_fg_color)).wrap());
    }
    // What it follows, whose name it bears (docs/model/bodies.md#links); one that lost its
    // source keeps that name. Else its body's: every copy shows it; emptied, it is named
    // by its nature again.
    let source = editor.link_map().source_of(part, b.id).and_then(|s| editor.document().component(s).ok());
    if let Some(c) = source {
        card_label(ui, t!("panel.entity_info.linked_to"));
        cut_label(ui, egui::RichText::new(&c.name), width);
    } else if def.source == skraft_model::BodySource::Linked {
        card_label(ui, t!("panel.entity_info.name"));
        cut_label(ui, egui::RichText::new(body_label(p, b)), width);
    } else {
        card_label(ui, t!("panel.entity_info.name"));
        if let Some(name) = name_field(ui, (def.id, 2), &body_label(p, b), width, true) {
            actions.push(Action::apply(Operation::RenameBody { part, body: def.id, name }));
        }
    }
    // A linked body made by « Empreindre »: its clearance (docs/model/bodies.md#links).
    if let Some(r) = def.imprint.as_ref().filter(|_| source.is_some()) {
        let c = r.clearance;
        let rows = [("around", t!("panel.entity_info.imprint_around"), c.around), ("deep", t!("panel.entity_info.imprint_deep"), c.deep)];
        let zero = units.exact(0.0);
        card_abreast::<2>(ui, PAIR_LEAST, |ui, k, width| {
            let (key, label, value) = &rows[k];
            card_label(ui, label);
            let f = Field { handle: Some(format!("info:imprint_{key}")), ..Field::number(width, &zero) };
            let id = ui.make_persistent_id(("info_imprint", *key, b.id));
            if let Some(text) = framed_field(ui, id, &units.format(*value), &units.exact(*value), f)
                && let Ok(v) = measure::length(&text, units, *value)
            {
                let (around, deep) = if k == 0 { (v, c.deep) } else { (c.around, v) };
                actions.push(Action::apply(Operation::SetClearance { part, occurrence: b.id, around, deep }));
            }
        });
    }
    // A body node's settings (docs/tools/rounds.md, docs/tools/taper.md).
    if def.op().is_some() {
        node_settings(ui, editor, b, def, width, actions);
    }
    let doc = editor.document();
    props::section(ui, doc, &PropTarget::Body { part, body: def.id }, t!("panel.properties.title"), actions);
    occurrence_head(ui);
    // Emptied, cleared: its body's name alone.
    card_label(ui, t!("panel.entity_info.occurrence_name"));
    if let Some(name) = name_field(ui, (b.id, 3), &b.name, width, true) {
        actions.push(Action::apply(Operation::RenameBodyOccurrence { part, occurrence: b.id, name }));
    }
    let label = |sign| match sign {
        Sign::Positive => t!("panel.entity_info.role_positive"),
        Sign::Negative => t!("panel.entity_info.role_negative"),
        Sign::Intersect => t!("panel.entity_info.role_intersect"),
    };
    // One that follows another part, or a generator, has its role from it.
    let fixed = match def.source {
        skraft_model::BodySource::Local => None,
        skraft_model::BodySource::Linked => Some(skraft_model::Refusal::LinkedBody),
        skraft_model::BodySource::Generated => Some(skraft_model::Refusal::GeneratedBody),
    };
    card_label(ui, t!("panel.entity_info.role"));
    let list = crate::kit::widgets::ChoiceList::new(("info_role", b.id), label(b.sign)).width(width).icon(sign_icon(b.sign));
    let shown = list.handle("info:role").enabled(fixed.is_none()).show(ui, |list| {
        // The order of the drawing tools' choices.
        for sign in [Sign::Negative, Sign::Positive, Sign::Intersect] {
            if list.option_icon(b.sign == sign, true, Some(sign_icon(sign)), label(sign), "")
                && b.sign != sign
                && let Some(target) = editor.open_part_path()
            {
                let scope = object_menu::scope_in(editor, &target);
                actions.push(Action::apply(Operation::SetSign { target, occurrences: vec![b.id], sign, scope }));
            }
        }
    });
    if let Some(why) = fixed {
        shown.tip(crate::kit::style::upper_first(&why.to_string()));
    }
    props::section(ui, doc, &PropTarget::BodyOccurrence { part, occurrence: b.id }, t!("panel.properties.title"), actions);
}

/// A body node's settings: its size or its angle, edited here.
fn node_settings(
    ui: &mut egui::Ui,
    editor: &Editor,
    b: &skraft_model::BodyOccurrence,
    def: &skraft_model::Body,
    field: f32,
    actions: &mut Vec<Action>,
) {
    let units = &editor.document().settings().units;
    // A body node's size, edited here (docs/tools/rounds.md).
    if let Some(op) = def.op().and_then(|o| o.blend()) {
        let label = match op.kind {
            skraft_model::kernel::names::Blend::Round => t!("tool.round.vcb"),
            skraft_model::kernel::names::Blend::Chamfer => t!("tool.chamfer.vcb"),
        };
        card_label(ui, label);
        let shown = units.format(op.size);
        let exact = units.exact(op.size);
        let size = skraft_tools::tools::blend_option_default(skraft_tools::tools::SIZE_OPTION).unwrap_or(0.0);
        let size_default = units.exact(size);
        // Its « × »: the size the tool starts with.
        let f = Field { handle: Some("info:blend_size".into()), ..Field::number(field, &size_default) };
        let id = ui.make_persistent_id(("info_blend_size", b.id));
        if let Some(text) = framed_field(ui, id, &shown, &exact, f)
            && let Ok(size) = measure::length(&text, units, op.size)
            && size > 0.0
            && let Some(target) = editor.open_part_path()
        {
            let scope = editor.part_scope();
            actions.push(Action::apply(Operation::SetBlend { target, occurrence: b.id, blend: op.kind, size, picks: Vec::new(), scope }));
        }
    }
    // A taper node's angle, or the inset it keeps, edited here (docs/tools/taper.md).
    if let Some(op) = def.op().and_then(|o| o.taper()) {
        taper_settings(ui, editor, b, op, field, actions);
    }
}

/// A taper node's rows: its angle, edited; or the inset it keeps, edited, and the angle it
/// gives; refused as too steep, the steepest that builds to take, once found.
fn taper_settings(
    ui: &mut egui::Ui,
    editor: &Editor,
    b: &skraft_model::BodyOccurrence,
    op: &skraft_model::kernel::names::TaperOp,
    field: f32,
    actions: &mut Vec<Action>,
) {
    use skraft_tools::tools::{TAPER_ANGLE_OPTION, TAPER_INSET_OPTION, taper_option_default};
    let units = &editor.document().settings().units;
    let degrees = |a: f64| skraft_tools::vcb::exact_angle(a.to_radians());
    let (target, scope) = (editor.open_part_path(), editor.part_scope());
    let set = |angle: f64, inset: Option<f64>| {
        let target = target.clone()?;
        Some(Action::apply(Operation::SetTaper { target, occurrence: b.id, angle, inset, pull: None, picks: Vec::new(), scope }))
    };
    match op.inset {
        Some(inset) => {
            card_label(ui, t!("tool.taper.option.inset"));
            let start = units.exact(taper_option_default(TAPER_INSET_OPTION).unwrap_or(0.0));
            // Its « × »: the inset the tool starts with.
            let f = Field { handle: Some("info:taper_inset".into()), ..Field::number(field, &start) };
            let id = ui.make_persistent_id(("info_taper_inset", b.id));
            if let Some(text) = framed_field(ui, id, &units.format(inset), &units.exact(inset), f)
                && let Ok(inset) = measure::length(&text, units, inset)
                && inset != 0.0
            {
                actions.extend(set(op.angle, Some(inset)));
            }
            // The angle it gives the faces as they are.
            card_label(ui, t!("tool.taper.vcb"));
            cut_label(ui, degrees(op.angle), field);
        }
        None => {
            card_label(ui, t!("tool.taper.vcb"));
            let shown = degrees(op.angle);
            let start = degrees(taper_option_default(TAPER_ANGLE_OPTION).unwrap_or(0.0));
            // Its « × »: the angle the tool starts with.
            let f = Field { handle: Some("info:taper_angle".into()), ..Field::number(field, &start) };
            let id = ui.make_persistent_id(("info_taper_angle", b.id));
            if let Some(text) = framed_field(ui, id, &shown, &shown, f)
                && let Ok(angle) = skraft_model::measure::angle(&text, op.angle)
                && angle != 0.0
                && angle.abs() < skraft_model::kernel::STEEPEST
            {
                actions.extend(set(angle, None));
            }
        }
    }
    // Too steep: the steepest that builds, taken in one click.
    if let Some(l) = editor.node_limit(b.id) {
        let (label, action) = match op.inset {
            Some(_) => (units.exact(l.inset), set(l.angle, Some(l.inset))),
            None => (degrees(l.angle), set(l.angle, None)),
        };
        let label = t!("panel.entity_info.taper_limit", value = label);
        card_row(ui);
        let take = crate::kit::widgets::TextButton::new(label).show(ui).tip(t!("panel.entity_info.taper_limit_tip"));
        crate::kit::handles::publish(|| "info:taper_limit".to_owned(), take.rect);
        if take.clicked() {
            actions.extend(action);
        }
    }
}
