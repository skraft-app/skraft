//! The rows of the trees and lists (docs/ui/interface.md#widgets): their line, their fold,
//! their name edited in place, the copy that follows a row dragged.

use skraft_model::FastSet;

use crate::kit::icons;
use crate::kit::style::CARD_MARGIN;

/// A row's fold: its key in its document's [`NavigatorState`](crate::workspaces::common::cards::NavigatorState), open or not.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Fold {
    pub(crate) key: egui::Id,
    pub(crate) open: bool,
}

/// A navigator row's fold toggle, one indent wide: the panels' chevron (as in their title bars),
/// turning from right (folded) to down (open) as it opens; a click folds or unfolds the row (in
/// `folds`, its document's). `salt` (the document's navigator) keeps its click and turn apart
/// from another document's row of the same ids.
pub(crate) fn fold_toggle(ui: &mut egui::Ui, salt: egui::Id, fold: Fold, folds: &mut FastSet<egui::Id>) {
    if fold_chevron(ui, salt.with(fold.key), fold.open) {
        if fold.open {
            folds.remove(&fold.key);
        } else {
            folds.insert(fold.key);
        }
    }
}

/// A row's fold chevron, one indent wide, under the key `id`, `open` or not: the [`fold_toggle`]
/// of a tree keeping its folds itself (the view picker's). True when clicked: the row's fold
/// changes, the chevron turning to it.
pub(crate) fn fold_chevron(ui: &mut egui::Ui, id: egui::Id, open: bool) -> bool {
    let (_, rect) = ui.allocate_space(egui::vec2(ui.spacing().indent, ui.spacing().icon_width));
    let response = ui.interact(rect, id, egui::Sense::click());
    let clicked = response.clicked();
    if clicked {
        ui.ctx().request_repaint();
    }
    let openness = ui.ctx().animate_bool_responsive(id, open != clicked);
    let color = ui.style().interact(&response).fg_stroke.color;
    let center = egui::pos2(rect.left() + ui.spacing().indent / 2.0, rect.center().y);
    icons::chevron(ui, center, 14.0, color, -(1.0 - openness) * std::f32::consts::FRAC_PI_2);
    clicked
}

/// The room of a [`fold_chevron`], for a row that has none (a leaf), so that the rows line up.
pub(crate) fn fold_room(ui: &mut egui::Ui) {
    ui.allocate_space(egui::vec2(ui.spacing().indent, ui.spacing().icon_width));
}

/// The background of a part's bodies in the navigator: white in the light theme, in the dark one
/// the card's a shade towards the text.
fn band_color(v: &egui::Visuals) -> egui::Color32 {
    if v.dark_mode { v.window_fill.lerp_to_gamma(v.text_color(), 0.07) } else { egui::Color32::WHITE }
}

/// What a tree's row lies on, under its selection and hover.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Band {
    /// The card.
    #[default]
    None,
    /// A part's bodies: [`band_color`].
    Bodies,
    /// The bodies of a source several parts share: that band, a shade towards the source's ink.
    Source,
}

impl Band {
    /// Its colour; the card's own: none.
    pub(crate) fn fill(self, v: &egui::Visuals) -> Option<egui::Color32> {
        match self {
            Band::None => None,
            Band::Bodies => Some(band_color(v)),
            Band::Source => {
                let share = if v.dark_mode { 0.16 } else { 0.1 };
                Some(band_color(v).lerp_to_gamma(super::source_color(v), share))
            }
        }
    }
}

/// The dashed rail of a source's bodies beside a row spanning `y`, under the fold of the row
/// `depth` indents deep they are unfolded from: across the row's height and half the spacing
/// above and below, its dashes laid on the list so that they run on from row to row. Painted
/// after the row, over its background.
pub(crate) fn source_rail(ui: &egui::Ui, y: egui::Rangef, depth: usize) {
    const DASH: f32 = 3.0;
    let gap = ui.spacing().item_spacing.y / 2.0;
    let x = ui.max_rect().left() + ui.spacing().indent * (depth as f32 + 0.5);
    let y = egui::Rangef::new(y.min - gap, y.max + gap);
    let stroke = egui::Stroke::new(1.5, super::source_ink(ui));
    let origin = ui.max_rect().top();
    let mut k = ((y.min - origin) / (2.0 * DASH)).floor();
    while origin + k * 2.0 * DASH < y.max {
        let top = origin + k * 2.0 * DASH;
        let dash = egui::Rangef::new(top.max(y.min), (top + DASH).min(y.max));
        if dash.span() > 0.0 {
            ui.painter().vline(x, dash, stroke);
        }
        k += 1.0;
    }
}

