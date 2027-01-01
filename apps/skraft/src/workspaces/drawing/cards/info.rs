//! The entity info of the drawing (docs/ui/drawing.md).

use glam::DVec2;
use skraft_i18n::{t, tp};
use skraft_model::{
    Border, Corner, Direction, Drawing, Element, ElementKind, Look, Paper, Place, Sheet, Side, Subject, Value, View, ViewKind, ViewStyle,
    drawing::Occurrence,
};
use skraft_model::{Document, Id, Operation, Units};
use skraft_tools::Editor;

use crate::commands::Action;
use crate::kit::icons;
use crate::kit::style::Tip;
use crate::kit::widgets::{
    Addon, CardHead, Field, OPTION_HEIGHT, Reset, card_abreast, card_check, card_form, card_label, card_row, framed_area, framed_field,
    joined_fields, joined_least, listed_field,
};
use crate::workspaces::common::cards::{PAIR_LEAST, text_field};

/// What the rows of the drawing's entity info read.
#[derive(Clone, Copy)]
struct DrawingCx<'a> {
    editor: &'a Editor,
    doc: &'a Document,
    d: &'a Drawing,
    units: &'a Units,
    /// The fields' width.
    field: f32,
}

/// The entity info in « Mise en plan »: the view picked on the sheet shown — its name, what it
/// shows, from where, at what scale, in what style; a projected view its base and side —, else
/// the sheet — its name, its paper, the document's projection.
pub fn drawing_info(
    ui: &mut egui::Ui,
    editor: &Editor,
    st: &mut crate::workspaces::drawing::sheet::SheetState,
    title: &str,
    actions: &mut Vec<Action>,
) {
    use crate::workspaces::drawing::sheet::InfoOn;
    let doc = editor.document();
    let d = doc.drawing();
    card_form(ui);
    let field = ui.available_width();
    // Several picked: how many.
    let many = crate::workspaces::drawing::sheet::selection(editor, st).len();
    if many > 1 {
        ui.label(tp!("panel.entity_info.selected", many));
        return;
    }
    // Nothing picked: the document or the presentation, if chosen in the navigator.
    if many == 0 {
        match st.info {
            InfoOn::Document => return document_info(ui, doc, title, field, actions),
            InfoOn::Presentation => {
                if let Some(p) = st.presentation(d) {
                    return presentation_info(ui, doc, p, field, actions);
                }
            }
            InfoOn::Sheet => {}
        }
    }
    let Some(sheet) = st.shown(d) else {
        ui.weak(t!("drawing.no_sheet"));
        return;
    };
    let cx = DrawingCx { editor, doc, d, units: &doc.settings().units, field };
    // A free element picked: its kind; a text its words and size; an occurrence its place.
    if let Some(el) = crate::workspaces::drawing::sheet::selected_element(editor, st).filter(|el| !matches!(el.kind, ElementKind::View(_)))
    {
        element_rows(ui, cx, el, sheet, st, actions);
        return;
    }
    if let Some((id, view)) = crate::workspaces::drawing::sheet::selected_view(editor, st) {
        view_rows(ui, cx, id, view, st, actions);
        return;
    }
    sheet_rows(ui, cx, sheet, actions);
}

/// What kind of dimension it is, in words (its entity info's type, its navigator row).
pub(crate) fn dim_kind_name(kind: &skraft_model::DimKind) -> String {
    use skraft_model::{DimKind, Orient};
    match kind {
        DimKind::Linear { diameter: true, .. } => t!("drawing.dim.diameter"),
        DimKind::Linear { orient: Orient::Horizontal, .. } => t!("drawing.dim.horizontal"),
        DimKind::Linear { orient: Orient::Vertical, .. } => t!("drawing.dim.vertical"),
        DimKind::Linear { orient: Orient::X | Orient::Y | Orient::Z, .. } => t!("drawing.dim.along_axis"),
        DimKind::Linear { .. } => t!("drawing.dim.aligned"),
        DimKind::Radius { diameter: false, .. } => t!("drawing.dim.radius"),
        DimKind::Radius { .. } => t!("drawing.dim.diameter"),
        DimKind::Rise { .. } => t!("drawing.dim.rise"),
        DimKind::Angle { .. } => t!("drawing.dim.angle"),
        DimKind::Chamfer { .. } => t!("drawing.dim.chamfer"),
        DimKind::Run { steps: false, .. } => t!("drawing.dim.run"),
        DimKind::Run { .. } => t!("drawing.dim.steps"),
        DimKind::Note { text: None, .. } => t!("drawing.dim.machining"),
        DimKind::Note { .. } => t!("drawing.dim.note"),
    }
}

/// What a free element is, in words.
fn element_type(kind: &ElementKind) -> String {
    match kind {
        ElementKind::Text { .. } => t!("panel.entity_info.type_text"),
        ElementKind::Line { .. } => t!("panel.entity_info.type_line"),
        ElementKind::Rect { .. } => t!("panel.entity_info.type_rect"),
        ElementKind::Circle { .. } => t!("panel.entity_info.type_circle"),
        ElementKind::Dimension(dim) => dim_kind_name(&dim.kind),
        ElementKind::PartsTable(_) => t!("panel.entity_info.type_parts_table"),
        ElementKind::Marks(_) => t!("panel.entity_info.type_marks"),
        ElementKind::Occurrence(_) => t!("panel.entity_info.type_occurrence"),
        _ => t!("panel.entity_info.type_image"),
    }
}

/// The rows of a free element picked.
fn element_rows(
    ui: &mut egui::Ui,
    cx: DrawingCx<'_>,
    el: &Element,
    sheet: &Sheet,
    st: &mut crate::workspaces::drawing::sheet::SheetState,
    actions: &mut Vec<Action>,
) {
    let DrawingCx { editor, d, .. } = cx;
    let id = el.id;
    CardHead::new(super::navigator::icon_of(el), element_type(&el.kind)).show(ui);
    // A dimension's value as the model is now, or why it has none; a note's is its text, below.
    if let ElementKind::Dimension(dim) = &el.kind
        && let Some(s) = crate::workspaces::drawing::sheet::dim_shape(editor, dim, d.projection_of(dim.view))
        && (s.orphan || s.unseen || !matches!(dim.kind, skraft_model::DimKind::Note { .. }))
    {
        card_label(ui, t!("panel.entity_info.value"));
        if s.orphan {
            ui.colored_label(ui.visuals().error_fg_color, t!("drawing.dim.orphan")).on_hover_text(t!("drawing.dim.orphan_tip"));
        } else if s.apart {
            ui.label(t!("drawing.dim.apart")).on_hover_text(t!("drawing.dim.apart_tip"));
        } else if s.unseen {
            ui.label(format!("{} ({})", s.text, t!("drawing.dim.unseen"))).on_hover_text(t!("drawing.dim.unseen_tip"));
        } else {
            ui.label(&s.text);
        }
    }
    if let ElementKind::Dimension(dim) = &el.kind {
        note_row(ui, cx, id, dim, actions);
        dim_text_row(ui, cx, id, dim, actions);
        if matches!(
            dim.kind,
            skraft_model::DimKind::Linear { .. } | skraft_model::DimKind::Rise { .. } | skraft_model::DimKind::Run { steps: true, .. }
        ) {
            dim_layout_rows(ui, cx, id, dim, actions);
        }
    }
    if let ElementKind::PartsTable(t) = &el.kind {
        parts_table_rows(ui, cx, id, t, st, actions);
    }
    if let ElementKind::Marks(m) = &el.kind {
        marks_rows(ui, cx, id, m, st, actions);
    }
    if let ElementKind::Text { .. } = &el.kind {
        text_rows(ui, cx, el, st.box_of(id), actions);
    }
    // An occurrence: its definition, its place, its values.
    if let ElementKind::Occurrence(i) = &el.kind {
        occurrence_rows(ui, cx, id, i, sheet, (&st.open, st.box_of(id)), actions);
    }
}

