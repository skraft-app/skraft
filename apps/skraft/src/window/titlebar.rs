//! The title bar (docs/ui/title-bar.md): one band at the top of the window with
//! the app's mark and name, the File menu, undo and redo, the file tabs (docs/ui/file-tabs.md,
//! [`crate::window::tabs`]), the command search and the preferences, every button a command of the
//! registry. The other menus are not in the bar: their commands are in the ribbon, the view bar
//! ([`crate::workspaces::common::viewport::view_bar`]), the command search and the shortcuts.
//!
//! On the macOS desktop this band stands in for the system's title bar, which
//! [`native_options`](crate::native_options) hides while letting the content reach the window's
//! top. The band keeps clear of the three window buttons; dragging a free part of it carries the
//! window and double-clicking there toggles its maximized size. The system menu bar
//! ([`crate::window::native_menu`]) holds the File menu only. The web, Windows and Linux keep the OS frame.

use skraft_i18n::{ellipsis, t};

/// The app's name, as the bar shows it next to its mark. Not translated.
const APP_NAME: &str = "Skraft";
/// The app's version (the workspace's, Cargo.toml), shown after its name.
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

use crate::commands::Menu;
use crate::commands::{Action, CommandView};
use crate::kit::icons;
use crate::kit::style::{BAR_BUTTON, BAR_ICON, Tip};
use crate::kit::widgets::{
    IconButton, Look, MenuFace, VEIL_RADIUS, bar_menu, command_item, icon_pill, is_toggle, menu_open, pill, veiled_area,
};
use crate::window::tabs::{self, Tab};

/// The bar's height, in points.
pub const HEIGHT: f32 = 34.0;
/// The compact bar's (docs/ui/touch.md#the-compact-arrangement): its buttons are a finger's.
pub const COMPACT_HEIGHT: f32 = 36.0;
/// A compact bar's button, and its icon.
const COMPACT_BUTTON: f32 = 34.0;
const COMPACT_ICON: f32 = 20.0;
/// Width left clear for the three macOS window buttons ahead of the app's mark, margin included.
const TRAFFIC_LIGHTS: f32 = 84.0;
/// The command search's widest.
const SEARCH_WIDTH: f32 = 160.0;
/// Below this width, the search is only its icon.
const SEARCH_MIN: f32 = 120.0;

/// What the bar shows besides the commands.
pub struct Bar<'a> {
    /// The file tabs, and the one shown (none: the start page).
    pub tabs: &'a [Tab],
    pub shown: Option<usize>,
    /// A tab's menu offers to show its file (desktop).
    pub reveal: bool,
    /// Set on the macOS desktop, where the bar replaces the title bar: it clears the window
    /// buttons and its free areas drag the window.
    pub integrated: bool,
    /// The 3D view's background under the bar and the text drawn on it (none: the start
    /// page): the shown tab opens onto it.
    pub ground: Option<(egui::Color32, egui::Color32)>,
    /// The control channel's mark (desktop, always; none on the web).
    pub remote: Option<RemoteMark>,
    /// The newer version to announce (docs/ui/updates.md; desktop).
    pub update: Option<String>,
    /// This app, when a dev build (desktop): its badge after the name says which build it is,
    /// several running at once.
    pub instance: Option<&'a skraft_control::instances::Instance>,
    /// The name of the Claude Code session that launched it, if it has one: named after a
    /// colour, it colours the badge.
    pub session: Option<String>,
    /// The compact arrangement's bar: the mark, a menu, the file tabs, undo and redo.
    pub compact: bool,
    /// Room the compact bar leaves free at the right of its tabs, for the app's (the cards' tabs,
    /// held sideways); none: the tabs take it all.
    pub reserve: f32,
}