/// The text and icons of a hidden row (itself or by a module above): the weak text halfway
/// to the row's background (`band`: a part's bodies'), well behind the rows shown.
pub(crate) fn hidden_color(v: &egui::Visuals, band: bool) -> egui::Color32 {
    let back = if band { band_color(v) } else { v.window_fill };
    v.weak_text_color().lerp_to_gamma(back, 0.5)
}

/// One line of the navigator across the whole list: its background — `band`'s (a part's
/// bodies), then the selection, or the hover (`lit`: hovered in the view; its context menu open:
/// the row it acts on stays marked) — painted under the widgets `add` lays in it from left to
/// right. The response is the line's click; the buttons in it (a fold, an eye, a sign), added
/// after, take theirs first.
pub(crate) fn tree_row<R>(
    ui: &mut egui::Ui,
    height: f32,
    selected: bool,
    lit: bool,
    band: Band,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> (egui::Response, R) {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(ui.available_width(), height), egui::Sense::click());
    // Edge to edge of the list, its indent included, and half the spacing above and below: the
    // band of a part's bodies unbroken, the hover covering the line's whole height.
    let gap = ui.spacing().item_spacing.y / 2.0;
    // Out to the card's border, across its margin: the list's width (a vertical scroll area
    // does not clip across), widened by the margin, painted past the list's clip.
    let x = ui.max_rect().x_range();
    let clip = egui::Rect::from_x_y_ranges(x, ui.clip_rect().y_range()).expand2(egui::vec2(CARD_MARGIN, 0.0));
    let back = egui::Rect::from_x_y_ranges(clip.x_range(), rect.y_range()).expand2(egui::vec2(0.0, gap));
    let v = ui.visuals();
    let fill = if selected {
        Some(v.selection.bg_fill)
    } else if lit || ui.rect_contains_pointer(back) || egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&response)) {
        Some(v.widgets.hovered.weak_bg_fill)
    } else {
        band.fill(v)
    };
    if let Some(fill) = fill {
        ui.painter().with_clip_rect(clip).rect_filled(back, 0.0, fill);
    }
    let layout = egui::Layout::left_to_right(egui::Align::Center);
    let mut row = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(layout));
    let inner = add(&mut row);
    (response, inner)
}

/// The rail of a tree's path (the navigator's active path) beside a row spanning `y`: a bar in
/// the accent at the card's left edge, across the row's height and half the spacing above and
/// below, so that the rails of rows one under the other join. Painted after the row, over its
/// background.
pub(crate) fn path_rail(ui: &egui::Ui, y: egui::Rangef) {
    let gap = ui.spacing().item_spacing.y / 2.0;
    let left = ui.max_rect().left() - CARD_MARGIN;
    let x = egui::Rangef::new(left, left + PATH_RAIL_WIDTH);
    let rail = egui::Rect::from_x_y_ranges(x, egui::Rangef::new(y.min - gap, y.max + gap));
    let clip = egui::Rect::from_x_y_ranges(x, ui.clip_rect().y_range());
    ui.painter().with_clip_rect(clip).rect_filled(rail, 0.0, ui.visuals().selection.stroke.color);
}

/// The width of [`path_rail`]'s bar.
const PATH_RAIL_WIDTH: f32 = 3.0;

/// What a tree's line shows before its own widgets: its [`tree_row`]'s height and marks, its
/// depth, its fold, its icon.
pub(crate) struct TreeLine<'a> {
    pub(crate) height: f32,
    pub(crate) selected: bool,
    pub(crate) lit: bool,
    pub(crate) band: Band,
    /// The indents before its fold.
    pub(crate) depth: usize,
    /// Its fold toggle; none: the room of one, so that the icons of a level line up.
    pub(crate) fold: Option<Fold>,
    pub(crate) icon: egui::Image<'a>,
}

