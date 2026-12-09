//! A body node's menu (docs/model/bodies.md#nodes): after Select's double-click on a round, a
//! chamfer or a draft, its two rows — its tool on it, the node opened — a [`drop_up`] whose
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
        // The node's name as the navigator writes it (« Gauche <Dépouille#1> »).
        let size = egui::TextStyle::Body.resolve(ui.style()).size;
        let ink = ui.visuals().text_color();
        let weak = ink.lerp_to_gamma(ui.visuals().window_fill, weak_share(ui.visuals()));
        // A part a generator made, or its module: it opened (docs/decisions/0078).
        let raw = if menu.part { t!("node_menu.open_part", name = "%{name}") } else { t!("node_menu.open", name = "%{name}") };
        let job = occurrence_name::within(&raw, &menu.own, &menu.def, menu.auto, NameInk { size, ink, weak });
        let icon = match (menu.part, menu.module) {
            (false, _) => icons::SOLID,
            (true, false) => icons::PART,
            (true, true) => icons::COMPONENT,
        };
        if MenuEntry::job(job).icon(icon).handle("node_menu:open").show(ui) {
            actions.push(Action::NodeMenu(Some(false)));
        }
        // A part a generator made: its source opened, to change what it is made from.
        if menu.part {
            let raw = t!("node_menu.edit_source", name = "%{name}");
            let job = occurrence_name::within(&raw, &menu.source_own, &menu.source_def, menu.source_auto, NameInk { size, ink, weak });
            if MenuEntry::job(job).icon(icons::PART_SOURCE).handle("node_menu:source").show(ui) {
                actions.push(Action::NodeMenuSource);
            }
        }
    });
    // A press off it (a panel, the ribbon): closed; one in the view closes it in the editor.
    if shown.pressed_off {
        actions.push(Action::NodeMenu(None));
    }
}