/// The control channel's mark (docs/ui/commands.md#external-driving): faint while it is off,
/// green while it runs, flashing at each request; in red when it could not start. Its menu: off,
/// what it is for, start it, copy the MCP configuration, the guide's page; on, the address, then
/// stop it (try again first when it failed); open the console, the journal; copy a test command
/// or the MCP configuration.
pub struct RemoteMark {
    /// Asked for (running, or failed to start).
    pub on: bool,
    pub port: u16,
    /// The requests served since it started.
    pub served: u64,
    /// 1 just after a request, down to 0.
    pub flash: f32,
    /// Why it is not running, though asked for.
    pub error: Option<String>,
    /// Its token file (docs/control-protocol.md), which the test command reads.
    pub token_file: Option<std::path::PathBuf>,
    /// The console's address, its token in it (docs/control-protocol.md#console).
    pub console: Option<String>,
}

/// The running channel's mark: a green readable on the bar's dark ground, whatever the palette.
pub const ACTIVE: egui::Color32 = egui::Color32::from_rgb(88, 204, 112);
/// The badge of a newer version: magenta, its text white.
const UPDATE: egui::Color32 = egui::Color32::from_rgb(0xe8, 0x4f, 0xa9);
const UPDATE_HOVERED: egui::Color32 = egui::Color32::from_rgb(0xf0, 0x6e, 0xbb);
/// The failed channel's mark: a red readable on the bar's dark ground.
const ALERT: egui::Color32 = egui::Color32::from_rgb(240, 96, 88);

/// The bar's panel, at the top of the window. The compact bar gives the room it leaves free,
/// between the document and undo.
pub fn show(ui: &mut egui::Ui, bar: &Bar, views: &[CommandView], actions: &mut Vec<Action>) -> Option<egui::Rect> {
    let mut style = ui.style().as_ref().clone();
    crate::kit::style::title_bar(ui.ctx(), &mut style);
    let frame = egui::Frame::side_top_panel(&style).inner_margin(egui::Margin::symmetric(8, 0));
    // The line along the bar's bottom edge is drawn by the bar, under the shown tab, which
    // opens through it onto the view.
    let height = if bar.compact { COMPACT_HEIGHT } else { HEIGHT };
    let panel = egui::Panel::top("title_bar").exact_size(height).resizable(false).show_separator_line(false).frame(frame);
    let shown = panel.show(ui, |ui| {
        ui.set_style(style);
        if bar.integrated {
            move_window(ui);
        }
        let rect = ui.max_rect().expand2(egui::vec2(8.0, 0.0));
        let line = ui.visuals().widgets.noninteractive.bg_stroke;
        ui.painter().hline(rect.x_range(), rect.bottom() - line.width / 2.0, line);
        let ground = bar.ground.map(|(fill, ink)| tabs::Ground { bottom: rect.bottom(), fill, ink });
        if bar.compact {
            return ui.horizontal_centered(|ui| compact_contents(ui, bar, ground, views, actions)).inner;
        }
        ui.horizontal_centered(|ui| contents(ui, bar, ground, views, actions));
        None
    });
    // Windows and boxes stand under it on a narrow screen (`style::app_window`).
    crate::kit::style::set_bar_bottom(ui.ctx(), shown.response.rect.bottom());
    shown.inner
}

