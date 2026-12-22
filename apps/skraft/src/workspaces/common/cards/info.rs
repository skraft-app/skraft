//! The entity info of what is selected in the model (docs/ui/interface.md#entity-info).

use super::*;

/// A name, in a [`framed_field`] applied by a click away too. `width` is fixed by the caller:
/// an infinite width inside a `Grid` feeds back on the column width of the previous frame and
/// widens the side panel at every relayout.
pub(crate) fn text_field(ui: &mut egui::Ui, key: (Id, u8), current: &str, width: f32) -> Option<String> {
    name_field(ui, key, current, width, false)
}

/// A [`text_field`], its text emptied applying too when `empty` (to clear a name).
fn name_field(ui: &mut egui::Ui, key: (Id, u8), current: &str, width: f32, empty: bool) -> Option<String> {
    let field = Field { empty_applies: empty, ..Field::text(width) };
    // The ui's id: the caller's, salted by its document, keeps fields of documents apart.
    let id = ui.make_persistent_id(("info_field", key));
    // Laid out as the label beside it (`field_label`): level with it.
    ui.vertical(|ui| framed_field(ui, id, current, current, field)).inner
}

/// The entity info's grid spacing.
pub(crate) const INFO_SPACING: egui::Vec2 = egui::vec2(8.0, 6.0);

/// The width of the entity info's label column: its widest label in the language shown, whatever
/// the entity. Its grids share one id and an egui `Grid` lays a frame out with the column widths
/// of the frame before: sized by its own labels, the column took another entity's width for one
/// frame when the selection changed kind (or a row came or went), the values sliding sideways.
/// Measured once per language, font and scale: the cards ask for it several times a frame.
pub(crate) fn info_label_width(ui: &egui::Ui) -> f32 {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let key = egui::Id::unique(("info_label_width", skraft_i18n::locale(), &font, ui.ctx().pixels_per_point().to_bits()));
    if let Some(width) = ui.ctx().data(|d| d.get_temp::<f32>(key)) {
        return width;
    }
    let painter = ui.painter();
    let width = INFO_LABELS
        .iter()
        .map(|key| painter.layout_no_wrap(skraft_i18n::translate(key, &[]), font.clone(), egui::Color32::PLACEHOLDER).size().x)
        .fold(0.0, f32::max)
        .ceil();
    ui.ctx().data_mut(|d| d.insert_temp(key, width));
    width
}

/// Every label of an entity info's label column, whatever the card. One missing, and longer
/// than these in a language, widens its column past [`info_label_width`]: the fields, sized by
/// [`info_field_width`], then overflow the card whatever its width (a test reads the cards).
const INFO_LABELS: &[&str] = &[
    "panel.entity_info.type",
    "panel.entity_info.name",
    "panel.entity_info.occurrence",
    "panel.entity_info.material",
    "panel.entity_info.finish",
    "panel.entity_info.materials",
    "panel.entity_info.dimensions",
    "panel.entity_info.position",
    "panel.entity_info.parts",
    "panel.entity_info.modules",
    "panel.entity_info.shape",
    "panel.entity_info.body",
    "panel.entity_info.corners",
    "panel.entity_info.role",
    "panel.entity_info.linked_to",
    "panel.entity_info.imprint_around",
    "panel.entity_info.imprint_deep",
    "panel.entity_info.state",
    "panel.entity_info.copies",
    "tool.round.vcb",
    "tool.chamfer.vcb",
    "tool.taper.vcb",
    "tool.taper.option.inset",
    "panel.entity_info.subject",
    "panel.entity_info.direction",
    "panel.entity_info.scale",
    "panel.entity_info.style",
    "panel.entity_info.projected_from",
    "panel.entity_info.paper",
    "panel.entity_info.orientation",
    "panel.entity_info.projection",
    "panel.entity_info.grid",
    "panel.entity_info.anchor",
    "panel.entity_info.rotation",
    "panel.entity_info.border",
    "panel.entity_info.margin",
    "panel.entity_info.border_width",
    "panel.entity_info.sheets",
    "panel.entity_info.text",
    "panel.entity_info.text_size",
    "panel.entity_info.arrows",
    "panel.entity_info.value",
    "panel.entity_info.source",
    "panel.entity_info.view_frame",
    "panel.entity_info.view_transparent",
    "panel.entity_info.view_tangent_edges",
    "panel.entity_info.dim_text",
    "panel.materials.kind_label",
    "panel.materials.color",
    "panel.materials.look",
];

