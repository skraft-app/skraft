//! The widgets the interface's screens share (docs/ui/interface.md#widgets): a screen draws
//! its buttons, fields and rows with these rather than its own.

use crate::kit::icons;

mod attributes;
mod badges;
mod block;
mod button;
mod card;
mod card_form;
mod choice;
pub(crate) mod color;
mod field;
mod form;
mod input;
mod keypad;
mod menu;
mod modal;
mod point_grid;
mod preset;
mod segmented;
mod size;
mod sort;
mod tabs;
mod tile;
mod tree;

pub(crate) use attributes::{AttrEvent, AttrRow, AttrTexts, StdKey, std_attributes};
pub(crate) use badges::Badge;
pub(crate) use block::{BlockLook, band_block, row_band};
pub(crate) use button::{
    Confirm, IconButton, LabelButton, Look, MenuFace, OPTION_HEIGHT, TextButton, TintedButton, VEIL_RADIUS, bar_frame, bar_menu,
    bar_menu_kept_open, confirm_buttons, link, menu_open, option_button, title_button, underline, veil, veiled_area, warning_flag,
};
pub(crate) use card::{Face, HEAD_PAD, card_chevron, card_slide, card_slides, card_title};
pub(crate) use card_form::{
    CardHead, FIELD_GAP, card_abreast, card_check, card_divider, card_form, card_group, card_label, card_row, card_subhead, joined_fields,
    joined_least,
};
pub(crate) use choice::{ChoiceList, Choices, choice_field, choice_item};
pub(crate) use field::{
    Field, FieldLook, Reset, axes_slider, badge_field, cut_label, field_stroke, focus_ring, framed_area, framed_field, listed_field,
    live_area, live_field, live_link, rename_field, slider,
};
pub(crate) use form::{Form, FormField, FormValue, SumBase, form, form_columns, warning_box};
pub(crate) use input::Addon;
pub(crate) use keypad::{KeypadAct, keypad};
pub(crate) use menu::{
    CommandHeaders, CommandRow, MenuEntry, PinEvent, PinItem, PinMenu, PinTexts, SECTION_GAP, command_header, command_item, drop_up,
    is_toggle, pin_list, pin_menu, unpin_menu,
};
pub(crate) use modal::{FORM_WIDTH, ModalBox, ModalShown, modal_list};
// Only the update dialog names it, on the desktop.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use modal::ModalParts;
pub(crate) use point_grid::{PointUse, point_grid};
pub(crate) use preset::{ActionBox, BoxAnswer, BoxPart, PresetMenu};
pub(crate) use segmented::{Segment, choice_bar, segmented, segmented_sized};
pub(crate) use size::{Offered, SizeEvent, SizeRow, SizeTexts, move_row, size_input, size_list};
pub(crate) use sort::{SortEvent, SortRow, SortTexts, sort_list};
pub(crate) use tabs::{Corners, TAB_ROW_HEIGHT, TabStrip, TabsAlign, TabsGround, open_tab};
pub(crate) use tile::{count_badge, icon_pill, pill, pill_at, tile_outline};
pub(crate) use tree::{
    Band, Fold, RENAMING, Tick, TreeLine, drag_scroll, drop_mark, fold_chevron, fold_room, hidden_color, paint_drag_ghost, path_rail,
    set_drag_ghost, source_rail, start_rename, tick, tree_line, tree_row,
};

/// How [`keycaps`] draws its keys.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Keycaps {
    /// The field's fill, a thicker edge at its bottom.
    Plain,
    /// Outlined and written in the selection's ink: a shortcut being typed.
    Lit,
    /// Hollow and dimmed: a key that cannot be changed.
    Fixed,
}

/// A key cap's padding, the gap between two caps; a cap's height (the body text's, plus 4).
const KEY_PAD: f32 = 5.0;
const KEY_GAP: f32 = 3.0;
fn key_height(ui: &egui::Ui) -> f32 {
    (ui.text_style_height(&egui::TextStyle::Body) + 4.0).round()
}

