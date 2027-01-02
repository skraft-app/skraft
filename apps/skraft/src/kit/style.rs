//! The interface's look (docs/render/look.md): the theme's interface tokens turned
//! into egui's visuals and spacing, for the light and the dark style, and the bundled fonts.
//! Both styles of a palette are installed together, when it is chosen; egui switches between
//! them when its theme changes.

use std::sync::Arc;

use egui::{CornerRadius, FontData, FontDefinitions, FontFamily, Shadow, Stroke, TextStyle};
use skraft_theme::{Mode, Palette, Rgba, TitleBarTokens, UiTokens};

/// A token as an egui colour (sRGB, unmultiplied alpha).
pub fn color(c: Rgba) -> egui::Color32 {
    let [r, g, b, a] = skraft_theme::to_srgba8(c);
    egui::Color32::from_rgba_unmultiplied(r, g, b, a)
}

/// The ink readable on `fill`: black on a light colour, white on a dark one (OCL's
/// `ColorUtils.color_is_dark?`).
pub fn ink_on(fill: egui::Color32) -> egui::Color32 {
    let l = egui::Rgba::from(fill);
    let luminance = 0.2126 * l.r() + 0.7152 * l.g() + 0.0722 * l.b();
    if luminance > 0.18 { egui::Color32::BLACK } else { egui::Color32::WHITE }
}

/// IBM Plex Sans (variable, SIL Open Font License: `assets/fonts/ibm-plex-sans/OFL.txt`).
pub const PLEX_SANS: &[u8] = include_bytes!("../../assets/fonts/ibm-plex-sans/IBMPlexSans-Variable.ttf");
/// IBM Plex Mono regular (SIL Open Font License: `assets/fonts/ibm-plex-mono/OFL.txt`).
const PLEX_MONO: &[u8] = include_bytes!("../../assets/fonts/ibm-plex-mono/IBMPlexMono-Regular.ttf");
/// The arrows and the technical symbols (U+2190–21FF, U+2300–23FF) of DejaVu Sans
/// (Bitstream Vera licence: `assets/fonts/dejavu-sans/LICENSE`): the macOS key symbols
/// (⌘ ⌥ ⌃ ⌫ ⌦ ⏎ ⇥) that Plex lacks.
pub const KEY_SYMBOLS: &[u8] = include_bytes!("../../assets/fonts/dejavu-sans/DejaVuSans-KeySymbols.ttf");
/// The family headings are written in.
const SEMIBOLD: &str = "plex-sans-semibold";

/// A floating card's background opacity at rest and under the pointer (the view bar, the quick
/// tools, the option cards): the model stays visible behind it, nearly opaque to read and
/// click.
const RESTING: f32 = 0.35;
const HOVERED: f32 = 0.92;

/// The floating bars' buttons (the option bar, the view bar, the quick tools' card): the side
/// of an icon's (the height of the option bar's fields and controls) and its icon's, the bars all
/// as thick (docs/ui/interface.md).
pub const BAR_BUTTON: f32 = 26.0;
pub const BAR_ICON: f32 = 18.0;

/// The margin inside a panel's card, around its content (its border just outside).
pub const CARD_MARGIN: f32 = 6.0;

/// The room between the cards floating over the stage, and around them (points).
pub const FLOAT_GAP: f32 = 8.0;

/// A window's body: scrolled both ways when the window is smaller than it (a phone's,
/// docs/ui/touch.md), the window itself kept within the screen by [`window_width`]. As high as
/// its content up to 80 % of the screen, whatever height the window had: egui's window keeps
/// its last size (420 pt at first) and a body scrolling within it would never make it grow.
pub fn window_body<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    window_body_overflow(ui, add).0
}

/// [`window_body`], with how much wider than its window its content is (0 when it fits): what a
/// window as wide as its content widens by at the next pass, the body never widening it.
pub fn window_body_overflow<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> (R, f32) {
    let height = ui.ctx().content_rect().height() * 0.8;
    // Its scroll bar within the window's width: the body no wider than the title bar.
    let width = window_width(ui.ctx(), f32::INFINITY) - ui.spacing().scroll.allocated_width();
    let out = egui::ScrollArea::both()
        .id_salt("window_body")
        .max_width(width)
        .max_height(height)
        .min_scrolled_height(height)
        .scroll_source(crate::kit::touch::scroll(ui.ctx()))
        .show(ui, add);
    let overflow = (out.content_size.x - out.inner_rect.width()).max(0.0);
    (out.inner, overflow)
}

/// A window's content width: `width`, or less in a narrow window (a phone's,
/// docs/ui/touch.md) — the window's frame and a gap on either side kept within the screen.
pub fn window_width(ctx: &egui::Context, width: f32) -> f32 {
    fit_width(ctx, width, &egui::Frame::window(&ctx.global_style()))
}

/// The content width of something floating in `frame` (a window, a modal box, a toast): `width`,
/// or less in a narrow window, the frame and a [`FLOAT_GAP`] on either side kept within the
/// screen.
pub fn fit_width(ctx: &egui::Context, width: f32, frame: &egui::Frame) -> f32 {
    width.min(ctx.content_rect().width() - frame.total_margin().sum().x - 2.0 * FLOAT_GAP).max(120.0)
}

/// Below this (points), a screen is a phone's: on its width, the windows and boxes are held under
/// the title bar ([`narrow_screen`], whatever the pointer); on its short side under a finger, the
/// window takes the compact arrangement (`window::form`, docs/ui/touch.md).
pub const PHONE_SIDE: f32 = 600.0;