/// An entity info's grid: label and value columns, the labels' as wide whatever the entity
/// ([`info_label_width`]; the value column is always wider).
pub(crate) fn info_grid(ui: &egui::Ui) -> egui::Grid {
    info_grid_salted(ui, "info")
}

/// An [`info_grid`] of its own id, for a second grid under a first one: the two kept apart
/// by a separator, their label columns as wide.
fn info_grid_salted(ui: &egui::Ui, salt: &str) -> egui::Grid {
    egui::Grid::new(salt).num_columns(2).spacing(INFO_SPACING).min_col_width(info_label_width(ui))
}

/// The width of a field in an entity info's value column: the room left by the labels.
pub(crate) fn info_field_width(ui: &egui::Ui) -> f32 {
    (ui.available_width() - info_label_width(ui) - INFO_SPACING.x).max(60.0)
}

/// A grid row's label, level with the [`framed_field`] beside it (or the first one, on top).
pub(crate) fn field_label(ui: &mut egui::Ui, text: String) {
    ui.vertical(|ui| {
        let size = egui::vec2(0.0, OPTION_HEIGHT);
        ui.allocate_ui_with_layout(size, egui::Layout::left_to_right(egui::Align::Center), |ui| {
            ui.add(egui::Label::new(text).extend());
        });
    });
}

/// What is selected: an occurrence (a part, a module), a guide; a part open, a body or a
/// composition of its bodies, in it or in the composition open (docs/model/bodies.md) — nothing shown for the part itself,
/// the selection empty.
pub fn info(ui: &mut egui::Ui, editor: &Editor, name: &str, actions: &mut Vec<Action>) {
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
            let field = info_field_width(ui);
            info_grid(ui).show(ui, |ui| {
                // Painted on this occurrence's part, every copy of it showing it
                // (docs/render/look.md#palette-and-materials).
                let paint = |layer, material| Operation::PaintParts {
                    targets: vec![EntityPath::new(editor.context().to_vec(), o.id)],
                    layer,
                    material,
                    scope: Scope::All,
                };
                component_rows(ui, editor, c, field, paint, actions);
            });
            edit_button(ui, c.id, actions);
            // The definition's rows above, the occurrence's own below.
            ui.separator();
            info_grid_salted(ui, "info_occurrence").show(ui, |ui| {
                field_label(ui, t!("panel.entity_info.occurrence"));
                // Emptied, cleared: the occurrence shown by its component's name alone.
                if let Some(name) = name_field(ui, (o.id, 0), &o.name, field, true) {
                    actions.push(Action::Apply(Operation::RenameComponentOccurrence { context, occurrence: o.id, name }));
                }
                ui.end_row();
                // At the top of its three fields, level with the first.
                field_label(ui, t!("panel.entity_info.position"));
                // Each after its axis' letter, in its colour. Typed like in the measurements
                // box: `@+19`, `600-2*19`, `2cm`; shown as everywhere (`~ 12` when rounded),
                // edited to the micron.
                let mut t = o.transform.translation;
                let before = t;
                // Their « × »: back to 0.
                let zero = units.exact(0.0);
                ui.vertical(|ui| {
                    let axes = [skraft_theme::AXIS_X, skraft_theme::AXIS_Y, skraft_theme::AXIS_Z];
                    for (k, (v, axis)) in [&mut t.x, &mut t.y, &mut t.z].into_iter().zip(axes).enumerate() {
                        let letter = ["X", "Y", "Z"][k];
                        let shown = units.format(*v);
                        let exact = units.exact(*v);
                        let addon = Some((letter, crate::kit::style::color(axis)));
                        let f = Field { addon, ..Field::number(field, &zero) };
                        let id = ui.make_persistent_id(("info_position", o.id, k));
                        if let Some(text) = framed_field(ui, id, &shown, &exact, f)
                            && let Ok(mm) = measure::coordinate(&text, units, *v)
                        {
                            *v = mm;
                        }
                    }
                });
                if t != before {
                    actions.push(Action::Apply(Operation::Transform {
                        context,
                        entities: vec![o.id],
                        transform: DAffine3::from_translation(t - before),
                    }));
                }
                ui.end_row();
            });
            // The part's (or module's), then the occurrence's own (docs/model/properties.md).
            props::section(ui, doc, &PropTarget::Component(c.id), t!("panel.properties.title"), actions);
            let occurrence = PropTarget::ComponentOccurrence { context, occurrence: o.id };
            props::section(ui, doc, &occurrence, t!("panel.properties.occurrence_title"), actions);
        }
        many => {
            ui.label(tp!("panel.entity_info.selected", many.len()));
        }
    }
}

