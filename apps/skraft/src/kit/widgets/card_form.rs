//! A card's form (docs/ui/interface.md#entity-info): one column, each label small over its field,
//! so that the fields take the card's whole width; short fields side by side where they fit.

use super::OPTION_HEIGHT;
use super::button::TextButton;
use crate::kit::style::{self, Tip};

/// The room between two rows, and between a label and its field (points).
const ROW_GAP: f32 = 8.0;
const LABEL_GAP: f32 = 2.0;
/// The room between two fields side by side (points).
pub(crate) const FIELD_GAP: f32 = 8.0;
/// A label's text (points).
const LABEL_TEXT: f32 = 11.0;
/// The head's icon (points).
const HEAD_ICON: f32 = 16.0;
/// How far the line under the head's kind rises into the kind's (points).
const HEAD_UNDER_RISE: f32 = 5.0;

/// Lays `ui` out as a card's form, from here on: its rows are [`CardHead`], [`card_label`] then
/// its field, [`card_row`], [`card_check`], [`card_divider`].
pub(crate) fn card_form(ui: &mut egui::Ui) {
    ui.spacing_mut().item_spacing.y = LABEL_GAP;
}

/// Starts a row without a label: the room over it.
pub(crate) fn card_row(ui: &mut egui::Ui) {
    ui.add_space(ROW_GAP - LABEL_GAP);
}

/// A row's label, small and faint, over the field drawn next; cut to the width.
pub(crate) fn card_label(ui: &mut egui::Ui, text: impl Into<String>) {
    card_row(ui);
    ui.add(egui::Label::new(egui::RichText::new(text).size(LABEL_TEXT).weak()).truncate());
}

/// A line between two groups of rows.
pub(crate) fn card_divider(ui: &mut egui::Ui) {
    card_row(ui);
    let (_, line) = ui.allocate_space(egui::vec2(ui.available_width(), 1.0));
    ui.painter().hline(line.x_range(), line.top(), ui.visuals().widgets.noninteractive.bg_stroke);
}

/// The title of a card's second part, under a [`card_divider`]: no icon.
pub(crate) fn card_subhead(ui: &mut egui::Ui, text: impl Into<String>) {
    card_row(ui);
    style::section_title(ui, text);
}

/// The title of some rows within a part of a card (its properties): a label's size, in bold.
pub(crate) fn card_group(ui: &mut egui::Ui, text: impl Into<String>) {
    card_row(ui);
    card_row(ui);
    ui.add(egui::Label::new(egui::RichText::new(text).font(style::semibold(LABEL_TEXT))).truncate());
}

/// A check box, a row of its own, its label after it.
pub(crate) fn card_check(ui: &mut egui::Ui, on: &mut bool, label: impl Into<String>, enabled: bool) -> egui::Response {
    card_row(ui);
    ui.add_enabled(enabled, egui::Checkbox::new(on, label.into()))
}

/// `N` rows side by side, each at least `least` wide, else one under the other: `add` draws the
/// row `k` at the width given.
pub(crate) fn card_abreast<const N: usize>(ui: &mut egui::Ui, least: f32, mut add: impl FnMut(&mut egui::Ui, usize, f32)) {
    let room = ui.available_width();
    let width = ((room - FIELD_GAP * (N - 1) as f32) / N as f32).floor();
    if width < least {
        for k in 0..N {
            add(ui, k, room);
        }
        return;
    }
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = FIELD_GAP;
        for k in 0..N {
            ui.allocate_ui_with_layout(egui::vec2(width, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(width);
                add(ui, k, width);
            });
        }
    });
}

/// `N` values of one thing in one frame (a position's X, Y and Z), a thin line between them, side
/// by side where each has `least`, else one under the other: `add` draws the field `k`
/// ([`Field::joined`](super::Field::joined)) at the width given.
pub(crate) fn joined_fields<const N: usize>(ui: &mut egui::Ui, least: f32, mut add: impl FnMut(&mut egui::Ui, usize, f32)) {
    /// The room a line leaves at its ends (points).
    const SHORT: f32 = 5.0;
    let room = ui.available_width();
    let abreast = room / N as f32 >= least;
    let cell = if abreast { egui::vec2((room / N as f32).floor(), OPTION_HEIGHT) } else { egui::vec2(room, OPTION_HEIGHT) };
    let step = if abreast { egui::vec2(cell.x, 0.0) } else { egui::vec2(0.0, cell.y) };
    let size = egui::vec2(room, if abreast { cell.y } else { cell.y * N as f32 });
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let v = ui.visuals().clone();
    let radius = v.widgets.inactive.corner_radius;
    ui.painter().rect_filled(rect, radius, v.extreme_bg_color);
    for k in 0..N {
        let at = egui::Rect::from_min_size(rect.min + step * k as f32, cell);
        if k > 0 {
            let line = v.widgets.noninteractive.bg_stroke;
            match abreast {
                true => ui.painter().vline(at.left(), at.y_range().shrink(SHORT), line),
                false => ui.painter().hline(at.x_range().shrink(SHORT), at.top(), line),
            };
        }
        add(&mut ui.new_child(egui::UiBuilder::new().id_salt(("joined", k)).max_rect(at)), k, cell.x);
    }
    // Its outline tells the state of the one typed in.
    let focused = ui.memory(|m| m.focused()).and_then(|id| ui.ctx().read_response(id));
    let focused = focused.is_some_and(|r| r.layer_id == ui.layer_id() && rect.contains(r.rect.center()));
    let stroke = super::field_stroke(&v, focused, false, ui.rect_contains_pointer(rect));
    ui.painter().rect_stroke(rect, radius, stroke, egui::StrokeKind::Inside);
}