/// Gives the bar's free areas their window behaviour: a drag carries the window, a double-click
/// toggles maximized. Set up ahead of the bar's widgets, so that those keep the pointer wherever
/// they sit.
fn move_window(ui: &egui::Ui) {
    let r = ui.interact(ui.max_rect(), egui::Id::unique("title_bar_drag"), egui::Sense::click_and_drag());
    if r.double_clicked() {
        let maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
    } else if r.drag_started_by(egui::PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
}

/// Room kept for the tabs before the search field narrows.
const TABS_MIN: f32 = 160.0;

fn contents(ui: &mut egui::Ui, bar: &Bar, ground: Option<tabs::Ground>, views: &[CommandView], actions: &mut Vec<Action>) {
    let find = |id: &str| views.iter().find(|v| v.id == id);
    // In full screen the traffic lights are gone.
    if bar.integrated && !ui.input(|i| i.viewport().fullscreen.unwrap_or(false)) {
        ui.add_space(TRAFFIC_LIGHTS - 8.0);
    }
    brand(ui, find("view.home"), actions);
    if let Some(i) = bar.instance {
        instance_badge(ui, i, bar.session.as_deref());
    }
    if let Some(version) = &bar.update {
        update_badge(ui, version, actions);
    }
    ui.separator();
    file_menu(ui, views, actions);
    for id in ["edit.undo", "edit.redo"] {
        if let Some(v) = find(id) {
            command_button(ui, id_icon(id), v, v.checked == Some(true), &v.tip(), actions);
        }
    }
    ui.separator();
    // The right end first (right to left): the preferences, the search; the tabs take what is
    // left between.
    let row = ui.available_rect_before_wrap();
    let right = ui
        .scope_builder(egui::UiBuilder::new().max_rect(row).layout(egui::Layout::right_to_left(egui::Align::Center)), |ui| {
            if let Some(v) = find("app.preferences") {
                command_button(ui, icons::SETTINGS, v, false, &v.tip(), actions);
            }
            if let Some(mark) = &bar.remote {
                remote_mark(ui, mark, actions);
            }
            if let Some(v) = find("app.support") {
                ui.add_space(4.0);
                support_button(ui, v, actions);
                ui.add_space(4.0);
            }
            if let Some(v) = find("app.command_palette") {
                ui.separator();
                let room = ui.available_width() - TABS_MIN;
                if room >= SEARCH_MIN {
                    if search(ui, v, room.min(SEARCH_WIDTH)) {
                        actions.push(Action::Command(v.id));
                    }
                } else {
                    command_button(ui, icons::SEARCH, v, false, &v.tip(), actions);
                }
            }
            ui.separator();
            ui.min_rect()
        })
        .inner;
    let room = egui::Rect::from_x_y_ranges(row.left()..=(right.left() - 4.0).max(row.left()), row.y_range());
    let window_moves = bar.integrated;
    for a in tabs::show(ui, room, bar.tabs, bar.shown, ground, window_moves, bar.reveal) {
        actions.push(Action::Tab(a));
    }
}

/// The compact bar (docs/ui/touch.md#the-compact-arrangement): the app's mark (to the start
/// page, as the desktop's), the menu (File's commands, the command search, the preferences), the
/// file tabs as the desktop's, undo and redo at the right end; with `bar.reserve`, that much room
/// left free before them, given back.
fn compact_contents(
    ui: &mut egui::Ui,
    bar: &Bar,
    ground: Option<tabs::Ground>,
    views: &[CommandView],
    actions: &mut Vec<Action>,
) -> Option<egui::Rect> {
    let find = |id: &str| views.iter().find(|v| v.id == id);
    mark(ui, find("view.home"), actions);
    // The menu: lit while open, as the desktop's menus' buttons.
    let menu = egui::Id::unique("titlebar_compact_menu");
    let open = egui::Popup::is_id_open(ui.ctx(), menu);
    let r = IconButton::new(icons::MENU, COMPACT_BUTTON, COMPACT_ICON).look(Look::Veil).lit(open).show(ui);
    crate::kit::handles::publish(|| "titlebar:menu".to_owned(), r.rect);
    egui::Popup::menu(&r).id(menu).style(crate::kit::style::menu).show(|ui| {
        menu_items(ui, views.iter().filter(|v| v.menu == Menu::File), actions);
        ui.separator();
        menu_items(ui, ["app.command_palette", "app.preferences"].into_iter().filter_map(find), actions);
    });
    // Undo and redo at the right end; the document takes the room left.
    let row = ui.available_rect_before_wrap();
    let right = ui
        .scope_builder(egui::UiBuilder::new().max_rect(row).layout(egui::Layout::right_to_left(egui::Align::Center)), |ui| {
            for id in ["edit.redo", "edit.undo"] {
                if let Some(v) = find(id) {
                    let r = IconButton::new(id_icon(id), COMPACT_BUTTON, COMPACT_ICON)
                        .look(Look::Veil)
                        .enabled(v.enabled)
                        .show(ui)
                        .tip(v.tip());
                    crate::kit::handles::publish_enabled(|| format!("titlebar:{}", v.id), r.rect, v.enabled);
                    if r.clicked() {
                        actions.push(Action::Command(v.id));
                    }
                }
            }
            ui.min_rect()
        })
        .inner;
    let end = (right.left() - 4.0).max(row.left());
    let tabs_end = (end - bar.reserve).max(row.left());
    let room = egui::Rect::from_x_y_ranges(row.left()..=tabs_end, row.y_range());
    for a in tabs::show(ui, room, bar.tabs, bar.shown, ground, false, bar.reveal) {
        actions.push(Action::Tab(a));
    }
    let free = egui::Rect::from_x_y_ranges((tabs_end + 4.0)..=end, row.y_range());
    (bar.reserve > 0.0 && free.width() > 0.0).then_some(free)
}

/// The app's mark alone (the compact bar's): a button to the start page while a document is
/// shown (`view.home`).
fn mark(ui: &mut egui::Ui, home: Option<&CommandView>, actions: &mut Vec<Action>) {
    // The icon's tile fills 824 of its 1024 units: drawn larger so the tile is MARK wide.
    const MARK: f32 = 20.0;
    const TILE: f32 = 824.0 / 1024.0;
    let home = home.filter(|v| v.enabled);
    let r = IconButton::new(icons::APP, COMPACT_BUTTON, MARK / TILE).look(Look::Veil).natural().enabled(home.is_some()).show(ui);
    crate::kit::handles::publish(|| "titlebar:mark".to_owned(), r.rect);
    if let Some(v) = home
        && r.tip(v.tip()).clicked()
    {
        actions.push(Action::Command(v.id));
    }
}

/// The badge of a newer version, after the app's own: opens its window.
fn update_badge(ui: &mut egui::Ui, version: &str, actions: &mut Vec<Action>) {
    let r = pill(ui, t!("update.mark", version = version), [UPDATE, UPDATE_HOVERED], egui::Color32::WHITE, egui::Sense::click());
    crate::kit::handles::publish(|| "titlebar:app.updates".to_owned(), r.rect);
    if r.tip(t!("update.toast", version = version)).clicked() {
        actions.push(Action::Command("app.updates"));
    }
}

/// The invitation to support Skraft (docs/ui/community.md): « ♥ Soutenir » on a pink fill, the
/// bar's one coloured button, always there.
fn support_button(ui: &mut egui::Ui, v: &CommandView, actions: &mut Vec<Action>) {
    let r = icon_pill(
        ui,
        icons::HEART,
        t!("support.button"),
        [crate::kit::style::SUPPORT_PINK, crate::kit::style::SUPPORT_PINK_HOVERED],
        egui::Color32::WHITE,
        24.0,
        "titlebar:app.support",
    );
    if r.tip(t!("support.button_tip")).clicked() {
        actions.push(Action::Command(v.id));
    }
}

/// The icon of a bar button.
fn id_icon(id: &str) -> egui::ImageSource<'static> {
    match id {
        "edit.undo" => icons::UNDO,
        _ => icons::REDO,
    }
}