/// A part's or a module's rows, in an entity info's grid: its nature, its name, its source, a
/// part's material, finish and dimensions; `paint` is the operation a material picked applies
/// (on an occurrence's part, on a library's).
fn component_rows(
    ui: &mut egui::Ui,
    editor: &Editor,
    c: &skraft_model::Component,
    field: f32,
    paint: impl Fn(Family, Option<Id>) -> Operation,
    actions: &mut Vec<Action>,
) {
    let doc = editor.document();
    ui.label(t!("panel.entity_info.type"));
    ui.label(if c.is_part() { t!("panel.entity_info.type_part") } else { t!("panel.entity_info.type_module") });
    ui.end_row();
    field_label(ui, t!("panel.entity_info.name"));
    if let Some(name) = text_field(ui, (c.id, 1), &c.name, field) {
        actions.push(Action::Apply(Operation::RenameComponent { component: c.id, name }));
    }
    ui.end_row();
    source_row(ui, c, field, actions);
    let ComponentKind::Part(p) = &c.kind else { return };
    field_label(ui, t!("panel.entity_info.material"));
    let on_part = |m: &skraft_model::Material| m.family() == Family::Material;
    if let Some(m) = material_choice(ui, doc, ("part_material", c.id), p.material, field, on_part, t!("panel.materials.none_material")) {
        actions.push(Action::Apply(paint(Family::Material, m)));
    }
    ui.end_row();
    field_label(ui, t!("panel.entity_info.finish"));
    let seen = |m: &skraft_model::Material| m.family() == Family::Finish;
    if let Some(m) = material_choice(ui, doc, ("part_finish", c.id), p.finish, field, seen, t!("panel.materials.none")) {
        actions.push(Action::Apply(paint(Family::Finish, m)));
    }
    ui.end_row();
    // In the part's own axes: length, width, thickness as the part lies; the final shape's exact
    // box, once the kernel has given it (docs/model/bodies.md). None for a part in several
    // pieces, or empty: an error to correct.
    if let Some(error) = pieces_error(p.pieces()) {
        ui.label(t!("panel.entity_info.dimensions"));
        cut_label(ui, egui::RichText::new(error).color(ui.visuals().error_fg_color), field);
        ui.end_row();
    } else if let Some((lo, hi)) = editor.scene().bounds_of(p.shape()) {
        ui.label(t!("panel.entity_info.dimensions"));
        cut_label(ui, doc.settings().units.size3(hi - lo), field);
        ui.end_row();
    }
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
    field_label(ui, t!("panel.entity_info.source"));
    let labels = Source::ALL.map(source_label);
    let current = source_label(c.source);
    let id = ui.make_persistent_id(("info_source", c.id));
    let picked = ui.scope(|ui| crate::kit::widgets::choice_field(ui, id, Some(&current), &labels, width)).inner;
    if let Some(k) = picked.and_then(|p| labels.iter().position(|l| *l == p))
        && Source::ALL[k] != c.source
    {
        actions.push(Action::Apply(Operation::SetSource { component: c.id, source: Source::ALL[k] }));
    }
    ui.end_row();
}

