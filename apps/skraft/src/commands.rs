//! The command registry (docs/ui/commands.md): every action of the menus, the tool
//! bar and the keyboard, by a stable id (`edit.undo`, `tool.move`, `view.top`…), with its
//! label, its menu and its default shortcut. The app says whether a command is enabled (or
//! checked) and runs it ([`crate::app`]); the command palette, the shortcut preferences and
//! the control channel ([`crate::system::control`]) go through the same ids.
//!
//! The keys of the active tool (Esc, arrows, Tab, Delete, typed values) are not commands: the
//! editor reads them.

use std::collections::BTreeMap;

use skraft_i18n::{ellipsis, t};
use skraft_model::{Boolean, EntityPath, Id, Operation, Scope};
use skraft_tools::{OptionValue, ToolKind};

/// A command's menu: File is shown (the title bar's and the macOS menu bar's); the others
/// group the commands (shortcut preferences, debug).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Menu {
    File,
    Edit,
    View,
    Tools,
    Solids,
    /// Only with the debug menu (a dev build, `?debug`, `SKRAFT_DEBUG`).
    Debug,
}

impl Menu {
    pub fn label(self) -> String {
        match self {
            Menu::File => t!("menu.file.title"),
            Menu::Edit => t!("menu.edit.title"),
            Menu::View => t!("menu.view.title"),
            Menu::Tools => t!("menu.tools.title"),
            Menu::Solids => t!("menu.solids.title"),
            Menu::Debug => t!("menu.debug.title"),
        }
    }
}

/// A command.
#[derive(Clone, Copy, Debug)]
pub struct Command {
    pub id: &'static str,
    /// Its label, in the current language.
    pub label: fn() -> String,
    pub menu: Menu,
    /// A separator goes before it in its menu.
    pub group: bool,
    /// Its default shortcut (`Cmd+Shift+Z`; Cmd is Ctrl off macOS).
    pub shortcut: Option<&'static str>,
}

const fn c(id: &'static str, label: fn() -> String, menu: Menu, shortcut: Option<&'static str>) -> Command {
    Command { id, label, menu, group: false, shortcut }
}

/// The same, with a separator before it.
const fn g(id: &'static str, label: fn() -> String, menu: Menu, shortcut: Option<&'static str>) -> Command {
    Command { id, label, menu, group: true, shortcut }
}

use Menu as M;