/// A bar button: smaller than the tool bar's.
fn bar_button(ui: &mut egui::Ui, icon: egui::ImageSource<'static>, lit: bool, enabled: bool, tip: &str) -> egui::Response {
    IconButton::new(icon, BAR_BUTTON, BAR_ICON).look(Look::Veil).lit(lit).enabled(enabled).show(ui).tip(tip)
}

fn command_button(ui: &mut egui::Ui, icon: egui::ImageSource<'static>, v: &CommandView, lit: bool, tip: &str, actions: &mut Vec<Action>) {
    let r = bar_button(ui, icon, lit, v.enabled, tip);
    crate::kit::handles::publish_enabled(|| format!("titlebar:{}", v.id), r.rect, v.enabled);
    if r.clicked() {
        actions.push(Action::Command(v.id));
    }
}

/// The app's mark, name and version: a button to the start page while a document is shown
/// (`view.home`); on the start page not a control, its place moving the window like the bar's
/// empty space.
fn brand(ui: &mut egui::Ui, home: Option<&CommandView>, actions: &mut Vec<Action>) {
    // The icon's tile fills 824 of its 1024 units: drawn larger so the tile is MARK wide.
    const MARK: f32 = 18.0;
    const TILE: f32 = 824.0 / 1024.0;
    // Between the name and the version (the mark and the name: the items' spacing).
    const GAP: f32 = 6.0;
    // Around them, the veil's margin.
    const PAD: egui::Vec2 = egui::vec2(4.0, 4.0);
    // The name in the headings' semibold at the text's size, then the version, smaller and
    // weak, on the name's baseline.
    let mut font = egui::TextStyle::Heading.resolve(ui.style());
    font.size = egui::TextStyle::Body.resolve(ui.style()).size;
    let small = egui::TextStyle::Small.resolve(ui.style());
    let name = ui.painter().layout_no_wrap(APP_NAME.to_owned(), font, ui.visuals().strong_text_color());
    let version = ui.painter().layout_no_wrap(APP_VERSION.to_owned(), small, ui.visuals().weak_text_color());
    let text = egui::vec2(name.size().x + GAP + version.size().x, name.size().y);
    let spacing = ui.spacing().item_spacing.x;
    let size = egui::vec2(MARK + spacing + text.x, MARK.max(text.y)) + 2.0 * PAD;
    let home = home.filter(|v| v.enabled);
    let sense = if home.is_some() { egui::Sense::click() } else { egui::Sense::hover() };
    // Drawn back by PAD: the mark stays where it was without the veil.
    ui.add_space(-PAD.x);
    let r = veiled_area(ui, size, sense);
    let rect = r.rect;
    ui.add_space(-PAD.x);
    let inner = rect.shrink2(PAD);
    let mark = egui::Rect::from_min_size(egui::pos2(inner.left(), inner.center().y - MARK / 2.0), egui::Vec2::splat(MARK));
    egui::Image::new(icons::APP).paint_at(ui, egui::Rect::from_center_size(mark.center(), egui::Vec2::splat(MARK / TILE)));
    let top = inner.center().y - text.y / 2.0;
    let lift = baseline(&version) - baseline(&name);
    let right = mark.right() + spacing + text.x;
    ui.painter().galley(egui::pos2(mark.right() + spacing, top), name, egui::Color32::PLACEHOLDER);
    ui.painter().galley(egui::pos2(right - version.size().x, top - lift), version, egui::Color32::PLACEHOLDER);
    let Some(v) = home else { return };
    crate::kit::handles::publish(|| format!("titlebar:{}", v.id), rect);
    if r.tip(v.tip()).clicked() {
        actions.push(Action::Command(v.id));
    }
}