/// A component chosen in the library (docs/ui/components-library.md#managing): its nature, its name
/// (edited there), its source, a part's material and finish (edited there too), its dimensions, the
/// materials it and its faces carry.
fn component_info(ui: &mut egui::Ui, editor: &Editor, id: Id, actions: &mut Vec<Action>) {
    let doc = editor.document();
    let Ok(c) = doc.component(id) else { return };
    let field = info_field_width(ui);
    // Its materials and finishes, the part's and its faces'; in the order of the document's.
    let mut used: FastSet<Id> = FastSet::default();
    if let ComponentKind::Part(p) = &c.kind {
        used.extend(p.materials_held());
    }
    let materials: Vec<&str> = doc.materials().filter(|(m, _)| used.contains(m)).map(|(_, m)| m.name.as_str()).collect();
    info_grid(ui).show(ui, |ui| {
        // The part's own, placed or not: every occurrence of it shows them.
        let paint = |layer, material| Operation::PaintPart { part: c.id, layer, material };
        component_rows(ui, editor, c, field, paint, actions);
        if !materials.is_empty() {
            ui.label(t!("panel.entity_info.materials"));
            cut_label(ui, materials.join(", "), field);
            ui.end_row();
        }
    });
    edit_button(ui, c.id, actions);
}

/// « Modifier… » under a part's or a module's first rows: its box, the rest of it
/// (docs/decisions/0069-resource-editors-in-modal-boxes.md).
fn edit_button(ui: &mut egui::Ui, component: Id, actions: &mut Vec<Action>) {
    let edit = crate::kit::widgets::TextButton::new(format!("{}…", t!("panel.entity_info.edit"))).show(ui);
    crate::kit::handles::publish(|| "info:component_edit".to_owned(), edit.rect);
    if edit.clicked() {
        actions.push(Action::EditComponent(component));
    }
}