/// One key cap: `key` laid out, as wide as it needs (at least square).
fn key_galley(ui: &egui::Ui, key: &str, ink: egui::Color32) -> (std::sync::Arc<egui::Galley>, egui::Vec2) {
    let font = egui::TextStyle::Body.resolve(ui.style());
    let g = ui.painter().layout_no_wrap(key.to_owned(), font, ink);
    let height = key_height(ui);
    let width = (g.size().x + 2.0 * KEY_PAD).max(height);
    (g, egui::vec2(width, height))
}

/// Paints one key cap at `cap`, as `look` says; `hovered` takes the hovered widgets' edge.
fn paint_key(ui: &egui::Ui, cap: egui::Rect, g: std::sync::Arc<egui::Galley>, look: Keycaps, hovered: bool) {
    let visuals = ui.visuals();
    let (ink, mut edge, fill) = key_colors(visuals, look);
    if hovered {
        edge = visuals.widgets.hovered.bg_stroke.color;
    }
    let radius = egui::CornerRadius::same(4);
    // The edge, one point thicker at the bottom: a key, not a field (a fixed one flat).
    if look != Keycaps::Fixed {
        ui.painter().rect_filled(cap.translate(egui::vec2(0.0, 1.0)), radius, edge);
    }
    ui.painter().rect(cap, radius, fill, egui::Stroke::new(1.0, edge), egui::StrokeKind::Inside);
    ui.painter().galley(cap.center() - g.size() / 2.0, g, ink);
}

/// A look's ink, edge and fill.
fn key_colors(visuals: &egui::Visuals, look: Keycaps) -> (egui::Color32, egui::Color32, egui::Color32) {
    match look {
        Keycaps::Plain => (visuals.text_color(), visuals.widgets.noninteractive.bg_stroke.color, visuals.widgets.inactive.weak_bg_fill),
        Keycaps::Lit => (visuals.selection.stroke.color, visuals.selection.stroke.color, visuals.selection.bg_fill),
        Keycaps::Fixed => (visuals.weak_text_color(), visuals.widgets.noninteractive.bg_stroke.color, egui::Color32::TRANSPARENT),
    }
}

/// A shortcut drawn as the keys to press (`⇧` `⌘` `S`), each a key cap, as `look` says. Laid
/// right to left from `right` (the right end of its middle line); the rect it covers.
pub fn keycaps(ui: &egui::Ui, keys: &[String], right: egui::Pos2, look: Keycaps) -> egui::Rect {
    let (ink, _, _) = key_colors(ui.visuals(), look);
    let mut x = right.x;
    let mut covered = egui::Rect::NOTHING;
    for key in keys.iter().rev() {
        let (g, size) = key_galley(ui, key, ink);
        let cap = egui::Rect::from_min_max(egui::pos2(x - size.x, right.y - size.y / 2.0), egui::pos2(x, right.y + size.y / 2.0));
        paint_key(ui, cap, g, look, false);
        covered = covered.union(cap);
        x -= size.x + KEY_GAP;
    }
    covered
}

/// A modifier key as a toggle (a gesture's ⇧ ⌃ ⌥ ⌘): one key cap, lit while `on`, plain when
/// off, its edge the hovered widgets' under the pointer; at least `min_width` wide. Clicked, it
/// flips `on`.
pub fn key_toggle(ui: &mut egui::Ui, key: &str, on: &mut bool, min_width: f32) -> egui::Response {
    let look = if *on { Keycaps::Lit } else { Keycaps::Plain };
    let (ink, _, _) = key_colors(ui.visuals(), look);
    let (g, size) = key_galley(ui, key, ink);
    // One point more below: the cap's thicker bottom edge.
    let (rect, mut r) = ui.allocate_exact_size(egui::vec2(size.x.max(min_width), size.y + 1.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let cap = egui::Rect::from_min_size(rect.min, egui::vec2(rect.width(), size.y));
        paint_key(ui, cap, g, look, r.hovered() || r.has_focus());
    }
    if r.clicked() {
        *on = !*on;
        r.mark_changed();
    }
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, ui.is_enabled(), *on, key));
    r
}

