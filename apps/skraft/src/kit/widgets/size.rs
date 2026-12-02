//! A form's list of sizes (docs/ui/interface.md#forms), OpenCutList's sizes editor
//! (`jquery.ladb.editor-sizes.js`, `jquery.ladb.textinput-size.js`).

use super::button::{IconButton, Look, OPTION_HEIGHT};
use super::field::{field_stroke, select_all};
use super::menu::MenuEntry;
use crate::kit::style::Tip;
use crate::kit::{handles, icons};

/// The room between two rows, and between a row and its « − » (points).
const GAP: f32 = 6.0;
/// The side of « + » and « − » (points).
const TOOL: f32 = 20.0;
/// What a list's « − » takes after its fields, its room before it included (points).
pub(super) const TOOLS: f32 = GAP + TOOL;
/// The margin within a field, and the rooms of its « x », quantity and chevron (points).
const PAD: f32 = 6.0;
const CROSS: f32 = 28.0;
/// The room between a size's unit and its quantity's label: each value reads as a zone of its
/// own (points).
const ZONE: f32 = 12.0;
const QUANTITY: f32 = 34.0;
const CHEVRON: f32 = 16.0;

/// A row of a [`SizeList`]: one size, and how many there are.
pub(crate) struct SizeRow<'a> {
    /// Its length, and its width when it has one: as typed, or as shown when it is picked.
    pub(crate) dims: Vec<&'a mut String>,
    /// None: a size alone ([`size_input`]).
    pub(crate) quantity: Option<&'a mut String>,
    /// What cannot be read: one of its dimensions, its quantity.
    pub(crate) bad: (bool, bool),
}

/// What the user did in a [`SizeList`] this frame, other than typing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SizeEvent {
    Add,
    Remove(usize),
    /// The row takes the offered size of this index.
    Pick(usize, usize),
    /// The last entry of the menu of sizes.
    Action,
}

/// The sizes picked in a [`SizeList`] rather than typed.
pub(crate) struct Offered<'a> {
    /// Those no row has yet.
    pub(crate) sizes: &'a [String],
    /// The menu's last entry, after a separator (« Ajouter une taille »).
    pub(crate) action: &'a str,
}

/// The texts of a [`SizeList`].
pub(crate) struct SizeTexts<'a> {
    /// Within each field, faint: after a dimension, and before the quantity (« Qté »).
    pub(crate) unit: &'a str,
    pub(crate) quantity: &'a str,
    /// Shown faint in an empty cell: the length's, the width's, the quantity's (« ∞ »).
    pub(crate) hints: [&'a str; 3],
    /// Shown for no row (« Aucune »).
    pub(crate) none: &'a str,
    pub(crate) add: &'a str,
    pub(crate) remove: &'a str,
}

/// A list of sizes, each with its quantity, in one field a row: « 2440 mm x 1220 mm Qté ∞ ».
/// Typed, `x` (or `;`) goes to the next cell; `offered`, a click lists the sizes left. « − »
/// ends each row, « + » comes under them; the keys `+` and `-` do the same in a cell. A click on
/// « Aucun » adds the first. Handles: `<id>:<row>` the field, `<id>:<row>:<cell>` its typed
/// cells, `<id>:remove:<row>`, `<id>:add`, `<id>:pick:<k>` and `<id>:action` in its menu.
pub(crate) fn size_list(
    ui: &mut egui::Ui,
    id: &str,
    texts: &SizeTexts,
    offered: Option<Offered>,
    rows: &mut [SizeRow],
) -> Option<SizeEvent> {
    let mut event = None;
    let width = (ui.available_width() - GAP - TOOL).max(60.0);
    let count = rows.len();
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing = egui::Vec2::splat(GAP);
        if rows.is_empty() {
            let (rect, response) = ui.allocate_exact_size(egui::vec2(width, OPTION_HEIGHT), egui::Sense::click());
            let v = ui.visuals();
            let stroke = field_stroke(v, false, false, response.hovered());
            ui.painter().rect(rect, v.widgets.inactive.corner_radius, v.extreme_bg_color, stroke, egui::StrokeKind::Inside);
            text(ui, rect.shrink2(egui::vec2(PAD, 0.0)), egui::Align2::LEFT_CENTER, texts.none);
            handles::publish(|| format!("{id}:none"), rect);
            if response.clicked() {
                event = Some(SizeEvent::Add);
            }
        }
        for (k, row) in rows.iter_mut().enumerate() {
            ui.horizontal(|ui| {
                event = event.or(size_field(ui, id, k, width, texts, offered.as_ref(), row));
                let r = IconButton::new(icons::MINUS, TOOL, 12.0).look(Look::Framed).show(ui).tip(texts.remove);
                handles::publish(|| format!("{id}:remove:{k}"), r.rect);
                if r.clicked() {
                    event = Some(SizeEvent::Remove(k));
                }
            });
        }
        let more = offered.as_ref().is_none_or(|o| !o.sizes.is_empty());
        ui.horizontal(|ui| {
            ui.add_space((width - TOOL).max(0.0));
            let r = IconButton::new(icons::ADD, TOOL, 12.0).look(Look::Framed).enabled(more).show(ui).tip(texts.add);
            handles::publish_enabled(|| format!("{id}:add"), r.rect, more);
            // The row added pushes the button down: kept in sight, to add another.
            let added = egui::Id::unique("size_list_added").with(id);
            if ui.data(|d| d.get_temp::<usize>(added)).is_some_and(|before| count > before) {
                ui.data_mut(|d| d.remove::<usize>(added));
                r.scroll_to_me(None);
            }
            if r.clicked() {
                event = Some(SizeEvent::Add);
            }
            if event == Some(SizeEvent::Add) {
                if more {
                    ui.data_mut(|d| d.insert_temp(added, count));
                } else {
                    event = None;
                }
            }
        });
        // A typed row added takes the focus, and the last one left does once one is removed by
        // its key.
        if offered.is_none() {
            let typing = (0..count).any(|k| (0..3).any(|c| ui.memory(|m| m.has_focus(cell_id(id, k, c)))));
            match event {
                Some(SizeEvent::Add) => ui.memory_mut(|m| m.request_focus(cell_id(id, count, 0))),
                Some(SizeEvent::Remove(_)) if typing && count > 1 => ui.memory_mut(|m| m.request_focus(cell_id(id, count - 2, 0))),
                _ => {}
            }
        }
    });
    event
}