/// A screen too narrow for the windows' own sizes (a phone's, docs/ui/touch.md).
pub fn narrow_screen(ctx: &egui::Context) -> bool {
    ctx.content_rect().width() < PHONE_SIDE
}

/// The bottom of the window's title bar, which tells it every frame: where windows and boxes go
/// on a narrow screen.
pub fn set_bar_bottom(ctx: &egui::Context, y: f32) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique("title_bar_bottom"), y));
}

/// Where a window or a box stands on a narrow screen: its top just under the title bar, centred.
fn under_the_bar(ctx: &egui::Context) -> egui::Pos2 {
    let top = ctx.data(|d| d.get_temp::<f32>(egui::Id::unique("title_bar_bottom"))).unwrap_or(ctx.content_rect().top());
    egui::pos2(ctx.content_rect().center().x, top + FLOAT_GAP)
}

/// Where one of the app's windows opens on a desktop's screen, centred across it.
#[derive(Clone, Copy)]
pub enum WindowPlace {
    /// Its title bar at a fixed height (15 % of the screen): a window whose height changes (a
    /// tab, a list) moves only its bottom edge.
    Top,
    /// Its middle at the screen's: a window of a fixed content.
    Middle,
}

/// One of the app's windows (About, the preferences, the journal), under `id` (its
/// title changes with the language): its title bar's frame and close button, never collapsed nor
/// resized (unless the caller says so), `width` wide or less on a narrow screen ([`window_width`]).
/// Each time it opens, it stands at `place` on the screen as it is then, never where it was left
/// (the app's window may have shrunk since); the user may move it while it stays open. On a narrow
/// screen it is held just under the title bar, and not to be moved. Its content goes in a
/// [`window_body`] when it may be taller or wider than a phone. Closed by its ✕, or by Esc
/// ([`app_window_escape`]), it says so ([`app_window_closed`]).
pub fn app_window<'a>(
    ctx: &egui::Context,
    title: impl Into<egui::WidgetText>,
    id: egui::Id,
    open: &'a mut bool,
    width: f32,
    place: WindowPlace,
) -> egui::Window<'a> {
    // Opening: not shown at the pass before this one, or closed at it.
    let pass = ctx.cumulative_pass_nr();
    let opening = shown_again(ctx, id);
    // Shown for the first time: egui lays it out where it is not yet (its handles not kept).
    if *open && egui::AreaState::load(ctx, id).is_none() {
        crate::kit::handles::unsettled();
    }
    // Esc closed it at this pass: as its ✕ would.
    if ctx.data_mut(|d| d.remove_temp::<bool>(escaped(id))).is_some() {
        *open = false;
    }
    if *open {
        ctx.data_mut(|d| {
            let windows = d.get_temp_mut_or_default::<Vec<OpenWindow>>(open_windows());
            windows.retain(|w| w.id != id);
            let since = if opening { pass } else { windows.iter().find(|w| w.id == id).map_or(pass, |w| w.since) };
            windows.push(OpenWindow { id, since, shown: pass });
        });
    }
    // egui's windows are furniture (`Order::Middle`), kept over the cards and the steps bar.
    if *open {
        super::depth::keep_on_top(ctx, super::depth::FURNITURE, id);
    }
    let window = egui::Window::new(title)
        .id(id)
        .title_frame(window_title_frame(ctx))
        .open(open)
        .collapsible(false)
        .resizable(false)
        .default_width(window_width(ctx, width))
        .max_width(window_width(ctx, f32::INFINITY));
    if narrow_screen(ctx) {
        window.movable(false).pivot(egui::Align2::CENTER_TOP).current_pos(under_the_bar(ctx))
    } else {
        let r = ctx.content_rect();
        let (pivot, pos) = match place {
            WindowPlace::Top => (egui::Align2::CENTER_TOP, egui::pos2(r.center().x, r.top() + r.height() * 0.15)),
            WindowPlace::Middle => (egui::Align2::CENTER_CENTER, r.center()),
        };
        if opening {
            // `current_pos` alone would not do: a window dragged by its title bar takes back its
            // stored place after `Area::begin` (egui 0.37, `Window::show_dyn`).
            if let Some(mut state) = egui::AreaState::load(ctx, id) {
                state.pivot = pivot;
                state.pivot_pos = Some(pos);
                ctx.memory_mut(|m| m.areas_mut().set_state(egui::LayerId::new(super::depth::FURNITURE, id), state));
            }
            window.pivot(pivot).current_pos(pos)
        } else {
            window.pivot(pivot)
        }
    }
}

/// One of the app's windows closed by its ✕ ([`app_window`] `id`): it was shown at the very pass
/// that closes it, and the app may draw no other before it opens again (nothing moves) — it
/// would open where it was left.
pub fn app_window_closed(ctx: &egui::Context, id: egui::Id) {
    ctx.data_mut(|d| d.remove_temp::<u64>(shown_at_pass(id)));
}

/// One of the app's windows open ([`app_window`]): since which pass, shown at which.
#[derive(Clone, Copy, Debug)]
struct OpenWindow {
    id: egui::Id,
    since: u64,
    shown: u64,
}

/// Where [`app_window`] keeps the app's windows open.
fn open_windows() -> egui::Id {
    egui::Id::unique("app_windows_open")
}

/// Where [`app_window_escape`] tells the window `id` to close.
fn escaped(id: egui::Id) -> egui::Id {
    id.with("escaped")
}