/// The warning sign before an error to correct (a part in several pieces, a shortcut's
/// conflict), in the error colour, as high as the text.
pub fn warning(ui: &egui::Ui) -> egui::Image<'static> {
    let side = ui.text_style_height(&egui::TextStyle::Body);
    egui::Image::new(icons::WARNING).fit_to_exact_size(egui::vec2(side, side)).tint(ui.visuals().error_fg_color)
}

/// The ink of what a row tells about what it shows, apart from what is clicked on it
/// (OpenCutList's blue info icons): the parts list's marks, the navigator's.
pub fn info_ink(ui: &egui::Ui) -> egui::Color32 {
    if ui.visuals().dark_mode { egui::Color32::from_rgb(110, 160, 220) } else { egui::Color32::from_rgb(51, 110, 180) }
}

/// A mark that only tells, `icon` in the [`info_ink`], its tip `tip` under the pointer: what a
/// row is (mirrored, made by a generator, shaping others, bought), never clicked.
pub fn info_mark(ui: &mut egui::Ui, icon: egui::ImageSource<'static>, tip: String) -> egui::Response {
    let ink = info_ink(ui);
    mark(ui, icon, ink, tip)
}

/// The ink of what a generator makes and of the source it shares: a generated body, its part.
pub fn source_ink(ui: &egui::Ui) -> egui::Color32 {
    source_color(ui.visuals())
}

/// The ink of a link between two parts: the part shaping others, the body shaped.
pub fn link_ink(ui: &egui::Ui) -> egui::Color32 {
    mode_color(ui.visuals(), skraft_theme::link_ink)
}

/// [`source_ink`], from the visuals.
fn source_color(v: &egui::Visuals) -> egui::Color32 {
    mode_color(v, skraft_theme::source_ink)
}

/// The theme's `ink` in the visuals' mode.
fn mode_color(v: &egui::Visuals, ink: fn(skraft_theme::Mode) -> skraft_theme::Rgba) -> egui::Color32 {
    let mode = if v.dark_mode { skraft_theme::Mode::Dark } else { skraft_theme::Mode::Light };
    let [r, g, b, _] = skraft_theme::to_srgba8(ink(mode));
    egui::Color32::from_rgb(r, g, b)
}

/// An [`info_mark`] in the [`source_ink`]: what made a part that follows its source.
pub fn source_mark(ui: &mut egui::Ui, icon: egui::ImageSource<'static>, tip: String) -> egui::Response {
    let ink = source_ink(ui);
    mark(ui, icon, ink, tip)
}

/// An [`info_mark`] in the [`link_ink`]: a part shaping others.
pub fn link_mark(ui: &mut egui::Ui, icon: egui::ImageSource<'static>, tip: String) -> egui::Response {
    let ink = link_ink(ui);
    mark(ui, icon, ink, tip)
}

/// An [`info_mark`]'s warning: the ⚠ in the warning's colour (not an error's, as [`warning`]),
/// its tip `tip` under the pointer: a row to check (the parts list's axes, a block off standard).
pub fn warning_mark(ui: &mut egui::Ui, tip: String) -> egui::Response {
    let ink = ui.visuals().warn_fg_color;
    mark(ui, icons::WARNING, ink, tip)
}

/// A row's mark, 14 points square, `icon` in `ink`, its tip `tip`.
fn mark(ui: &mut egui::Ui, icon: egui::ImageSource<'static>, ink: egui::Color32, tip: String) -> egui::Response {
    let (rect, mark) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
    egui::Image::new(icon).tint(ink).paint_at(ui, rect);
    crate::kit::style::Tip::tip(mark, tip)
}