/// A size alone, across `ui`, in one field: « 500 mm x 300 mm », `x` (or `;`) going from the
/// length to the width. `bad`: it cannot be read. Handles as a [`size_list`]'s row 0.
pub(crate) fn size_input(ui: &mut egui::Ui, id: &str, unit: &str, hints: [&str; 2], dims: Vec<&mut String>, bad: bool) {
    let texts = SizeTexts { unit, quantity: "", hints: [hints[0], hints[1], ""], none: "", add: "", remove: "" };
    let width = ui.available_width();
    size_field(ui, id, 0, width, &texts, None, &mut SizeRow { dims, quantity: None, bad: (bad, false) });
}

/// The quantity's cell.
const QUANTITY_CELL: usize = 2;

/// The egui field of a cell: 0 the length, 1 the width, 2 the quantity.
fn cell_id(id: &str, row: usize, cell: usize) -> egui::Id {
    egui::Id::unique("size_list").with((id, row, cell))
}

/// One row's field, `width` wide.
fn size_field(
    ui: &mut egui::Ui,
    id: &str,
    k: usize,
    width: f32,
    texts: &SizeTexts,
    offered: Option<&Offered>,
    row: &mut SizeRow,
) -> Option<SizeEvent> {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, OPTION_HEIGHT), egui::Sense::click());
    handles::publish(|| format!("{id}:{k}"), rect);
    let focused = (0..3).any(|c| ui.memory(|m| m.has_focus(cell_id(id, k, c))));
    let menu_id = egui::Id::unique("size_list_menu").with((id, k));
    let open = egui::Popup::is_id_open(ui.ctx(), menu_id);
    let v = ui.visuals();
    let mut stroke = field_stroke(v, focused || open, false, response.hovered());
    if row.bad.0 || row.bad.1 {
        stroke.color = v.error_fg_color;
    }
    ui.painter().rect(rect, v.widgets.inactive.corner_radius, v.extreme_bg_color, stroke, egui::StrokeKind::Inside);

    // From the right: the chevron, the quantity, its label; the dimensions share the rest.
    let inner = rect.shrink2(egui::vec2(PAD, 0.0));
    let mut right = inner.right();
    let mut take = |w: f32| {
        right -= w;
        egui::Rect::from_x_y_ranges(right..=right + w, rect.y_range())
    };
    // Its room always in a list: the quantities of a form's lists line up.
    let alone = row.quantity.is_none();
    let chevron = take(if alone { 0.0 } else { CHEVRON });
    if offered.is_some() {
        icons::chevron(ui, egui::pos2(chevron.right() - CHEVRON / 2.0 + 2.0, chevron.center().y), 14.0, ui.visuals().text_color(), 0.0);
    }
    let quantity = take(if alone { 0.0 } else { QUANTITY });
    let font = egui::TextStyle::Body.resolve(ui.style());
    let wide = |t: &str| ui.painter().layout_no_wrap(t.to_owned(), font.clone(), egui::Color32::PLACEHOLDER).size().x;
    if !alone {
        let label = take(wide(texts.quantity) + ZONE);
        text(ui, label, egui::Align2::RIGHT_CENTER, texts.quantity);
    }
    let n = row.dims.len().max(1);
    let each = ((right - inner.left() - CROSS * (n - 1) as f32) / n as f32).max(10.0);
    let dims: Vec<egui::Rect> = (0..n)
        .map(|c| {
            egui::Rect::from_min_size(egui::pos2(inner.left() + c as f32 * (each + CROSS), rect.top()), egui::vec2(each, rect.height()))
        })
        .collect();
    for d in dims.iter().skip(1) {
        let cross = egui::Rect::from_x_y_ranges(d.left() - CROSS..=d.left(), rect.y_range());
        text(ui, cross, egui::Align2::CENTER_CENTER, "x");
    }

    let mut event = None;
    for (c, (at, value)) in dims.iter().zip(row.dims.iter_mut()).enumerate() {
        if offered.is_some() {
            let (painter, v) = (ui.painter_at(*at), ui.visuals());
            let unit = painter.text(at.right_center(), egui::Align2::RIGHT_CENTER, texts.unit, font.clone(), v.weak_text_color());
            let end = egui::pos2(unit.left() - ui.spacing().icon_spacing, at.center().y);
            painter.text(end, egui::Align2::RIGHT_CENTER, value.as_str(), font.clone(), v.text_color());
            continue;
        }
        let next = if c + 1 < n { Some(c + 1) } else { (!alone).then_some(QUANTITY_CELL) };
        event = event.or(cell(ui, id, (k, c), *at, value, (texts.hints[c.min(1)], texts.unit), next, !alone));
    }
    if let Some(value) = &mut row.quantity {
        event = event.or(cell(ui, id, (k, QUANTITY_CELL), quantity, value, (texts.hints[2], ""), None, true));
    }

    match offered {
        None => {
            if response.clicked() {
                ui.memory_mut(|m| m.request_focus(cell_id(id, k, 0)));
            }
        }
        Some(offered) => {
            let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
            egui::Popup::menu(&response).id(menu_id).style(crate::kit::style::menu).show(|ui| {
                crate::kit::style::menu_under(ui, width);
                for (i, size) in offered.sizes.iter().enumerate() {
                    if MenuEntry::new(size.as_str()).handle(format!("{id}:pick:{i}")).show(ui) {
                        event = Some(SizeEvent::Pick(k, i));
                    }
                }
                if !offered.sizes.is_empty() {
                    ui.separator();
                }
                if MenuEntry::new(format!("{}…", offered.action)).icon(icons::ADD).handle(format!("{id}:action")).show(ui) {
                    event = Some(SizeEvent::Action);
                }
            });
        }
    }
    event
}