/// A dev build's badge: its worktree (its branch for the main checkout) and commit, `*` when
/// changes not committed went in, on a colour of the worktree's own — or the one its Claude
/// Code session is named after; the hover says all, who launched it among it.
fn instance_badge(ui: &mut egui::Ui, i: &skraft_control::instances::Instance, session: Option<&str>) {
    let Some(b) = &i.build else { return };
    let label = b.label();
    let text = format!("{label} · {}{}", b.commit, if b.dirty { "*" } else { "" });
    let fill = crate::system::identity::color(&label, session);
    let r = pill(ui, text, [fill; 2], egui::Color32::from_gray(24), egui::Sense::hover());
    r.tip_ui(|ui| {
        let now = skraft_control::instances::now();
        ui.strong(t!("titlebar.instance.title", label = label));
        ui.label(t!("titlebar.instance.worktree", path = b.worktree));
        ui.label(t!("titlebar.instance.commit", branch = b.branch, commit = b.commit));
        if b.dirty {
            ui.label(t!("titlebar.instance.dirty"));
        }
        ui.label(t!("titlebar.instance.built", ago = ago(now.saturating_sub(b.built))));
        ui.label(t!("titlebar.instance.started", ago = ago(now.saturating_sub(i.started)), pid = i.pid));
        match (&i.claude_session, &i.launcher) {
            (_, Some(who)) => ui.label(t!("titlebar.instance.launcher", who = who)),
            (Some(s), None) => {
                let id = s.chars().take(8).collect::<String>();
                match session {
                    Some(name) => ui.label(t!("titlebar.instance.session_named", name = name, id = id)),
                    None => ui.label(t!("titlebar.instance.session", id = id)),
                }
            }
            (None, None) => ui.label(t!("titlebar.instance.by_hand")),
        };
        if let Some(port) = i.port {
            ui.label(t!("titlebar.instance.port", port = port));
        }
    });
}