/// What a note says, typed: a machining's until then, and again once emptied.
fn note_row(ui: &mut egui::Ui, cx: DrawingCx<'_>, id: Id, dim: &skraft_model::Dimension, actions: &mut Vec<Action>) {
    let skraft_model::DimKind::Note { on, at, text: was } = &dim.kind else { return };
    let with = |text| skraft_model::Dimension { kind: skraft_model::DimKind::Note { on: on.clone(), at: *at, text }, ..dim.clone() };
    let machining = crate::workspaces::drawing::sheet::dim_shape(cx.editor, &with(None), cx.d.projection_of(dim.view))
        .filter(|s| !s.orphan)
        .map(|s| s.text);
    card_label(ui, t!("panel.entity_info.text"));
    let shown = was.as_deref().unwrap_or_default();
    let field = Field {
        hint: machining.as_deref(),
        empty_applies: machining.is_some(),
        handle: Some("drawing_note_text".into()),
        ..Field::text(cx.field)
    };
    let key = ui.make_persistent_id(("drawing_note", id.0));
    let typed = framed_area(ui, key, shown, field);
    if let Some(typed) = typed {
        let text = Some(typed.trim().to_owned()).filter(|t| !t.is_empty() && Some(t) != machining.as_ref());
        if text != *was && (text.is_some() || machining.is_some()) {
            actions.push(Action::apply(Operation::SetElement { element: id, kind: ElementKind::Dimension(with(text)) }));
        }
    }
}

/// The text heights offered for dimensions (paper millimetres): ISO 3098's.
const DIM_TEXTS: [f64; 6] = [1.8, 2.5, 3.5, 5.0, 7.0, 10.0];

/// A text height, in paper millimetres whatever the document's unit, exact.
fn mm(v: f64) -> String {
    format!("{} mm", skraft_i18n::number(&v.to_string()))
}

/// A dimension's text height: the drawing's, or one of its own.
fn dim_text_row(ui: &mut egui::Ui, cx: DrawingCx<'_>, id: Id, dim: &skraft_model::Dimension, actions: &mut Vec<Action>) {
    let default = t!("drawing.dim.text_default", size = mm(cx.d.dim_text.unwrap_or(skraft_model::DIM_TEXT_MM)));
    if let Some(text) = text_height_row(ui, cx, id, dim.text, default) {
        let kind = ElementKind::Dimension(skraft_model::Dimension { text, ..dim.clone() });
        actions.push(Action::apply(Operation::SetElement { element: id, kind }));
    }
}

/// The row of element `id`'s text height, `now` (none: `default`): the one chosen.
fn text_height_row(ui: &mut egui::Ui, cx: DrawingCx<'_>, id: Id, now: Option<f64>, default: String) -> Option<Option<f64>> {
    card_label(ui, t!("panel.entity_info.text_size"));
    let shown = now.map_or_else(|| default.clone(), mm);
    let mut chosen = None;
    crate::kit::widgets::ChoiceList::new(("drawing_dim_text", id.0), shown).width(cx.field).show(ui, |list| {
        if list.item(now.is_none(), default) && now.is_some() {
            chosen = Some(None);
        }
        for v in DIM_TEXTS {
            if list.item(now == Some(v), mm(v)) && now != Some(v) {
                chosen = Some(Some(v));
            }
        }
    });
    chosen
}

/// The view a parts list or marks are of, by its name, and what it shows, changed from here too
/// (a projected view shows its base's).
fn hung_on_row(ui: &mut egui::Ui, cx: DrawingCx<'_>, view: Id, st: &mut crate::workspaces::drawing::sheet::SheetState) {
    card_label(ui, t!("panel.entity_info.of_view"));
    ui.label(cx.d.view(view).map_or("—", |v| v.name.as_str()));
    let base = crate::workspaces::drawing::sheet::framer::base_of(cx.editor, view);
    if let Some((base, View { kind: ViewKind::Base { subject, .. }, .. })) = base.and_then(|b| Some((b, cx.d.view(b)?))) {
        view_subject_row(ui, cx.doc, st, base, subject, cx.field);
    }
}

/// Parts of view `view` under one number, those of several groups numbered each from its first:
/// said, with what numbers them all in a row.
fn alike_row(
    ui: &mut egui::Ui,
    cx: DrawingCx<'_>,
    view: Id,
    kept: &[skraft_model::PartsGroup],
    st: &mut crate::workspaces::drawing::sheet::SheetState,
    actions: &mut Vec<Action>,
) {
    let groups = st.shown_parts(cx.editor, view);
    let kept = skraft_model::cutlist::kept(cx.doc, &groups, kept);
    let mut numbers: Vec<u32> = kept.iter().flat_map(|g| &g.rows).map(|r| r.number as u32).collect();
    let all = numbers.len();
    numbers.sort_unstable();
    numbers.dedup();
    if numbers.len() == all {
        return;
    }
    card_label(ui, t!("drawing.marks.numbers"));
    let action = (crate::kit::icons::SORT_ASCENDING, t!("drawing.marks.number_through"));
    let through = crate::kit::widgets::warning_flag(ui, &t!("drawing.marks.alike"), Some(action));
    if let Some(r) = through {
        crate::kit::handles::publish(|| "number_through".into(), r.rect);
        if r.clicked() {
            let mut options = cx.doc.parts_options().cloned().unwrap_or_default();
            options.numbering.continuous = true;
            actions.push(Action::apply(Operation::SetPartsOptions(options)));
        }
    }
}

/// The groups of the parts list a table or marks keep of what their view shows, none for all of
/// them (docs/ui/drawing.md#parts-lists).
fn groups_row(
    ui: &mut egui::Ui,
    cx: DrawingCx<'_>,
    id: Id,
    view: Id,
    kept: &[skraft_model::PartsGroup],
    st: &mut crate::workspaces::drawing::sheet::SheetState,
    set: impl FnOnce(Vec<skraft_model::PartsGroup>),
) {
    use crate::workspaces::common::parts_table::group_name;
    use crate::workspaces::drawing::dialogs::view_picker::listing;
    let shown = st.shown_parts(cx.editor, view);
    let tolerance = skraft_model::cutlist::tolerance(&cx.doc.settings().units);
    let mut listed: Vec<skraft_model::PartsGroup> = shown.iter().map(|g| g.kind.group()).collect();
    // Those its view shows no more too, to be left out.
    let gone = kept.iter().filter(|k| !shown.iter().any(|g| k.is(&g.kind.group(), tolerance)));
    listed.extend(gone);
    let mut next = None;
    card_label(ui, t!("drawing.kept_groups.label"));
    let all = || t!("drawing.kept_groups.all");
    let names = if kept.is_empty() { all() } else { listing(kept.iter().map(|g| group_name(cx.doc, g))) };
    let list = crate::kit::widgets::ChoiceList::new(("drawing_groups", id.0), names).width(cx.field).handle("drawing_groups").keep_open();
    list.show(ui, |list| {
        if list.item(kept.is_empty(), all()) {
            next = Some(Vec::new());
        }
        list.separator();
        for g in &listed {
            let mut on = kept.iter().any(|k| k.is(g, tolerance));
            if list.check(&mut on, group_name(cx.doc, g), None) {
                let mut groups = kept.to_vec();
                groups.retain(|k| !k.is(g, tolerance));
                if on {
                    groups.push(*g);
                }
                next = Some(groups);
            }
        }
    });
    if let Some(groups) = next.filter(|n| n != kept) {
        set(groups);
    }
}