/// A tree's line in its [`tree_row`]: its indents, its fold toggle (under `salt` in `folds`), its
/// icon, then what `trailing` lays at the right end, right to left (given whether the pointer is
/// over the line), and `label` in the room left, left to right. The row's response, and what
/// both gave.
pub(crate) fn tree_line<T, L>(
    ui: &mut egui::Ui,
    line: TreeLine<'_>,
    (salt, folds): (egui::Id, &mut FastSet<egui::Id>),
    trailing: impl FnOnce(&mut egui::Ui, bool) -> T,
    label: impl FnOnce(&mut egui::Ui) -> L,
) -> (egui::Response, (T, L)) {
    let TreeLine { height, selected, lit, band, depth, fold, icon } = line;
    let out = tree_row(ui, height, selected, lit, band, |ui| {
        let spacing = ui.spacing().item_spacing.x;
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space(ui.spacing().indent * depth as f32);
        match fold {
            Some(fold) => fold_toggle(ui, salt, fold, folds),
            None => fold_room(ui),
        }
        ui.spacing_mut().item_spacing.x = spacing;
        ui.add(icon);
        let over = ui.rect_contains_pointer(ui.max_rect());
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let trailing = trailing(ui, over);
            let label = ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), label).inner;
            (trailing, label)
        })
        .inner
    });
    if let Some(fold) = fold
        && !fold.open
    {
        drag_unfold(ui, &out.0, fold.key, folds);
    }
    out
}

/// A folded row (`response`, its fold `key` in `folds`) unfolds once something carried has stayed
/// [`DRAG_UNFOLD_DELAY`] over it (docs/ui/interface.md#navigator): what it holds is reached
/// without letting go. Not the row being dragged itself.
fn drag_unfold(ui: &egui::Ui, response: &egui::Response, key: egui::Id, folds: &mut FastSet<egui::Id>) {
    let ctx = ui.ctx();
    if !egui::DragAndDrop::has_any_payload(ctx) || !response.contains_pointer() || ctx.is_being_dragged(response.id) {
        return;
    }
    // The row hovered and since when, kept while it is hovered frame after frame.
    let memory = egui::Id::unique(DRAG_UNFOLD);
    let (now, pass) = (ctx.input(|i| i.time), ctx.cumulative_pass_nr());
    let since = match ctx.data(|d| d.get_temp::<Hovered>(memory)) {
        Some(Hovered { row, since, pass: last }) if row == response.id && last + 1 >= pass => since,
        _ => now,
    };
    let left = DRAG_UNFOLD_DELAY - (now - since);
    if left <= 0.0 {
        folds.insert(key);
        ctx.data_mut(|d| d.remove::<Hovered>(memory));
    } else {
        ctx.data_mut(|d| d.insert_temp(memory, Hovered { row: response.id, since, pass }));
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
    }
}

/// How long (s) something carried stays over a folded row before it unfolds ([`drag_unfold`]).
const DRAG_UNFOLD_DELAY: f64 = 0.7;

/// The key of the row a carried thing hovers and since when ([`drag_unfold`]).
const DRAG_UNFOLD: &str = "tree_drag_unfold";

/// The folded row something carried hovers ([`drag_unfold`]): since when (s), and the last pass it
/// was hovered in.
#[derive(Clone, Copy)]
struct Hovered {
    row: egui::Id,
    since: f64,
    pass: u64,
}

/// A check box's state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tick {
    No,
    Yes,
    /// Through something above it (a row above, ticked): egui's indeterminate mark.
    Covered,
}

/// The app's check box, egui's, without text, showing `tick`: its response (a click on it acts
/// as one on its row).
pub(crate) fn tick(ui: &mut egui::Ui, tick: Tick) -> egui::Response {
    let mut on = tick == Tick::Yes;
    ui.add(egui::Checkbox::without_text(&mut on).indeterminate(tick == Tick::Covered))
}

/// What follows the pointer while a navigator's row is dragged (docs/ui/interface.md#navigator):
/// its icon and name, how many go with it.
#[derive(Clone)]
struct RowGhost {
    icon: egui::ImageSource<'static>,
    name: String,
    count: usize,
}

/// The key of the row being dragged, in the context's memory: the row itself may scroll out of
/// the list, which then no longer draws it.
const ROW_GHOST: &str = "navigator_row_ghost";

/// A row was picked up: its translucent copy, `count` elements going with it, follows the pointer.
pub(crate) fn set_drag_ghost(ctx: &egui::Context, icon: egui::ImageSource<'static>, name: String, count: usize) {
    ctx.data_mut(|d| d.insert_temp(egui::Id::unique(ROW_GHOST), RowGhost { icon, name, count }));
}