/// A notice across a box's body (OpenCutList's info alert): what it acts on is not all it could
/// be (« Ce calepinage se limite aux 2 pièces cochées »). `parts` its text, the strong ones in
/// semibold; centred, wrapped, on the selection's ground in its colour, as the rows checked.
pub(crate) fn notice(ui: &mut egui::Ui, parts: &[(String, bool)]) {
    let visuals = ui.visuals();
    let (ground, ink) = (visuals.selection.bg_fill, visuals.selection.stroke.color);
    let font = egui::TextStyle::Body.resolve(ui.style());
    let mut job = egui::text::LayoutJob::default();
    for (text, strong) in parts {
        let font_id = if *strong { crate::kit::style::semibold(font.size) } else { font.clone() };
        let format = egui::TextFormat { font_id, color: ink, ..Default::default() };
        job.append(text, 0.0, format);
    }
    job.halign = egui::Align::Center;
    egui::Frame::new().fill(ground).corner_radius(visuals.widgets.inactive.corner_radius).inner_margin(egui::Margin::same(10)).show(
        ui,
        |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| ui.add(egui::Label::new(job).selectable(false)));
        },
    );
}

/// `text` cut where `mark` stands, the mark's part `strong` in bold: a [`notice`]'s parts.
pub(crate) fn notice_parts(text: &str, mark: &str, strong: &str) -> Vec<(String, bool)> {
    match text.split_once(mark) {
        Some((before, after)) => vec![(before.to_owned(), false), (strong.to_owned(), true), (after.to_owned(), false)],
        None => vec![(text.to_owned(), false)],
    }
}

/// A short vertical line between a row's [`info_mark`]s and its buttons (OpenCutList's), only
/// when it has some.
pub fn info_separator(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(1.0, 12.0), egui::Sense::hover());
    ui.painter().vline(rect.center().x, rect.y_range(), ui.visuals().widgets.noninteractive.bg_stroke);
}

/// How many a row's mark stands for, small, in `ink`, left of it: the parts a source makes, those
/// a part shapes. One says nothing more than the mark: not written by its callers.
pub fn mark_count(ui: &mut egui::Ui, text: String, ink: egui::Color32) {
    ui.add(egui::Label::new(egui::RichText::new(text).small().color(ink)).selectable(false));
}

/// A padlock, small, on the bottom right corner of an icon at `on`: the sign of a body that
/// follows another part, not changed there. A disc of `ground`, its row's background, cuts the icon under it.
pub fn locked_badge(ui: &egui::Ui, on: egui::Rect, ink: egui::Color32, ground: egui::Color32) {
    const SIDE: f32 = 9.0;
    let center = on.right_bottom() - egui::vec2(SIDE / 2.0 - 2.0, SIDE / 2.0 - 2.0);
    badge(ui, egui::Rect::from_center_size(center, egui::Vec2::splat(SIDE + 2.0)), icons::LOCK, SIDE, ink, ground);
}

/// A badge: `icon`, `glyph` points wide, in `ink`, on a disc of `ground` filling `disc`, which
/// cuts what is under it (a locked sign, a locked colour).
pub fn badge(ui: &egui::Ui, disc: egui::Rect, icon: egui::ImageSource<'static>, glyph: f32, ink: egui::Color32, ground: egui::Color32) {
    ui.painter().circle_filled(disc.center(), disc.width() / 2.0, ground);
    egui::Image::new(icon).tint(ink).paint_at(ui, egui::Rect::from_center_size(disc.center(), egui::Vec2::splat(glyph)));
}

/// The side of a [`tag`] (points).
pub const TAG: f32 = 18.0;

/// Where the [`tag`] of what is seen at `at` goes.
pub fn tag_rect(at: egui::Pos2) -> egui::Rect {
    egui::Rect::from_center_size(at, egui::Vec2::splat(TAG))
}