/// A typed cell (its row, its place) of a field, frameless; `next`, the cell `x` goes to, if
/// any; `listed`, in a list, `+` and `-` add and remove rows (else typed: `500+20`).
#[allow(clippy::too_many_arguments)]
fn cell(
    ui: &mut egui::Ui,
    id: &str,
    (k, c): (usize, usize),
    at: egui::Rect,
    value: &mut String,
    (hint, unit): (&str, &str),
    next: Option<usize>,
    listed: bool,
) -> Option<SizeEvent> {
    let field = cell_id(id, k, c);
    let mut event = None;
    // Its keys, taken before the field sees them.
    if ui.memory(|m| m.has_focus(field)) {
        match take_key(ui, c == QUANTITY_CELL, listed) {
            Some(Key::Next) => {
                if let Some(next) = next {
                    ui.memory_mut(|m| m.request_focus(cell_id(id, k, next)));
                }
            }
            Some(Key::Add) => event = Some(SizeEvent::Add),
            Some(Key::Remove) => event = Some(SizeEvent::Remove(k)),
            None => {}
        }
    }
    let weak = ui.visuals().weak_text_color();
    let mut edit = egui::TextEdit::singleline(value)
        .id(field)
        .frame(egui::Frame::NONE)
        .desired_width(at.width())
        .min_size(at.size())
        .align(egui::Align2::RIGHT_CENTER)
        .hint_text(hint);
    if !unit.is_empty() {
        edit = edit.suffix(egui::RichText::new(unit).color(weak));
    }
    let builder = egui::UiBuilder::new().id_salt(field).max_rect(at).layout(egui::Layout::left_to_right(egui::Align::Center));
    // A child of its own: the cell leaves the row's cursor after the whole field.
    let r = ui.new_child(builder).add(edit);
    handles::publish(|| format!("{id}:{k}:{c}"), at);
    if r.gained_focus() {
        select_all(ui, &r, value);
    }
    event
}