/// The copy of the row being dragged under the pointer, over everything and never in the way of
/// what is under it; forgotten once nothing is dragged.
pub(crate) fn paint_drag_ghost(ctx: &egui::Context) {
    let key = egui::Id::unique(ROW_GHOST);
    if !egui::DragAndDrop::has_any_payload(ctx) {
        ctx.data_mut(|d| d.remove::<RowGhost>(key));
        return;
    }
    let (Some(ghost), Some(at)) = (ctx.data(|d| d.get_temp::<RowGhost>(key)), ctx.input(|i| i.pointer.latest_pos())) else { return };
    egui::Area::new(key).order(crate::kit::depth::TIPS).interactable(false).fixed_pos(at + egui::vec2(12.0, 10.0)).show(ctx, |ui| {
        ui.multiply_opacity(0.75);
        egui::Frame::popup(ui.style()).inner_margin(egui::Margin::symmetric(8, 3)).show(ui, |ui| {
            ui.set_max_width(240.0);
            ui.horizontal(|ui| {
                let ink = ui.visuals().text_color();
                ui.add(egui::Image::new(ghost.icon.clone()).fit_to_exact_size(egui::vec2(14.0, 14.0)).tint(ink));
                ui.add(egui::Label::new(egui::RichText::new(&ghost.name).color(ink)).selectable(false).truncate());
                if ghost.count > 1 {
                    ui.label(egui::RichText::new(format!("+{}", ghost.count - 1)).color(ui.visuals().weak_text_color()));
                }
            });
        });
    });
}

/// The list scrolled while something is carried near its top or bottom (docs/ui/interface.md#navigator):
/// called in the list's scroll area, `height` its rows' height. From a row's height inside its
/// edge, and beyond it over the card's width, it scrolls the faster the deeper the pointer, up to
/// [`DRAG_SCROLL_ROWS`] rows a second, until the list's end.
pub(crate) fn drag_scroll(ui: &egui::Ui, height: f32) {
    let ctx = ui.ctx();
    if !egui::DragAndDrop::has_any_payload(ctx) {
        return;
    }
    let Some(at) = ctx.input(|i| i.pointer.latest_pos()) else { return };
    let view = ui.clip_rect();
    if !view.x_range().expand(CARD_MARGIN).contains(at.x) {
        return;
    }
    // The content's height hidden above and below the view.
    let content = ui.max_rect();
    let (above, below) = (view.top() - content.top(), content.bottom() - view.bottom());
    // How deep into the band: 0 on its inner line, 1 a row past the edge.
    let depth = |d: f32| (d / (2.0 * height)).clamp(0.0, 1.0);
    let up = depth(view.top() + height - at.y);
    let down = depth(at.y - (view.bottom() - height));
    let way = if up > 0.0 && above > 0.5 {
        up
    } else if down > 0.0 && below > 0.5 {
        -down
    } else {
        return;
    };
    let dt = ctx.input(|i| i.stable_dt).min(0.1);
    ui.scroll_with_delta_animation(egui::vec2(0.0, way * DRAG_SCROLL_ROWS * height * dt), egui::style::ScrollAnimation::none());
    ctx.request_repaint();
}

/// The fastest a list scrolls under something carried to its edge ([`drag_scroll`]), in rows a
/// second.
const DRAG_SCROLL_ROWS: f32 = 20.0;

/// The temporary key of the body row whose name is edited in place, if any.
pub(crate) const RENAMING: &str = "navigator_renaming";

/// A navigator row's name edited in place, under the key `rename` (`renaming`: it is): a
/// double-click on the row (`response`), or F2 while it is the one thing selected (`alone`),
/// opens its field; `renamed`, the field's outcome, closes it and is given back.
pub(crate) fn start_rename(
    ui: &mut egui::Ui,
    response: &egui::Response,
    renaming: bool,
    alone: bool,
    rename: egui::Id,
    renamed: Option<Option<String>>,
) -> Option<Option<String>> {
    if renamed.is_some() {
        ui.data_mut(|d| d.remove::<egui::Id>(egui::Id::unique(RENAMING)));
    } else if !renaming {
        let f2 = alone && ui.memory(|m| m.focused().is_none()) && ui.input(|i| i.key_pressed(egui::Key::F2));
        if response.double_clicked() || f2 {
            ui.data_mut(|d| d.insert_temp(egui::Id::unique(RENAMING), rename));
        }
    }
    renamed
}

/// Where what is dragged over a row would go, marked on it: into it (the row framed), or beside
/// it in its level (a line above it, `true`, or under it, from `indent`). The 3D navigator's and
/// the sheets' alike.
pub(crate) fn drop_mark(ui: &egui::Ui, row: egui::Rect, beside: Option<bool>, indent: f32) {
    let stroke = egui::Stroke::new(1.5, ui.visuals().selection.stroke.color);
    match beside {
        Some(above) => {
            let y = if above { row.top() } else { row.bottom() };
            ui.painter().hline(row.left() + indent..=row.right(), y, stroke);
        }
        None => {
            ui.painter().rect_stroke(row.shrink(1.0), 3.0, stroke, egui::StrokeKind::Inside);
        }
    }
}