/// Esc closes the app's window in front (docs/ui/interface.md#widgets): the one on top of the
/// furniture's layer, else the last opened, of those shown at the last pass. To call before
/// the tools get the keys, and only when nothing else takes Esc — a field typed in, a shortcut
/// being set, a modal box; a list open keeps it here. Whether it took the key.
pub fn app_window_escape(ctx: &egui::Context) -> bool {
    let last = ctx.cumulative_pass_nr().saturating_sub(1);
    let windows: Vec<OpenWindow> =
        ctx.data(|d| d.get_temp::<Vec<OpenWindow>>(open_windows())).unwrap_or_default().into_iter().filter(|w| w.shown >= last).collect();
    if windows.is_empty() || egui::Popup::is_any_open(ctx) {
        return false;
    }
    let top = ctx.memory(|m| m.areas().top_layer_id(super::depth::FURNITURE));
    let Some(front) = windows.iter().find(|w| top.is_some_and(|t| t.id == w.id)).or_else(|| windows.iter().max_by_key(|w| w.since)) else {
        return false;
    };
    if !ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)) {
        return false;
    }
    let id = front.id;
    ctx.data_mut(|d| {
        d.insert_temp(escaped(id), true);
        d.get_temp_mut_or_default::<Vec<OpenWindow>>(open_windows()).retain(|w| w.id != id);
    });
    ctx.request_repaint();
    true
}

/// Where [`app_window`] keeps the last pass it showed the window `id` at.
fn shown_at_pass(id: egui::Id) -> egui::Id {
    id.with("shown_at_pass")
}

/// Is what `id` names shown again: not shown at the pass before this one (a window opened, a
/// tab picked again)? Each call marks it shown at this pass.
pub fn shown_again(ctx: &egui::Context, id: egui::Id) -> bool {
    let pass = ctx.cumulative_pass_nr();
    let shown = shown_at_pass(id);
    let again = ctx.data(|d| d.get_temp::<u64>(shown)).is_none_or(|last| last + 1 != pass);
    ctx.data_mut(|d| d.insert_temp(shown, pass));
    again
}

/// A modal box's area, and how high the box may be there: a `form`'s top at a fixed height
/// ([`form_top`]), so that only its bottom edge moves when its content changes; a question
/// centred; either on a narrow screen just under the title bar (the system's keyboard rises from
/// the bottom).
pub fn modal_place(ctx: &egui::Context, id: egui::Id, form: bool) -> (egui::Area, f32) {
    let area = egui::Modal::default_area(id);
    let screen = ctx.content_rect();
    let top = if narrow_screen(ctx) {
        under_the_bar(ctx).y - screen.top()
    } else if form {
        form_top(screen.height())
    } else {
        return (area, screen.height() - 2.0 * FLOAT_GAP);
    };
    (area.anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, top)), screen.height() - top - FLOAT_GAP)
}

/// The height a form's box is left, if the screen has it, before its top goes down (points).
const FORM_ROOM: f32 = 560.0;

/// Where a form's top is on a screen `height` points high: at 15 % as the windows'
/// ([`WindowPlace::Top`]), higher on a low screen. It depends on the screen alone, never on
/// what the form holds.
fn form_top(height: f32) -> f32 {
    (height * 0.15).min(height - FORM_ROOM).max(FLOAT_GAP)
}

/// The frame of a panel's card.
pub fn card_frame(style: &egui::Style) -> egui::Frame {
    egui::Frame::window(style).inner_margin(CARD_MARGIN)
}

/// A card's body scrolled vertically: the floating scroll bar out in the card's right margin, a
/// pixel short of its border, and no wider than that margin once hovered (over the content it
/// hid the rows' right end: the navigator's eyes, a table's last column). Set on `ui` before its
/// area; the scroll style it replaces is returned, for the areas within the body (a block
/// scrolled sideways keeps its bar inside it).
pub fn card_scroll_bar(ui: &mut egui::Ui) -> egui::style::ScrollStyle {
    let scroll = &mut ui.spacing_mut().scroll;
    let before = *scroll;
    scroll.bar_outer_margin = -(CARD_MARGIN - 1.0);
    scroll.bar_width = CARD_MARGIN;
    before
}

/// The frame of the option bar's cards (docs/ui/interface.md#context-card): as tight above and
/// below its buttons as the view bar around its own, a little more room on the sides for the
/// groups' names.
pub fn option_card(style: &egui::Style) -> egui::Frame {
    egui::Frame::window(style).inner_margin(egui::Margin::symmetric(6, 3))
}

/// A floating card's opacity: [`RESTING`], or [`HOVERED`] when `hovered`.
pub fn card_alpha(hovered: bool) -> f32 {
    if hovered { HOVERED } else { RESTING }
}

/// `frame` translucent at rest, nearly opaque when `hovered`.
pub fn translucent(mut frame: egui::Frame, hovered: bool) -> egui::Frame {
    let alpha = card_alpha(hovered);
    frame.fill = frame.fill.gamma_multiply(alpha);
    frame.stroke.color = frame.stroke.color.gamma_multiply(alpha);
    frame.shadow.color = frame.shadow.color.gamma_multiply(alpha * alpha);
    frame
}

/// `frame` shown [`translucent`], nearly opaque while hovered or while a field of it has the
/// keyboard's focus (as of the last frame, kept under `id`: the card is drawn before egui knows
/// this frame's hover). What `add` paints may follow it: [`fill_alpha`].
pub fn hover_card<R>(ui: &mut egui::Ui, frame: egui::Frame, id: egui::Id, add: impl FnOnce(&mut egui::Ui) -> R) -> egui::InnerResponse<R> {
    hover_card_over(ui, frame, id, false, add)
}