/// A key of the list, typed in a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Key {
    Next,
    Add,
    Remove,
}

/// The list's key that the text `typed` is; in a quantity, a comma is none's and goes nowhere.
fn key(typed: &str, quantity: bool, listed: bool) -> Option<Key> {
    match typed {
        "x" | "X" | ";" => Some(Key::Next),
        "," if quantity => Some(Key::Next),
        "+" if listed => Some(Key::Add),
        "-" if listed => Some(Key::Remove),
        _ => None,
    }
}

/// The first key of the list typed this frame, taken from the input.
fn take_key(ui: &egui::Ui, quantity: bool, listed: bool) -> Option<Key> {
    ui.input_mut(|i| {
        let (at, found) = i.events.iter().enumerate().find_map(|(at, e)| match e {
            egui::Event::Text(t) => key(t, quantity, listed).map(|k| (at, k)),
            _ => None,
        })?;
        i.events.remove(at);
        Some(found)
    })
}

/// `text` in `rect`, faint, cut to it.
fn text(ui: &egui::Ui, rect: egui::Rect, align: egui::Align2, text: &str) {
    let font = egui::TextStyle::Body.resolve(ui.style());
    ui.painter_at(rect).text(align.pos_in_rect(&rect), align, text, font, ui.visuals().weak_text_color());
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One frame of a typed list of `rows`, with `events`.
    fn frame(ctx: &egui::Context, rows: &mut [[String; 3]], events: Vec<egui::Event>) -> Option<SizeEvent> {
        let texts = SizeTexts { unit: "mm", quantity: "Qty", hints: ["Length", "Width", "1"], none: "None", add: "Add", remove: "Remove" };
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0))),
            events,
            ..Default::default()
        };
        let mut event = None;
        ctx.run_ui(input, |ui| {
            let mut shown: Vec<SizeRow> =
                rows.iter_mut().map(|[l, w, q]| SizeRow { dims: vec![l, w], quantity: Some(q), bad: (false, false) }).collect();
            event = event.or(size_list(ui, "test", &texts, None, &mut shown));
        })
        .textures_delta
        .clear();
        event
    }

    fn typed(t: &str) -> Vec<egui::Event> {
        vec![egui::Event::Text(t.to_owned())]
    }

    #[test]
    fn a_size_is_typed_in_one_go() {
        let ctx = egui::Context::default();
        let mut rows = vec![[String::new(), String::new(), String::new()]];
        frame(&ctx, &mut rows, Vec::new());
        ctx.memory_mut(|m| m.request_focus(cell_id("test", 0, 0)));
        frame(&ctx, &mut rows, Vec::new());
        for t in ["1850", "x", "900", "x", "2"] {
            assert_eq!(frame(&ctx, &mut rows, typed(t)), None);
            frame(&ctx, &mut rows, Vec::new());
        }
        assert_eq!(rows[0], ["1850", "900", "2"]);
        assert_eq!(frame(&ctx, &mut rows, typed("x")), None);
        assert_eq!(rows[0][2], "2", "nothing after the quantity");
    }

    #[test]
    fn plus_adds_a_row_that_takes_the_focus_and_minus_removes_it() {
        let ctx = egui::Context::default();
        let mut rows = vec![["1".to_owned(), "2".to_owned(), String::new()]];
        frame(&ctx, &mut rows, Vec::new());
        ctx.memory_mut(|m| m.request_focus(cell_id("test", 0, 2)));
        frame(&ctx, &mut rows, Vec::new());
        assert_eq!(frame(&ctx, &mut rows, typed("+")), Some(SizeEvent::Add));
        rows.push(Default::default());
        frame(&ctx, &mut rows, Vec::new());
        assert!(ctx.memory(|m| m.has_focus(cell_id("test", 1, 0))));
        assert_eq!(frame(&ctx, &mut rows, typed("-")), Some(SizeEvent::Remove(1)));
        rows.pop();
        frame(&ctx, &mut rows, Vec::new());
        assert!(ctx.memory(|m| m.has_focus(cell_id("test", 0, 0))));
        assert_eq!(rows[0], ["1", "2", ""], "the keys are not typed");
    }

    #[test]
    fn sums_are_typed_in_a_size_alone() {
        assert_eq!(key("+", false, false), None);
        assert_eq!(key("-", false, false), None);
        assert_eq!(key(",", false, false), None, "a decimal comma");
        assert_eq!(key("x", false, false), Some(Key::Next));
        assert_eq!(key("+", false, true), Some(Key::Add));
    }
}