/// Every command, in menu order.
pub const COMMANDS: &[Command] = &[
    c("file.new", || t!("menu.file.new"), M::File, Some("Cmd+N")),
    c("file.open", || ellipsis(t!("menu.file.open")), M::File, Some("Cmd+O")),
    c("file.import", || ellipsis(t!("menu.file.import")), M::File, Some("Cmd+I")),
    // The export box: a format, the model or the selection (docs/io/export.md).
    c("file.export", || ellipsis(t!("menu.file.export")), M::File, Some("Cmd+E")),
    c("file.save", || t!("menu.file.save"), M::File, Some("Cmd+S")),
    c("file.save_as", || ellipsis(t!("menu.file.save_as")), M::File, Some("Cmd+Shift+S")),
    // The shown document's tab (docs/ui/file-tabs.md).
    c("file.close", || t!("menu.file.close"), M::File, Some("Cmd+W")),
    // The last files opened or saved ([`recent_slot`]): hidden while their slot is empty.
    g("file.recent.1", || t!("menu.file.recent", n = 1), M::File, None),
    c("file.recent.2", || t!("menu.file.recent", n = 2), M::File, None),
    c("file.recent.3", || t!("menu.file.recent", n = 3), M::File, None),
    c("file.recent.4", || t!("menu.file.recent", n = 4), M::File, None),
    // In the app menu on macOS; not on the web (the page is closed instead).
    g("app.about", || t!("menu.app.about", app = t!("start.title")), M::File, None),
    // The user guide on the web, in the interface's language (docs/guide.md#on-the-web).
    c("app.guide", || t!("menu.app.guide"), M::File, None),
    g("app.quit", || t!("menu.file.quit"), M::File, Some("Cmd+Q")),
    c("edit.undo", || t!("menu.edit.undo"), M::Edit, Some("Cmd+Z")),
    c("edit.redo", || t!("menu.edit.redo"), M::Edit, Some("Cmd+Shift+Z")),
    // ⌘X, ⌘C and ⌘V come as egui's clipboard events, whatever the shortcuts ([`crate::app`]).
    g("edit.cut", || t!("menu.edit.cut"), M::Edit, Some("Cmd+X")),
    c("edit.copy", || t!("menu.edit.copy"), M::Edit, Some("Cmd+C")),
    c("edit.paste", || t!("menu.edit.paste"), M::Edit, Some("Cmd+V")),
    c("edit.paste_in_place", || t!("menu.edit.paste_in_place"), M::Edit, Some("Cmd+Shift+V")),
    g("edit.select_all", || t!("menu.edit.select_all"), M::Edit, Some("Cmd+A")),
    c("edit.erase", || t!("menu.edit.erase"), M::Edit, None),
    // « Grouper »: a module of parts, or in an open part a composition of its bodies
    // (docs/model/bodies.md#compositions); « Dégrouper » undoes either.
    g("edit.group", || t!("menu.edit.group"), M::Edit, Some("G")),
    c("edit.ungroup", || t!("menu.edit.ungroup"), M::Edit, None),
    c("edit.make_unique", || t!("menu.edit.make_unique"), M::Edit, None),
    // The bodies selected one level up, out of the part at its root (decision 0044).
    c("edit.move_out", || t!("menu.edit.move_out"), M::Edit, None),
    // The parts selected cut what they enter, linked (decision 0055).
    c("edit.imprint", || t!("menu.edit.imprint"), M::Edit, None),
    c("edit.delete_guides", || t!("menu.edit.delete_guides"), M::Edit, None),
    // The library's « Purger » (docs/ui/components-library.md#managing).
    c("components.purge", || t!("menu.edit.purge_unused"), M::Edit, None),
    // The drawing's (docs/ui/drawing.md).
    g("drawing.new_sheet", || t!("menu.drawing.new_sheet"), M::Edit, None),
    g("drawing.new_presentation", || t!("menu.drawing.new_presentation"), M::Edit, None),
    c("drawing.add_view", || t!("menu.drawing.add_view"), M::Edit, None),
    // Views projected from the view picked, placed on the side the pointer is.
    c("drawing.project_view", || t!("menu.drawing.project_view"), M::Edit, None),
    // The view picked adjusted where it is (docs/ui/drawing.md#adjusting-a-view).
    c("drawing.frame_view", || t!("menu.drawing.frame_view"), M::Edit, None),
    // The parts a view shows (docs/ui/drawing.md#parts-lists).
    c("drawing.add_marks", || t!("menu.drawing.add_marks"), M::Edit, None),
    c("drawing.add_parts_table", || t!("menu.drawing.add_parts_table"), M::Edit, None),
    // The elements picked gathered into a composition, an occurrence ungrouped, given a composition of its own,
    // its composition edited in place (docs/ui/drawing.md#compositions).
    g("drawing.group", || t!("menu.drawing.group"), M::Edit, Some("G")),
    c("drawing.ungroup", || t!("menu.drawing.ungroup"), M::Edit, None),
    c("drawing.make_unique", || t!("menu.drawing.make_unique"), M::Edit, None),
    c("drawing.edit_composition", || t!("menu.drawing.edit_composition"), M::Edit, None),
    // Free elements drawn on the sheet.
    g("drawing.tool_text", || t!("menu.drawing.tool_text"), M::Tools, None),
    c("drawing.tool_rect", || t!("menu.drawing.tool_rect"), M::Tools, None),
    c("drawing.tool_circle", || t!("menu.drawing.tool_circle"), M::Tools, None),
    c("drawing.tool_line", || t!("menu.drawing.tool_line"), M::Tools, None),
    // Dimensions through a view (docs/ui/drawing.md#dimensions).
    g("drawing.dim_linear", || t!("menu.drawing.dim_linear"), M::Tools, None),
    c("drawing.dim_radius", || t!("menu.drawing.dim_radius"), M::Tools, None),
    c("drawing.dim_diameter", || t!("menu.drawing.dim_diameter"), M::Tools, None),
    c("drawing.dim_rise", || t!("menu.drawing.dim_rise"), M::Tools, None),
    c("drawing.dim_angle", || t!("menu.drawing.dim_angle"), M::Tools, None),
    c("drawing.dim_chamfer", || t!("menu.drawing.dim_chamfer"), M::Tools, None),
    c("drawing.dim_run", || t!("menu.drawing.dim_run"), M::Tools, None),
    c("drawing.dim_note", || t!("menu.drawing.dim_note"), M::Tools, None),
    // The presentation shown as a template in the library (docs/ui/drawing.md#templates).
    c("drawing.save_template", || t!("menu.drawing.save_template"), M::File, None),
    // The presentation shown written as a PDF, a page per sheet (docs/ui/drawing.md#pdf).
    c("drawing.export_pdf", || ellipsis(t!("menu.drawing.export_pdf")), M::File, None),
    // The same PDF handed to the system's printing, its dialog first (docs/io/printing.md).
    c("drawing.print", || ellipsis(t!("menu.drawing.print")), M::File, Some("Cmd+P")),
    // The view picked on the sheet drawn in lines, rendered, or both.
    g("drawing.style_lines", || t!("menu.drawing.style_lines"), M::Edit, None),
    c("drawing.style_visible_lines", || t!("menu.drawing.style_visible_lines"), M::Edit, None),
    c("drawing.style_rendered", || t!("menu.drawing.style_rendered"), M::Edit, None),
    c("drawing.style_hybrid", || t!("menu.drawing.style_hybrid"), M::Edit, None),
    g("app.command_palette", || ellipsis(t!("menu.edit.command_palette")), M::Edit, Some("Cmd+K")),
    c("app.preferences", || ellipsis(t!("menu.edit.preferences")), M::Edit, Some("Cmd+Comma")),
    // The check for a new version (docs/ui/updates.md; desktop): in no menu, the palette, the
    // title bar's badge and « À propos » run it.
    c("app.updates", || ellipsis(t!("menu.app.updates")), M::Edit, None),
    // The box to support Skraft on Open Collective (docs/ui/community.md): in no menu, the
    // title bar's button and the palette run it.
    c("app.support", || ellipsis(t!("menu.app.support")), M::Edit, None),
    // The control channel, on or off (desktop).
    c("app.remote_control", || t!("menu.edit.remote_control"), M::Edit, None),
    // The journal window: what the shown document's editor went through (docs/control-protocol.md).
    c("app.journal", || t!("menu.edit.journal"), M::Edit, None),
    c("view.parallel", || t!("menu.view.parallel"), M::View, None),
    c("view.grid", || t!("menu.view.grid"), M::View, None),
    c("view.axes", || t!("menu.view.axes"), M::View, None),
    c("view.guides", || t!("menu.view.guides"), M::View, None),
    c("view.silhouettes", || t!("menu.view.silhouettes"), M::View, None),
    c("view.shadows", || t!("menu.view.shadows"), M::View, None),
    c("view.xray", || t!("menu.view.xray"), M::View, None),
    c("view.hide_rest_of_model", || t!("menu.view.hide_rest_of_model"), M::View, Some("W")),
    c("view.hide_rest_of_part", || t!("menu.view.hide_rest_of_part"), M::View, Some("Shift+W")),
    c("view.show_result", || t!("menu.view.show_result"), M::View, None),
    g("view.show_hidden", || t!("menu.view.show_hidden"), M::View, None),
    c("view.show_all", || t!("menu.view.show_all"), M::View, None),
    g("view.section", || t!("menu.view.section"), M::View, None),
    c("view.section_clear", || t!("menu.view.section_clear"), M::View, None),
    g("view.entity_info", || t!("menu.view.entity_info"), M::View, None),
    c("view.materials", || t!("menu.view.materials"), M::View, None),
    c("view.navigator", || t!("menu.view.navigator"), M::View, None),
    c("view.library", || t!("menu.view.library"), M::View, None),
    c("view.render_stats", || t!("menu.view.render_stats"), M::View, None),
    g("view.top", || t!("menu.view.top"), M::View, Some("Cmd+1")),
    c("view.front", || t!("menu.view.front"), M::View, Some("Cmd+2")),
    c("view.right", || t!("menu.view.right"), M::View, Some("Cmd+3")),
    c("view.back", || t!("menu.view.back"), M::View, Some("Cmd+4")),
    c("view.left", || t!("menu.view.left"), M::View, Some("Cmd+5")),
    c("view.iso", || t!("menu.view.iso"), M::View, Some("Cmd+6")),
    g("view.zoom_extents", || t!("menu.view.zoom_extents"), M::View, Some("Shift+Z")),
    c("view.zoom_selection", || t!("menu.view.zoom_selection"), M::View, None),
    // The start page, the documents staying open (also a click on the title bar's mark).
    g("view.home", || t!("menu.view.home"), M::View, None),
    // Ctrl+Tab and Ctrl+Shift+Tab too, whatever these are given ([`crate::app`]).
    c("view.next_tab", || t!("menu.view.next_tab"), M::View, None),
    c("view.previous_tab", || t!("menu.view.previous_tab"), M::View, None),
    // The shown document into each workspace (docs/ui/workspaces.md): its name, ticked when shown.
    g("workspace.modelling", || t!("ribbon.workspace.modelling"), M::View, None),
    c("workspace.parts", || t!("ribbon.workspace.parts"), M::View, None),
    c("workspace.drawing", || t!("ribbon.workspace.drawing"), M::View, None),
    c("tool.select", || ToolKind::Select.label(), M::Tools, Some("Space")),
    c("tool.erase", || ToolKind::Erase.label(), M::Tools, Some("E")),
    c("tool.cuboid", || ToolKind::Cuboid.label(), M::Tools, Some("R")),
    c("tool.cylinder", || ToolKind::Cylinder.label(), M::Tools, Some("C")),
    c("tool.regular_prism", || ToolKind::RegularPrism.label(), M::Tools, None),
    c("tool.prism", || ToolKind::Prism.label(), M::Tools, Some("P")),
    c("tool.turn", || ToolKind::Turn.label(), M::Tools, Some("L")),
    c("tool.move", || ToolKind::Move.label(), M::Tools, Some("M")),
    c("tool.rotate", || ToolKind::Rotate.label(), M::Tools, Some("Q")),
    c("tool.flip", || ToolKind::Flip.label(), M::Tools, None),
    c("tool.copy_line", || ToolKind::CopyLine.label(), M::Tools, None),
    c("tool.copy_grid", || ToolKind::CopyGrid.label(), M::Tools, None),
    c("tool.distribute", || ToolKind::Distribute.label(), M::Tools, None),
    g("tool.paint", || ToolKind::Paint.label(), M::Tools, Some("B")),
    c("tool.sample", || ToolKind::Sample.label(), M::Tools, None),
    c("tool.section", || ToolKind::Section.label(), M::Tools, None),
    c("tool.measure", || ToolKind::Measure.label(), M::Tools, Some("T")),
    c("tool.measure_angle", || ToolKind::MeasureAngle.label(), M::Tools, None),
    c("tool.measure_length", || ToolKind::MeasureLength.label(), M::Tools, None),
    c("tool.measure_surface", || ToolKind::MeasureSurface.label(), M::Tools, None),
    c("tool.measure_volume", || ToolKind::MeasureVolume.label(), M::Tools, None),
    c("tool.capture", || ToolKind::Capture.label(), M::Tools, None),
    c("tool.export_dxf", || ToolKind::ExportDxf.label(), M::Tools, None),
    c("tool.export_svg", || ToolKind::ExportSvg.label(), M::Tools, None),
    c("tool.union", || ToolKind::Boolean(Boolean::Union).label(), M::Solids, None),
    c("tool.difference", || ToolKind::Boolean(Boolean::Difference).label(), M::Solids, None),
    c("tool.intersection", || ToolKind::Boolean(Boolean::Intersection).label(), M::Solids, None),
    c("tool.stretch", || ToolKind::Stretch.label(), M::Solids, Some("S")),
    c("tool.reorient", || ToolKind::Reorient.label(), M::Solids, None),
    c("tool.slice", || ToolKind::Slice.label(), M::Solids, None),
    c("tool.trim", || ToolKind::Trim.label(), M::Solids, None),
    c("tool.paneling", || ToolKind::Paneling.label(), M::Solids, None),
    c("tool.round", || ToolKind::Round.label(), M::Solids, None),
    c("tool.chamfer", || ToolKind::Chamfer.label(), M::Solids, None),
    c("tool.taper", || ToolKind::Taper.label(), M::Solids, None),
    c("debug.crash_kernel", || t!("menu.debug.crash_kernel"), M::Debug, None),
    // The interface's thread panics: the app's death, as its users see it (crash box, or the
    // web page's overlay).
    c("debug.crash_app", || t!("menu.debug.crash_app"), M::Debug, None),
    // Every widget of the kit in its states (docs/ui/interface.md#the-kits-gallery).
    c("debug.kit_gallery", || t!("menu.debug.kit_gallery"), M::Debug, None),
];

