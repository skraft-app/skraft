//! The user's preferences (docs/ui/interface.md): navigation, and the settings new
//! models start with. A versioned JSON file of our own in the OS's configuration folder
//! (`~/Library/Application Support/Skraft/preferences.json` on macOS); in the browser,
//! `localStorage`.
//!
//! Every field has a default, so an older or partial file still loads; a file that cannot be
//! read is left alone (the defaults are used, and it is only replaced once a preference
//! changes).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::window::dock::Layout;
use skraft_i18n::t;
use skraft_model::Settings;
use skraft_theme::{Choice, Palette};
use skraft_tools::OptionValues;
use skraft_tools::navigation::NavStyle;

use crate::commands::RECENT_FILES;

/// The control channel's port by default.
pub const DEFAULT_REMOTE_PORT: u16 = 7858;

/// The memory the undo histories of the documents open may hold together by default, in MiB
/// (docs/model/undo.md#memory-cap): less in the browser, whose tab has less.
pub const DEFAULT_HISTORY_MEMORY: u32 = if cfg!(target_arch = "wasm32") { 512 } else { 1024 };

/// The version this build writes.
pub const VERSION: u32 = 1;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub version: u32,
    pub navigation: Navigation,
    /// The display style and units of new models.
    pub new_model: Settings,
    /// The tools' settings from their option bar (the booleans' scope…), by tool id.
    pub tool_options: BTreeMap<String, OptionValues>,
    /// The language of the app, a locale of /locales (`fr`); none: the system's
    /// (src/system/language.rs).
    pub locale: Option<String>,
    /// The interface's theme (docs/render/look.md): the system's, light or dark.
    pub theme: Choice,
    /// The interface's colours, in the variant the theme picks.
    pub palette: Palette,
    /// The interface's zoom (1: 100 %), set here or by ⌘+ / ⌘− (docs/ui/interface.md#interface-zoom).
    pub zoom: f32,
    /// Shortcuts changed by the user, by command id (`Cmd+Shift+Z`; empty: none).
    pub shortcuts: BTreeMap<String, String>,
    /// The render statistics overlay, in a corner of the view.
    pub show_render_stats: bool,
    /// The light rendering, for a modest GPU (docs/render/display.md#light-mode): taken at
    /// once. Set by the page too (web/index.html, after a GPU out of memory): the name is
    /// the page's.
    pub light_mode: bool,
    /// The library's components as a list, not a grid of thumbnails (docs/ui/components-library.md).
    pub components_list: bool,
    /// The library's compositions as a list.
    pub compositions_list: bool,
    /// The « Matières » card as a list.
    pub materials_list: bool,
    /// The model's navigator lists each kind (modules, then parts; compositions, then bodies) by
    /// name, not in its order of creation (docs/ui/interface.md#sorting).
    pub navigator_by_name: bool,
    /// The colours kept in the colour panels' « Favorites » (docs/ui/interface.md#colours).
    pub favorite_colors: Vec<[u8; 3]>,
    /// The material types' defaults as an older build kept them: read once into their presets'
    /// « Mes valeurs par défaut » ([`material_dictionary`], decision 0067), never written.
    #[serde(default, skip_serializing)]
    pub material_defaults: BTreeMap<skraft_model::MaterialKind, skraft_model::TypeSpec>,
    /// The actions' presets: per kind of action, the user's defaults, named presets, the last
    /// run's settings (docs/ui/presets.md, decision 0067).
    #[serde(default, skip_serializing_if = "crate::presets::Presets::is_empty")]
    pub presets: crate::presets::Presets,
    /// The last files opened or saved, the latest first (desktop: the browser gives no path to
    /// open again).
    pub recent_files: Vec<String>,
    /// Open again at launch the saved documents open when the app quit (desktop,
    /// docs/ui/file-tabs.md)…
    pub reopen_documents: bool,
    /// …which are these, in tab order, and the one shown among them.
    pub open_files: Vec<String>,
    pub shown_file: Option<usize>,
    /// The side panels: their columns, order, sizes, folded or closed — the first workspace's
    /// (Modelling)…
    pub panels: Layout,
    /// …and the other workspaces', by id ([`Preferences::layout`], decision 0047).
    pub workspace_panels: BTreeMap<String, Layout>,
    /// A split stage's share of the room between the columns that its table takes, the 3D view
    /// the rest (docs/ui/workspaces.md#stage).
    pub table_share: f32,
    /// The workspace and tab shown, the ribbon's pins and labels (docs/ui/ribbon.md).
    pub ribbon: crate::window::ribbon::Prefs,
    /// The commands the quick tools' card shows (docs/tools/quick-tools.md); absent: the
    /// defaults.
    pub quick_tools: Option<Vec<String>>,
    /// The commands the view bar shows (docs/ui/view-bar.md); absent: the defaults.
    pub view_bar: Option<Vec<String>>,
    /// The side of the view the view bar is docked to.
    pub view_bar_side: crate::window::dock::Dock,
    /// The control channel (docs/ui/commands.md) is on at launch (desktop).
    pub remote_control: bool,
    /// Its port, on 127.0.0.1.
    pub remote_port: u16,
    /// The memory the undo histories of the documents open may hold together, in MiB (their
    /// states' B-reps and meshes, besides the current documents): beyond, their oldest steps
    /// are forgotten (docs/model/undo.md#memory-cap).
    pub history_memory: u32,
    /// The check for a new version and what it found (docs/ui/updates.md; desktop).
    #[cfg(not(target_arch = "wasm32"))]
    pub updates: crate::dialogs::update::Prefs,
    /// The community's data last read (docs/ui/community.md).
    pub community: crate::system::community::Prefs,
}