/// [`hover_card`], kept nearly opaque at rest too when `veiled`: over « Capturer »'s dimmed
/// view, a translucent card would turn muddy (docs/ui/capture.md).
pub fn hover_card_over<R>(
    ui: &mut egui::Ui,
    frame: egui::Frame,
    id: egui::Id,
    veiled: bool,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<R> {
    let hovered = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
    let alpha_id = fill_alpha_id();
    ui.data_mut(|d| d.insert_temp(alpha_id, card_alpha(hovered || veiled)));
    let shown = translucent(frame, hovered || veiled).show(ui, add);
    ui.data_mut(|d| d.remove::<f32>(alpha_id));
    let rect = shown.response.rect;
    let ctx = ui.ctx();
    let focused = ctx.memory(|m| m.focused()).and_then(|f| ctx.read_response(f)).is_some_and(|r| rect.contains_rect(r.rect));
    let now = shown.response.contains_pointer() || focused;
    if now != hovered {
        ctx.data_mut(|d| d.insert_temp(id, now));
        ctx.request_repaint();
    }
    shown
}

fn fill_alpha_id() -> egui::Id {
    egui::Id::unique("hover_card_alpha")
}

/// The opacity of the card being drawn by [`hover_card`], 1 outside one: the fills of its
/// widgets fade with it (the option bar's rails), their ink does not.
pub fn fill_alpha(ui: &egui::Ui) -> f32 {
    ui.data(|d| d.get_temp::<f32>(fill_alpha_id())).unwrap_or(1.0)
}

/// Plex Sans semibold at `size`: text painted bold (a heading's family).
pub fn semibold(size: f32) -> egui::FontId {
    egui::FontId::new(size, egui::FontFamily::Name(SEMIBOLD.into()))
}

/// `text` in the bold of the titles: the [`semibold`] at the body's size.
pub fn bold(ui: &egui::Ui, text: impl Into<String>) -> egui::RichText {
    let size = egui::TextStyle::Body.resolve(ui.style()).size;
    egui::RichText::new(text).font(semibold(size))
}

/// A window's title bar frame: the window's, filled with the title bar's ground whether the
/// window is on top or not (egui fills only the top window's, the others take the window's
/// ground and look white).
pub fn window_title_frame(ctx: &egui::Context) -> egui::Frame {
    let style = ctx.global_style();
    egui::Frame::window(&style).fill(style.visuals.widgets.open.weak_bg_fill)
}

/// `ui`'s framed buttons on a band (a modal box's, a block's title, a card's): the band's ground is a
/// button's at rest, only its label would show; [`on_band`]'s grounds instead.
pub fn buttons_on_band(ui: &mut egui::Ui) {
    let (rest, hovered) = on_band(ui.visuals());
    let w = &mut ui.visuals_mut().widgets;
    w.inactive.weak_bg_fill = rest;
    w.hovered.weak_bg_fill = hovered;
}

/// The ground of what is clicked on a band (a button, a `choice_bar`'s segments not chosen), at
/// rest and hovered: the outlines' colour, a tone deeper than the band in the theme's hue, a
/// little more hovered.
pub fn on_band(v: &egui::Visuals) -> (egui::Color32, egui::Color32) {
    let outline = v.widgets.noninteractive.bg_stroke.color;
    (outline, outline.lerp_to_gamma(v.text_color(), 0.08))
}

/// The width of a settings window's labels' column (points), the same in every section.
const LABEL_WIDTH: f32 = 170.0;

/// A settings window's section: some room above, its title (semibold), a thin line under it.
pub fn settings_section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(10.0);
    section_title(ui, title);
    ui.separator();
}

/// A settings window's two-column grid, its labels' column as wide in every section.
pub fn settings_grid(ui: &mut egui::Ui, id: &str, body: impl FnOnce(&mut egui::Ui)) {
    egui::Grid::new(id).num_columns(2).spacing([12.0, 8.0]).min_col_width(LABEL_WIDTH).show(ui, body);
}

/// A section's title in a settings window: semibold, at the body's size, in the strong text
/// colour.
pub fn section_title(ui: &mut egui::Ui, title: impl Into<String>) -> egui::Response {
    let size = egui::TextStyle::Body.resolve(ui.style()).size;
    ui.label(egui::RichText::new(title.into()).font(semibold(size)).color(ui.visuals().strong_text_color()))
}

/// A small title in capitals, in `ink` (the weak text's mostly), its top left at `at`: a
/// list's section (the command palette's menus), the start page's « FICHIERS RÉCENTS », the
/// support box's parts. Its place.
pub fn caps_title(painter: &egui::Painter, at: egui::Pos2, text: &str, font: egui::FontId, ink: egui::Color32) -> egui::Rect {
    let galley = painter.layout_no_wrap(text.to_uppercase(), font, ink);
    let rect = egui::Rect::from_min_size(at, galley.size());
    painter.galley(at, galley, ink);
    rect
}

/// The pink of supporting Skraft (docs/ui/community.md): the title bar's « Soutenir », the
/// support box's amounts, marks and hovered tiles; lighter, hovered.
pub const SUPPORT_PINK: egui::Color32 = egui::Color32::from_rgb(0xec, 0x3b, 0x7c);
pub const SUPPORT_PINK_HOVERED: egui::Color32 = egui::Color32::from_rgb(0xf5, 0x5a, 0x93);

/// Installs the fonts (once, at start-up).
pub fn install_fonts(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
}