/// A view's part marks: their view, their text, what they show, back where they stand by
/// themselves (docs/ui/drawing.md#part-marks).
fn marks_rows(
    ui: &mut egui::Ui,
    cx: DrawingCx<'_>,
    id: Id,
    m: &skraft_model::Marks,
    st: &mut crate::workspaces::drawing::sheet::SheetState,
    actions: &mut Vec<Action>,
) {
    use skraft_model::Marks;
    let set = |m: Marks| Action::apply(Operation::SetElement { element: id, kind: ElementKind::Marks(m) });
    hung_on_row(ui, cx, m.view, st);
    alike_row(ui, cx, m.view, &m.groups, st, actions);
    groups_row(ui, cx, id, m.view, &m.groups, st, |groups| actions.push(set(Marks { groups, ..m.clone() })));
    let default = t!("drawing.parts_table.text_default", size = mm(skraft_model::MARK_TEXT_MM));
    if let Some(text) = text_height_row(ui, cx, id, m.text, default) {
        actions.push(set(Marks { text, ..m.clone() }));
    }
    card_label(ui, t!("panel.entity_info.text"));
    let label = |named: bool| if named { t!("drawing.marks.number_and_name") } else { t!("drawing.marks.number") };
    crate::kit::widgets::ChoiceList::new(("marks_text", id.0), label(m.named)).width(cx.field).handle("marks_text").show(ui, |list| {
        for named in [false, true] {
            if list.item(m.named == named, label(named)) && m.named != named {
                actions.push(set(Marks { named, ..m.clone() }));
            }
        }
    });
    let mut check = |ui: &mut egui::Ui, label: String, tip: Option<String>, handle: &str, now: bool, to: &dyn Fn(bool) -> Marks| {
        let mut on = now;
        let mut check = card_check(ui, &mut on, label, true);
        if let Some(tip) = tip {
            check = check.tip(tip);
        }
        crate::kit::handles::publish(|| handle.to_owned(), check.rect);
        if check.changed() {
            actions.push(set(to(on)));
        }
    };
    check(ui, t!("drawing.marks.one_per_part"), None, "marks_one_per_part", m.one_per_part, &|on| Marks { one_per_part: on, ..m.clone() });
    let tip = Some(t!("drawing.marks.coloured_tip"));
    check(ui, t!("drawing.marks.coloured"), tip, "marks_coloured", m.coloured, &|on| Marks { coloured: on, ..m.clone() });
    if !m.moved.is_empty() {
        card_row(ui);
        let size = egui::vec2(cx.field, ui.spacing().interact_size.y);
        let back = crate::kit::widgets::TextButton::new(t!("drawing.marks.lay_out")).size(size).show(ui);
        crate::kit::handles::publish(|| "marks_lay_out".into(), back.rect);
        if back.tip(t!("drawing.marks.lay_out_tip")).clicked() {
            actions.push(set(Marks { moved: Vec::new(), ..m.clone() }));
        }
    }
}

/// A view's parts list: its view, its text, how it is split, whose parts, its columns
/// (docs/ui/drawing.md#parts-lists).
fn parts_table_rows(
    ui: &mut egui::Ui,
    cx: DrawingCx<'_>,
    id: Id,
    t: &skraft_model::PartsTable,
    st: &mut crate::workspaces::drawing::sheet::SheetState,
    actions: &mut Vec<Action>,
) {
    use skraft_model::{PartsTable, TableColumn};
    let set = |t: PartsTable| Action::apply(Operation::SetElement { element: id, kind: ElementKind::PartsTable(t) });
    hung_on_row(ui, cx, t.view, st);
    alike_row(ui, cx, t.view, &t.groups, st, actions);
    let default = t!("drawing.parts_table.text_default", size = mm(skraft_model::TABLE_TEXT_MM));
    if let Some(text) = text_height_row(ui, cx, id, t.text, default) {
        actions.push(set(PartsTable { text, ..t.clone() }));
    }
    groups_row(ui, cx, id, t.view, &t.groups, st, |groups| actions.push(set(PartsTable { groups, ..t.clone() })));
    let mut on = t.by_group;
    let check = card_check(ui, &mut on, t!("drawing.parts_table.by_group"), true);
    crate::kit::handles::publish(|| "parts_table_by_group".into(), check.rect);
    if check.changed() {
        actions.push(set(PartsTable { by_group: on, ..t.clone() }));
    }
    // Its columns, one at least.
    card_label(ui, t!("drawing.parts_table.columns"));
    ui.vertical(|ui| {
        let last = t.columns().count() == 1;
        for c in TableColumn::ALL {
            let titled = t.by_group && c == TableColumn::Material;
            let mut on = !t.without.contains(&c) && !titled;
            let label = crate::workspaces::drawing::sheet::column_of(c).label();
            let check = ui.add_enabled(!titled && !(on && last), egui::Checkbox::new(&mut on, label));
            crate::kit::handles::publish(|| format!("parts_table_column:{c:?}"), check.rect);
            if check.changed() {
                let mut without = t.without.clone();
                without.retain(|x| *x != c);
                if !on {
                    without.push(c);
                }
                actions.push(set(PartsTable { without, ..t.clone() }));
            }
        }
    });
}

/// A linear dimension's text place along its line and its arrows' way: automatic, or its own.
fn dim_layout_rows(ui: &mut egui::Ui, cx: DrawingCx<'_>, id: Id, dim: &skraft_model::Dimension, actions: &mut Vec<Action>) {
    use skraft_model::{DimArrows, DimPlace};
    let field = cx.field;
    let set = |d: skraft_model::Dimension| Action::apply(Operation::SetElement { element: id, kind: ElementKind::Dimension(d) });
    let places = [
        (DimPlace::Auto, t!("drawing.dim.place_auto")),
        (DimPlace::Before, t!("drawing.dim.place_before")),
        (DimPlace::Middle, t!("drawing.dim.place_middle")),
        (DimPlace::After, t!("drawing.dim.place_after")),
    ];
    card_label(ui, t!("panel.entity_info.text"));
    let shown = places.iter().find(|(p, _)| *p == dim.place).map(|(_, s)| s.clone()).unwrap_or_default();
    crate::kit::widgets::ChoiceList::new(("drawing_dim_place", id.0), shown).width(field).handle("drawing_dim_place").show(ui, |list| {
        for (place, label) in &places {
            if list.item(dim.place == *place, label.clone()) && dim.place != *place {
                actions.push(set(skraft_model::Dimension { place: *place, ..dim.clone() }));
            }
        }
    });
    let arrows = [
        (DimArrows::Auto, t!("drawing.dim.arrows_auto")),
        (DimArrows::Inside, t!("drawing.dim.arrows_inside")),
        (DimArrows::Outside, t!("drawing.dim.arrows_outside")),
    ];
    card_label(ui, t!("panel.entity_info.arrows"));
    let shown = arrows.iter().find(|(a, _)| *a == dim.arrows).map(|(_, s)| s.clone()).unwrap_or_default();
    crate::kit::widgets::ChoiceList::new(("drawing_dim_arrows", id.0), shown).width(field).handle("drawing_dim_arrows").show(ui, |list| {
        for (way, label) in &arrows {
            if list.item(dim.arrows == *way, label.clone()) && dim.arrows != *way {
                actions.push(set(skraft_model::Dimension { arrows: *way, ..dim.clone() }));
            }
        }
    });
}

