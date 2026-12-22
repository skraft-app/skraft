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
use crate::kit::style::Tip;
use crate::kit::widgets::{Field, OPTION_HEIGHT, framed_field};
use crate::workspaces::common::cards::{field_label, info_field_width, info_grid, info_label_width, text_field};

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
    let field = info_field_width(ui);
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
        info_grid(ui).show(ui, |ui| element_rows(ui, cx, el, sheet, st, actions));
        return;
    }
    if let Some((id, view)) = crate::workspaces::drawing::sheet::selected_view(editor, st) {
        info_grid(ui).show(ui, |ui| view_rows(ui, cx, id, view, st, actions));
        return;
    }
    info_grid(ui).show(ui, |ui| sheet_rows(ui, cx, sheet, actions));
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
        DimKind::Angle { .. } => t!("drawing.dim.angle"),
        DimKind::Chamfer { .. } => t!("drawing.dim.chamfer"),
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
    st: &crate::workspaces::drawing::sheet::SheetState,
    actions: &mut Vec<Action>,
) {
    let DrawingCx { editor, d, .. } = cx;
    let id = el.id;
    ui.label(t!("panel.entity_info.type"));
    ui.label(element_type(&el.kind));
    ui.end_row();
    // A dimension's value as the model is now, or why it has none.
    if let ElementKind::Dimension(dim) = &el.kind
        && let Some(s) = crate::workspaces::drawing::sheet::dim_shape(editor, dim, d.projection_of(dim.view))
    {
        ui.label(t!("panel.entity_info.value"));
        if s.orphan {
            ui.colored_label(ui.visuals().error_fg_color, t!("drawing.dim.orphan")).on_hover_text(t!("drawing.dim.orphan_tip"));
        } else if s.unseen {
            ui.label(format!("{} ({})", s.text, t!("drawing.dim.unseen"))).on_hover_text(t!("drawing.dim.unseen_tip"));
        } else {
            ui.label(&s.text);
        }
        ui.end_row();
    }
    if let ElementKind::Dimension(dim) = &el.kind {
        dim_text_row(ui, cx, id, dim, actions);
        if matches!(dim.kind, skraft_model::DimKind::Linear { .. }) {
            dim_layout_rows(ui, cx, id, dim, actions);
        }
    }
    if let ElementKind::Text { at, text, size } = &el.kind {
        text_rows(ui, cx, id, (at, text, size), actions);
    }
    // An occurrence: its definition, its place, its values.
    if let ElementKind::Occurrence(i) = &el.kind {
        occurrence_rows(ui, cx, id, i, sheet, (&st.open, st.box_of(id)), actions);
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
    let DrawingCx { d, field, .. } = cx;
    let default = t!("drawing.dim.text_default", size = mm(d.dim_text.unwrap_or(skraft_model::DIM_TEXT_MM)));
    let set = |text: Option<f64>| {
        Action::Apply(Operation::SetElement { element: id, kind: ElementKind::Dimension(skraft_model::Dimension { text, ..dim.clone() }) })
    };
    field_label(ui, t!("panel.entity_info.text_size"));
    let shown = dim.text.map_or_else(|| default.clone(), mm);
    crate::kit::widgets::ChoiceList::new(("drawing_dim_text", id.0), shown).width(field).show(ui, |list| {
        if list.item(dim.text.is_none(), default.clone()) && dim.text.is_some() {
            actions.push(set(None));
        }
        for v in DIM_TEXTS {
            if list.item(dim.text == Some(v), mm(v)) && dim.text != Some(v) {
                actions.push(set(Some(v)));
            }
        }
    });
    ui.end_row();
}

/// A linear dimension's text place along its line and its arrows' way: automatic, or its own.
fn dim_layout_rows(ui: &mut egui::Ui, cx: DrawingCx<'_>, id: Id, dim: &skraft_model::Dimension, actions: &mut Vec<Action>) {
    use skraft_model::{DimArrows, DimPlace};
    let field = cx.field;
    let set = |d: skraft_model::Dimension| Action::Apply(Operation::SetElement { element: id, kind: ElementKind::Dimension(d) });
    let places = [
        (DimPlace::Auto, t!("drawing.dim.place_auto")),
        (DimPlace::Before, t!("drawing.dim.place_before")),
        (DimPlace::Middle, t!("drawing.dim.place_middle")),
        (DimPlace::After, t!("drawing.dim.place_after")),
    ];
    field_label(ui, t!("panel.entity_info.text"));
    let shown = places.iter().find(|(p, _)| *p == dim.place).map(|(_, s)| s.clone()).unwrap_or_default();
    crate::kit::widgets::ChoiceList::new(("drawing_dim_place", id.0), shown).width(field).handle("drawing_dim_place").show(ui, |list| {
        for (place, label) in &places {
            if list.item(dim.place == *place, label.clone()) && dim.place != *place {
                actions.push(set(skraft_model::Dimension { place: *place, ..dim.clone() }));
            }
        }
    });
    ui.end_row();
    let arrows = [
        (DimArrows::Auto, t!("drawing.dim.arrows_auto")),
        (DimArrows::Inside, t!("drawing.dim.arrows_inside")),
        (DimArrows::Outside, t!("drawing.dim.arrows_outside")),
    ];
    field_label(ui, t!("panel.entity_info.arrows"));
    let shown = arrows.iter().find(|(a, _)| *a == dim.arrows).map(|(_, s)| s.clone()).unwrap_or_default();
    crate::kit::widgets::ChoiceList::new(("drawing_dim_arrows", id.0), shown).width(field).handle("drawing_dim_arrows").show(ui, |list| {
        for (way, label) in &arrows {
            if list.item(dim.arrows == *way, label.clone()) && dim.arrows != *way {
                actions.push(set(skraft_model::Dimension { arrows: *way, ..dim.clone() }));
            }
        }
    });
    ui.end_row();
}

/// A text's words, with the fields to put in them, and its size.
fn text_rows(ui: &mut egui::Ui, cx: DrawingCx<'_>, id: Id, (at, text, size): (&glam::DVec2, &String, &f64), actions: &mut Vec<Action>) {
    let DrawingCx { d, field, .. } = cx;
    let set =
        |text: String, size: f64| Action::Apply(Operation::SetElement { element: id, kind: ElementKind::Text { at: *at, text, size } });
    field_label(ui, t!("panel.entity_info.text"));
    ui.vertical(|ui| {
        // The words as typed, applied when the field is left.
        let key = ui.make_persistent_id(("drawing_text", id.0));
        let mut buf: String = ui.data(|m| m.get_temp::<String>(key)).unwrap_or_else(|| text.clone());
        let edit = ui.add(egui::TextEdit::multiline(&mut buf).desired_width(field).desired_rows(2));
        if edit.has_focus() {
            ui.data_mut(|m| m.insert_temp(key, buf.clone()));
        } else {
            ui.data_mut(|m| m.remove::<String>(key));
        }
        if edit.lost_focus() && buf != *text {
            actions.push(set(buf.clone(), *size));
        }
        // A field put at the end (docs/ui/drawing.md#fields).
        let append = |f: &str| set(format!("{text}{{{f}}}"), *size);
        field_menu(ui, d, id, &append, actions);
    });
    ui.end_row();
    ui.label(t!("panel.entity_info.text_size"));
    let mut v = *size;
    if ui.add(egui::DragValue::new(&mut v).speed(0.1).range(0.5..=200.0).suffix(" mm")).changed() {
        actions.push(set(text.clone(), v));
    }
    ui.end_row();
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
    let DrawingCx { doc, d, units, field, .. } = cx;
    let set_place = |place: Place| {
        Action::Apply(Operation::SetElement { element: id, kind: ElementKind::Occurrence(Occurrence { place, ..i.clone() }) })
    };
    let composition = d.composition(i.composition);
    if let Some(b) = composition {
        field_label(ui, t!("panel.entity_info.name"));
        if let Some(name) = text_field(ui, (id, 12), &b.name, field) {
            actions.push(Action::Apply(Operation::RenameComposition { composition: b.id, name }));
        }
        ui.end_row();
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
        field_label(ui, t!("panel.entity_info.anchor"));
        crate::kit::widgets::ChoiceList::new(("drawing_anchor", id.0), label(i.place.corner)).width(field).show(ui, |list| {
            for c in [None, Some(Corner::BottomLeft), Some(Corner::BottomRight), Some(Corner::TopLeft), Some(Corner::TopRight)] {
                if list.item(i.place.corner == c, label(c)) && i.place.corner != c {
                    actions.push(set_place(i.place.with_corner(c, sheet.paper)));
                }
            }
        });
        ui.end_row();
    }
    // Its box's corner the anchor names, not its origin, which nothing shows.
    let k = bx.map_or(DVec2::ZERO, |(lo, hi)| box_corner(i.place.corner, lo, hi) - i.place.origin(Some(sheet.paper)));
    let at = i.place.at;
    let shown = at + k;
    if let Some(Value::Length(x)) = typed_row(ui, "X".to_owned(), (id, 13), &Value::Length(shown.x), units, field) {
        actions.push(set_place(Place { at: DVec2::new(x - k.x, at.y), ..i.place }));
    }
    if let Some(Value::Length(y)) = typed_row(ui, "Y".to_owned(), (id, 14), &Value::Length(shown.y), units, field) {
        actions.push(set_place(Place { at: DVec2::new(at.x, y - k.y), ..i.place }));
    }
    let turn = Value::Angle(i.place.rotation);
    if let Some(Value::Angle(r)) = typed_row(ui, t!("panel.entity_info.rotation"), (id, 15), &turn, units, field) {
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
    let set = |v: View| Action::Apply(Operation::SetElement { element: id, kind: ElementKind::View(v) });
    ui.label(t!("panel.entity_info.type"));
    ui.label(match view.kind {
        ViewKind::Base { .. } => t!("panel.entity_info.type_view"),
        ViewKind::Projected { .. } => t!("panel.entity_info.type_projected_view"),
    });
    ui.end_row();
    field_label(ui, t!("panel.entity_info.name"));
    if let Some(name) = text_field(ui, (id, 10), &view.name, field) {
        actions.push(set(View { name, ..view.clone() }));
    }
    ui.end_row();
    match &view.kind {
        ViewKind::Base { .. } => base_view_rows(ui, cx, id, view, st, actions),
        ViewKind::Projected { .. } => projected_view_rows(ui, d, id, view),
    }
    if let ViewKind::Base { look, .. } = &view.kind {
        ui.label(t!("panel.entity_info.view_frame"));
        let automatic = view.crop.is_none() && look.frame().1.is_none();
        ui.label(if automatic { t!("drawing.frame_auto") } else { t!("drawing.frame_free") });
        ui.end_row();
    }
    field_label(ui, t!("panel.entity_info.style"));
    let label = |s: ViewStyle| match s {
        ViewStyle::Lines => t!("menu.drawing.style_lines"),
        ViewStyle::VisibleLines => t!("menu.drawing.style_visible_lines"),
        ViewStyle::Rendered => t!("menu.drawing.style_rendered"),
        ViewStyle::Hybrid => t!("menu.drawing.style_hybrid"),
    };
    crate::kit::widgets::ChoiceList::new(("drawing_style", id.0), label(view.style)).width(field).show(ui, |list| {
        for s in ViewStyle::ALL {
            if list.item(view.style == s, label(s)) {
                actions.push(set(View { style: s, ..view.clone() }));
            }
        }
    });
    ui.end_row();
    // Its picture on a clear ground, what lies under it showing through.
    field_label(ui, t!("panel.entity_info.view_transparent"));
    let mut on = view.transparent;
    let check = ui.checkbox(&mut on, "");
    crate::kit::handles::publish(|| "drawing_view_transparent".into(), check.rect);
    if check.changed() {
        actions.push(set(View { transparent: on, ..view.clone() }));
    }
    ui.end_row();
    // Its tangent joins: as the other edges, thin, or left out.
    field_label(ui, t!("panel.entity_info.view_tangent_edges"));
    crate::kit::widgets::ChoiceList::new(("drawing_tangent_edges", id.0), view.tangent_edges.name()).width(field).show(ui, |list| {
        for mode in skraft_model::TangentEdges::ALL {
            if list.item(view.tangent_edges == mode, mode.name()) {
                actions.push(set(View { tangent_edges: mode, ..view.clone() }));
            }
        }
    });
    ui.end_row();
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
    ui.label(t!("panel.entity_info.subject"));
    let shows = match subject {
        Subject::Model => t!("drawing.subject.model"),
        Subject::Component(c) => doc.component(*c).map_or_else(|_| "—".into(), |c| c.name.clone()),
        Subject::Occurrences(paths) => t!("drawing.subject.occurrences", count = paths.len()),
    };
    // Changed in the dialog a new view is chosen in (decision 0051).
    let change = crate::kit::widgets::TextButton::new(shows).size(egui::vec2(field, ui.spacing().interact_size.y)).show(ui);
    crate::kit::handles::publish(|| "view_subject".into(), change.rect);
    if change.tip(t!("drawing.picker.change_tip")).clicked() {
        let purpose = crate::workspaces::drawing::dialogs::view_picker::Purpose::Change(id);
        st.picker = Some(crate::workspaces::drawing::dialogs::view_picker::ViewPicker::new(doc, purpose, subject.clone()));
    }
    ui.end_row();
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
    let set = |v: View| Action::Apply(Operation::SetElement { element: id, kind: ElementKind::View(v) });
    view_subject_row(ui, doc, st, id, subject, field);
    // Another scale shows the same part of it; another direction, the whole.
    let was = look;
    let base = |look: Look, s: f64| View {
        crop: if look == *was { view.crop.map(|c| c.scaled(s / *scale)) } else { None },
        kind: ViewKind::Base { subject: subject.clone(), look, scale: s, at: *at },
        ..view.clone()
    };
    field_label(ui, t!("panel.entity_info.direction"));
    let shown = match look {
        Look::Standard(d) => direction_label(*d),
        Look::Camera { .. } => t!("drawing.direction.camera"),
    };
    crate::kit::widgets::ChoiceList::new(("drawing_direction", id.0), shown).width(field).handle("drawing_direction").show(ui, |list| {
        for d in [Direction::Front, Direction::Back, Direction::Left, Direction::Right, Direction::Top, Direction::Bottom, Direction::Iso] {
            if list.item(*look == Look::Standard(d), direction_label(d)) {
                actions.push(set(base(Look::Standard(d), *scale)));
            }
        }
        list.separator();
        // The 3D view's camera now, perspective or parallel.
        if list.item(matches!(look, Look::Camera { .. }), t!("drawing.direction.camera")) {
            // A perspective keeps the frame the view has now.
            let size = d.resolve(id).map_or(glam::DVec2::splat(100.0), |r| {
                let (lo, hi) = crate::workspaces::drawing::sheet::view_frame(editor, &r);
                (hi - lo).max(glam::DVec2::splat(10.0))
            });
            let look = crate::workspaces::drawing::dialogs::view_framer::camera_look(doc, subject, &editor.camera, size);
            actions.push(set(base(look, *scale)));
        }
    });
    ui.end_row();
    if look.frame().1.is_some() {
        ui.label(t!("panel.entity_info.scale"));
        ui.label(t!("drawing.no_scale"));
        ui.end_row();
    } else {
        field_label(ui, t!("panel.entity_info.scale"));
        crate::kit::widgets::ChoiceList::new(("drawing_scale", id.0), crate::workspaces::drawing::sheet::scale_label(*scale))
            .width(field)
            .handle("drawing_scale")
            .show(ui, |list| {
                for s in crate::workspaces::drawing::sheet::SCALES {
                    if list.item((s - scale).abs() < 1e-12, crate::workspaces::drawing::sheet::scale_label(*s)) {
                        actions.push(set(base(look.clone(), *s)));
                    }
                }
            });
        ui.end_row();
    }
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
    ui.label(t!("panel.entity_info.projected_from"));
    ui.label(format!("{base_name}, {side}"));
    ui.end_row();
    ui.label(t!("panel.entity_info.scale"));
    ui.label(d.resolve(id).map_or_else(String::new, |r| crate::workspaces::drawing::sheet::scale_label(r.scale)));
    ui.end_row();
}

/// The rows of the sheet.
fn sheet_rows(ui: &mut egui::Ui, cx: DrawingCx<'_>, sheet: &Sheet, actions: &mut Vec<Action>) {
    let DrawingCx { doc, d, units, field, .. } = cx;
    let id = sheet.id;
    let paper = sheet.paper;
    let portrait = paper.height > paper.width;
    let landscape = |p: Paper| if p.height > p.width { Paper { width: p.height, height: p.width } } else { p };
    let set_paper = |p: Paper, portrait: bool| {
        let p = landscape(p);
        let p = if portrait { Paper { width: p.height, height: p.width } } else { p };
        Action::Apply(Operation::SetSheet { sheet: id, name: sheet.name.clone(), paper: p, grid: sheet.grid, border: sheet.border })
    };
    const SIZES: [(&str, Paper); 5] = [("A4", Paper::A4), ("A3", Paper::A3), ("A2", Paper::A2), ("A1", Paper::A1), ("A0", Paper::A0)];
    let named = SIZES.iter().find(|(_, p)| *p == landscape(paper)).map(|(n, _)| n.to_string());
    ui.label(t!("panel.entity_info.type"));
    ui.label(t!("panel.entity_info.type_sheet"));
    ui.end_row();
    field_label(ui, t!("panel.entity_info.name"));
    if let Some(name) = text_field(ui, (id, 11), &sheet.name, field) {
        actions.push(Action::Apply(Operation::SetSheet { sheet: id, name, paper, grid: sheet.grid, border: sheet.border }));
    }
    ui.end_row();
    field_label(ui, t!("panel.entity_info.paper"));
    let shown = named.unwrap_or_else(|| format!("{} × {}", units.number(paper.width), units.number(paper.height)));
    crate::kit::widgets::ChoiceList::new(("drawing_paper", id.0), shown).width(field).show(ui, |list| {
        for (n, p) in SIZES {
            if list.item(p == landscape(paper), n) {
                actions.push(set_paper(p, portrait));
            }
        }
    });
    ui.end_row();
    field_label(ui, t!("panel.entity_info.orientation"));
    let orientation = |portrait: bool| if portrait { t!("drawing.paper.portrait") } else { t!("drawing.paper.landscape") };
    crate::kit::widgets::ChoiceList::new(("drawing_orientation", id.0), orientation(portrait)).width(field).show(ui, |list| {
        for o in [false, true] {
            if list.item(portrait == o, orientation(o)) && o != portrait {
                actions.push(set_paper(paper, o));
            }
        }
    });
    ui.end_row();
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
    field_label(ui, t!("panel.entity_info.grid"));
    let grid_label = |g: f64| if g > 0.0 { format!("{} mm", units.number(g)) } else { t!("drawing.grid_none") };
    crate::kit::widgets::ChoiceList::new(("drawing_grid", id.0), grid_label(sheet.grid)).width(field).show(ui, |list| {
        for g in [0.0, 1.0, 2.0, 5.0, 10.0] {
            if list.item(sheet.grid == g, grid_label(g)) && g != sheet.grid {
                actions.push(Action::Apply(Operation::SetSheet {
                    sheet: id,
                    name: sheet.name.clone(),
                    paper,
                    grid: g,
                    border: sheet.border,
                }));
            }
        }
    });
    ui.end_row();
}

/// The sheet's frame.
fn sheet_border_rows(ui: &mut egui::Ui, cx: DrawingCx<'_>, sheet: &Sheet, actions: &mut Vec<Action>) {
    let DrawingCx { units, field, .. } = cx;
    let (id, paper) = (sheet.id, sheet.paper);
    // Its frame, drawn from its paper (docs/ui/drawing.md#compositions).
    let set_border = |border: Option<Border>| {
        Action::Apply(Operation::SetSheet { sheet: id, name: sheet.name.clone(), paper, grid: sheet.grid, border })
    };
    field_label(ui, t!("panel.entity_info.border"));
    let mut on = sheet.border.is_some();
    let check = ui.checkbox(&mut on, "");
    crate::kit::handles::publish(|| "drawing_border".into(), check.rect);
    if check.changed() {
        actions.push(set_border(on.then_some(Border { margin: 10.0, width: 0.25 })));
    }
    ui.end_row();
    if let Some(b) = sheet.border {
        if let Some(Value::Length(margin)) = typed_row(ui, t!("panel.entity_info.margin"), (id, 16), &Value::Length(b.margin), units, field)
        {
            actions.push(set_border(Some(Border { margin, ..b })));
        }
        if let Some(Value::Length(width)) =
            typed_row(ui, t!("panel.entity_info.border_width"), (id, 17), &Value::Length(b.width), units, field)
        {
            actions.push(set_border(Some(Border { width, ..b })));
        }
    }
}

/// A row of the entity info holding a value of its kind (a length, an angle), shown and typed in
/// the document's units. The value typed.
fn typed_row(
    ui: &mut egui::Ui,
    label: String,
    key: (Id, u8),
    value: &skraft_model::Value,
    units: &Units,
    width: f32,
) -> Option<skraft_model::Value> {
    field_label(ui, label);
    // Its « × »: back to 0.
    let f = Field { handle: Some(format!("drawing_value:{}:{}", key.0.0, key.1)), ..Field::number(width, "0") };
    let id = ui.make_persistent_id(("drawing_typed", key));
    // Exact: on paper a line of 0.25 mm is no « ~ 0 », whatever the precision of the model's.
    let exact = value.exact(units);
    let typed = ui.vertical(|ui| framed_field(ui, id, &exact, &exact, f)).inner;
    ui.end_row();
    typed.and_then(|t| skraft_model::Value::typed(&value.kind(), &t, units, Some(value)))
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
    ui.weak(t!("panel.entity_info.values"));
    ui.label("");
    ui.end_row();
    let d = doc.drawing();
    let units = &doc.settings().units;
    let root = doc.component(doc.root()).ok().map(|c| &c.props);
    let owner = match on {
        ValuesOn::Document => doc.root().0,
        ValuesOn::Presentation(p) => p.id.0,
        ValuesOn::Sheet(s) => s.id.0,
        ValuesOn::Occurrence { id, .. } => id.0,
    };
    let label_width = info_label_width(ui);
    for name in names {
        let key = field_key(&name);
        let in_root = root.and_then(|p| p.get(&key));
        let (own, above): (Option<&Value>, Option<&Value>) = match on {
            ValuesOn::Document => (in_root, None),
            ValuesOn::Presentation(p) => (p.props.get(&key), in_root),
            ValuesOn::Sheet(s) => (s.props.get(&key), d.presentation_of(s.id).and_then(|p| p.props.get(&key)).or(in_root)),
            ValuesOn::Occurrence { occurrence, sheet, above, .. } => (occurrence.props.get(&key), doc.field(*sheet, above, &key)),
        };
        ui.vertical(|ui| {
            let size = egui::vec2(label_width, OPTION_HEIGHT);
            ui.allocate_ui_with_layout(size, egui::Layout::left_to_right(egui::Align::Center), |ui| {
                ui.add(egui::Label::new(&name).truncate());
            });
        });
        let hint = above.map(|v| v.shown(units));
        let shown = own.map_or_else(String::new, |v| v.shown(units));
        let exact = own.map_or_else(String::new, |v| v.exact(units));
        let f =
            Field { hint: hint.as_deref(), empty_applies: true, handle: Some(format!("drawing_field_value:{name}")), ..Field::text(width) };
        let id = ui.make_persistent_id(("drawing_field_value", owner, &key));
        let typed = ui.vertical(|ui| framed_field(ui, id, &shown, &exact, f)).inner;
        ui.end_row();
        let Some(text) = typed else { continue };
        // Of the kind it has or inherits; emptied, it is taken off.
        let value = (!text.is_empty()).then(|| {
            let kind = own.or(above).map_or(ValueKind::Text, Value::kind);
            Value::typed(&kind, &text, units, own).unwrap_or(Value::Text(text))
        });
        actions.push(Action::Apply(match on {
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
    info_grid(ui).show(ui, |ui| {
        ui.label(t!("panel.entity_info.type"));
        ui.label(t!("panel.entity_info.type_document"));
        ui.end_row();
        ui.label(t!("panel.entity_info.name"));
        ui.label(title);
        ui.end_row();
        // The dimensions' text height, where one has none of its own.
        let now = doc.drawing().dim_text.unwrap_or(skraft_model::DIM_TEXT_MM);
        field_label(ui, t!("panel.entity_info.dim_text"));
        crate::kit::widgets::ChoiceList::new("drawing_dim_text_default", mm(now)).width(field).show(ui, |list| {
            for v in DIM_TEXTS {
                if list.item(now == v, mm(v)) && now != v {
                    actions.push(Action::Apply(Operation::SetDimText { size: v }));
                }
            }
        });
        ui.end_row();
        let names = crate::workspaces::drawing::sheet::custom_fields(doc.drawing().all_field_names());
        value_rows(ui, doc, &ValuesOn::Document, names, field, actions);
    });
}

/// The entity info of a presentation: its name, its sheets, where its projected views go, the
/// values of its fields.
fn presentation_info(ui: &mut egui::Ui, doc: &Document, p: &skraft_model::Presentation, field: f32, actions: &mut Vec<Action>) {
    use skraft_model::Projection;
    let d = doc.drawing();
    info_grid(ui).show(ui, |ui| {
        ui.label(t!("panel.entity_info.type"));
        ui.label(t!("panel.entity_info.type_presentation"));
        ui.end_row();
        field_label(ui, t!("panel.entity_info.name"));
        if let Some(name) = text_field(ui, (p.id, 18), &p.name, field) {
            actions.push(Action::Apply(Operation::SetPresentation { presentation: p.id, name, projection: p.projection }));
        }
        ui.end_row();
        ui.label(t!("panel.entity_info.sheets"));
        ui.label(p.sheets.len().to_string());
        ui.end_row();
        field_label(ui, t!("panel.entity_info.projection"));
        let label = |x: Projection| match x {
            Projection::FirstAngle => t!("drawing.projection.first_angle"),
            Projection::ThirdAngle => t!("drawing.projection.third_angle"),
        };
        crate::kit::widgets::ChoiceList::new(("drawing_projection", p.id.0), label(p.projection)).width(field).show(ui, |list| {
            for x in [Projection::FirstAngle, Projection::ThirdAngle] {
                if list.item(p.projection == x, label(x)) && x != p.projection {
                    actions.push(Action::Apply(Operation::SetPresentation { presentation: p.id, name: p.name.clone(), projection: x }));
                }
            }
        });
        ui.end_row();
        let used = p.sheets.iter().flat_map(|s| d.field_names(&s.elements)).collect();
        let names = field_rows(used, Some(&p.props));
        value_rows(ui, doc, &ValuesOn::Presentation(p), names, field, actions);
    });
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

/// A standard direction's name.
pub(crate) fn direction_label(d: skraft_model::Direction) -> String {
    use skraft_model::Direction;
    match d {
        Direction::Front => t!("drawing.direction.front"),
        Direction::Back => t!("drawing.direction.back"),
        Direction::Left => t!("drawing.direction.left"),
        Direction::Right => t!("drawing.direction.right"),
        Direction::Top => t!("drawing.direction.top"),
        Direction::Bottom => t!("drawing.direction.bottom"),
        Direction::Iso => t!("drawing.direction.iso"),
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