impl Default for Preferences {
    fn default() -> Self {
        Preferences {
            version: VERSION,
            navigation: Navigation::default(),
            new_model: Settings::default(),
            tool_options: BTreeMap::new(),
            locale: None,
            theme: Choice::System,
            palette: Palette::Warm,
            zoom: 1.0,
            shortcuts: BTreeMap::new(),
            show_render_stats: false,
            light_mode: false,
            components_list: false,
            compositions_list: false,
            materials_list: false,
            navigator_by_name: false,
            favorite_colors: Vec::new(),
            material_defaults: BTreeMap::new(),
            presets: crate::presets::Presets::default(),
            recent_files: Vec::new(),
            reopen_documents: true,
            open_files: Vec::new(),
            shown_file: None,
            panels: Layout::default(),
            workspace_panels: BTreeMap::new(),
            table_share: 0.5,
            ribbon: crate::window::ribbon::Prefs::default(),
            quick_tools: None,
            view_bar: None,
            view_bar_side: crate::window::dock::Dock::Left,
            remote_control: false,
            remote_port: DEFAULT_REMOTE_PORT,
            history_memory: DEFAULT_HISTORY_MEMORY,
            #[cfg(not(target_arch = "wasm32"))]
            updates: crate::dialogs::update::Prefs::default(),
            community: crate::system::community::Prefs::default(),
        }
    }
}

/// How the mouse and the trackpad move the camera.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Navigation {
    /// Orbit speed factor (1: `ORBIT_BASE` times SketchUp's).
    pub orbit_speed: f64,
    pub mouse_invert_x: bool,
    pub mouse_invert_y: bool,
    pub trackpad_invert_x: bool,
    pub trackpad_invert_y: bool,
    /// Two fingers sliding with Ctrl or ⌘ zoom the other way (a pinch never does).
    pub trackpad_invert_zoom: bool,
    /// Zoom speed factor (1: `ZOOM_BASE` times a 15 % zoom per wheel notch).
    pub zoom_speed: f64,
    /// Zoom towards the cursor (else towards the centre of the view).
    pub zoom_to_cursor: bool,
    /// Which buttons and gestures do what (docs/ui/navigation-styles.md): a preset, maybe edited. The wheel's
    /// direction is the style's.
    pub style: NavStyle,
}