/// The model, chosen (the navigator's first row clicked): its name (`name`, its file's), its
/// parts and modules as placed, its materials; its properties and the definitions of all
/// (docs/model/properties.md).
fn model_info(ui: &mut egui::Ui, doc: &Document, name: &str, actions: &mut Vec<Action>) {
    let (parts, modules) = placed_counts(doc, doc.root(), &mut FastMap::default(), 0);
    let field = info_field_width(ui);
    info_grid(ui).show(ui, |ui| {
        ui.label(t!("panel.entity_info.type"));
        ui.label(t!("panel.entity_info.type_model"));
        ui.end_row();
        ui.label(t!("panel.entity_info.name"));
        cut_label(ui, name, field);
        ui.end_row();
        ui.label(t!("panel.entity_info.parts"));
        ui.label(parts.to_string());
        ui.end_row();
        ui.label(t!("panel.entity_info.modules"));
        ui.label(modules.to_string());
        ui.end_row();
        ui.label(t!("panel.entity_info.materials"));
        ui.label(doc.materials().count().to_string());
        ui.end_row();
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
    info_grid(ui).show(ui, |ui| {
        ui.label(t!("panel.entity_info.type"));
        ui.label(t!("panel.entity_info.type_guide"));
        ui.end_row();
        ui.label(t!("panel.entity_info.shape"));
        ui.label(match g.shape {
            GuideShape::Line { .. } => t!("panel.entity_info.guide_line"),
            GuideShape::Circle { radius, .. } => t!("panel.entity_info.guide_circle", radius = units.format(radius)),
            GuideShape::Point { .. } => t!("panel.entity_info.guide_point"),
        });
        ui.end_row();
    });
    props::section(ui, doc, &PropTarget::Guide { component, guide: g.id }, t!("panel.properties.title"), actions);
}

/// The profile of the body `k` of `p` (the open part, or the composition open in it), being edited:
/// its body, how it is swept, its corners.
fn profile_info(ui: &mut egui::Ui, p: &skraft_model::Part, k: usize) {
    let b = &p.children[k];
    let Some(profile) = p.profile_of(b) else { return };
    info_grid(ui).show(ui, |ui| {
        ui.label(t!("panel.entity_info.type"));
        ui.label(t!("panel.entity_info.type_profile"));
        ui.end_row();
        ui.label(t!("panel.entity_info.body"));
        ui.label(body_label(p, b));
        ui.end_row();
        ui.label(t!("panel.entity_info.corners"));
        ui.label(profile.profile.len().to_string());
        ui.end_row();
    });
}

/// The occurrence `k` of `p` (the open part, or the composition open in it, docs/model/bodies.md): a body or a composition, its
/// name as the navigator gives it — its body's, edited here —, blank or machining (its
/// sign toggled in the navigator), failed or not, its solid's size, how many occurrences share its
/// body.
fn body_info(ui: &mut egui::Ui, editor: &Editor, part: Id, p: &skraft_model::Part, k: usize, actions: &mut Vec<Action>) {
    let units = &editor.document().settings().units;
    let b = &p.children[k];
    let def = p.body_of(b);
    let field = info_field_width(ui);
    info_grid(ui).show(ui, |ui| {
        ui.label(t!("panel.entity_info.type"));
        ui.label(match def.nature() {
            Nature::Round => t!("default_name.round"),
            Nature::Chamfer => t!("default_name.chamfer"),
            Nature::Taper => t!("default_name.taper"),
            _ if def.is_composition() => t!("panel.entity_info.type_composition"),
            _ => t!("panel.entity_info.type_body"),
        });
        ui.end_row();
        // What it follows, whose name it bears (docs/model/bodies.md#links); one that lost its
        // source keeps that name. Else its body's: every copy shows it; emptied, it is named
        // by its nature again.
        let source = editor.link_map().source_of(part, b.id).and_then(|s| editor.document().component(s).ok());
        if let Some(c) = source {
            ui.label(t!("panel.entity_info.linked_to"));
            cut_label(ui, egui::RichText::new(&c.name), field);
        } else if def.source == skraft_model::BodySource::Linked {
            ui.label(t!("panel.entity_info.name"));
            cut_label(ui, egui::RichText::new(body_label(p, b)), field);
        } else {
            field_label(ui, t!("panel.entity_info.name"));
            if let Some(name) = name_field(ui, (def.id, 2), &body_label(p, b), field, true) {
                actions.push(Action::Apply(Operation::RenameBody { part, body: def.id, name }));
            }
        }
        ui.end_row();
        // Its own, as an occurrence's: emptied, cleared.
        field_label(ui, t!("panel.entity_info.occurrence"));
        if let Some(name) = name_field(ui, (b.id, 3), &b.name, field, true) {
            actions.push(Action::Apply(Operation::RenameBodyOccurrence { part, occurrence: b.id, name }));
        }
        ui.end_row();
        ui.label(t!("panel.entity_info.role"));
        ui.label(match b.sign {
            Sign::Positive => t!("panel.entity_info.role_positive"),
            Sign::Negative => t!("panel.entity_info.role_negative"),
            Sign::Intersect => t!("panel.entity_info.role_intersect"),
        });
        ui.end_row();
        // A linked body made by « Empreindre »: its clearance (docs/model/bodies.md#links).
        if let Some(r) = def.imprint.as_ref().filter(|_| source.is_some()) {
            let c = r.clearance;
            let rows =
                [("around", t!("panel.entity_info.imprint_around"), c.around), ("deep", t!("panel.entity_info.imprint_deep"), c.deep)];
            let zero = units.exact(0.0);
            for (key, label, value) in rows {
                field_label(ui, label);
                let shown = units.format(value);
                let exact = units.exact(value);
                let f = Field { handle: Some(format!("info:imprint_{key}")), ..Field::number(field, &zero) };
                let id = ui.make_persistent_id(("info_imprint", key, b.id));
                if let Some(text) = ui.vertical(|ui| framed_field(ui, id, &shown, &exact, f)).inner
                    && let Ok(v) = measure::length(&text, units, value)
                {
                    let (around, deep) = if key == "around" { (v, c.deep) } else { (c.around, v) };
                    actions.push(Action::Apply(Operation::SetClearance { part, occurrence: b.id, around, deep }));
                }
                ui.end_row();
            }
        }
        if p.is_failed(b.id) {
            ui.label(t!("panel.entity_info.state"));
            // A taper too steep: how far it goes, once sought (docs/tools/taper.md).
            let limit = editor.node_limit(b.id).map(|l| l.refusal());
            let error = if let Some(r) = limit.as_ref().or(p.refusal_of(b.id)) {
                skraft_model::blend_refusal(r)
            } else if def.solid.is_empty() {
                t!("panel.entity_info.empty")
            } else {
                t!("panel.entity_info.failed")
            };
            cut_label(ui, egui::RichText::new(error).color(ui.visuals().error_fg_color), field);
            ui.end_row();
        }
        // Its solid's exact box, in its own axes, once the kernel has given it.
        if let Some((lo, hi)) = editor.scene().bounds_of(&def.solid) {
            ui.label(t!("panel.entity_info.dimensions"));
            cut_label(ui, units.size3(hi - lo), field);
            ui.end_row();
        }
        let copies = p.copies_of(b.body);
        if copies > 1 {
            ui.label(t!("panel.entity_info.copies"));
            ui.label(copies.to_string());
            ui.end_row();
        }
    });
    // A body node's settings, under its dimensions, apart (docs/tools/rounds.md, docs/tools/taper.md).
    if def.op().is_some() {
        ui.separator();
        info_grid_salted(ui, "info_node").show(ui, |ui| node_settings(ui, editor, b, def, field, actions));
    }
    // Its body's (every copy's), then its own (docs/model/properties.md).
    let doc = editor.document();
    props::section(ui, doc, &PropTarget::Body { part, body: def.id }, t!("panel.properties.title"), actions);
    props::section(ui, doc, &PropTarget::BodyOccurrence { part, occurrence: b.id }, t!("panel.properties.occurrence_title"), actions);
}

/// A body node's settings, rows of an entity info's grid: its size or its angle, edited here,
/// then « Modifier » (its tool started on it, the node opened), at the value column's right.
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
        field_label(ui, label);
        let shown = units.format(op.size);
        let exact = units.exact(op.size);
        let size = skraft_tools::tools::blend_option_default(skraft_tools::tools::SIZE_OPTION).unwrap_or(0.0);
        let size_default = units.exact(size);
        // Its « × »: the size the tool starts with.
        let f = Field { handle: Some("info:blend_size".into()), ..Field::number(field, &size_default) };
        let id = ui.make_persistent_id(("info_blend_size", b.id));
        if let Some(text) = ui.vertical(|ui| framed_field(ui, id, &shown, &exact, f)).inner
            && let Ok(size) = measure::length(&text, units, op.size)
            && size > 0.0
            && let Some(target) = editor.open_part_path()
        {
            let scope = editor.part_scope();
            actions.push(Action::Apply(Operation::SetBlend { target, occurrence: b.id, blend: op.kind, size, picks: Vec::new(), scope }));
        }
        ui.end_row();
        // Its edges, picked again on its children (the node opened).
        edit_row(ui, field, &t!("panel.entity_info.blend_edges_tip"), b.id, actions);
    }
    // A taper node's angle, or the inset it keeps, edited here (docs/tools/taper.md).
    if let Some(op) = def.op().and_then(|o| o.taper()) {
        taper_settings(ui, editor, b, op, field, actions);
        // Its fixed face and faces, picked again on its children (the node opened).
        edit_row(ui, field, &t!("panel.entity_info.taper_faces_tip"), b.id, actions);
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
        Some(Action::Apply(Operation::SetTaper { target, occurrence: b.id, angle, inset, pull: None, picks: Vec::new(), scope }))
    };
    match op.inset {
        Some(inset) => {
            field_label(ui, t!("tool.taper.option.inset"));
            let start = units.exact(taper_option_default(TAPER_INSET_OPTION).unwrap_or(0.0));
            // Its « × »: the inset the tool starts with.
            let f = Field { handle: Some("info:taper_inset".into()), ..Field::number(field, &start) };
            let id = ui.make_persistent_id(("info_taper_inset", b.id));
            if let Some(text) = ui.vertical(|ui| framed_field(ui, id, &units.format(inset), &units.exact(inset), f)).inner
                && let Ok(inset) = measure::length(&text, units, inset)
                && inset != 0.0
            {
                actions.extend(set(op.angle, Some(inset)));
            }
            ui.end_row();
            // The angle it gives the faces as they are.
            field_label(ui, t!("tool.taper.vcb"));
            cut_label(ui, degrees(op.angle), field);
            ui.end_row();
        }
        None => {
            field_label(ui, t!("tool.taper.vcb"));
            let shown = degrees(op.angle);
            let start = degrees(taper_option_default(TAPER_ANGLE_OPTION).unwrap_or(0.0));
            // Its « × »: the angle the tool starts with.
            let f = Field { handle: Some("info:taper_angle".into()), ..Field::number(field, &start) };
            let id = ui.make_persistent_id(("info_taper_angle", b.id));
            if let Some(text) = ui.vertical(|ui| framed_field(ui, id, &shown, &shown, f)).inner
                && let Ok(angle) = skraft_model::measure::angle(&text, op.angle)
                && angle != 0.0
                && angle.abs() < skraft_model::kernel::STEEPEST
            {
                actions.extend(set(angle, None));
            }
            ui.end_row();
        }
    }
    // Too steep: the steepest that builds, taken in one click.
    if let Some(l) = editor.node_limit(b.id) {
        let (label, action) = match op.inset {
            Some(_) => (units.exact(l.inset), set(l.angle, Some(l.inset))),
            None => (degrees(l.angle), set(l.angle, None)),
        };
        let label = t!("panel.entity_info.taper_limit", value = label);
        if button_row(ui, field, "info:taper_limit", &label, &t!("panel.entity_info.taper_limit_tip")) {
            actions.extend(action);
        }
    }
}

