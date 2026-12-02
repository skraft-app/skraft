//! A modal box's form (docs/ui/interface.md#forms): two columns, the labels against the fields,
//! which all start at the same place; titled sections; a warning in a tinted box.

use super::button::OPTION_HEIGHT;
use super::choice::ChoiceList;
use super::field::{FieldLook, live_field};
use super::size;
use crate::kit::style;

/// A form's width in columns: the labels' take five, the fields' the next six, the last stays
/// empty but for a list's « − » and « + »; and the room between the labels and the fields
/// (points).
const COLUMNS: f32 = 12.0;
const LABEL_COLUMNS: f32 = 5.0;
const FIELD_COLUMNS: f32 = 6.0;
const LABEL_GAP: f32 = 12.0;
/// The room between two rows, and above a section but the first (points).
const ROW_GAP: f32 = 6.0;
const SECTION_GAP: f32 = 8.0;
/// A number's field's width, its unit included (points).
const NUMBER: f32 = 110.0;

/// A form being drawn, from its top: every room between its parts is its own, the caller adds
/// none.
pub(crate) struct Form<'u> {
    ui: &'u mut egui::Ui,
    /// The labels' column's width, its room to the fields included, and the fields' (points).
    labels: f32,
    fields: f32,
    /// Its rows depend on the one before them ([`Form::under`]).
    under: bool,
    /// Nothing drawn yet: a first section has no room above.
    first: bool,
}

/// A form across what `ui` has left, drawn by `add`: its rows one under the other, beside a
/// figure too (`ui` then laid out from left to right).
pub(crate) fn form<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut Form) -> R) -> R {
    let column = ui.available_width() / COLUMNS;
    let (labels, fields) = (column * LABEL_COLUMNS, column * FIELD_COLUMNS);
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = ROW_GAP;
        add(&mut Form { ui, labels, fields, under: false, first: true })
    })
    .inner
}

impl Form<'_> {
    /// A section's title over a line: when the form has several.
    pub(crate) fn section(&mut self, title: &str) {
        if !std::mem::take(&mut self.first) {
            self.ui.add_space(SECTION_GAP);
        }
        style::section_title(self.ui, title);
        let (_, line) = self.ui.allocate_space(egui::vec2(self.ui.available_width(), 1.0));
        self.ui.painter().hline(line.x_range(), line.top(), self.ui.visuals().widgets.noninteractive.bg_stroke);
    }

    /// Rows shown for the value of the one before them: right under it, their labels faint (an
    /// indent would not read against the fields).
    pub(crate) fn under<R>(&mut self, add: impl FnOnce(&mut Form) -> R) -> R {
        add(&mut Form { ui: self.ui, labels: self.labels, fields: self.fields, under: true, first: false })
    }

    /// A row: `label` against the fields' column, where `field` draws. What it answers, and
    /// where the label is.
    pub(crate) fn row<R>(&mut self, label: &str, lit: bool, field: impl FnOnce(&mut egui::Ui) -> R) -> (R, egui::Rect) {
        let faint = self.under;
        self.first = false;
        let (labels, fields) = (self.labels, self.fields);
        let ui = &mut *self.ui;
        let row = egui::vec2(ui.available_width(), OPTION_HEIGHT);
        let layout = egui::Layout::left_to_right(egui::Align::Center);
        ui.allocate_ui_with_layout(row, layout, |ui| {
            let spacing = std::mem::take(&mut ui.spacing_mut().item_spacing.x);
            let label = label_column(ui, labels, label, lit, faint);
            ui.spacing_mut().item_spacing.x = spacing;
            (ui.allocate_ui_with_layout(egui::vec2(fields, OPTION_HEIGHT), layout, field).inner, label)
        })
        .inner
    }

    /// Several rows of fields under one `label`, level with the first: a
    /// [`size_list`](super::size_list), its fields as wide as the others, its « − » and « + »
    /// in the last column.
    pub(crate) fn rows<R>(&mut self, label: &str, fields: impl FnOnce(&mut egui::Ui) -> R) -> R {
        self.first = false;
        let (labels, faint) = (self.labels, self.under);
        let width = self.fields + size::TOOLS;
        self.ui
            .horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                label_column(ui, labels, label, false, faint);
                ui.allocate_ui_with_layout(egui::vec2(width, 0.0), egui::Layout::top_down(egui::Align::Min), fields).inner
            })
            .inner
    }

    /// A number (`text`, in the egui field `id`), its unit within the field. Where its label
    /// is, for a figure's leader to it.
    pub(crate) fn number(&mut self, id: egui::Id, text: &mut String, f: FormField) -> egui::Rect {
        let field = |ui: &mut egui::Ui| {
            let look = FieldLook {
                hint: None,
                tip: None,
                width: ui.available_width().min(NUMBER),
                align: egui::Align2::RIGHT_CENTER,
                lit: false,
                bad: f.bad,
                addon: None,
                unit: f.unit,
                handle: Some(f.handle.to_owned()),
            };
            live_field(ui, id, text, look)
        };
        self.row(f.label, f.lit, field).1
    }

    /// A choice among values listed, across the fields' column (`values[chosen]` shown): the
    /// index of one picked other than the chosen one. Published as `handle`, its values as
    /// `<handle>:<k>`.
    pub(crate) fn list(&mut self, label: &str, values: &[FormValue], chosen: usize, handle: &str) -> Option<usize> {
        let pick = |ui: &mut egui::Ui| {
            let mut picked = None;
            let shown = values.get(chosen).map(|v| v.label.clone()).unwrap_or_default();
            ChoiceList::new(handle, shown).handle(handle).width(ui.available_width()).show(ui, |list| {
                for (i, v) in values.iter().enumerate() {
                    if list.option(i == chosen, v.enabled, &v.label, &v.help) && i != chosen {
                        picked = Some(i);
                    }
                }
            });
            picked
        };
        self.row(label, false, pick).0
    }

    /// A small faint line in the fields' column: what the values above make.
    pub(crate) fn note(&mut self, text: impl Into<String>) {
        self.first = false;
        let (labels, fields) = (self.labels, self.fields);
        self.ui.horizontal_top(|ui| {
            // As high as its text, not as a button.
            ui.spacing_mut().interact_size.y = 0.0;
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.add_space(labels);
            ui.allocate_ui_with_layout(egui::vec2(fields, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.add(egui::Label::new(style::caption(text.into())).wrap());
            });
        });
    }
}