impl Navigation {
    /// The orbit rate at speed 1, relative to SketchUp's.
    const ORBIT_BASE: f64 = 0.7;
    /// The zoom rate at speed 1, in 15 % steps per wheel notch.
    const ZOOM_BASE: f64 = 0.5;

    /// The orbit rate the speed preference gives, relative to SketchUp's.
    pub fn orbit_rate(&self) -> f64 {
        self.orbit_speed * Self::ORBIT_BASE
    }

    /// What a point of a mouse's orbit drag counts for, each way: its speed and directions.
    pub fn mouse_orbit(&self) -> glam::DVec2 {
        glam::DVec2::new(sign(self.mouse_invert_x), sign(self.mouse_invert_y)) * self.orbit_rate()
    }

    /// The same of two fingers' orbit on a trackpad.
    pub fn trackpad_orbit(&self) -> glam::DVec2 {
        glam::DVec2::new(sign(self.trackpad_invert_x), sign(self.trackpad_invert_y)) * self.orbit_rate()
    }

    /// The zoom steps of a wheel notch forward: their rate, in the style's direction.
    pub fn wheel_steps(&self) -> f64 {
        self.zoom_rate() * sign(self.style.wheel_reversed)
    }

    /// Which scrolls zoom the other way: the wheel by the style, the trackpad by its preference.
    pub fn zoom_reversed(&self) -> crate::kit::scroll::Reversed {
        crate::kit::scroll::Reversed { wheel: self.style.wheel_reversed, fingers: self.trackpad_invert_zoom }
    }

    /// The zoom rate the speed preference gives, in 15 % steps per wheel notch.
    pub fn zoom_rate(&self) -> f64 {
        self.zoom_speed * Self::ZOOM_BASE
    }
}

fn sign(invert: bool) -> f64 {
    if invert { -1.0 } else { 1.0 }
}

impl Default for Navigation {
    fn default() -> Self {
        Navigation {
            orbit_speed: 1.0,
            mouse_invert_x: false,
            mouse_invert_y: false,
            trackpad_invert_x: false,
            trackpad_invert_y: false,
            trackpad_invert_zoom: false,
            zoom_speed: 1.0,
            zoom_to_cursor: true,
            style: NavStyle::default(),
        }
    }
}

/// The presets' dictionary of a material type: `material.sheet` (decision 0067).
pub fn material_dictionary(kind: skraft_model::MaterialKind) -> String {
    let key = serde_json::to_value(kind).ok().and_then(|v| v.as_str().map(str::to_owned)).unwrap_or_default();
    format!("material.{key}")
}

impl Preferences {
    /// The values a material or a covering of `kind` takes when given it: the user's defaults of
    /// its type's presets, laid over OpenCutList's workshop values in `units`' system (decision
    /// 0067).
    pub fn material_defaults(&self, kind: skraft_model::MaterialKind, units: &skraft_model::Units) -> skraft_model::TypeSpec {
        let dict = material_dictionary(kind);
        self.presets.mine_in(crate::presets::Dict { name: &dict, origin: Self::material_origin(kind, units), project_keys: &[] })
    }

    /// The material types' defaults of an older build, into their presets' « Mes valeurs par
    /// défaut » (those set since kept).
    fn adopt_material_defaults(&mut self) {
        for (kind, spec) in std::mem::take(&mut self.material_defaults) {
            if let Ok(values) = serde_json::to_value(&spec) {
                self.presets.adopt_mine(&material_dictionary(kind), values);
            }
        }
    }

    /// A material type's « Valeurs d'origine »: OpenCutList's workshop values in `units`' system.
    pub fn material_origin(kind: skraft_model::MaterialKind, units: &skraft_model::Units) -> skraft_model::TypeSpec {
        skraft_model::TypeSpec::workshop(kind, units.is_imperial())
    }