/// How many recent files the File menu keeps (`file.recent.1` to `file.recent.4`).
pub const RECENT_FILES: usize = 4;

/// The index in the recent files of a `file.recent.N` command.
pub fn recent_slot(id: &str) -> Option<usize> {
    let n: usize = id.strip_prefix("file.recent.")?.parse().ok()?;
    (1..=RECENT_FILES).contains(&n).then(|| n - 1)
}

pub fn find(id: &str) -> Option<&'static Command> {
    COMMANDS.iter().find(|c| c.id == id)
}

/// A key and its modifiers. `command` is Cmd on macOS, Ctrl elsewhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shortcut {
    pub key: egui::Key,
    pub command: bool,
    pub shift: bool,
    pub alt: bool,
}

/// Is `key` a modifier key itself? egui sends them as key events of their own (Shift, Ctrl,
/// Alt, Cmd, left or right): never a shortcut's key.
pub fn is_modifier_key(key: egui::Key) -> bool {
    use egui::Key as K;
    matches!(key, K::ShiftLeft | K::ShiftRight | K::ControlLeft | K::ControlRight | K::AltLeft | K::AltRight | K::SuperLeft | K::SuperRight)
}

/// The key a shortcut being set takes among this frame's `events`, with its modifiers. The
/// modifiers come as keys of their own before the key they go with: skipped, that key's event
/// carries them.
pub fn captured_key(events: &[egui::Event]) -> Option<(egui::Key, egui::Modifiers)> {
    events.iter().find_map(|e| match e {
        egui::Event::Key { key, pressed: true, modifiers, .. } if !is_modifier_key(*key) => Some((*key, *modifiers)),
        _ => None,
    })
}

impl Shortcut {
    /// Reads `Cmd+Shift+Z`, `Shift+Z`, `Space`, `Comma`… (egui's key names).
    pub fn parse(text: &str) -> Option<Shortcut> {
        let mut s = Shortcut { key: egui::Key::Space, command: false, shift: false, alt: false };
        let mut key = None;
        for part in text.split('+').map(str::trim) {
            match part.to_ascii_lowercase().as_str() {
                "cmd" | "ctrl" | "command" => s.command = true,
                "shift" => s.shift = true,
                "alt" | "option" => s.alt = true,
                _ => key = Some(egui::Key::from_name(part)?),
            }
        }
        s.key = key?;
        Some(s)
    }

    /// As stored: `Cmd+Shift+Z`.
    pub fn text(&self) -> String {
        let mut out = String::new();
        for (on, name) in [(self.command, "Cmd+"), (self.alt, "Alt+"), (self.shift, "Shift+")] {
            if on {
                out.push_str(name);
            }
        }
        out.push_str(self.key.name());
        out
    }

    /// As shown on this platform: `⇧⌘Z` on macOS, `Ctrl+Maj+Z` elsewhere.
    pub fn display(&self, mac: bool) -> String {
        self.keys(mac).join(if mac { "" } else { "+" })
    }

