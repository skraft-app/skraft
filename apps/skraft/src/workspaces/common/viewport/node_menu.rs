//! A body node's menu (docs/model/bodies.md#nodes): after Select's double-click on a round, a
//! chamfer or a taper, its two rows — its tool on it, the node opened — a [`drop_up`] whose
//! bottom left corner is on the cursor. The editor keeps it ([`skraft_tools::NodeMenu`]); a
//! press elsewhere than on it closes it.

use egui::Rect;
use skraft_i18n::t;
use skraft_tools::NodeMenu;

use crate::commands::Action;
use crate::kit::icons;
use crate::kit::widgets::{MenuEntry, drop_up};
use crate::workspaces::common::cards::weak_share;
use crate::workspaces::common::occurrence_name::{self, NameInk};

/// The menu, its bottom left corner on `at` (the cursor, screen points), kept inside `view`.
pub fn show(ctx: &egui::Context, view: Rect, at: egui::Pos2, menu: &NodeMenu, actions: &mut Vec<Action>) {
    let shown = drop_up(ctx, "node_menu", (view, at, egui::Align2::LEFT_BOTTOM), Some(&t!("node_menu.title")), |ui| {
        let mut edit = MenuEntry::new(menu.edit.as_str()).handle("node_menu:edit");
        if let Some(icon) = icons::command(&format!("tool.{}", menu.tool.id())) {
            edit = edit.icon(icon);
        }
        if edit.show(ui) {
            actions.push(Action::NodeMenu(Some(true)));
        }
        let icon = if menu.generated { icons::PART_SOURCE } else { icons::SOLID };
        if open_entry(ui, menu).icon(icon).handle("node_menu:open").show(ui) {
            actions.push(Action::NodeMenu(Some(false)));
        }
    });
    // A press off it (a panel, the ribbon): closed; one in the view closes it in the editor.
    if shown.pressed_off {
        actions.push(Action::NodeMenu(None));
    }
}

/// The menu's second row, the node opened, without its icon (an object's menu shows none): the
/// node named as the navigator writes it (« Éditer le corps Gauche <Effilement#1> »); for a
/// generated body its source opened, to change what it is made from (docs/model/generators.md),
/// named when the user named it — an automatic name is the part consumed's, gone.
pub(crate) fn open_entry(ui: &egui::Ui, menu: &NodeMenu) -> MenuEntry {
    let size = egui::TextStyle::Body.resolve(ui.style()).size;
    let ink = ui.visuals().text_color();
    let weak = ink.lerp_to_gamma(ui.visuals().window_fill, weak_share(ui.visuals()));
    match (menu.generated, menu.auto) {
        (true, true) => MenuEntry::new(t!("node_menu.edit_source_unnamed")),
        (true, false) => {
            let raw = t!("node_menu.edit_source", name = "%{name}");
            MenuEntry::job(occurrence_name::within(&raw, &menu.own, &menu.def, false, NameInk { size, ink, weak }))
        }
        (false, _) => {
            let raw = t!("node_menu.open", name = "%{name}");
            MenuEntry::job(occurrence_name::within(&raw, &menu.own, &menu.def, menu.auto, NameInk { size, ink, weak }))
        }
    }
}
