//! A form's table (docs/ui/interface.md#forms): a list of things each set by a few values.

use super::button::{IconButton, OPTION_HEIGHT, TextButton};
use crate::kit::style::Tip;
use crate::kit::{handles, icons, style};

/// The room between two columns, and between two rows (points).
const GAP: egui::Vec2 = egui::vec2(8.0, 4.0);
/// The room under the titles' line (points), besides a row's.
const UNDER_TITLES: f32 = 3.0;
/// The side of a row's ✕ (points).
const REMOVE: f32 = 20.0;

/// A column of a [`FormTable`].
pub(crate) struct FormColumn {
    title: String,
    /// None: what the others leave.
    width: Option<f32>,
}

impl FormColumn {
    /// A column `width` wide (points) of numbers, its title against its right edge as they are.
    pub(crate) fn number(title: impl Into<String>, width: f32) -> Self {
        FormColumn { title: title.into(), width: Some(width) }
    }

    /// A column as wide as the others leave it, its content from its left.
    pub(crate) fn rest(title: impl Into<String>) -> Self {
        FormColumn { title: title.into(), width: None }
    }
}

/// What the user did in a [`FormTable`] this frame, other than in its cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TableEvent {
    Add,
    Remove(usize),
}

/// A form's table, across it: its columns' titles over a line, its rows, and when they can be
/// added and removed (`editable`) a ✕ ending each and « Ajouter » under them.
pub(crate) struct FormTable<'a> {
    id: &'a str,
    columns: &'a [FormColumn],
    /// « Ajouter »'s label, the ✕'s tip.
    edit: Option<(String, String)>,
    empty: Option<String>,
}

impl<'a> FormTable<'a> {
    /// The table of `columns`, its handles under `id` (`<id>:add`, `<id>:remove:<row>`).
    pub(crate) fn new(id: &'a str, columns: &'a [FormColumn]) -> Self {
        FormTable { id, columns, edit: None, empty: None }
    }

    /// Its rows can be added (a button labelled `add`) and removed (a ✕, its tip `remove`).
    pub(crate) fn editable(mut self, add: impl Into<String>, remove: impl Into<String>) -> Self {
        self.edit = Some((add.into(), remove.into()));
        self
    }

    /// Said when it has no row.
    pub(crate) fn empty(mut self, text: impl Into<String>) -> Self {
        self.empty = Some(text.into());
        self
    }

    /// Draws its `rows`, `cell` each of their cells given its row and column, in a `ui` the
    /// cell's width. Its titles show only over rows.
    pub(crate) fn show(self, ui: &mut egui::Ui, rows: usize, mut cell: impl FnMut(&mut egui::Ui, usize, usize)) -> Option<TableEvent> {
        let mut event = None;
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = GAP.y;
            // The ✕'s room always: the tables of a form line up.
            let end = REMOVE + GAP.x;
            let widths: Vec<Option<f32>> = self.columns.iter().map(|c| c.width).collect();
            let spans = spans(ui.available_width() - end, &widths);
            let across = |ui: &mut egui::Ui, height: f32| ui.allocate_space(egui::vec2(ui.available_width(), height)).1;
            if rows > 0 {
                let row = across(ui, ui.text_style_height(&egui::TextStyle::Small));
                for (c, &(left, width)) in self.columns.iter().zip(&spans) {
                    let layout = match c.width {
                        Some(_) => egui::Layout::right_to_left(egui::Align::Center),
                        None => egui::Layout::left_to_right(egui::Align::Center),
                    };
                    ui.scope_builder(egui::UiBuilder::new().max_rect(place(row, left, width)).layout(layout), |ui| {
                        ui.add(egui::Label::new(style::caption(&c.title)).truncate());
                    });
                }
                ui.painter().hline(row.x_range(), row.bottom() + GAP.y / 2.0, ui.visuals().widgets.noninteractive.bg_stroke);
                ui.add_space(UNDER_TITLES);
            } else if let Some(text) = &self.empty {
                ui.weak(text);
            }
            for k in 0..rows {
                let row = across(ui, OPTION_HEIGHT);
                for (c, &(left, width)) in spans.iter().enumerate() {
                    let layout = egui::Layout::left_to_right(egui::Align::Center);
                    let cell_ui = egui::UiBuilder::new().id_salt((self.id, k, c)).max_rect(place(row, left, width)).layout(layout);
                    ui.scope_builder(cell_ui, |ui| cell(ui, k, c));
                }
                if let Some((_, tip)) = &self.edit {
                    let at = place(row, row.width() - REMOVE, REMOVE);
                    let layout = egui::Layout::left_to_right(egui::Align::Center);
                    let cell_ui = egui::UiBuilder::new().id_salt((self.id, k, "remove")).max_rect(at).layout(layout);
                    ui.scope_builder(cell_ui, |ui| {
                        let r = IconButton::new(icons::CLOSE, REMOVE, 12.0).show(ui).tip(tip.as_str());
                        handles::publish(|| format!("{}:remove:{k}", self.id), r.rect);
                        if r.clicked() {
                            event = Some(TableEvent::Remove(k));
                        }
                    });
                }
            }
            if let Some((label, _)) = &self.edit {
                ui.add_space(GAP.y);
                let r = TextButton::new(label.clone()).icon(icons::ADD).small().show(ui);
                handles::publish(|| format!("{}:add", self.id), r.rect);
                // The row added pushes the button down: kept in sight, to add another. The
                // rows drawn when it was clicked, until there are more.
                let added = egui::Id::unique("form_table_added").with(self.id);
                if ui.data(|d| d.get_temp::<usize>(added)).is_some_and(|before| rows > before) {
                    ui.data_mut(|d| d.remove::<usize>(added));
                    r.scroll_to_me(None);
                }
                if r.clicked() {
                    ui.data_mut(|d| d.insert_temp(added, rows));
                    event = Some(TableEvent::Add);
                }
            }
        });
        event
    }
}

/// The part of `row` starting `left` from its left, `width` wide.
fn place(row: egui::Rect, left: f32, width: f32) -> egui::Rect {
    egui::Rect::from_min_size(row.min + egui::vec2(left, 0.0), egui::vec2(width, row.height()))
}

/// Where each column starts and how wide it is, in `total`: the fixed ones against the right of
/// what comes before them, those without a width sharing what is left; all narrowed alike when
/// the fixed ones do not fit (a phone's).
fn spans(total: f32, widths: &[Option<f32>]) -> Vec<(f32, f32)> {
    let room = (total - GAP.x * widths.len().saturating_sub(1) as f32).max(0.0);
    let fixed: f32 = widths.iter().flatten().sum();
    let shrink = if fixed > room { room / fixed } else { 1.0 };
    let rest = widths.iter().filter(|w| w.is_none()).count().max(1) as f32;
    let mut left = 0.0;
    widths
        .iter()
        .map(|w| {
            let width = w.map_or((room - fixed).max(0.0) / rest, |w| w * shrink);
            let at = left;
            left += width + GAP.x;
            (at, width)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_share_the_room_and_shrink_to_fit() {
        assert_eq!(spans(316.0, &[None, Some(100.0)]), vec![(0.0, 208.0), (216.0, 100.0)]);
        assert_eq!(spans(316.0, &[Some(100.0), Some(80.0)]), vec![(0.0, 100.0), (108.0, 80.0)]);
        let narrow = spans(108.0, &[Some(150.0), Some(50.0)]);
        assert_eq!(narrow, vec![(0.0, 75.0), (83.0, 25.0)]);
    }
}