/// A text's words, with the fields to put in them, its size, whether it is centred where it is
/// (`shown`, its box).
fn text_rows(ui: &mut egui::Ui, cx: DrawingCx<'_>, el: &Element, shown: Option<(DVec2, DVec2)>, actions: &mut Vec<Action>) {
    let DrawingCx { d, field, .. } = cx;
    let ElementKind::Text { at, text, size, centred } = &el.kind else { return };
    let id = el.id;
    let put = |at: DVec2, text: String, size: f64, centred: bool| {
        Action::apply(Operation::SetElement { element: id, kind: ElementKind::Text { at, text, size, centred } })
    };
    let set = |text: String, size: f64| put(*at, text, size, *centred);
    card_label(ui, t!("panel.entity_info.text"));
    ui.vertical(|ui| {
        let look = Field { empty_applies: true, handle: Some("drawing_text".into()), ..Field::text(field) };
        let key = ui.make_persistent_id(("drawing_text", id.0));
        if let Some(words) = framed_area(ui, key, text, look) {
            actions.push(set(words, *size));
        }
        // A field put at the end (docs/ui/drawing.md#fields).
        let append = |f: &str| set(format!("{text}{{{f}}}"), *size);
        field_menu(ui, d, id, &append, actions);
    });
    card_label(ui, t!("panel.entity_info.text_size"));
    // On paper: in millimetres whatever the document's unit.
    let units = Units::default();
    let usual = units.exact(skraft_model::DIM_TEXT_MM);
    let f = Field { handle: Some("drawing_text_size".into()), ..Field::number(field, &usual) };
    let key = ui.make_persistent_id(("drawing_text_size", id.0));
    if let Some(typed) = framed_field(ui, key, &mm(*size), &units.exact(*size), f)
        && let Ok(v) = skraft_model::measure::length(&typed, &units, *size)
    {
        let range = skraft_model::TEXT_RANGE;
        actions.push(set(text.clone(), v.clamp(*range.start(), *range.end())));
    }
    // It stays where it is shown, whichever point of it is kept.
    let mut on = *centred;
    let check = card_check(ui, &mut on, t!("panel.entity_info.text_centred"), true).tip(t!("panel.entity_info.text_centred_tip"));
    crate::kit::handles::publish(|| "drawing_text_centred".into(), check.rect);
    if check.changed()
        && let Some((lo, hi)) = shown
    {
        let x = if on { (lo.x + hi.x) / 2.0 } else { lo.x };
        actions.push(put(DVec2::new(x, at.y), text.clone(), *size, on));
    }
}

/// The button putting a field at the end of a text: Skraft's, those the drawing's texts name, a
/// new one; `append` what that makes of the text.
fn field_menu(ui: &mut egui::Ui, d: &Drawing, id: Id, append: &dyn Fn(&str) -> Action, actions: &mut Vec<Action>) {
    let button = crate::kit::widgets::TextButton::new(t!("drawing.insert_field")).show(ui);
    crate::kit::handles::publish(|| "drawing_insert_field".into(), button.rect);
    let menu = egui::Popup::menu(&button).style(crate::kit::style::menu);
    menu.close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
        // Skraft's own, those the drawing's texts already name, a new one.
        let custom = crate::workspaces::drawing::sheet::custom_fields(d.all_field_names());
        let own = crate::workspaces::drawing::sheet::FIELDS.iter().map(|f| (*f, field_name(f)));
        for (f, label) in own.chain(custom.iter().map(|f| (f.as_str(), f.clone()))) {
            let item = ui.add(crate::kit::style::menu_item(label, None, false));
            crate::kit::handles::publish(|| format!("drawing_field:{f}"), item.rect);
            if item.clicked() {
                actions.push(append(f));
                ui.close();
            }
        }
        ui.separator();
        let key = ui.make_persistent_id(("drawing_new_field", id.0));
        let mut name = ui.data(|m| m.get_temp::<String>(key)).unwrap_or_default();
        let edit = ui.add(egui::TextEdit::singleline(&mut name).hint_text(t!("drawing.new_field")).desired_width(150.0));
        crate::kit::handles::publish(|| "drawing_new_field".into(), edit.rect);
        let entered = edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let clean = name.replace(['{', '}', '.'], " ").trim().to_owned();
        ui.data_mut(|m| m.insert_temp(key, name));
        if entered && !clean.is_empty() {
            ui.data_mut(|m| m.remove::<String>(key));
            actions.push(append(&clean));
            ui.close();
        }
    });
}

/// An occurrence's definition, place and values; `open` the occurrences entered, `bx` its box
/// in their axes (last frame).
fn occurrence_rows(
    ui: &mut egui::Ui,
    cx: DrawingCx<'_>,
    id: Id,
    i: &Occurrence,
    sheet: &Sheet,
    (open, bx): (&[Id], Option<(DVec2, DVec2)>),
    actions: &mut Vec<Action>,
) {
    let DrawingCx { doc, d, field, .. } = cx;
    let set_place = |place: Place| {
        Action::apply(Operation::SetElement { element: id, kind: ElementKind::Occurrence(Occurrence { place, ..i.clone() }) })
    };
    let composition = d.composition(i.composition);
    if let Some(b) = composition {
        card_label(ui, t!("panel.entity_info.name"));
        if let Some(name) = text_field(ui, (id, 12), &b.name, field) {
            actions.push(Action::apply(Operation::RenameComposition { composition: b.id, name }));
        }
    }
    // A corner of the paper only right on a sheet; changing it keeps it where it is.
    if open.is_empty() {
        let label = |c: Option<Corner>| match c {
            None => t!("drawing.anchor.free"),
            Some(Corner::BottomLeft) => t!("drawing.anchor.bottom_left"),
            Some(Corner::BottomRight) => t!("drawing.anchor.bottom_right"),
            Some(Corner::TopLeft) => t!("drawing.anchor.top_left"),
            Some(Corner::TopRight) => t!("drawing.anchor.top_right"),
        };
        card_label(ui, t!("panel.entity_info.anchor"));
        crate::kit::widgets::ChoiceList::new(("drawing_anchor", id.0), label(i.place.corner)).width(field).show(ui, |list| {
            for c in [None, Some(Corner::BottomLeft), Some(Corner::BottomRight), Some(Corner::TopLeft), Some(Corner::TopRight)] {
                if list.item(i.place.corner == c, label(c)) && i.place.corner != c {
                    actions.push(set_place(i.place.with_corner(c, sheet.paper)));
                }
            }
        });
    }
    // Its box's corner the anchor names, not its origin, which nothing shows.
    let corner = bx.map_or(DVec2::ZERO, |(lo, hi)| box_corner(i.place.corner, lo, hi) - i.place.origin(Some(sheet.paper)));
    let at = i.place.at;
    let shown = at + corner;
    let turn = Value::Angle(i.place.rotation);
    let settings = cx.doc.settings();
    // Each after its letter, as a part's position: X, Y, its turn.
    let ink = ui.visuals().weak_text_color();
    let rows = [
        (Addon::Letter("X", ink), 13, Value::Length(shown.x)),
        (Addon::Letter("Y", ink), 14, Value::Length(shown.y)),
        (Addon::Icon(&icons::DIM_ANGLE, ink), 15, turn),
    ];
    card_label(ui, t!("panel.entity_info.position"));
    let least = joined_least(ui, [0, 1, 2].map(|k| rows[k].2.exact(settings)));
    let mut typed = None;
    joined_fields::<3>(ui, least, |ui, k, width| {
        let (addon, key, value) = &rows[k];
        let tip = (k == 2).then(|| t!("panel.entity_info.rotation"));
        let f = Field { tip: tip.as_deref(), ..Field::joined(width, *addon, "0") };
        if let Some(v) = typed_field(ui, (id, *key), value, settings, f) {
            typed = Some((k, v));
        }
    });
    match typed {
        Some((0, Value::Length(x))) => actions.push(set_place(Place { at: DVec2::new(x - corner.x, at.y), ..i.place })),
        Some((1, Value::Length(y))) => actions.push(set_place(Place { at: DVec2::new(at.x, y - corner.y), ..i.place })),
        _ => {}
    }
    if let Some((2, Value::Angle(r))) = typed {
        // About its box's middle, which stays where it is.
        let place = match bx {
            Some((lo, hi)) => turned_about(i.place, sheet.paper, (lo + hi) / 2.0, r),
            None => Place { rotation: r, ..i.place },
        };
        actions.push(set_place(place));
    }
    if let Some(b) = composition {
        let names = field_rows(d.field_names(&b.elements), Some(&i.props));
        let on = ValuesOn::Occurrence { id, occurrence: i, sheet: sheet.id, above: open };
        value_rows(ui, doc, &on, names, field, actions);
    }
}