    /// « Dépouiller » is « Effiler » (docs/tools/taper.md): what the user set for it under its
    /// former ids — its shortcut, its pin in a ribbon group, its angle — kept under the new ones.
    fn taper_renamed(&mut self) {
        if let Some(keys) = self.shortcuts.remove("tool.draft") {
            self.shortcuts.entry("tool.taper".to_owned()).or_insert(keys);
        }
        for id in self.ribbon.pins.values_mut().flatten().filter(|id| *id == "tool.draft") {
            *id = "tool.taper".to_owned();
        }
        if let Some(options) = self.tool_options.remove("draft") {
            self.tool_options.entry("taper".to_owned()).or_insert(options);
        }
    }

    /// The new models' currency chosen by its code, before money had a symbol (`new_model`'s
    /// `currency`, in the stored `text`), kept as its symbol.
    fn currency_symbol(&mut self, text: &str) {
        let stored: serde_json::Value = serde_json::from_str(text).unwrap_or_default();
        if let Some(code) = stored["new_model"]["currency"].as_str() {
            self.new_model.money.symbol = skraft_model::Money::symbol_of(code).to_owned();
        }
    }

    /// Reads the stored preferences: the defaults when there are none, and an error message
    /// when they cannot be read.
    pub fn load() -> (Preferences, Option<String>) {
        match store::read() {
            Ok(None) => (Preferences::default(), None),
            Ok(Some(text)) => match serde_json::from_str::<Preferences>(&text) {
                Ok(mut p) if p.version <= VERSION => {
                    // The panels' former commands: their shortcuts kept.
                    for (old, new) in
                        [("view.outliner", "view.navigator"), ("view.components", "view.library"), ("view.compositions", "view.library")]
                    {
                        if let Some(keys) = p.shortcuts.remove(old) {
                            p.shortcuts.entry(new.to_owned()).or_insert(keys);
                        }
                    }
                    p.taper_renamed();
                    p.currency_symbol(&text);
                    p.adopt_material_defaults();
                    p.panels.normalize();
                    // A panel new to a workspace's layout shown if the workspace shows it at first.
                    for (id, l) in p.workspace_panels.iter_mut() {
                        l.normalize_with(crate::workspaces::WORKSPACES.iter().find(|w| w.id == id).and_then(|w| w.panels));
                    }
                    (Preferences { version: VERSION, ..p }, None)
                }
                Ok(p) => (Preferences::default(), Some(t!("error.preferences.newer", version = p.version))),
                Err(e) => (Preferences::default(), Some(t!("error.preferences.unreadable", error = e))),
            },
            Err(e) => (Preferences::default(), Some(t!("error.preferences.unreadable", error = e))),
        }
    }

