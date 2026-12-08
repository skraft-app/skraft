//! OpenCutList's tree drop-up (docs/tools/selection.md): the path of the part under
//! the cursor, from the model down to the part, listed while the copy modifier is held — a
//! [`drop_up`] whose bottom right corner is on the cursor; a row hovered is drawn hovered in
//! the view, a row clicked selected. The editor keeps the list ([`skraft_tools::Tree`]); this
//! draws it.

use egui::Rect;
use skraft_tools::{Tree, TreeRow};

use crate::commands::Action;
use crate::kit::widgets::{MenuEntry, drop_up};
use crate::workspaces::common::occurrence_name::{self, NameInk};

/// The indent per level of the path (points).
const INDENT: f32 = 6.0;

/// The list, its bottom right corner on `at` (the cursor, screen points), kept inside `view`.
/// Every row a menu's entry, its name as [`occurrence_name`] writes it, in the strong ink —
/// greyed for the levels that cannot be chosen.
pub fn show(ctx: &egui::Context, view: Rect, at: egui::Pos2, tree: &Tree, actions: &mut Vec<Action>) {
    let shown = drop_up(ctx, "tree_drop_up", (view, at, egui::Align2::RIGHT_BOTTOM), None, |ui| {
        let size = egui::TextStyle::Body.resolve(ui.style()).size;
        let (strong, weak) = (ui.visuals().strong_text_color(), ui.visuals().weak_text_color());
        let ink = |r: &TreeRow| if r.enabled { strong } else { weak };
        let mut hovered = None;
        for (k, row) in tree.rows.iter().enumerate() {
            let mut job = occurrence_name::job(&row.name, &row.component, row.auto, NameInk { size, ink: ink(row), weak });
            if let Some(first) = job.sections.first_mut() {
                first.leading_space = row.depth as f32 * INDENT;
            }
            let response = MenuEntry::job(job).enabled(row.enabled).handle(format!("drop_up:{k}")).response(ui);
            if row.enabled && response.hovered() {
                hovered = Some(k);
            }
            if response.clicked() {
                actions.push(Action::TreePick(k));
            }
        }
        hovered
    });
    if shown.inner != tree.hovered {
        actions.push(Action::TreeHover(shown.inner));
    }
}