/// The corner of box `lo`–`hi` an occurrence's X and Y give: the one of its anchor's corner of
/// the paper, its low one when free (docs/ui/drawing.md#entity-info).
fn box_corner(corner: Option<Corner>, lo: DVec2, hi: DVec2) -> DVec2 {
    match corner {
        None | Some(Corner::BottomLeft) => lo,
        Some(Corner::BottomRight) => DVec2::new(hi.x, lo.y),
        Some(Corner::TopLeft) => DVec2::new(lo.x, hi.y),
        Some(Corner::TopRight) => hi,
    }
}

/// Place `place` turned to `rotation` about point `c` of its container (on `paper`), its anchor
/// kept.
fn turned_about(place: Place, paper: skraft_model::Paper, c: DVec2, rotation: f64) -> Place {
    let origin = c + DVec2::from_angle(rotation - place.rotation).rotate(place.origin(Some(paper)) - c);
    let at = origin - place.corner.map_or(DVec2::ZERO, |k| k.on(paper));
    Place { at, rotation, ..place }
}

/// The least width of a view's style beside its tangent edges (points).
const STYLE_LEAST: f32 = 170.0;

/// The rows of a view picked.
fn view_rows(
    ui: &mut egui::Ui,
    cx: DrawingCx<'_>,
    id: Id,
    view: &View,
    st: &mut crate::workspaces::drawing::sheet::SheetState,
    actions: &mut Vec<Action>,
) {
    let DrawingCx { d, field, .. } = cx;
    // As the gesture under way over it shows it.
    let tried = st.framer.as_ref().and_then(|f| f.view_under_way(id));
    let view = tried.as_ref().unwrap_or(view);
    let set = |v: View| Action::apply(Operation::SetElement { element: id, kind: ElementKind::View(v) });
    let (icon, kind) = match view.kind {
        ViewKind::Base { .. } => (icons::VIEWS, t!("panel.entity_info.type_view")),
        ViewKind::Projected { .. } => (icons::VIEW_PROJECT, t!("panel.entity_info.type_projected_view")),
    };
    CardHead::new(icon, kind).show(ui);
    card_label(ui, t!("panel.entity_info.name"));
    if let Some(name) = text_field(ui, (id, 10), &view.name, field) {
        actions.push(set(View { name, ..view.clone() }));
    }
    match &view.kind {
        ViewKind::Base { .. } => base_view_rows(ui, cx, id, view, st, actions),
        ViewKind::Projected { .. } => projected_view_rows(ui, d, id, view),
    }
    // A part alone has nothing to go apart from.
    if matches!(view.kind, ViewKind::Base { .. }) && st.parts_shown(cx.editor, id) > 1 {
        explode_row(ui, cx, id, view, st, actions);
    }
    frame_rows(ui, cx, id, view, actions);
    // The styles' names are long.
    card_abreast::<2>(ui, STYLE_LEAST, |ui, k, width| {
        if k == 0 {
            card_label(ui, t!("panel.entity_info.style"));
            let label = |s: ViewStyle| match s {
                ViewStyle::Lines => t!("menu.drawing.style_lines"),
                ViewStyle::VisibleLines => t!("menu.drawing.style_visible_lines"),
                ViewStyle::Rendered => t!("menu.drawing.style_rendered"),
                ViewStyle::Hybrid => t!("menu.drawing.style_hybrid"),
            };
            crate::kit::widgets::ChoiceList::new(("drawing_style", id.0), label(view.style)).width(width).show(ui, |list| {
                for s in ViewStyle::ALL {
                    if list.item(view.style == s, label(s)) {
                        actions.push(set(View { style: s, ..view.clone() }));
                    }
                }
            });
        } else {
            // Its tangent joins: as the other edges, thin, or left out.
            card_label(ui, t!("panel.entity_info.view_tangent_edges"));
            crate::kit::widgets::ChoiceList::new(("drawing_tangent_edges", id.0), view.tangent_edges.name()).width(width).show(
                ui,
                |list| {
                    for mode in skraft_model::TangentEdges::ALL {
                        if list.item(view.tangent_edges == mode, mode.name()) {
                            actions.push(set(View { tangent_edges: mode, ..view.clone() }));
                        }
                    }
                },
            );
        }
    });
    // Its holes' axes: none is square to an isometric view, nor means anything in perspective.
    let mut on = view.centre_lines;
    let square = match &view.kind {
        ViewKind::Base { look, .. } => look.frame().1.is_none() && *look != skraft_model::Look::Standard(skraft_model::Direction::Iso),
        ViewKind::Projected { .. } => true,
    };
    let check = card_check(ui, &mut on, t!("panel.entity_info.view_centre_lines"), square);
    crate::kit::handles::publish(|| "drawing_view_centre_lines".into(), check.rect);
    if check.tip(t!("panel.entity_info.view_centre_lines_tip")).changed() {
        actions.push(set(View { centre_lines: on, ..view.clone() }));
    }
    // Its picture on a clear ground, what lies under it showing through.
    let mut on = view.transparent;
    let check = card_check(ui, &mut on, t!("panel.entity_info.view_transparent"), true);
    crate::kit::handles::publish(|| "drawing_view_transparent".into(), check.rect);
    if check.changed() {
        actions.push(set(View { transparent: on, ..view.clone() }));
    }
    // The line on its frame.
    if let Some(on) = border_check(ui, "drawing_view_border", view.border.is_some()) {
        actions.push(set(View { border: on.then_some(BORDER_MM), ..view.clone() }));
    }
    if let Some(border) = view.border.and_then(|w| border_width_row(ui, cx, id, w, cx.field)) {
        actions.push(set(View { border: Some(border), ..view.clone() }));
    }
}

/// Whether a view's frame follows what it shows, and the margin it then leaves around: a projected
/// view's always does.
fn frame_rows(ui: &mut egui::Ui, cx: DrawingCx<'_>, id: Id, view: &View, actions: &mut Vec<Action>) {
    use crate::workspaces::drawing::sheet::framer;
    let editor = cx.editor;
    let automatic = match &view.kind {
        ViewKind::Base { look, .. } if look.frame().1.is_some() => framer::is_automatic(editor, id),
        ViewKind::Base { .. } => view.crop.is_none(),
        ViewKind::Projected { .. } => true,
    };
    let frame = |ui: &mut egui::Ui| {
        card_label(ui, t!("panel.entity_info.view_frame"));
        // Level with the field beside it.
        ui.allocate_ui_with_layout(
            egui::vec2(ui.available_width(), OPTION_HEIGHT),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| ui.label(if automatic { t!("drawing.frame_auto") } else { t!("drawing.frame_free") }),
        );
    };
    if !automatic {
        return frame(ui);
    }
    card_abreast::<2>(ui, PAIR_LEAST, |ui, k, width| {
        if k == 0 {
            frame(ui);
        } else if let Some(Value::Length(margin)) =
            typed_row(ui, t!("panel.entity_info.margin"), (id, 16), &Value::Length(view.margin), cx.doc.settings(), width)
        {
            let next = match view.kind {
                ViewKind::Base { .. } => framer::with_margin(editor, id, view, margin),
                ViewKind::Projected { .. } => View { margin, ..view.clone() },
            };
            actions.push(Action::apply(Operation::SetElement { element: id, kind: ElementKind::View(next) }));
        }
    });
}