/// A duration, `seconds` long, as the hover says it: in the largest unit that fits.
fn ago(seconds: u64) -> String {
    use crate::system::dates::Span;
    match crate::system::dates::span(seconds) {
        Span::Seconds(n) => t!("titlebar.instance.seconds", n = n),
        Span::Minutes(n) => t!("titlebar.instance.minutes", n = n),
        Span::Hours(n) => t!("titlebar.instance.hours", n = n),
        Span::Days(n) => t!("titlebar.instance.days", n = n),
    }
}

/// The baseline of a galley's first row, from its top.
fn baseline(galley: &egui::Galley) -> f32 {
    galley.rows.first().and_then(|r| r.glyphs.first().map(|g| r.pos.y + g.pos.y)).unwrap_or(galley.size().y)
}

/// The File menu: a text button opening the registry's File commands.
fn file_menu(ui: &mut egui::Ui, views: &[CommandView], actions: &mut Vec<Action>) {
    /// The button's side margins, wider than the buttons' padding.
    const PADDING_X: f32 = 10.0;
    let face = MenuFace::Text { label: Menu::File.label(), padding: PADDING_X };
    // The menu opens in the window's style: its items keep their padding.
    let r = bar_menu(ui, face, 26.0, |ui| menu_items(ui, views.iter().filter(|v| v.menu == Menu::File), actions));
    crate::kit::handles::publish(|| "titlebar:file".to_owned(), r.rect);
}

/// A menu's items, a separator before each group.
fn menu_items<'a>(ui: &mut egui::Ui, items: impl Iterator<Item = &'a CommandView>, actions: &mut Vec<Action>) {
    let items: Vec<&CommandView> = items.collect();
    // A check box among them: every label after their column.
    let column = items.iter().any(|v| is_toggle(v));
    let mut first = true;
    for v in items {
        if v.group && !first {
            ui.separator();
        }
        first = false;
        if command_item(ui, v, column) {
            actions.push(Action::Command(v.id));
        }
    }
}