/// A row's label in its column, `width` wide with its room to the fields' column: where the
/// label is.
fn label_column(ui: &mut egui::Ui, width: f32, label: &str, lit: bool, faint: bool) -> egui::Rect {
    let mut text = egui::RichText::new(label);
    if lit {
        let size = egui::TextStyle::Body.resolve(ui.style()).size;
        text = text.font(style::semibold(size)).color(ui.visuals().selection.stroke.color);
    } else if faint {
        text = text.color(ui.visuals().weak_text_color());
    }
    let width = (width - LABEL_GAP).max(0.0);
    let column = egui::vec2(width, OPTION_HEIGHT);
    let rect = ui
        .allocate_ui_with_layout(column, egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.set_min_width(width);
            ui.add(egui::Label::new(text).truncate()).rect
        })
        .inner;
    ui.add_space(LABEL_GAP);
    rect
}

/// A number's row in a form ([`Form::number`]).
pub(crate) struct FormField<'a> {
    pub(crate) label: &'a str,
    /// Within the field, after the number, faint (`mm`).
    pub(crate) unit: &'a str,
    /// Its value being typed, read in a figure beside the form: the label in semibold, in the
    /// accent's ink, as the figure's leader to it.
    pub(crate) lit: bool,
    /// What is typed cannot be read: the field outlined in the error colour.
    pub(crate) bad: bool,
    /// Its name among the named handles (docs/control-protocol.md).
    pub(crate) handle: &'a str,
}

/// A value of a form's list ([`Form::list`]): its label, what it does (the open list's note), whether it can be
/// chosen.
pub(crate) struct FormValue {
    pub(crate) label: String,
    pub(crate) help: String,
    pub(crate) enabled: bool,
}

/// A warning in a box tinted with the error colour, its sign before it, wrapped to the width.
pub(crate) fn warning_box(ui: &mut egui::Ui, text: &str) {
    let error = ui.visuals().error_fg_color;
    egui::Frame::new()
        .fill(error.gamma_multiply(0.08))
        .stroke(egui::Stroke::new(1.0, error.gamma_multiply(0.35)))
        .corner_radius(4.0)
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                ui.add(super::warning(ui));
                ui.add(egui::Label::new(text).wrap());
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_stay_one_under_the_other_beside_a_figure() {
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(470.0, 300.0))),
            ..Default::default()
        };
        let mut fields = Vec::new();
        ctx.run_ui(input, |ui| {
            fields.clear();
            ui.horizontal_top(|ui| {
                ui.allocate_space(egui::vec2(116.0, 92.0));
                form(ui, |f| {
                    for label in ["One", "A longer one"] {
                        fields.push(f.row(label, false, |ui| ui.allocate_space(egui::vec2(50.0, 20.0)).1).0);
                    }
                });
            });
        })
        .textures_delta
        .clear();
        let [a, b] = fields[..] else { panic!("{fields:?}") };
        assert_eq!(a.left(), b.left(), "the fields start at the same place");
        assert!(a.left() > 116.0 + LABEL_GAP && b.top() > a.bottom(), "{a:?} {b:?}");
    }
}