/// « Modifier », alone at the right of the value column: the node's tool started on it.
fn edit_row(ui: &mut egui::Ui, field: f32, tip: &str, node: Id, actions: &mut Vec<Action>) {
    if button_row(ui, field, "info:edit_node", &t!("panel.entity_info.edit"), tip) {
        actions.push(Action::EditBlend(node));
    }
}

/// A button alone at the right of the value column, a row of its own: clicked?
fn button_row(ui: &mut egui::Ui, field: f32, handle: &str, label: &str, tip: &str) -> bool {
    ui.label("");
    let row = egui::vec2(field, OPTION_HEIGHT);
    let response = ui
        .allocate_ui_with_layout(row, egui::Layout::right_to_left(egui::Align::Center), |ui| {
            crate::kit::widgets::TextButton::new(label).show(ui).tip(tip)
        })
        .inner;
    crate::kit::handles::publish(|| handle.to_owned(), response.rect);
    ui.end_row();
    response.clicked()
}

#[cfg(test)]
mod tests {
    /// The cards drawing an entity info's grid.
    const CARDS: &[&str] = &["workspaces/common/cards/info.rs", "workspaces/common/cards/material.rs", "workspaces/drawing/cards/info.rs"];

    /// The keys a card's code gives its label column: `field_label` and `typed_row` rows, and
    /// the entity info's plain `ui.label` ones but its `type_*` (the values of the « Type » row).
    /// A label passed through a variable is not seen, nor a text with arguments (a message).
    fn labels(src: &str) -> Vec<String> {
        let mut keys = Vec::new();
        // Split at the macro's `!`: whole, the i18n test would take them for calls.
        let starts =
            [concat!("field_label(ui, t", "!(\""), concat!("typed_row(ui, t", "!(\""), concat!("ui.label(t", "!(\"panel.entity_info.")];
        for start in starts {
            for (i, _) in src.match_indices(start) {
                let rest = &src[i + start.len()..];
                let end = rest.find('"').unwrap();
                // A text with arguments (« Editing {name} ») is a message, not a label.
                if !rest[end..].starts_with("\")") {
                    continue;
                }
                let key = &rest[..end];
                let key = if start.starts_with("ui.label") { format!("panel.entity_info.{key}") } else { key.to_owned() };
                if !key.starts_with("panel.entity_info.type_") {
                    keys.push(key);
                }
            }
        }
        keys
    }

    #[test]
    fn every_info_label_sizes_the_label_column() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut missing = Vec::new();
        let mut seen = 0;
        for card in CARDS {
            let src = std::fs::read_to_string(root.join(card)).unwrap();
            for key in labels(&src) {
                seen += 1;
                if !super::INFO_LABELS.contains(&key.as_str()) {
                    missing.push(format!("{card}: {key}"));
                }
            }
        }
        assert!(seen > 30, "the cards' labels were not read ({seen})");
        assert!(
            missing.is_empty(),
            "An entity info's label not in INFO_LABELS widens its column, the fields overflowing the card: \
             add it there.\n{}",
            missing.join("\n")
        );
    }
}