/// The command search: its icon, a hint and its shortcut, opens the command palette. Drawn as
/// the bar's buttons: no background at rest, a veil when hovered ([`veiled_area`]). True when
/// clicked.
fn search(ui: &mut egui::Ui, v: &CommandView, width: f32) -> bool {
    let r = veiled_area(ui, egui::vec2(width, 26.0), egui::Sense::click());
    let rect = r.rect;
    crate::kit::handles::publish(|| format!("titlebar:{}", v.id), rect);
    let visuals = ui.visuals();
    let p = ui.painter();
    let weak = visuals.weak_text_color();
    let icon = egui::Rect::from_center_size(rect.left_center() + egui::vec2(14.0, 0.0), egui::vec2(14.0, 14.0));
    egui::Image::new(icons::SEARCH).tint(weak).paint_at(ui, icon);
    let font = egui::TextStyle::Body.resolve(ui.style());
    let mut right = rect.right() - 8.0;
    if let Some(s) = &v.shortcut {
        let g = p.layout_no_wrap(s.clone(), font.clone(), weak);
        right -= g.size().x;
        p.galley(egui::pos2(right, rect.center().y - g.size().y / 2.0), g, weak);
        right -= 8.0;
    }
    let left = icon.right() + 6.0;
    let hint = egui::WidgetText::from(ellipsis(t!("titlebar.search"))).into_galley(
        ui,
        Some(egui::TextWrapMode::Truncate),
        (right - left).max(0.0),
        font,
    );
    ui.painter().galley(egui::pos2(left, rect.center().y - hint.size().y / 2.0), hint, weak);
    r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// The control channel's mark and its menu.
fn remote_mark(ui: &mut egui::Ui, mark: &RemoteMark, actions: &mut Vec<Action>) {
    let ink = if !mark.on {
        ui.visuals().weak_text_color()
    } else if mark.error.is_some() {
        ALERT
    } else {
        ACTIVE
    };
    let img = egui::Image::new(icons::REMOTE).fit_to_exact_size(egui::vec2(18.0, 18.0)).tint(ink);
    let address = format!("127.0.0.1:{}", mark.port);
    let tip = match &mark.error {
        _ if !mark.on => t!("titlebar.remote.off"),
        Some(e) => t!("titlebar.remote.failed", error = e),
        None => t!("titlebar.remote.on", address = address, n = mark.served),
    };
    // The flash: its green behind the mark, fading.
    let behind = ui.painter().add(egui::Shape::Noop);
    let r = bar_menu(ui, MenuFace::Image(img), 26.0, |ui| {
        if !mark.on {
            remote_off_menu(ui, actions);
            return;
        }
        ui.weak(&tip);
        ui.separator();
        if mark.error.is_some() && crate::kit::widgets::MenuEntry::new(t!("titlebar.remote.retry")).show(ui) {
            actions.push(Action::RemoteRetry);
        }
        if crate::kit::widgets::MenuEntry::new(t!("titlebar.remote.stop")).show(ui) {
            actions.push(Action::Command("app.remote_control"));
        }
        ui.separator();
        // Running only: its address holds the token.
        if let Some(console) = &mark.console
            && crate::kit::widgets::MenuEntry::new(t!("titlebar.remote.console")).show(ui)
        {
            crate::system::open::url(ui.ctx(), console.clone());
        }
        if crate::kit::widgets::MenuEntry::new(t!("titlebar.remote.journal")).show(ui) {
            actions.push(Action::Command("app.journal"));
        }
        ui.separator();
        if mark.error.is_none() && crate::kit::widgets::MenuEntry::new(t!("titlebar.remote.copy_ping")).show(ui) {
            let token =
                mark.token_file.as_ref().map_or_else(|| "$SKRAFT_CONTROL_TOKEN".to_owned(), |f| format!("$(cat '{}')", f.display()));
            actions.push(Action::Copy {
                text: format!(
                    "curl -s -H 'X-Skraft: 1' -H \"Authorization: Bearer {token}\" -d '{{\"method\": \"app.ping\"}}' http://{address}/call"
                ),
                note: t!("titlebar.remote.copied_ping"),
            });
        }
        copy_mcp_entry(ui, actions);
    });
    crate::kit::handles::publish(|| "titlebar:remote".to_owned(), r.rect);
    if mark.flash > 0.0 {
        let fill = ACTIVE.gamma_multiply(0.45 * mark.flash);
        ui.painter().set(behind, egui::Shape::rect_filled(r.rect, VEIL_RADIUS, fill));
    }
    if !menu_open(&r) {
        r.tip(tip);
    }
}

/// The mark's menu while the control channel is off: what it is for, start it, the MCP
/// configuration (an assistant starts its own app: no channel needed), the guide's page.
fn remote_off_menu(ui: &mut egui::Ui, actions: &mut Vec<Action>) {
    ui.set_max_width(260.0);
    ui.add(egui::Label::new(egui::RichText::new(t!("titlebar.remote.about")).weak()).wrap());
    ui.separator();
    if crate::kit::widgets::MenuEntry::new(t!("titlebar.remote.start")).show(ui) {
        actions.push(Action::Command("app.remote_control"));
    }
    copy_mcp_entry(ui, actions);
    ui.separator();
    if crate::kit::widgets::MenuEntry::new(t!("titlebar.remote.guide")).show(ui) {
        crate::system::open::url(ui.ctx(), crate::app::guide_page_url(&skraft_i18n::locale(), "ai-assistant"));
    }
}

/// « Copier la configuration MCP »: what an AI assistant's configuration takes to drive this app
/// (the guide's ai-assistant.md); none on the web, which has no executable to start.
fn copy_mcp_entry(ui: &mut egui::Ui, actions: &mut Vec<Action>) {
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(config) = crate::system::control::mcp_config()
        && crate::kit::widgets::MenuEntry::new(t!("titlebar.remote.copy_mcp")).show(ui)
    {
        actions.push(Action::Copy { text: config, note: t!("titlebar.remote.copied_mcp") });
    }
    #[cfg(target_arch = "wasm32")]
    let _ = (ui, actions);
}