/// How far apart a base view's parts are (docs/ui/drawing.md#exploded-views): the sheet follows
/// the slider, the document takes where it is let go, one step to undo.
fn explode_row(
    ui: &mut egui::Ui,
    cx: DrawingCx<'_>,
    id: Id,
    view: &View,
    st: &mut crate::workspaces::drawing::sheet::SheetState,
    actions: &mut Vec<Action>,
) {
    card_label(ui, t!("panel.entity_info.view_explode"));
    let mut explode = match st.trying.take() {
        Some((of, ElementKind::View(v))) if of == id => v.explode,
        _ => view.explode,
    };
    let mut apart = st.explode_apart == Some(id);
    let slider =
        crate::kit::widgets::axes_slider(ui, &mut explode, &mut apart, skraft_model::EXPLODE_MAX, cx.field, "drawing_view_explode");
    if apart || st.explode_apart == Some(id) {
        st.explode_apart = apart.then_some(id);
    }
    if explode != view.explode {
        // Its frame goes with its parts.
        let next = View { explode, ..view.clone() };
        let next = crate::workspaces::drawing::sheet::framer::following(cx.editor, id, view, next);
        let kind = ElementKind::View(next);
        if slider.dragged() {
            st.trying = Some((id, kind));
        } else {
            actions.push(Action::apply(Operation::Batch(vec![Operation::SetElement { element: id, kind }])));
        }
    }
}

/// What a view shows, changed in the dialog a new view is chosen in.
fn view_subject_row(
    ui: &mut egui::Ui,
    doc: &Document,
    st: &mut crate::workspaces::drawing::sheet::SheetState,
    id: Id,
    subject: &Subject,
    field: f32,
) {
    card_label(ui, t!("panel.entity_info.subject"));
    let shows = crate::workspaces::drawing::dialogs::view_picker::subject_name(doc, subject);
    // Changed in the dialog a new view is chosen in (decision 0051).
    let change = crate::kit::widgets::TextButton::new(shows).size(egui::vec2(field, ui.spacing().interact_size.y)).show(ui);
    crate::kit::handles::publish(|| "view_subject".into(), change.rect);
    if change.tip(t!("drawing.picker.change_tip")).clicked() {
        let purpose = crate::workspaces::drawing::dialogs::view_picker::Purpose::Change(id);
        st.picker = Some(crate::workspaces::drawing::dialogs::view_picker::ViewPicker::new(doc, purpose, subject.clone()));
    }
}

/// A base view's subject, direction and scale.
fn base_view_rows(
    ui: &mut egui::Ui,
    cx: DrawingCx<'_>,
    id: Id,
    view: &View,
    st: &mut crate::workspaces::drawing::sheet::SheetState,
    actions: &mut Vec<Action>,
) {
    let DrawingCx { editor, doc, d, field, .. } = cx;
    let ViewKind::Base { subject, look, scale, at } = &view.kind else { return };
    let set = |v: View| Action::apply(Operation::SetElement { element: id, kind: ElementKind::View(v) });
    view_subject_row(ui, doc, st, id, subject, field);
    // Another scale shows the same part of it; another direction, the whole.
    let was = look;
    let base = |look: Look, s: f64| View {
        crop: if look == *was { view.crop.map(|c| c.scaled(s / *scale)) } else { None },
        kind: ViewKind::Base { subject: subject.clone(), look, scale: s, at: *at },
        ..view.clone()
    };
    card_abreast::<2>(ui, PAIR_LEAST, |ui, k, width| {
        if k == 0 {
            card_label(ui, t!("panel.entity_info.direction"));
            let shown = match look {
                Look::Standard(d) => d.label(),
                Look::Camera { .. } => t!("drawing.direction.camera"),
            };
            crate::kit::widgets::ChoiceList::new(("drawing_direction", id.0), shown).width(width).handle("drawing_direction").show(
                ui,
                |list| {
                    // One others are projected from stays along an axis.
                    let turns = !d.has_projected_views(id);
                    let why = if turns { String::new() } else { t!("drawing.framer.has_projections") };
                    for d in Direction::ALL {
                        let can = turns || Look::Standard(d).is_straight();
                        if list.option(*look == Look::Standard(d), can, d.label(), if can { "" } else { &why }) {
                            actions.push(set(base(Look::Standard(d), *scale)));
                        }
                    }
                    list.separator();
                    // The 3D view's camera now, perspective or parallel.
                    if list.option(matches!(look, Look::Camera { .. }), turns, t!("drawing.direction.camera"), &why) {
                        // A perspective keeps the frame the view has now.
                        let size = d.resolve(id).map_or(glam::DVec2::splat(100.0), |r| {
                            let (lo, hi) = crate::workspaces::drawing::sheet::view_frame(editor, &r);
                            (hi - lo).max(glam::DVec2::splat(10.0))
                        });
                        let look = crate::workspaces::drawing::sheet::framer::camera_look(doc, subject, &editor.camera, size);
                        actions.push(set(base(look, *scale)));
                    }
                },
            );
        } else {
            if look.frame().1.is_some() {
                card_label(ui, t!("panel.entity_info.scale"));
                ui.label(t!("drawing.no_scale"));
            } else {
                card_label(ui, t!("panel.entity_info.scale"));
                // Any scale typed, the standard ones listed.
                use crate::workspaces::drawing::sheet::{SCALES, parse_scale, scale_label};
                let standard: Vec<String> = SCALES.iter().map(|s| scale_label(*s)).collect();
                let shown = scale_label(*scale);
                let look_of = Field { handle: Some("drawing_scale".into()), reset: Reset::None, ..Field::text(width) };
                let typed = listed_field(ui, egui::Id::unique(("drawing_scale", id.0)), &shown, &standard, look_of);
                if let Some(s) = typed.and_then(|text| parse_scale(&text)) {
                    actions.push(set(base(look.clone(), s)));
                }
            }
        }
    });
}

/// A projected view's base, side and scale.
fn projected_view_rows(ui: &mut egui::Ui, d: &Drawing, id: Id, view: &View) {
    let ViewKind::Projected { base, side, .. } = &view.kind else { return };
    let base_name = d
        .element(*base)
        .and_then(|el| match &el.kind {
            ElementKind::View(v) => Some(v.name.clone()),
            _ => None,
        })
        .unwrap_or_default();
    let side = match side {
        Side::Left => t!("drawing.side.left"),
        Side::Right => t!("drawing.side.right"),
        Side::Above => t!("drawing.side.above"),
        Side::Below => t!("drawing.side.below"),
    };
    card_label(ui, t!("panel.entity_info.projected_from"));
    ui.label(format!("{base_name}, {side}"));
    card_label(ui, t!("panel.entity_info.scale"));
    ui.label(d.resolve(id).map_or_else(String::new, |r| crate::workspaces::drawing::sheet::scale_label(r.scale)));
}