    /// The side panels of workspace `id`: a workspace never arranged has its first layout
    /// ([`Preferences::first_layout`]).
    pub fn layout(&self, id: &str) -> std::borrow::Cow<'_, Layout> {
        if id == crate::workspaces::WORKSPACES[0].id {
            return std::borrow::Cow::Borrowed(&self.panels);
        }
        match self.workspace_panels.get(id) {
            Some(l) => std::borrow::Cow::Borrowed(l),
            None => std::borrow::Cow::Owned(self.first_layout(id)),
        }
    }

    /// The same, to arrange them: kept from then on.
    pub fn layout_mut(&mut self, id: &str) -> &mut Layout {
        if id == crate::workspaces::WORKSPACES[0].id {
            return &mut self.panels;
        }
        if !self.workspace_panels.contains_key(id) {
            let first = self.first_layout(id);
            self.workspace_panels.insert(id.to_owned(), first);
        }
        self.workspace_panels.get_mut(id).expect("inserted")
    }

    /// The layout of workspace `id` until it is arranged: the first workspace's, the panels
    /// shown those it says ([`crate::workspaces::Workspace::panels`]), each keeping its place.
    fn first_layout(&self, id: &str) -> Layout {
        let mut layout = self.panels.clone();
        if let Some(shown) = crate::workspaces::WORKSPACES.iter().find(|w| w.id == id).and_then(|w| w.panels) {
            for c in layout.left.cards.iter_mut().chain(layout.right.cards.iter_mut()) {
                c.shown = shown.contains(&c.id);
            }
        }
        layout
    }

    /// Puts `path` first in the recent files, keeping the last [`RECENT_FILES`].
    #[cfg_attr(target_arch = "wasm32", allow(dead_code))]
    pub fn add_recent_file(&mut self, path: &str) {
        self.recent_files.retain(|p| p != path);
        self.recent_files.insert(0, path.to_owned());
        self.recent_files.truncate(RECENT_FILES);
    }

    pub fn save(&self) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        store::write(&text)
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod store {
    use std::path::PathBuf;

    use skraft_i18n::t;

    fn path() -> Option<PathBuf> {
        if let Some(own) = super::own_file() {
            return Some(own);
        }
        Some(dirs::config_dir()?.join("Skraft").join("preferences.json"))
    }

    pub fn read() -> Result<Option<String>, String> {
        let Some(p) = path() else { return Ok(None) };
        match std::fs::read_to_string(&p) {
            Ok(t) => Ok(Some(t)),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(t!("error.io", path = p.display(), error = e)),
        }
    }

    /// Writes through a temporary file, so a crash never leaves half a file.
    pub fn write(text: &str) -> Result<(), String> {
        let p = path().ok_or_else(|| t!("error.preferences.no_config_dir"))?;
        let err = |e: std::io::Error| t!("error.io", path = p.display(), error = e);
        if let Some(dir) = p.parent() {
            std::fs::create_dir_all(dir).map_err(err)?;
        }
        let tmp = p.with_extension("json.tmp");
        std::fs::write(&tmp, text).map_err(err)?;
        std::fs::rename(&tmp, &p).map_err(err)
    }
}

/// A preferences file of this launch's own (`SKRAFT_PREFERENCES`, desktop): read and written
/// instead of the user's, which it leaves untouched — the guide's images in a known language and
/// theme (docs/guide.md#images).
#[cfg(not(target_arch = "wasm32"))]
pub fn own_file() -> Option<std::path::PathBuf> {
    std::env::var_os("SKRAFT_PREFERENCES").filter(|p| !p.is_empty()).map(Into::into)
}

#[cfg(target_arch = "wasm32")]
mod store {
    use skraft_i18n::t;

    const KEY: &str = "skraft.preferences";

    fn storage() -> Result<web_sys::Storage, String> {
        web_sys::window().and_then(|w| w.local_storage().ok().flatten()).ok_or_else(|| t!("error.preferences.no_browser_storage"))
    }

    pub fn read() -> Result<Option<String>, String> {
        storage()?.get_item(KEY).map_err(|e| format!("{e:?}"))
    }