/// The least width of each of [`joined_fields`]' fields: the longest of `values` shown whole.
pub(crate) fn joined_least<const N: usize>(ui: &egui::Ui, values: [String; N]) -> f32 {
    let font = egui::TextStyle::Body.resolve(ui.style());
    super::input::JOINED_AROUND + values.iter().map(|v| text_width(ui, v, &font)).fold(0.0, f32::max)
}

/// The width of `text` on one line, in `font`.
fn text_width(ui: &egui::Ui, text: &str, font: &egui::FontId) -> f32 {
    ui.painter().layout_no_wrap(text.to_owned(), font.clone(), egui::Color32::PLACEHOLDER).size().x
}

/// What a card shows, its first line: its icon, its kind, what is read of it at a glance, and
/// the button that edits it, at the right.
pub(crate) struct CardHead {
    icon: egui::ImageSource<'static>,
    kind: String,
    detail: Option<(egui::RichText, String)>,
    under: Option<String>,
    button: Option<(String, String, &'static str)>,
}

impl CardHead {
    pub(crate) fn new(icon: egui::ImageSource<'static>, kind: impl Into<String>) -> Self {
        CardHead { icon, kind: kind.into(), detail: None, under: None, button: None }
    }

    /// `text` after the kind, faint; `tip`, what it is.
    pub(crate) fn detail(mut self, text: impl Into<String>, tip: impl Into<String>) -> Self {
        self.detail = Some((egui::RichText::new(text).weak(), tip.into()));
        self
    }

    /// What is wrong, after the kind, in the error's colour.
    pub(crate) fn error(mut self, ui: &egui::Ui, text: impl Into<String>) -> Self {
        self.detail = Some((egui::RichText::new(text).color(ui.visuals().error_fg_color), String::new()));
        self
    }

    /// `text` under the kind, small and faint, the line over it staying where it is.
    pub(crate) fn under(mut self, text: impl Into<String>) -> Self {
        self.under = Some(text.into());
        self
    }

    /// A button at the right, on the next line when the first has no room for it; published as
    /// `handle`.
    pub(crate) fn edit(mut self, label: impl Into<String>, tip: impl Into<String>, handle: &'static str) -> Self {
        self.button = Some((label.into(), tip.into(), handle));
        self
    }

    /// Draws it: whether its button was clicked.
    pub(crate) fn show(self, ui: &mut egui::Ui) -> bool {
        let CardHead { icon, kind, detail, under, button } = self;
        let body = egui::TextStyle::Body.resolve(ui.style());
        let strong = style::semibold(body.size);
        let wide = |text: &str, font: &egui::FontId| text_width(ui, text, font);
        let gap = ui.spacing().item_spacing.x;
        let used = HEAD_ICON + gap + wide(&kind, &strong) + detail.as_ref().map_or(0.0, |(t, _)| gap + wide(t.text(), &body));
        let beside = button
            .as_ref()
            .is_some_and(|(label, ..)| used + gap + wide(label, &body) + 2.0 * ui.spacing().button_padding.x <= ui.available_width());
        let edit = |ui: &mut egui::Ui, (label, tip, handle): (String, String, &'static str)| {
            let r = TextButton::new(label).show(ui);
            crate::kit::handles::publish(|| handle.to_owned(), r.rect);
            r.tip(tip).clicked()
        };
        let mut button = button;
        let row = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
        let clicked = ui
            .allocate_ui_with_layout(row, egui::Layout::left_to_right(egui::Align::Center), |ui| {
                let ink = ui.visuals().text_color();
                ui.add(egui::Image::new(icon).tint(ink).fit_to_exact_size(egui::Vec2::splat(HEAD_ICON)));
                ui.label(egui::RichText::new(kind).font(strong));
                if let Some((text, tip)) = detail {
                    ui.add(egui::Label::new(text).truncate()).tip(tip);
                }
                let button = if beside { button.take() } else { None };
                button.is_some_and(|b| ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| edit(ui, b)).inner)
            })
            .inner;
        if let Some(text) = under {
            // Close to the kind, whose line is a button high.
            ui.add_space(-HEAD_UNDER_RISE);
            ui.horizontal(|ui| {
                ui.spacing_mut().interact_size.y = 0.0;
                ui.add_space(HEAD_ICON + gap);
                ui.add(egui::Label::new(style::caption(text)).truncate());
            });
        }
        clicked
            || button.is_some_and(|b| {
                ui.add_space(LABEL_GAP);
                edit(ui, b)
            })
    }
}