/// The rows of the sheet.
fn sheet_rows(ui: &mut egui::Ui, cx: DrawingCx<'_>, sheet: &Sheet, actions: &mut Vec<Action>) {
    let DrawingCx { doc, d, units, field, .. } = cx;
    let id = sheet.id;
    let paper = sheet.paper;
    let set_paper = |p: Paper| {
        Action::apply(Operation::SetSheet { sheet: id, name: sheet.name.clone(), paper: p, grid: sheet.grid, border: sheet.border })
    };
    CardHead::new(icons::SHEET, t!("panel.entity_info.type_sheet")).show(ui);
    card_label(ui, t!("panel.entity_info.name"));
    if let Some(name) = text_field(ui, (id, 11), &sheet.name, field) {
        actions.push(Action::apply(Operation::SetSheet { sheet: id, name, paper, grid: sheet.grid, border: sheet.border }));
    }
    card_abreast::<2>(ui, PAIR_LEAST, |ui, k, width| {
        if k == 0 {
            card_label(ui, t!("panel.entity_info.paper"));
            let (sizes, chosen) = crate::workspaces::common::paper::sizes(paper, units);
            crate::kit::widgets::ChoiceList::new(("drawing_paper", id.0), sizes[chosen].0.clone()).width(width).show(ui, |list| {
                for (k, (name, p)) in sizes.iter().enumerate() {
                    if list.item(k == chosen, name) && k != chosen {
                        actions.push(set_paper(*p));
                    }
                }
            });
        } else {
            card_label(ui, t!("panel.entity_info.orientation"));
            use crate::workspaces::common::paper::{ORIENTATIONS, orientation};
            let portrait = paper.is_portrait();
            crate::kit::widgets::ChoiceList::new(("drawing_orientation", id.0), orientation(portrait)).width(width).show(ui, |list| {
                for o in ORIENTATIONS {
                    if list.item(portrait == o, orientation(o)) && o != portrait {
                        actions.push(set_paper(paper.oriented(o)));
                    }
                }
            });
        }
    });
    sheet_grid_row(ui, cx, sheet, actions);
    sheet_border_rows(ui, cx, sheet, actions);
    let names = field_rows(d.field_names(&sheet.elements), Some(&sheet.props));
    value_rows(ui, doc, &ValuesOn::Sheet(sheet), names, field, actions);
}

/// The sheet's grid.
fn sheet_grid_row(ui: &mut egui::Ui, cx: DrawingCx<'_>, sheet: &Sheet, actions: &mut Vec<Action>) {
    let DrawingCx { units, field, .. } = cx;
    let (id, paper) = (sheet.id, sheet.paper);
    // The grid the points drawn snap to when nothing else is near (docs/ui/drawing.md#snapping).
    card_label(ui, t!("panel.entity_info.grid"));
    let grid_label = |g: f64| if g > 0.0 { format!("{} mm", units.number(g)) } else { t!("drawing.grid_none") };
    crate::kit::widgets::ChoiceList::new(("drawing_grid", id.0), grid_label(sheet.grid)).width(field).show(ui, |list| {
        for g in [0.0, 1.0, 2.0, 5.0, 10.0] {
            if list.item(sheet.grid == g, grid_label(g)) && g != sheet.grid {
                actions.push(Action::apply(Operation::SetSheet {
                    sheet: id,
                    name: sheet.name.clone(),
                    paper,
                    grid: g,
                    border: sheet.border,
                }));
            }
        }
    });
}

/// The width a border comes with (paper millimetres).
const BORDER_MM: f64 = 0.25;

/// The sheet's frame, drawn from its paper (docs/ui/drawing.md#compositions).
fn sheet_border_rows(ui: &mut egui::Ui, cx: DrawingCx<'_>, sheet: &Sheet, actions: &mut Vec<Action>) {
    let (id, paper) = (sheet.id, sheet.paper);
    let mut set = |border| {
        actions.push(Action::apply(Operation::SetSheet { sheet: id, name: sheet.name.clone(), paper, grid: sheet.grid, border }));
    };
    if let Some(on) = border_check(ui, "drawing_border", sheet.border.is_some()) {
        set(on.then_some(Border { margin: 10.0, width: BORDER_MM }));
    }
    let Some(b) = sheet.border else { return };
    card_abreast::<2>(ui, PAIR_LEAST, |ui, k, width| {
        if k == 1 {
            if let Some(width) = border_width_row(ui, cx, id, b.width, width) {
                set(Some(Border { width, ..b }));
            }
            return;
        }
        let margin = Value::Length(b.margin);
        if let Some(Value::Length(margin)) = typed_row(ui, t!("panel.entity_info.margin"), (id, 16), &margin, cx.doc.settings(), width) {
            set(Some(Border { margin, ..b }));
        }
    });
}

/// Whether the sheet or a view has a border, its box named `handle`. What it becomes.
fn border_check(ui: &mut egui::Ui, handle: &str, mut on: bool) -> Option<bool> {
    let check = card_check(ui, &mut on, t!("panel.entity_info.border"), true);
    crate::kit::handles::publish(|| handle.to_owned(), check.rect);
    check.changed().then_some(on)
}

/// How wide the border of `id` is. The width typed.
fn border_width_row(ui: &mut egui::Ui, cx: DrawingCx<'_>, id: Id, width: f64, field: f32) -> Option<f64> {
    match typed_row(ui, t!("panel.entity_info.border_width"), (id, 17), &Value::Length(width), cx.doc.settings(), field) {
        Some(Value::Length(width)) => Some(width),
        _ => None,
    }
}

/// A row of the entity info holding a value of its kind (a length, an angle), shown and typed in
/// the document's units. The value typed.
fn typed_row(
    ui: &mut egui::Ui,
    label: String,
    key: (Id, u8),
    value: &skraft_model::Value,
    settings: &skraft_model::Settings,
    width: f32,
) -> Option<skraft_model::Value> {
    card_label(ui, label);
    // Its « × »: back to 0.
    typed_field(ui, key, value, settings, Field::number(width, "0"))
}

/// [`typed_row`]'s field, looking as `f`.
fn typed_field(
    ui: &mut egui::Ui,
    key: (Id, u8),
    value: &skraft_model::Value,
    settings: &skraft_model::Settings,
    f: Field<'_>,
) -> Option<skraft_model::Value> {
    let f = Field { handle: Some(format!("drawing_value:{}:{}", key.0.0, key.1)), ..f };
    let id = ui.make_persistent_id(("drawing_typed", key));
    // Exact: on paper a line of 0.25 mm is no « ~ 0 », whatever the precision of the model's.
    let exact = value.exact(settings);
    let typed = framed_field(ui, id, &exact, &exact, f);
    typed.and_then(|t| skraft_model::Value::typed(&value.kind(), &t, settings, Some(value)))
}