    pub fn write(text: &str) -> Result<(), String> {
        storage()?.set_item(KEY, text).map_err(|e| format!("{e:?}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn older_material_defaults_become_their_types_presets() {
        use skraft_model::{MaterialKind, MaterialSpec, TypeSpec};
        let mm = skraft_model::Units::default();
        let sheet = TypeSpec::Material(MaterialSpec::Sheet {
            thicknesses: vec![9.0, 12.0],
            formats: vec![[2500.0, 1250.0]],
            allowances: Default::default(),
            directed: false,
        });
        let text = serde_json::json!({ "material_defaults": { "sheet": sheet } }).to_string();
        let mut p: Preferences = serde_json::from_str(&text).unwrap();
        p.adopt_material_defaults();
        assert!(p.material_defaults.is_empty());
        assert_eq!(p.material_defaults(MaterialKind::Sheet, &mm), sheet);
        assert_eq!(material_dictionary(MaterialKind::Sheet), "material.sheet");
        // Another type: OpenCutList's workshop values; and the old field never written again.
        assert_eq!(p.material_defaults(MaterialKind::Profile, &mm), TypeSpec::workshop(MaterialKind::Profile, false));
        let written = serde_json::to_value(&p).unwrap();
        assert!(written.get("material_defaults").is_none());
        assert!(written["presets"]["material.sheet"]["mine"].is_object());
    }

    #[test]
    fn the_palette_0_1_0_called_neutral_stays_chosen() {
        let p: Preferences = serde_json::from_str(r#"{"palette":"Neutral"}"#).unwrap();
        assert_eq!(p.palette, Palette::Navy);
    }

    #[test]
    fn each_workspace_arranges_its_panels_from_the_first_ones() {
        use crate::window::dock::PanelId;
        let mut p = Preferences::default();
        let first = crate::workspaces::WORKSPACES[0].id;
        p.layout_mut(first).toggle(PanelId::Materials);
        assert!(!p.layout(first).is_shown(PanelId::Materials));
        assert!(p.workspace_panels.is_empty(), "the first workspace's are `panels`");
        // Another, never arranged: the first one's, until it is.
        assert!(!p.layout("other").is_shown(PanelId::Materials));
        // The parts list shows none at first, each in its place to come back to.
        let parts = p.layout("parts");
        assert!(PanelId::ALL.iter().all(|&id| !parts.is_shown(id)), "{parts:?}");
        assert!(PanelId::ALL.iter().all(|&id| parts.card(id).is_some()));
        p.layout_mut("other").toggle(PanelId::Materials);
        assert!(p.layout("other").is_shown(PanelId::Materials));
        assert!(!p.layout(first).is_shown(PanelId::Materials), "the first one's untouched");
        // Old preferences: the ribbon's workspace, gone, is ignored.
        let p: Preferences = serde_json::from_str(r#"{"ribbon":{"workspace":"modelling","labels":true}}"#).unwrap();
        assert!(p.ribbon.labels);
    }

    #[test]
    fn the_former_draft_tool_s_settings_follow_it() {
        let mut p: Preferences = serde_json::from_str(
            r#"{"shortcuts":{"tool.draft":"Shift+D"},"ribbon":{"pins":{"modelling/build/reshape":["tool.round","tool.draft"]}},"tool_options":{"draft":{}}}"#,
        )
        .unwrap();
        p.taper_renamed();
        assert_eq!(p.shortcuts.get("tool.taper").map(String::as_str), Some("Shift+D"));
        assert!(!p.shortcuts.contains_key("tool.draft"));
        assert_eq!(p.ribbon.pins["modelling/build/reshape"], ["tool.round", "tool.taper"]);
        assert!(p.tool_options.contains_key("taper") && !p.tool_options.contains_key("draft"));
    }

    #[test]
    fn the_new_models_currency_keeps_its_symbol() {
        let text = r#"{"new_model":{"currency":"CHF"}}"#;
        let mut p: Preferences = serde_json::from_str(text).unwrap();
        p.currency_symbol(text);
        assert_eq!(p.new_model.money.symbol, "CHF");
        let text = serde_json::to_string(&p).unwrap();
        let mut back: Preferences = serde_json::from_str(&text).unwrap();
        back.currency_symbol(&text);
        assert_eq!(back, p);
    }

    #[test]
    fn partial_files_load_with_defaults() {
        let p: Preferences = serde_json::from_str(r#"{"navigation":{"mouse_invert_y":true}}"#).unwrap();
        assert!(p.navigation.mouse_invert_y);
        assert_eq!(p.navigation.orbit_speed, 1.0);
        assert_eq!(p.new_model, Settings::default());
        let back: Preferences = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert_eq!(back, p);
    }

    #[test]
    fn recent_files_keep_the_last_ones_without_duplicates() {
        let mut p = Preferences::default();
        for f in ["a", "b", "c", "d", "e", "c"] {
            p.add_recent_file(f);
        }
        assert_eq!(p.recent_files, ["c", "e", "d", "b"]);
    }
}