    /// Its keys as shown on this platform, one by one: `⇧ ⌘ Z` on macOS, `Ctrl Maj Z` elsewhere
    /// (the Raccourcis tab draws each as a key).
    pub fn keys(&self, mac: bool) -> Vec<String> {
        let key = match self.key {
            egui::Key::Comma => ",".to_owned(),
            egui::Key::Space => t!("key.space"),
            egui::Key::Delete => t!("key.delete"),
            // Plain arrows: the interface's font has them, not egui's triangles (⏴).
            egui::Key::ArrowLeft => "←".to_owned(),
            egui::Key::ArrowRight => "→".to_owned(),
            egui::Key::ArrowUp => "↑".to_owned(),
            egui::Key::ArrowDown => "↓".to_owned(),
            k => k.symbol_or_name().to_owned(),
        };
        use crate::kit::keys::Modifier;
        // egui's command: ⌘ on macOS, Ctrl elsewhere.
        let mut keys = crate::kit::keys::modifier_names(mac, |m| match m {
            Modifier::Ctrl => !mac && self.command,
            Modifier::Alt => self.alt,
            Modifier::Shift => self.shift,
            Modifier::Cmd => self.command,
        });
        keys.push(key);
        keys
    }

    /// Does a key press with these modifiers make this shortcut? (`command` as egui gives it:
    /// Cmd on macOS, Ctrl elsewhere.)
    pub fn matches(&self, key: egui::Key, m: egui::Modifiers) -> bool {
        self.key == key && self.command == m.command && self.shift == m.shift && self.alt == m.alt
    }
}

/// The shortcuts in use: the defaults, with the user's changes (`id → shortcut`, an empty
/// one for none) over them.
#[derive(Clone, Debug)]
pub struct Keymap {
    map: Vec<(&'static str, Shortcut)>,
}

impl Keymap {
    pub fn new(overrides: &BTreeMap<String, String>) -> Self {
        let map = COMMANDS
            .iter()
            .filter_map(|c| {
                let text = overrides.get(c.id).map(String::as_str).or(c.shortcut)?;
                Some((c.id, Shortcut::parse(text)?))
            })
            .collect();
        Keymap { map }
    }

    pub fn get(&self, id: &str) -> Option<Shortcut> {
        self.map.iter().find(|(c, _)| *c == id).map(|(_, s)| *s)
    }

    /// The command a key press runs, among those `available` (the workspace shown's: one key
    /// may serve two workspaces, decision 0047).
    pub fn command_for(&self, key: egui::Key, m: egui::Modifiers, available: impl Fn(&str) -> bool) -> Option<&'static str> {
        self.map.iter().find(|(c, s)| s.matches(key, m) && available(c)).map(|(c, _)| *c)
    }

    /// The other commands bound to `s` that some workspace has with `id` (`share`).
    pub fn conflicts(&self, id: &str, s: Shortcut, share: impl Fn(&str, &str) -> bool) -> Vec<&'static str> {
        self.map.iter().filter(|(c, t)| *c != id && *t == s && share(c, id)).map(|(c, _)| *c).collect()
    }
}

/// Does `query` find the command: every word in its label or id, case and diacritics ignored, as
/// every search of the app (`skraft_tools::search`)?
pub fn matches(query: &str, c: &Command) -> bool {
    skraft_tools::search::Matcher::new(query).words([(c.label)().as_str(), c.id])
}

/// The workspace a `workspace.*` command shows.
pub fn workspace_of(id: &str) -> Option<&'static str> {
    let w = id.strip_prefix("workspace.")?;
    crate::workspaces::WORKSPACES.iter().find(|ws| ws.id == w).map(|ws| ws.id)
}

/// The shortcut `query` reads as, if any: `B`, `⇧⌘Z`, `cmd+shift+z`, `Ctrl Maj Z`… — its
/// modifiers by their stored, macOS or shown names, in any order; its key by its name or as
/// shown (`Espace`, `←`). Ctrl is Cmd on macOS too, as the shortcuts store them.
pub fn shortcut_query(query: &str, mac: bool) -> Option<Shortcut> {
    let mut spaced = String::new();
    for ch in query.chars() {
        match ch {
            '⌘' | '⇧' | '⌥' => spaced.extend([' ', ch, ' ']),
            '+' => spaced.push(' '),
            ch => spaced.push(ch),
        }
    }
    use skraft_i18n::Key;
    let (command, shift, alt) = (Key::Command.names(), Key::Shift.names(), Key::Alt.names());
    let mut s = Shortcut { key: egui::Key::Space, command: false, shift: false, alt: false };
    let mut key = None;
    for word in spaced.split_whitespace().map(str::to_lowercase) {
        if command.contains(&word) {
            s.command = true;
        } else if shift.contains(&word) {
            s.shift = true;
        } else if alt.contains(&word) {
            s.alt = true;
        } else if key.is_some() {
            return None;
        } else {
            let shown = |k: egui::Key| Shortcut { key: k, command: false, shift: false, alt: false }.keys(mac).pop().unwrap_or_default();
            key = Some(
                *egui::Key::ALL
                    .iter()
                    .find(|&&k| [k.name().to_owned(), k.symbol_or_name().to_owned(), shown(k)].iter().any(|n| n.to_lowercase() == word))?,
            );
        }
    }
    s.key = key?;
    Some(s)
}

/// Where a search (the command palette, the Raccourcis tab) shows what it found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Found {
    /// First, under the shortcut: the commands whose shortcut the query is.
    Shortcut(Shortcut),
    /// Then, under their menu's name, those found by words ([`matches`]).
    Menu(Menu),
    /// Last, in the palette: those found that cannot run now ([`runnable_first`]).
    Off,
}

impl Found {
    /// Its section's title.
    pub fn title(self, mac: bool) -> String {
        match self {
            Found::Shortcut(s) => t!("palette.shortcut", shortcut = s.display(mac)),
            Found::Menu(m) => m.label(),
            Found::Off => t!("palette.off"),
        }
    }
}

/// What `query` finds among `items` (`command` names each one's), each once: first those whose
/// shortcut in `keymap` it is, then those it finds by words, in their order.
pub fn search<T>(query: &str, mac: bool, keymap: &Keymap, items: Vec<T>, command: impl Fn(&T) -> &Command) -> Vec<(Found, T)> {
    let key = shortcut_query(query, mac);
    let (by_key, rest): (Vec<T>, Vec<T>) = items.into_iter().partition(|i| key.is_some() && keymap.get(command(i).id) == key);
    let mut found: Vec<(Found, T)> = by_key.into_iter().map(|i| (Found::Shortcut(key.expect("partitioned on it")), i)).collect();
    found.extend(rest.into_iter().filter(|i| matches(query, command(i))).map(|i| (Found::Menu(command(&i).menu), i)));
    found
}

/// What the palette found, those that can run first, the others after them in a section of their
/// own: what Enter runs is then the best find.
pub fn runnable_first<T>(found: Vec<(Found, T)>, enabled: impl Fn(&T) -> bool) -> Vec<(Found, T)> {
    let (mut on, off): (Vec<_>, Vec<_>) = found.into_iter().partition(|(_, i)| enabled(i));
    on.extend(off.into_iter().map(|(_, i)| (Found::Off, i)));
    on
}