/// Installs the light and the dark style of `palette`.
pub fn install_palette(ctx: &egui::Context, palette: Palette) {
    for (theme, mode) in [(egui::Theme::Light, Mode::Light), (egui::Theme::Dark, Mode::Dark)] {
        let t = UiTokens::of(palette, mode);
        ctx.style_mut_of(theme, |s| apply(s, &t));
        ctx.data_mut(|d| d.insert_temp(title_bar_id(theme), t.title_bar));
    }
}

fn title_bar_id(theme: egui::Theme) -> egui::Id {
    egui::Id::unique(("title_bar_tokens", theme == egui::Theme::Dark))
}

/// The title bar's tokens in the shown theme. The theme is read before the data, never inside its
/// closure: egui's lock is not re-entrant, and another thread asking for a repaint between the
/// two reads would freeze the app.
fn title_bar_tokens(ctx: &egui::Context) -> Option<TitleBarTokens> {
    let id = title_bar_id(ctx.theme());
    ctx.data(|d| d.get_temp(id))
}

/// The title bar's ground and text in the shown theme (docs/ui/title-bar.md): the dark of the
/// theme, for what heads others (a [`crate::kit::widgets::BlockLook::Strong`] block).
pub fn title_bar_colors(ctx: &egui::Context) -> Option<(egui::Color32, egui::Color32)> {
    let t = title_bar_tokens(ctx)?;
    Some((color(t.ground), color(t.text)))
}

/// Turns `style` into the title bar's: its dark ground, light text, separators and lit fill
/// (docs/ui/title-bar.md). The popups it opens (menus, tips) keep the window's
/// style.
pub fn title_bar(ctx: &egui::Context, style: &mut egui::Style) {
    let Some(t) = title_bar_tokens(ctx) else { return };
    let v = &mut style.visuals;
    let text = color(t.text);
    v.panel_fill = color(t.ground);
    v.override_text_color = Some(text);
    v.weak_text_color = Some(color(t.text_dim));
    // The lit buttons (and the open menus' buttons), the shown tab, a tab being dragged.
    v.selection.bg_fill = color(t.lit);
    v.selection.stroke.color = text;
    v.window_fill = color(t.lit);
    let w = &mut v.widgets;
    w.noninteractive.bg_stroke.color = color(t.border);
    w.active.weak_bg_fill = color(t.lit);
    w.hovered.weak_bg_fill = text.gamma_multiply(0.12);
    for state in [&mut w.noninteractive, &mut w.inactive, &mut w.hovered, &mut w.active] {
        state.fg_stroke.color = text;
    }
    // The bar's buttons are frameless (their background is painted behind them). egui keeps a
    // button's size by taking its state's stroke and expansion out of its margins: with a
    // stroke or an expansion on hover, a frameless button would narrow when hovered.
    for state in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
        state.bg_stroke = egui::Stroke::NONE;
        state.expansion = 0.0;
    }
}

/// The side margins of a menu's items: egui's menus keep only 2 pt.
const MENU_PADDING_X: f32 = 8.0;

/// The style of every menu (drop-down, context menu, and the submenus they open): egui's
/// menus', their items wider.
pub fn menu(style: &mut egui::Style) {
    egui::containers::menu::menu_style(style);
    style.spacing.button_padding.x = MENU_PADDING_X;
}

/// In the menu `ui` opened under a field `width` wide: at least as wide as it, its frame
/// included (the popup's margins and outline go around its content), wider only for a value
/// that does not fit.
pub fn menu_under(ui: &mut egui::Ui, width: f32) {
    let frame = egui::Frame::popup(ui.style()).total_margin().sum().x;
    ui.set_min_width((width - frame).max(0.0));
}

/// A caption: small text in the dim ink (a box's name under it, a note under a menu's rows).
pub fn caption(text: impl Into<String>) -> egui::RichText {
    egui::RichText::new(text.into()).small().weak()
}

/// The check box column of a menu that has check boxes: its side, the box's.
const MENU_CHECK: f32 = 13.0;

/// The side of a [`menu_mark`]'s square (a check box, a swatch); a field showing what its menu
/// picked draws the mark at this size too.
pub const MENU_MARK: f32 = MENU_CHECK - 1.0;

/// A menu item: `check` its check box (a toggle's state), in a column every item of the menu
/// keeps when one of them has one (`column`), so that their labels start at the same place.
pub fn menu_item<'a>(label: impl Into<String>, check: Option<bool>, column: bool) -> egui::Button<'a> {
    let label = label.into();
    if !column && check.is_none() {
        return egui::Button::new(label);
    }
    menu_item_lead(menu_check(check), label)
}

/// A menu item whose label follows `lead`, a mark of the same size on every row of the menu
/// (a check box, a material's swatch: [`menu_mark`]): the labels start at the same place, and
/// the row stays a button as wide as the menu.
pub fn menu_item_lead<'a>(lead: egui::Atom<'a>, label: impl Into<String>) -> egui::Button<'a> {
    egui::Button::new((lead, label.into()))
}

/// A mark for [`menu_item_lead`], the size of the menus' check boxes: `paint` draws it in its
/// square, given the row's ink.
pub fn menu_mark<'a>(paint: impl Fn(&egui::Ui, egui::Rect, egui::Color32) + 'a) -> egui::Atom<'a> {
    egui::Atom::paint(egui::Vec2::splat(MENU_CHECK), move |ui: &egui::Ui, args: egui::AtomPaintArgs| {
        let r = egui::Rect::from_center_size(args.rect.center(), egui::Vec2::splat(MENU_MARK));
        paint(ui, r, args.fallback_text_color);
    })
}