/// What a field's value is set on, in the entity info.
pub(super) enum ValuesOn<'a> {
    Document,
    Presentation(&'a skraft_model::Presentation),
    Sheet(&'a skraft_model::Sheet),
    /// An occurrence on `sheet` under the occurrences `above`.
    Occurrence {
        id: Id,
        occurrence: &'a skraft_model::drawing::Occurrence,
        sheet: Id,
        above: &'a [Id],
    },
}

/// The fields to list: those `names` Skraft does not fill itself, and those `props` has a value
/// for, under the name a text gives them.
fn field_rows(names: std::collections::BTreeSet<String>, props: Option<&skraft_model::Props>) -> Vec<String> {
    let held = props.into_iter().flat_map(|p| p.iter()).map(|(k, _)| k.strip_prefix("user.").unwrap_or(k).to_owned());
    let all: std::collections::BTreeSet<String> = names.into_iter().chain(held).collect();
    crate::workspaces::drawing::sheet::custom_fields(all)
}

/// The fields `names`, a row each: the value set on `on`, typed over or emptied; while it has
/// none, faint, the one it takes from above (docs/ui/drawing.md#fields).
fn value_rows(ui: &mut egui::Ui, doc: &Document, on: &ValuesOn<'_>, names: Vec<String>, width: f32, actions: &mut Vec<Action>) {
    use skraft_model::{FieldOn, Value, ValueKind, field_key};
    if names.is_empty() {
        return;
    }
    card_row(ui);
    card_row(ui);
    crate::kit::style::section_title(ui, t!("panel.entity_info.values"));
    let d = doc.drawing();
    let settings = doc.settings();
    let root = doc.component(doc.root()).ok().map(|c| &c.props);
    let owner = match on {
        ValuesOn::Document => doc.root().0,
        ValuesOn::Presentation(p) => p.id.0,
        ValuesOn::Sheet(s) => s.id.0,
        ValuesOn::Occurrence { id, .. } => id.0,
    };
    for name in names {
        let key = field_key(&name);
        let in_root = root.and_then(|p| p.get(&key));
        let (own, above): (Option<&Value>, Option<&Value>) = match on {
            ValuesOn::Document => (in_root, None),
            ValuesOn::Presentation(p) => (p.props.get(&key), in_root),
            ValuesOn::Sheet(s) => (s.props.get(&key), d.presentation_of(s.id).and_then(|p| p.props.get(&key)).or(in_root)),
            ValuesOn::Occurrence { occurrence, sheet, above, .. } => (occurrence.props.get(&key), doc.field(*sheet, above, &key)),
        };
        card_label(ui, &name);
        let hint = above.map(|v| v.shown(settings));
        let shown = own.map_or_else(String::new, |v| v.shown(settings));
        let exact = own.map_or_else(String::new, |v| v.exact(settings));
        let f =
            Field { hint: hint.as_deref(), empty_applies: true, handle: Some(format!("drawing_field_value:{name}")), ..Field::text(width) };
        let id = ui.make_persistent_id(("drawing_field_value", owner, &key));
        let typed = framed_field(ui, id, &shown, &exact, f);
        let Some(text) = typed else { continue };
        // Of the kind it has or inherits; emptied, it is taken off.
        let value = (!text.is_empty()).then(|| {
            let kind = own.or(above).map_or(ValueKind::Text, Value::kind);
            Value::typed(&kind, &text, settings, own).unwrap_or(Value::Text(text))
        });
        actions.push(Action::apply(match on {
            ValuesOn::Document => Operation::SetProps {
                target: skraft_model::PropTarget::Component(doc.root()),
                props: std::collections::BTreeMap::from([(key, value)]),
            },
            ValuesOn::Presentation(p) => Operation::SetField { on: FieldOn::Presentation(p.id), key, value },
            ValuesOn::Sheet(s) => Operation::SetField { on: FieldOn::Sheet(s.id), key, value },
            ValuesOn::Occurrence { id, .. } => Operation::SetField { on: FieldOn::Occurrence(*id), key, value },
        }));
    }
}

/// The entity info of the document in « Mise en plan »: its name, the values of its fields.
fn document_info(ui: &mut egui::Ui, doc: &Document, title: &str, field: f32, actions: &mut Vec<Action>) {
    CardHead::new(icons::MODEL, t!("panel.entity_info.type_document")).detail(title, t!("panel.entity_info.name")).show(ui);
    // The dimensions' text height, where one has none of its own.
    let now = doc.drawing().dim_text.unwrap_or(skraft_model::DIM_TEXT_MM);
    card_label(ui, t!("panel.entity_info.dim_text"));
    crate::kit::widgets::ChoiceList::new("drawing_dim_text_default", mm(now)).width(field).show(ui, |list| {
        for v in DIM_TEXTS {
            if list.item(now == v, mm(v)) && now != v {
                actions.push(Action::apply(Operation::SetDimText { size: v }));
            }
        }
    });
    let names = crate::workspaces::drawing::sheet::custom_fields(doc.drawing().all_field_names());
    value_rows(ui, doc, &ValuesOn::Document, names, field, actions);
}

/// The entity info of a presentation: its name, its sheets, where its projected views go, the
/// values of its fields.
fn presentation_info(ui: &mut egui::Ui, doc: &Document, p: &skraft_model::Presentation, field: f32, actions: &mut Vec<Action>) {
    use skraft_model::Projection;
    let d = doc.drawing();
    CardHead::new(icons::DRAWING, t!("panel.entity_info.type_presentation")).show(ui);
    card_label(ui, t!("panel.entity_info.name"));
    if let Some(name) = text_field(ui, (p.id, 18), &p.name, field) {
        actions.push(Action::apply(Operation::SetPresentation { presentation: p.id, name, projection: p.projection }));
    }
    card_label(ui, t!("panel.entity_info.sheets"));
    ui.label(p.sheets.len().to_string());
    card_label(ui, t!("panel.entity_info.projection"));
    let label = |x: Projection| match x {
        Projection::FirstAngle => t!("drawing.projection.first_angle"),
        Projection::ThirdAngle => t!("drawing.projection.third_angle"),
    };
    crate::kit::widgets::ChoiceList::new(("drawing_projection", p.id.0), label(p.projection)).width(field).show(ui, |list| {
        for x in [Projection::FirstAngle, Projection::ThirdAngle] {
            if list.item(p.projection == x, label(x)) && x != p.projection {
                actions.push(Action::apply(Operation::SetPresentation { presentation: p.id, name: p.name.clone(), projection: x }));
            }
        }
    });
    let used = p.sheets.iter().flat_map(|s| d.field_names(&s.elements)).collect();
    let names = field_rows(used, Some(&p.props));
    value_rows(ui, doc, &ValuesOn::Presentation(p), names, field, actions);
}

/// A text field's name in the « Insérer un champ » menu.
fn field_name(f: &str) -> String {
    match f {
        "document" => t!("drawing.field.document"),
        "date" => t!("drawing.field.date"),
        "sheet" => t!("drawing.field.sheet"),
        "sheet.number" => t!("drawing.field.sheet_number"),
        "sheet.count" => t!("drawing.field.sheet_count"),
        "scale" => t!("drawing.field.scale"),
        other => other.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use skraft_model::{Corner, Paper, Place};

    use super::*;

    #[test]
    fn an_occurrence_is_placed_by_its_box_s_corner_of_its_anchor() {
        // A title block 40 × 20 at the bottom right of an A4, 10 mm in, its origin at its middle.
        let paper = Paper::A4;
        let (lo, hi) = (DVec2::new(247.0, 10.0), DVec2::new(287.0, 30.0));
        let place = Place::anchored(Corner::BottomRight, DVec2::new(-30.0, 20.0));
        assert_eq!(place.origin(Some(paper)), DVec2::new(267.0, 20.0));
        let shown = |p: Place| p.at + box_corner(p.corner, lo, hi) - p.origin(Some(paper));
        assert_eq!(shown(place), DVec2::new(-10.0, 10.0));
        // Free, the same box: its low corner on the sheet.
        assert_eq!(shown(place.with_corner(None, paper)), lo);
        assert_eq!(shown(place.with_corner(Some(Corner::TopLeft), paper)), DVec2::new(247.0, 30.0 - 210.0));
    }

    #[test]
    fn an_occurrence_turns_about_its_box_s_middle() {
        let paper = Paper::A4;
        // Its origin 20 left of the middle (267, 20), anchored at the bottom right.
        let place = Place::anchored(Corner::BottomRight, DVec2::new(-50.0, 20.0));
        let turned = turned_about(place, paper, DVec2::new(267.0, 20.0), std::f64::consts::FRAC_PI_2);
        // A quarter turn takes the origin 20 below the middle; the anchor stays.
        assert!(turned.origin(Some(paper)).distance(DVec2::new(267.0, 0.0)) < 1e-9);
        assert_eq!((turned.corner, turned.rotation), (Some(Corner::BottomRight), std::f64::consts::FRAC_PI_2));
        // Turned back: where it was.
        let back = turned_about(turned, paper, DVec2::new(267.0, 20.0), 0.0);
        assert!(back.at.distance(place.at) < 1e-9);
    }
}