/// The row `steps` runnable ones after `from` (before it, negative), over those that cannot run;
/// `from` itself, or the nearest runnable row, when there is none that way.
pub fn step_runnable(on: &[bool], from: usize, steps: isize) -> usize {
    let rows: Vec<usize> = (0..on.len()).filter(|k| on[*k]).collect();
    let at = rows.partition_point(|k| *k < from).min(rows.len().saturating_sub(1));
    rows.get(at.saturating_add_signed(steps).min(rows.len().saturating_sub(1))).copied().unwrap_or(0)
}

/// What the interface asks the app to do (applied after drawing, so what draws only reads).
pub enum Action {
    /// A command of the registry, by id.
    Command(&'static str),
    /// The control channel failed to start: try again (the title bar's mark).
    RemoteRetry,
    /// `text` put on the system clipboard, and `note` said in a toast (what was copied).
    Copy {
        text: String,
        note: String,
    },
    /// The recent file `k` taken off the list (a missing file's card, docs/ui/file-tabs.md#start-page).
    ForgetRecent(usize),
    /// A navigator's click (docs/ui/interface.md#selecting-in-a-list): selects alone, or with
    /// Cmd (`true`, Ctrl elsewhere) adds or takes off.
    SelectPath(EntityPath, bool),
    /// A navigator's range of occurrences, of one module: selected, or added (`true`).
    SelectPathRange(Vec<EntityPath>, bool),
    /// A row of the tree drop-up hovered (none: left), or clicked (docs/tools/selection.md).
    TreeHover(Option<usize>),
    TreePick(usize),
    /// A row of a body node's menu clicked: its tool on it (`true`), the node opened; none: the
    /// menu closed (docs/model/bodies.md#nodes).
    NodeMenu(Option<bool>),
    /// An object's menu on a node or a generated body of the part or composition the path leads
    /// into: its tool on it, its generator opened (`true`), else it opened.
    EditNode(EntityPath, Id, bool),
    /// An object's menu on a part made, or the module of a generator's parts: its generator
    /// opened (docs/model/generators.md#in-the-editor).
    EditGenerator(EntityPath),
    /// The navigator's first row, the model, clicked: every module and part edited left,
    /// nothing selected.
    SelectModel,
    /// A component chosen in the library (docs/ui/components-library.md).
    ChooseComponent(Id),
    /// One more occurrence of a component carried at the cursor, dragged out of its row (the
    /// view follows the drag, docs/ui/components-library.md#placing).
    PlaceComponent(Id),
    /// A card of definitions as a list (true) or a grid (docs/ui/catalog.md).
    CardList(crate::workspaces::common::cards::catalog::Card, bool),
    /// The model's navigator's kinds listed by name, or in their order of creation (docs/ui/interface.md#sorting).
    NavigatorByName(bool),
    /// The library's menu: its occurrences selected, the selection replaced by it, deleted.
    SelectOccurrences(Id),
    ReplaceSelection(Id),
    DeleteComponent(Id),
    Apply(Box<Operation>),
    /// A key for the active tool, from a button (the validation's ✓ Enter, ✗ Esc,
    /// docs/ui/interface.md#steps-bar).
    ToolKey(skraft_tools::Key),
    /// Shift lit or put out by a finger (docs/ui/touch.md#modifiers).
    LatchShift,
    /// An option of the active tool changed in its bar.
    ToolOption(&'static str, OptionValue),
    /// A length option of the active tool typed in its field of the bar.
    ToolLength(&'static str, String),
    /// A material chosen in its card (none: « Aucune »): what the paint tool paints with, the
    /// tool left as it is (docs/ui/catalog.md).
    ChooseMaterial(Option<Id>),
    /// Paint with this material (none: remove paint): the paint tool starts.
    PaintWith(Option<Id>),
    /// The family « Aucune » is chosen in: what the paint tool takes off.
    PaintFamily(skraft_model::Family),
    /// Delete this item of the catalog: a coat that sequences lay asks first (decision 0057).
    DeleteMaterial(Id),
    /// Pick an image for this material's texture (docs/render/look.md#textures).
    PickTexture(Id, skraft_tools::texture::LookSlot),
    /// Give this item another type of its family, from the user's defaults for it
    /// (docs/decisions/0064-material-standards-and-parts-list-groups.md).
    SetMaterialKind(Id, skraft_model::MaterialKind),
    /// The presets' menu of this material's type decided this, on its values (decision 0067).
    MaterialPreset(Id, crate::presets::PresetEvent),
    /// The box of this material, to edit it (docs/decisions/0069-resource-editors-in-modal-boxes.md).
    EditMaterial(Id),
    /// The box of this part or module, to edit it
    /// (docs/decisions/0069-resource-editors-in-modal-boxes.md).
    EditComponent(Id),
    /// One box for these parts or modules at once, the parts checked in the parts list
    /// (docs/decisions/0083-parts-list-checked-parts.md).
    EditComponents(Vec<Id>),
    /// The box of a new item of this family, empty: it is made once validated.
    NewMaterial(skraft_model::Family),
    /// The cutting diagram's box of the group of this material at this standard dimension
    /// (decisions 0066, 0067): « Calepinage » on its block and in its diagram's title bar.
    OpenCutting(Id, skraft_model::StdDim),
    /// The cutting diagram shown, printed or written as a PDF: its box first
    /// (docs/io/printing.md#cutting-diagrams).
    PrintCutting(crate::workspaces::parts::dialogs::print::Output),
    /// The sheets of the cutting diagram shown, written as DXF or SVG files: their box first
    /// (docs/io/flat-export.md#a-diagrams-sheets).
    ExportSheets(skraft_model::kernel::flat_file::FlatFormat),
    /// The parts list as shown, printed or written as a PDF: its box first
    /// (docs/io/printing.md#the-parts-list).
    PrintList(crate::workspaces::parts::dialogs::print::Output),
    /// The box of the flat files' options (docs/io/flat-export.md#the-options).
    FlatLayers,
    /// The parts list's options' box: its sort strategy (docs/decisions/0081-parts-list-sort-strategy.md).
    PartsOptions,
    /// « Mettre en plan… », on the parts list or one of its groups.
    LayOutParts(Option<skraft_model::PartsGroup>),
    /// Export the document's materials (`.skraftmat`): one, or all (`None`); import some
    /// (docs/io/file-format.md).
    ExportMaterials(Option<Id>),
    ImportMaterials,
    /// What changes to the open part reach (docs/model/data-model.md).
    PartScope(Scope),
    /// The body of the open part hovered in the navigator, if any (its part open on it, the
    /// bodies shown).
    HoverMachining(Option<Id>),
    /// A body of a part chosen in the navigator (docs/model/bodies.md#compositions): the part, and the composition
    /// the path names, opened; the body selected alone, or with Cmd (`true`, Ctrl elsewhere)
    /// added or taken off.
    SelectBody(EntityPath, Id, bool),
    /// A navigator's range of bodies of the part or composition the path names: selected, or added
    /// (`true`).
    SelectBodyRange(EntityPath, Vec<Id>, bool),
    /// The body node `Id` of the part (or composition) open: opened, its tool started on its edges
    /// (docs/tools/rounds.md).
    EditBlend(Id),
    /// A body's « Profil » row chosen in the navigator: its part (and composition) opened, its profile
    /// edited.
    EditProfile(EntityPath, Id),
    /// The occurrence hovered in the navigator, if any.
    HoverNavigator(Option<EntityPath>),
    /// The body hovered in the navigator, its part closed, if any: the path of what holds it
    /// (its part, a composition, a generator's source), its id, whether its « Profil » row is
    /// (docs/render/look.md#a-body-hovered-in-the-navigator).
    HoverNavigatorBody(Option<(EntityPath, Id, bool)>),
    /// The occurrences of the parts list's row hovered, if any (docs/ui/parts-list.md).
    HoverParts(Vec<EntityPath>),
    /// The cutting diagram shown lacks these parts seen flat from this side: asked of the kernel.
    SeeFlat(Vec<Id>, skraft_model::cutting::PartShapes),
    /// Hide the occurrences (true) or show them again, in one operation: the navigator's eye,
    /// an object's menu.
    SetHidden(Vec<EntityPath>, bool),
    /// The view's object menu closed (docs/tools/interaction.md#object-menu).
    CloseObjectMenu,
    /// The ribbon's own state: tab, pins, labels (docs/ui/ribbon.md).
    Ribbon(crate::window::ribbon::Change),
    /// The shown document into workspace `id` (decision 0047).
    Workspace(&'static str),
    /// A tool started from the quick tools' card, on what was just made (docs/tools/quick-tools.md).
    QuickTool(&'static str),
    /// A command of the quick tools' card pinned, or unpinned.
    QuickPin(&'static str),
    /// A command of the view bar pinned, or unpinned (docs/ui/view-bar.md).
    ViewPin(&'static str),
    /// A pinned command dragged before another (none: at the end), in the view bar or in the
    /// quick tools' card.
    ViewMove(&'static str, Option<&'static str>),
    /// The view bar's grip dragged to the other side.
    ViewBarSide(crate::window::dock::Dock),
    QuickMove(&'static str, Option<&'static str>),
    /// On the file tabs (docs/ui/file-tabs.md).
    Tab(crate::window::tabs::TabAction),
}

impl Action {
    /// [`Action::Apply`] of `op`.
    pub fn apply(op: Operation) -> Action {
        Action::Apply(Box::new(op))
    }
}

/// A command as shown now: its label, whether it can run, its state, its shortcut.
#[derive(Clone, Debug)]
pub struct CommandView {
    pub id: &'static str,
    pub label: String,
    pub menu: Menu,
    pub group: bool,
    pub enabled: bool,
    /// A toggle's state, or whether a tool is the active one.
    pub checked: Option<bool>,
    /// A tool waiting under the active one, which hands back to it (the tool stack).
    pub waiting: bool,
    /// As shown on this platform.
    pub shortcut: Option<String>,
    /// While disabled, why, when the selection is what it would act on but the model refuses
    /// it (« Dégrouper » on a composition that spares material): said under its tip.
    pub refusal: Option<String>,
}

impl CommandView {
    /// Its tool tip: the label and the shortcut.
    pub fn tip(&self) -> String {
        match &self.shortcut {
            Some(s) => t!("toolbar.with_shortcut", label = self.label, shortcut = s),
            None => self.label.clone(),
        }
    }

    /// Why it is disabled, if known: its tip's second line, as a sentence.
    pub fn why_off(&self) -> Option<String> {
        self.refusal.as_deref().filter(|_| !self.enabled).map(crate::kit::style::upper_first)
    }
}

/// What command `id` needs to run, when that is always the same thing: said while it is disabled
/// (the view bar's ▾, the palette). What depends on the moment is the app's (`why_off`).
pub fn needs(id: &str) -> Option<String> {
    Some(match id {
        "view.hide_rest_of_model" => t!("view_bar.in_level"),
        "view.hide_rest_of_part" => t!("view_bar.in_part_level"),
        "view.show_result" => t!("view_bar.in_part"),
        "view.show_all" => t!("command_off.nothing_hidden"),
        "view.section" | "view.section_clear" => t!("command_off.no_section"),
        "view.next_tab" | "view.previous_tab" => t!("command_off.one_tab"),
        "edit.undo" => t!("command_off.nothing_to_undo"),
        "edit.redo" => t!("command_off.nothing_to_redo"),
        "edit.cut" | "edit.copy" | "edit.erase" | "edit.group" | "edit.make_unique" | "view.zoom_selection" | "drawing.group" => {
            t!("command_off.selection")
        }
        "edit.ungroup" => t!("command_off.ungroup"),
        "edit.move_out" => t!("command_off.move_out"),
        "edit.paste" | "edit.paste_in_place" => t!("command_off.nothing_to_paste"),
        "edit.delete_guides" => t!("command_off.no_guides"),
        "components.purge" => t!("command_off.nothing_unused"),
        "drawing.ungroup" | "drawing.make_unique" | "drawing.edit_composition" => t!("command_off.composition"),
        _ => return None,
    })
}

/// What command `id` does, in a sentence: said in a pin menu's note while its row is hovered
/// (the ribbon's groups, the view bar's ▾). The standard views' button is `view.views`.
pub fn about(id: &str) -> Option<String> {
    Some(match id {
        "tool.select" => t!("command_about.tool.select"),
        "tool.erase" => t!("command_about.tool.erase"),
        "edit.select_all" => t!("command_about.edit.select_all"),
        "edit.move_out" => t!("command_about.edit.move_out"),
        "components.purge" => t!("command_about.components.purge"),
        "app.journal" => t!("command_about.app.journal"),
        "edit.erase" => t!("command_about.edit.erase"),
        "tool.cuboid" => t!("command_about.tool.cuboid"),
        "tool.cylinder" => t!("command_about.tool.cylinder"),
        "tool.regular_prism" => t!("command_about.tool.regular_prism"),
        "tool.prism" => t!("command_about.tool.prism"),
        "tool.turn" => t!("command_about.tool.turn"),
        "tool.move" => t!("command_about.tool.move"),
        "tool.rotate" => t!("command_about.tool.rotate"),
        "tool.flip" => t!("command_about.tool.flip"),
        "tool.copy_line" => t!("command_about.tool.copy_line"),
        "tool.copy_grid" => t!("command_about.tool.copy_grid"),
        "tool.distribute" => t!("command_about.tool.distribute"),
        "tool.reorient" => t!("command_about.tool.reorient"),
        "tool.export_dxf" => t!("command_about.tool.export_dxf"),
        "tool.export_svg" => t!("command_about.tool.export_svg"),
        "tool.stretch" => t!("command_about.tool.stretch"),
        "tool.slice" => t!("command_about.tool.slice"),
        "tool.trim" => t!("command_about.tool.trim"),
        "tool.paneling" => t!("command_about.tool.paneling"),
        "tool.round" => t!("command_about.tool.round"),
        "tool.chamfer" => t!("command_about.tool.chamfer"),
        "tool.taper" => t!("command_about.tool.taper"),
        "tool.union" => t!("command_about.tool.union"),
        "tool.difference" => t!("command_about.tool.difference"),
        "tool.intersection" => t!("command_about.tool.intersection"),
        "tool.paint" => t!("command_about.tool.paint"),
        "tool.sample" => t!("command_about.tool.sample"),
        "edit.group" => t!("command_about.edit.group"),
        "edit.ungroup" => t!("command_about.edit.ungroup"),
        "edit.make_unique" => t!("command_about.edit.make_unique"),
        "edit.imprint" => t!("command_about.edit.imprint"),
        "tool.measure" => t!("command_about.tool.measure"),
        "tool.measure_angle" => t!("command_about.tool.measure_angle"),
        "tool.measure_length" => t!("command_about.tool.measure_length"),
        "tool.measure_surface" => t!("command_about.tool.measure_surface"),
        "tool.measure_volume" => t!("command_about.tool.measure_volume"),
        "edit.delete_guides" => t!("command_about.edit.delete_guides"),
        "tool.section" => t!("command_about.tool.section"),
        "view.section_clear" => t!("command_about.view.section_clear"),
        "view.section" => t!("command_about.view.section"),
        "view.zoom_extents" => t!("command_about.view.zoom_extents"),
        "view.zoom_selection" => t!("command_about.view.zoom_selection"),
        "view.top" => t!("command_about.view.top"),
        "view.front" => t!("command_about.view.front"),
        "view.right" => t!("command_about.view.right"),
        "view.back" => t!("command_about.view.back"),
        "view.left" => t!("command_about.view.left"),
        "view.iso" => t!("command_about.view.iso"),
        "view.views" => t!("command_about.view.views"),
        "tool.capture" => t!("command_about.tool.capture"),
        "view.parallel" => t!("command_about.view.parallel"),
        "view.shadows" => t!("command_about.view.shadows"),
        "view.xray" => t!("command_about.view.xray"),
        "view.grid" => t!("command_about.view.grid"),
        "view.axes" => t!("command_about.view.axes"),
        "view.guides" => t!("command_about.view.guides"),
        "view.silhouettes" => t!("command_about.view.silhouettes"),
        "view.show_hidden" => t!("command_about.view.show_hidden"),
        "view.show_all" => t!("command_about.view.show_all"),
        "view.hide_rest_of_model" => t!("command_about.view.hide_rest_of_model"),
        "view.hide_rest_of_part" => t!("command_about.view.hide_rest_of_part"),
        "view.show_result" => t!("command_about.view.show_result"),
        "drawing.new_presentation" => t!("command_about.drawing.new_presentation"),
        "drawing.new_sheet" => t!("command_about.drawing.new_sheet"),
        "drawing.export_pdf" => t!("command_about.drawing.export_pdf"),
        "drawing.print" => t!("command_about.drawing.print"),
        "drawing.add_view" => t!("command_about.drawing.add_view"),
        "drawing.project_view" => t!("command_about.drawing.project_view"),
        "drawing.frame_view" => t!("command_about.drawing.frame_view"),
        "drawing.add_marks" => t!("command_about.drawing.add_marks"),
        "drawing.add_parts_table" => t!("command_about.drawing.add_parts_table"),
        "drawing.tool_text" => t!("command_about.drawing.tool_text"),
        "drawing.tool_rect" => t!("command_about.drawing.tool_rect"),
        "drawing.tool_circle" => t!("command_about.drawing.tool_circle"),
        "drawing.tool_line" => t!("command_about.drawing.tool_line"),
        "drawing.group" => t!("command_about.drawing.group"),
        "drawing.ungroup" => t!("command_about.drawing.ungroup"),
        "drawing.make_unique" => t!("command_about.drawing.make_unique"),
        "drawing.dim_linear" => t!("command_about.drawing.dim_linear"),
        "drawing.dim_radius" => t!("command_about.drawing.dim_radius"),
        "drawing.dim_diameter" => t!("command_about.drawing.dim_diameter"),
        "drawing.dim_rise" => t!("command_about.drawing.dim_rise"),
        "drawing.dim_angle" => t!("command_about.drawing.dim_angle"),
        "drawing.dim_chamfer" => t!("command_about.drawing.dim_chamfer"),
        "drawing.dim_run" => t!("command_about.drawing.dim_run"),
        "drawing.dim_note" => t!("command_about.drawing.dim_note"),
        "drawing.style_lines" => t!("command_about.drawing.style_lines"),
        "drawing.style_visible_lines" => t!("command_about.drawing.style_visible_lines"),
        "drawing.style_rendered" => t!("command_about.drawing.style_rendered"),
        "drawing.style_hybrid" => t!("command_about.drawing.style_hybrid"),
        _ => return None,
    })
}

/// The delete key's name (Backspace works too).
pub fn delete_key() -> String {
    if skraft_i18n::mac() { "⌫".to_owned() } else { t!("key.delete") }
}

/// The key a command answers outside the shortcuts, which the user cannot change: Delete erases
/// the selection unless the tool takes it (docs/ui/interface.md#shortcuts).
pub fn fixed_key(id: &str) -> Option<String> {
    (id == "edit.erase").then(delete_key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_captured_shortcut_skips_its_modifier_keys() {
        let key = |key, modifiers| egui::Event::Key { key, physical_key: Some(key), pressed: true, repeat: false, modifiers };
        let cmd_shift = egui::Modifiers::COMMAND | egui::Modifiers::SHIFT;
        let events =
            [key(egui::Key::SuperLeft, egui::Modifiers::COMMAND), key(egui::Key::ShiftLeft, cmd_shift), key(egui::Key::D, cmd_shift)];
        assert_eq!(captured_key(&events), Some((egui::Key::D, cmd_shift)));
        // A modifier alone, the key still to come: nothing yet.
        assert_eq!(captured_key(&events[..2]), None);
    }

    #[test]
    fn ids_are_unique_and_defaults_parse_without_conflict() {
        let mut ids: Vec<_> = COMMANDS.iter().map(|c| c.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), COMMANDS.len());
        for c in COMMANDS {
            if let Some(s) = c.shortcut {
                let parsed = Shortcut::parse(s).unwrap_or_else(|| panic!("{}: {s}", c.id));
                assert_eq!(parsed.text(), s, "{} round trip", c.id);
            }
        }
        let keymap = Keymap::new(&BTreeMap::new());
        for c in COMMANDS {
            if let Some(s) = keymap.get(c.id) {
                assert!(keymap.conflicts(c.id, s, crate::workspaces::share).is_empty(), "{} shares {}", c.id, s.text());
            }
        }
    }

    #[test]
    fn every_recent_file_has_its_command() {
        for k in 0..RECENT_FILES {
            let id = format!("file.recent.{}", k + 1);
            assert!(find(&id).is_some(), "{id}");
            assert_eq!(recent_slot(&id), Some(k));
        }
        assert_eq!(recent_slot("file.recent.0"), None);
        assert_eq!(recent_slot(&format!("file.recent.{}", RECENT_FILES + 1)), None);
        assert_eq!(recent_slot("file.open"), None);
    }

    #[test]
    fn shortcuts_read_show_and_match() {
        let s = Shortcut::parse("Cmd+Shift+Z").unwrap();
        assert_eq!(s.display(true), "⇧⌘Z");
        assert_eq!(s.display(false), "Ctrl+Maj+Z");
        let m = egui::Modifiers { command: true, shift: true, ..Default::default() };
        assert!(s.matches(egui::Key::Z, m));
        assert!(!s.matches(egui::Key::Z, egui::Modifiers { command: true, ..Default::default() }));
        assert_eq!(Shortcut::parse("Cmd+Comma").unwrap().display(true), "⌘,");
        assert!(Shortcut::parse("Cmd+Nope").is_none());
    }

    #[test]
    fn user_shortcuts_replace_or_remove_defaults() {
        let overrides = BTreeMap::from([("tool.cuboid".to_owned(), "Shift+B".to_owned()), ("tool.move".to_owned(), String::new())]);
        let k = Keymap::new(&overrides);
        let all = |_: &str| true;
        assert_eq!(k.command_for(egui::Key::B, egui::Modifiers::SHIFT, all), Some("tool.cuboid"));
        assert_eq!(k.command_for(egui::Key::R, egui::Modifiers::NONE, all), None);
        assert_eq!(k.get("tool.move"), None, "an empty shortcut removes it");
        assert_eq!(k.command_for(egui::Key::B, egui::Modifiers::NONE, all), Some("tool.paint"));
    }

    #[test]
    fn a_key_runs_the_command_available_in_the_workspace_shown() {
        // Two commands on one key, each in its own workspace: the one available runs, and they
        // do not conflict.
        let overrides = BTreeMap::from([("tool.measure".to_owned(), "R".to_owned())]);
        let k = Keymap::new(&overrides);
        let only = |id: &'static str| move |c: &str| c == id;
        assert_eq!(k.command_for(egui::Key::R, egui::Modifiers::NONE, only("tool.measure")), Some("tool.measure"));
        assert_eq!(k.command_for(egui::Key::R, egui::Modifiers::NONE, only("tool.cuboid")), Some("tool.cuboid"));
        assert_eq!(k.command_for(egui::Key::R, egui::Modifiers::NONE, only("edit.undo")), None);
        let r = Shortcut::parse("R").unwrap();
        assert_eq!(k.conflicts("tool.cuboid", r, |_, _| true), ["tool.measure"]);
        assert!(k.conflicts("tool.cuboid", r, |_, _| false).is_empty());
    }

    #[test]
    fn the_palette_finds_by_words_without_accents() {
        let find = |q: &str| COMMANDS.iter().filter(|c| matches(q, c)).map(|c| c.id).collect::<Vec<_>>();
        assert_eq!(find("etendu"), ["view.zoom_extents"]);
        assert!(find("coupe").contains(&"tool.section"));
        assert_eq!(find("tool cuboid"), ["tool.cuboid"]);
        // Folded as every search: « Œ », « Ñ » found unaccented, as in the navigator.
        let c = &COMMANDS[0];
        let label = (c.label)();
        assert_eq!(matches(&skraft_i18n::fold(&label), c), matches(&label, c));
    }

    #[test]
    fn a_query_reads_as_a_shortcut() {
        let read = |q: &str, mac: bool| shortcut_query(q, mac).map(|s| s.text());
        assert_eq!(read("b", true).as_deref(), Some("B"));
        assert_eq!(read("⇧⌘Z", true).as_deref(), Some("Cmd+Shift+Z"));
        assert_eq!(read("shift+cmd+z", false).as_deref(), Some("Cmd+Shift+Z"));
        assert_eq!(read("Ctrl + Shift + Z", false).as_deref(), Some("Cmd+Shift+Z"));
        assert_eq!(read("space", true).as_deref(), Some("Space"));
        assert_eq!(shortcut_query("→", true).map(|s| s.key), Some(egui::Key::ArrowRight));
        // Words, not a key: the search goes by labels only.
        assert_eq!(read("cube", true), None);
        assert_eq!(read("b c", true), None);
        assert_eq!(read("", true), None);
    }

    #[test]
    fn a_search_shows_the_shortcut_s_commands_first() {
        let keymap = Keymap::new(&BTreeMap::new());
        let found = search("e", true, &keymap, COMMANDS.iter().collect(), |&c| c);
        assert_eq!(found[0].1.id, "tool.erase");
        assert!(matches!(found[0].0, Found::Shortcut(_)));
        // The others found by words, each once.
        assert!(found[1..].iter().all(|(f, c)| matches!(f, Found::Menu(_)) && c.id != "tool.erase"));
        assert!(found.len() > 1);
    }

    #[test]
    fn the_palette_puts_what_cannot_run_last() {
        let keymap = Keymap::new(&BTreeMap::new());
        let found = search("e", true, &keymap, COMMANDS.iter().collect(), |&c| c);
        let all = found.len();
        // Even the command whose shortcut is typed.
        let found = runnable_first(found, |c| c.id != "tool.erase");
        assert_eq!(found.len(), all);
        assert!(found[..all - 1].iter().all(|(f, _)| matches!(f, Found::Menu(_))));
        assert_eq!((found[all - 1].0, found[all - 1].1.id), (Found::Off, "tool.erase"));
    }

    #[test]
    fn the_arrows_step_over_what_cannot_run() {
        let on = [false, true, false, false, true, false];
        assert_eq!(step_runnable(&on, 0, 0), 1);
        assert_eq!(step_runnable(&on, 1, 1), 4);
        assert_eq!(step_runnable(&on, 4, 1), 4);
        assert_eq!(step_runnable(&on, 4, -1), 1);
        assert_eq!(step_runnable(&on, 1, -1), 1);
        assert_eq!(step_runnable(&on, 9, 0), 4);
        assert_eq!(step_runnable(&[false], 0, 1), 0);
        assert_eq!(step_runnable(&[], 0, 1), 0);
    }
}