/// A menu item's check box (none: its empty column), as [`menu_item`] draws it.
pub fn menu_check<'a>(check: Option<bool>) -> egui::Atom<'a> {
    menu_mark(move |ui, r, ink| {
        let Some(on) = check else { return };
        let p = ui.painter();
        p.rect_stroke(r, CornerRadius::same(3), Stroke::new(1.0, ink.gamma_multiply(0.7)), egui::StrokeKind::Inside);
        if on {
            let (c, s) = (r.center(), r.width() / 2.0);
            let points = vec![c + egui::vec2(-0.55 * s, 0.0), c + egui::vec2(-0.15 * s, 0.4 * s), c + egui::vec2(0.55 * s, -0.4 * s)];
            p.add(egui::Shape::line(points, Stroke::new(1.6, ink)));
        }
    })
}

/// A palette's card in the preferences: a small window drawn in its colours (`mode`'s
/// variant), its name below; outlined in the current accent when `selected`.
pub fn palette_card(ui: &mut egui::Ui, palette: Palette, mode: Mode, name: &str, selected: bool) -> egui::Response {
    let t = UiTokens::of(palette, mode);
    let size = egui::vec2(96.0, 60.0);
    let (rect, response) = ui.allocate_exact_size(size + egui::vec2(0.0, 18.0), egui::Sense::click());
    let card = egui::Rect::from_min_size(rect.min, size);
    let p = ui.painter();
    let r = CornerRadius::same(t.radius_md);
    p.rect_filled(card, r, color(t.panel));
    // A header, two lines of text, a button and a selected row.
    let header = egui::Rect::from_min_size(card.min, egui::vec2(size.x, 14.0));
    p.rect_filled(header, CornerRadius { nw: t.radius_md, ne: t.radius_md, sw: 0, se: 0 }, color(t.panel_header));
    let line =
        |y: f32, w: f32, c| p.rect_filled(egui::Rect::from_min_size(card.min + egui::vec2(8.0, y), egui::vec2(w, 3.0)), 1.0, color(c));
    line(22.0, 44.0, t.text);
    line(30.0, 32.0, t.text_dim);
    let row = egui::Rect::from_min_size(card.min + egui::vec2(6.0, 38.0), egui::vec2(52.0, 9.0));
    p.rect_filled(row, 2.0, color(t.accent_soft));
    let button = egui::Rect::from_min_size(card.min + egui::vec2(66.0, 42.0), egui::vec2(22.0, 10.0));
    p.rect_filled(button, 2.0, color(t.accent));
    let outline = if selected {
        Stroke::new(2.0, ui.visuals().selection.stroke.color)
    } else if response.hovered() {
        Stroke::new(1.0, ui.visuals().widgets.hovered.fg_stroke.color)
    } else {
        Stroke::new(1.0, color(t.border))
    };
    p.rect_stroke(card, r, outline, egui::StrokeKind::Outside);
    let text = if selected { ui.visuals().strong_text_color() } else { ui.visuals().text_color() };
    p.text(egui::pos2(card.center().x, card.max.y + 4.0), egui::Align2::CENTER_TOP, name, egui::FontId::proportional(12.0), text);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Plex Sans regular for the text, semibold for headings, Plex Mono for monospace, each
/// followed by the key symbols; monospace then by Plex Sans, for the Greek Plex Mono lacks.
/// None of egui's fonts (eframe's `default_fonts` off): they drew no text of the app.
fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::empty();
    for (name, weight) in [("plex-sans", 400.0), (SEMIBOLD, 600.0)] {
        let mut data = FontData::from_static(PLEX_SANS);
        data.tweak.coords = egui::epaint::text::VariationCoords::new([(b"wght", weight)]);
        fonts.font_data.insert(name.to_owned(), Arc::new(data));
    }
    fonts.font_data.insert("plex-mono".to_owned(), Arc::new(FontData::from_static(PLEX_MONO)));
    fonts.font_data.insert("key-symbols".to_owned(), Arc::new(FontData::from_static(KEY_SYMBOLS)));
    let family = |names: &[&str]| names.iter().map(|name| (*name).to_owned()).collect();
    fonts.families.insert(FontFamily::Proportional, family(&["plex-sans", "key-symbols"]));
    fonts.families.insert(FontFamily::Name(SEMIBOLD.into()), family(&[SEMIBOLD, "key-symbols"]));
    fonts.families.insert(FontFamily::Monospace, family(&["plex-mono", "key-symbols", "plex-sans"]));
    fonts
}