/// A tag over the view, in `rect` ([`tag_rect`]): `icon` in white on `ink`, edged in white;
/// `hovered`, a little larger and lighter.
pub fn tag(
    ui: &egui::Ui,
    rect: egui::Rect,
    icon: egui::ImageSource<'static>,
    ink: fn(skraft_theme::Mode) -> skraft_theme::Rgba,
    hovered: bool,
) {
    let (rect, edge) = if hovered { (rect.expand(2.0), 2.0) } else { (rect, 1.0) };
    let edge = egui::Stroke::new(edge, egui::Color32::WHITE);
    ui.painter().rect(rect, 4.0, tag_ground(ink, hovered), edge, egui::StrokeKind::Outside);
    egui::Image::new(icon).tint(egui::Color32::WHITE).paint_at(ui, rect.shrink(2.0));
}

/// The line of a [`tag`] standing at `at` to what it is about, a dot on it at `to`: edged in
/// white as the tag is, to be seen over anything; `hovered` with it, a little thicker.
pub fn tag_line(ui: &egui::Ui, at: egui::Pos2, to: egui::Pos2, ink: fn(skraft_theme::Mode) -> skraft_theme::Rgba, hovered: bool) {
    let (p, ground, more) = (ui.painter(), tag_ground(ink, hovered), if hovered { 1.0 } else { 0.0 });
    p.line_segment([at, to], egui::Stroke::new(3.5 + more, egui::Color32::WHITE));
    p.circle_filled(to, 4.5 + more, egui::Color32::WHITE);
    p.line_segment([at, to], egui::Stroke::new(1.5 + more, ground));
    p.circle_filled(to, 3.5 + more, ground);
}

/// A tag's ground: the light mode's `ink` in both, dark enough under a white icon; `hovered`,
/// a little lighter.
fn tag_ground(ink: fn(skraft_theme::Mode) -> skraft_theme::Rgba, hovered: bool) -> egui::Color32 {
    let [r, g, b, _] = skraft_theme::to_srgba8(ink(skraft_theme::Mode::Light));
    let ground = egui::Color32::from_rgb(r, g, b);
    if hovered { ground.lerp_to_gamma(egui::Color32::WHITE, 0.2) } else { ground }
}

/// The side of a badge over a picture: a colour box's, a texture's (points).
pub const BADGE: f32 = 18.0;

/// A [`BADGE`] square in `on`'s corner `corner`, a little inside it.
pub fn badge_rect(on: egui::Rect, corner: egui::Align2) -> egui::Rect {
    corner.align_size_within_rect(egui::Vec2::splat(BADGE), on.shrink(3.0))
}

/// A badge's ground over a picture: the panel's, a little see-through, readable over any colour
/// or image.
pub fn picture_ground(ui: &egui::Ui) -> egui::Color32 {
    ui.visuals().panel_fill.gamma_multiply(0.85)
}

/// A badge in `on`'s corner `corner` showing `icon` (a lock).
pub fn picture_badge(ui: &egui::Ui, on: egui::Rect, corner: egui::Align2, icon: egui::ImageSource<'static>, glyph: f32) {
    badge(ui, badge_rect(on, corner), icon, glyph, ui.visuals().text_color(), picture_ground(ui));
}

/// A button as a badge in `on`'s corner `corner`, on its disc (a texture's ✕ and ↻), under the
/// key `id`.
pub fn badge_button(
    ui: &mut egui::Ui,
    on: egui::Rect,
    corner: egui::Align2,
    icon: egui::ImageSource<'static>,
    glyph: f32,
    id: egui::Id,
) -> egui::Response {
    let rect = badge_rect(on, corner);
    ui.painter().circle_filled(rect.center(), BADGE / 2.0, picture_ground(ui));
    IconButton::new(icon, BADGE, glyph).untabbed().show_at(ui, rect, id)
}