/// One style (light or dark) from its tokens.
fn apply(s: &mut egui::Style, t: &UiTokens) {
    if let Some(heading) = s.text_styles.get_mut(&TextStyle::Heading) {
        heading.family = FontFamily::Name(SEMIBOLD.into());
    }
    s.spacing.item_spacing = t.item_spacing.into();
    s.spacing.button_padding = t.button_padding.into();
    // Tips come at once, the pointer still moving over the widget (egui waits 0.5 s once it is
    // still), as OpenCutList's.
    s.interaction.tooltip_delay = 0.0;
    s.interaction.show_tooltips_only_when_still = false;
    // A tip's text wraps at this width (egui's 500 pt): a description reads better on a few
    // short lines than on a long one.
    s.spacing.tooltip_width = 220.0;

    let v = &mut s.visuals;
    let border = Stroke::new(1.0, color(t.border));
    let text = Stroke::new(1.0, color(t.text));
    v.panel_fill = color(t.panel);
    v.window_fill = color(t.panel);
    v.window_stroke = border;
    v.extreme_bg_color = color(t.field);
    v.faint_bg_color = color(t.panel_header);
    v.override_text_color = Some(color(t.text));
    v.weak_text_color = Some(color(t.text_dim));
    v.selection.bg_fill = color(t.accent_soft);
    v.selection.stroke = Stroke::new(1.0, color(t.accent));
    v.window_corner_radius = CornerRadius::same(t.radius_md);
    v.menu_corner_radius = CornerRadius::same(t.radius_md);
    // One short, soft shadow for the floating cards, the windows and the popups (egui's: offset
    // 10×20 blur 15 for windows, 6×10 blur 8 for popups): they sit on the view, not high above it.
    for shadow in [&mut v.window_shadow, &mut v.popup_shadow] {
        *shadow = Shadow { offset: [0, 2], blur: 6, spread: 0, color: shadow.color };
    }

    let w = &mut v.widgets;
    w.noninteractive.bg_stroke = border;
    w.noninteractive.fg_stroke = text;
    w.inactive.weak_bg_fill = color(t.panel_header);
    w.inactive.bg_fill = color(t.panel_header);
    w.inactive.fg_stroke = text;
    w.hovered.weak_bg_fill = color(t.hover);
    w.hovered.bg_fill = color(t.hover);
    w.active.weak_bg_fill = color(t.accent_soft);
    // A widget hovered or pressed outlined in the colour of a text field's focus (egui's width
    // kept): every button, the bars' and the ribbon's painting their state's stroke; a focused
    // field's thicker outline takes over its hover's.
    w.hovered.bg_stroke.color = color(t.accent);
    w.active.bg_stroke.color = color(t.accent);
    // egui fills a movable window's title bar with the open state's when it is on top,
    // [`window_title_frame`] when it is not.
    w.open.weak_bg_fill = color(t.panel_header);
    // Every state, so that hovering or pressing does not bring back other corners.
    for state in [&mut w.noninteractive, &mut w.inactive, &mut w.active, &mut w.open] {
        state.corner_radius = CornerRadius::same(t.radius_sm / 2);
    }
    w.hovered.corner_radius = CornerRadius::same(t.radius_sm.saturating_sub(1));
}

/// `text` with its first letter capital: a model's refusal (« un usinage… ») said as a
/// sentence of its own.
pub fn upper_first(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map(|c| c.to_uppercase().chain(chars).collect()).unwrap_or_default()
}

/// The room around a tip's text (points): tight, a tip covers little.
const TIP_MARGIN: egui::Margin = egui::Margin::symmetric(6, 3);

/// Tips (tooltips) centred under their widget (above it when there is no room below), where
/// egui puts them at its left: `.tip(text)` in place of egui's `.on_hover_text(text)`,
/// `.tip_ui(add)` of its `.on_hover_ui(add)` (docs/ui/interface.md#tips).
pub trait Tip {
    fn tip(self, text: impl Into<egui::WidgetText>) -> Self;
    /// A tip of a name and what it does: `more` smaller, on a line of its own (none when
    /// empty).
    fn tip_more(self, text: &str, more: &str) -> Self;
    fn tip_ui(self, add: impl FnOnce(&mut egui::Ui)) -> Self;
    /// A tip of `text` at the side `align` of `rect`, which it hides nothing of (at the other side
    /// for want of room): of a widget among others it would hide, a field over the next one.
    fn tip_by(self, rect: egui::Rect, align: egui::RectAlign, text: &str) -> Self;
    /// A disabled widget's tip, saying why it is (egui shows none on one otherwise): beside
    /// it, a menu's row not hiding the next ones.
    fn tip_off(self, text: &str) -> Self;
}

impl Tip for egui::Response {
    fn tip(self, text: impl Into<egui::WidgetText>) -> Self {
        let text = text.into();
        // Nothing to say, no tip: an empty one would still show its frame.
        if text.is_empty() {
            return self;
        }
        describe_for_accessibility(&self, text.text());
        self.tip_ui(|ui| tip_text(ui, text))
    }

    fn tip_by(self, rect: egui::Rect, align: egui::RectAlign, text: &str) -> Self {
        describe_for_accessibility(&self, text);
        show_tip(&self, align, Some(rect), |ui| tip_text(ui, text.into()));
        self
    }

    fn tip_more(self, text: &str, more: &str) -> Self {
        if more.is_empty() {
            return self.tip(text);
        }
        describe_for_accessibility(&self, &format!("{text}. {more}"));
        self.tip_ui(|ui| {
            ui.set_max_width(ui.spacing().tooltip_width);
            ui.label(text);
            ui.label(egui::RichText::new(more).small());
        })
    }

    fn tip_ui(self, add: impl FnOnce(&mut egui::Ui)) -> Self {
        show_tip(&self, egui::RectAlign::BOTTOM, None, add);
        self
    }

    fn tip_off(self, text: &str) -> Self {
        describe_for_accessibility(&self, text);
        let mut tip = egui::Tooltip::for_disabled(&self);
        tip.popup = tip.popup.align(egui::RectAlign::RIGHT_START);
        let shown = tip.show(|ui| {
            ui.set_max_width(ui.spacing().tooltip_width);
            ui.label(text);
        });
        if let Some(shown) = shown {
            crate::kit::handles::publish(|| "tip".into(), shown.response.rect);
        }
        self
    }
}

/// A tip's `text`, at an explicit width: an auto-sized tip shrinks when its text changes.
fn tip_text(ui: &mut egui::Ui, text: egui::WidgetText) {
    ui.set_max_width(ui.spacing().tooltip_width);
    ui.label(text);
}

/// The tip of `r`, at the side `align` of `by` (None: of `r` itself).
fn show_tip(r: &egui::Response, align: egui::RectAlign, by: Option<egui::Rect>, add: impl FnOnce(&mut egui::Ui)) {
    let mut tip = egui::Tooltip::for_enabled(r);
    let frame = egui::Frame::popup(&r.ctx.global_style()).inner_margin(TIP_MARGIN);
    tip.popup = tip.popup.align(align).frame(frame);
    if let Some(by) = by {
        tip.popup = tip.popup.anchor(by);
    }
    if let Some(shown) = tip.show(add) {
        crate::kit::handles::publish(|| "tip".into(), shown.response.rect);
    }
}

/// Hands a tip's `text` to assistive tools, on widgets that have an AccessKit node: as the
/// node's description if it has none, and as its name if it is otherwise nameless (an icon-only
/// button).
fn describe_for_accessibility(r: &egui::Response, text: &str) {
    if !r.ctx.has_accesskit_node(r.id) {
        return;
    }
    r.ctx.accesskit_node_builder(r.id, |node| {
        if node.description().is_none() {
            node.set_description(text);
        }
        let named = node.role() == egui::accesskit::Role::Label
            || !node.labelled_by().is_empty()
            || node.label().is_some_and(|label| !label.is_empty());
        if !named {
            node.set_label(text);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_styles_follow_the_palette() {
        let ctx = egui::Context::default();
        for palette in [Palette::Warm, Palette::Graphite, Palette::Navy] {
            install_palette(&ctx, palette);
            for (theme, mode) in [(egui::Theme::Light, Mode::Light), (egui::Theme::Dark, Mode::Dark)] {
                let (v, t) = (&ctx.style_of(theme).visuals, UiTokens::of(palette, mode));
                assert_eq!(v.panel_fill, color(t.panel));
                assert_eq!(v.text_color(), color(t.text));
                assert_eq!(v.weak_text_color(), color(t.text_dim));
                assert_eq!(v.selection.stroke.color, color(t.accent));
                assert_eq!(v.widgets.hovered.bg_stroke.color, color(t.accent));
            }
        }
    }

    /// egui's context is never read inside a read of it: a thread asking for a repaint between the
    /// two would freeze the app (in a debug build, egui panics after 10 s).
    #[test]
    fn title_bar_colours_are_read_while_another_thread_asks_for_repaints() {
        let ctx = egui::Context::default();
        install_palette(&ctx, Palette::Warm);
        let until = std::time::Instant::now() + std::time::Duration::from_secs(1);
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| {
                    while std::time::Instant::now() < until {
                        ctx.request_repaint();
                    }
                });
            }
            while std::time::Instant::now() < until {
                assert!(title_bar_colors(&ctx).is_some());
            }
        });
    }

    #[test]
    fn headings_are_semibold_plex() {
        let fonts = fonts();
        assert_eq!(fonts.families[&FontFamily::Proportional], ["plex-sans", "key-symbols"]);
        assert_eq!(fonts.families[&FontFamily::Name(SEMIBOLD.into())], [SEMIBOLD, "key-symbols"]);
        assert_eq!(fonts.families[&FontFamily::Monospace], ["plex-mono", "key-symbols", "plex-sans"]);
        let mut style = egui::Style::default();
        apply(&mut style, &UiTokens::light());
        assert_eq!(style.text_styles[&TextStyle::Heading].family, FontFamily::Name(SEMIBOLD.into()));
    }

    #[test]
    fn every_family_has_the_key_symbols() {
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        ctx.run_ui(Default::default(), |_| {}).textures_delta.clear();
        let families = [FontFamily::Proportional, FontFamily::Monospace, FontFamily::Name(SEMIBOLD.into())];
        for family in families {
            let font = egui::FontId::new(13.0, family.clone());
            let missing: String = ctx.fonts_mut(|f| "⌘⌥⇧⌃⌫⌦⏎↩⇥←↑→↓".chars().filter(|c| !f.has_glyph(&font, *c)).collect());
            assert!(missing.is_empty(), "{family:?} lacks {missing}");
        }
    }

    /// Every character of the catalogs and of the symbols the code writes has a glyph in every
    /// family: without egui's fonts, nothing else would draw it.
    #[test]
    fn every_family_draws_the_app_texts() {
        let ctx = egui::Context::default();
        install_fonts(&ctx);
        ctx.run_ui(Default::default(), |_| {}).textures_delta.clear();
        let catalog: String = skraft_i18n::available_locales().iter().flat_map(|l| skraft_i18n::texts(l).into_values()).collect();
        let code = "«»°µ·×—–•…−‹›′″’€";
        let greek = "αβγδεθλμπστφω";
        let families = [FontFamily::Proportional, FontFamily::Monospace, FontFamily::Name(SEMIBOLD.into())];
        for family in families {
            let font = egui::FontId::new(13.0, family.clone());
            let text = catalog.chars().chain(code.chars()).chain(greek.chars()).filter(|c| !c.is_control());
            let mut missing: Vec<char> = ctx.fonts_mut(|f| text.filter(|c| !f.has_glyph(&font, *c)).collect());
            missing.sort_unstable();
            missing.dedup();
            assert!(missing.is_empty(), "{family:?} lacks {missing:?}");
        }
    }
}
