//! The start page (docs/ui/file-tabs.md#start-page), shown when no document is: the app's
//! mark, its name and what it is, the buttons starting a document, the recent files, over a
//! drafting grid. Its colours are the theme's. The recent files are looked at here too, for
//! the File menu as well ([`Recent`]).

use std::collections::HashMap;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::mpsc;
#[cfg(not(target_arch = "wasm32"))]
use std::time::{Duration, Instant};

use skraft_i18n::t;
use skraft_theme::Theme;
use web_time::SystemTime;

use crate::commands::{self, Action};
use crate::docs::file_name;
use crate::kit::icons;
use crate::kit::style::Tip;
use crate::kit::widgets::{IconButton, LabelButton};
use crate::system::community::{Community, Data};
use crate::system::dates::{self, days};
#[cfg(not(target_arch = "wasm32"))]
use crate::system::images::{Decoder, Size};

/// The app's mark, its tile as wide (as in the title bar): the icon's tile fills 824 of its
/// 1024 units, the icon is drawn larger.
pub(crate) const MARK: f32 = 72.0;
pub(crate) const MARK_TILE: f32 = 824.0 / 1024.0;
const TITLE_SIZE: f32 = 30.0;
const TAGLINE_SIZE: f32 = 15.0;
const BUTTON_HEIGHT: f32 = 40.0;
const BUTTON_GAP: f32 = 10.0;
/// The room kept on each side when the buttons do not fit on one line and stack (a narrow
/// window, a phone), and the most a stacked button spans.
const STACK_MARGIN: f32 = 16.0;
const STACK_WIDTH: f32 = 320.0;

/// The recent files' cards: at most this wide all together, four on a line (two when that
/// would make them narrower than `CARD_MIN`), their picture's height this share of their
/// width (the pictures' proportions), their text under it this high.
const CARDS_WIDTH: f32 = 920.0;
const CARD_MIN: f32 = 150.0;
const CARD_GAP: f32 = 16.0;
const CARD_PICTURE: f32 = 124.0 / 220.0;
const CARD_TEXT: f32 = 52.0;
const CARD_RADIUS: u8 = 8;
/// The news' cards: this high, their picture this much wider than high.
const NEWS_HEIGHT: f32 = 104.0;
const NEWS_PICTURE: f32 = 1.6;
/// The pictures are decoded this large (the files' are 480 × 270).
#[cfg(not(target_arch = "wasm32"))]
const PICTURE_SIDE: u32 = 480;
/// The button taking a missing file's card off the list, this square, this far in from the
/// card's top right corner.
const FORGET_SIDE: f32 = 22.0;
const FORGET_INSET: f32 = 6.0;
/// A missing file's card is drawn this opaque (its × is not).
const MISSING_OPACITY: f32 = 0.5;
/// The recent files are looked at again at most this often.
#[cfg(not(target_arch = "wasm32"))]
const CHECK_EVERY: Duration = Duration::from_secs(2);

/// The drafting grid: a line every `GRID_STEP` points, every `GRID_MAJOR`th stronger, in the
/// accent's colour; it fades out from a little above the page's middle towards its edges
/// (`GRID_FADE`: the fade's start and end, in the ellipse's radii, these `GRID_RADII` of the
/// page).
const GRID_STEP: f32 = 24.0;
const GRID_MAJOR: i32 = 5;
const GRID_ALPHA: (f32, f32) = (0.06, 0.12);
const GRID_FADE: (f32, f32) = (0.3, 1.0);
const GRID_RADII: egui::Vec2 = egui::vec2(0.6, 0.7);
const GRID_MIDDLE: f32 = 0.42;

/// The recent files as last looked at (docs/ui/file-tabs.md#start-page): whether each one is
/// still there, when it changed, the picture of its model, read from its file
/// (docs/io/file-format.md). Looked at off the interface's thread, a file on a volume that does
/// not answer (a network share) stalling nothing; again every [`CHECK_EVERY`] at most, and at
/// once when the list has a file not looked at yet. A picture is read again when its file
/// changes, decoded off the thread too.
#[derive(Default)]
pub(crate) struct Recent {
    seen: HashMap<String, Seen>,
    #[cfg(not(target_arch = "wasm32"))]
    decoder: Decoder,
    /// The look under way, and when the last one started.
    #[cfg(not(target_arch = "wasm32"))]
    looking: Option<mpsc::Receiver<Vec<Looked>>>,
    #[cfg(not(target_arch = "wasm32"))]
    looked: Option<Instant>,
}

/// A recent file as last looked at: when it changed (none: it is not there, or cannot be read),
/// its picture once decoded. A file not looked at yet has none.
struct Seen {
    modified: Option<SystemTime>,
    texture: Option<egui::TextureHandle>,
}

/// What a look found of a file: when it changed, and its picture when that changed.
#[cfg(not(target_arch = "wasm32"))]
struct Looked {
    path: String,
    modified: Option<SystemTime>,
    changed: bool,
    picture: Option<Vec<u8>>,
}

impl Recent {
    /// Is `path` known to be missing (looked at, not found)? A file not looked at yet is not.
    pub(crate) fn missing(&self, path: &str) -> bool {
        self.seen.get(path).is_some_and(|s| s.modified.is_none())
    }

    /// Takes in what the last look found and the pictures decoded, then starts the next look
    /// at `recent` when it is time; every frame, the start page shown or not (the File menu).
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn watch(&mut self, ctx: &egui::Context, recent: &[String]) {
        for (key, image) in self.decoder.take(ctx) {
            if let (Some(seen), Some(image)) = (self.seen.get_mut(&key), image) {
                let color = egui::ColorImage::from_rgba_unmultiplied([image.size[0] as usize, image.size[1] as usize], &image.rgba);
                seen.texture = Some(ctx.load_texture(format!("start:{key}"), color, egui::TextureOptions::LINEAR));
            }
        }
        self.seen.retain(|path, _| recent.contains(path));
        if let Some(looking) = &self.looking {
            match looking.try_recv() {
                Ok(found) => {
                    self.looking = None;
                    for f in found.into_iter().filter(|f| f.changed && recent.contains(&f.path)) {
                        let texture = self.seen.remove(&f.path).and_then(|s| s.texture).filter(|_| f.picture.is_some());
                        if let Some(png) = f.picture {
                            self.decoder.ask(ctx, f.path.clone(), png.into(), Size::Fit(PICTURE_SIDE));
                        }
                        self.seen.insert(f.path, Seen { modified: f.modified, texture });
                    }
                }
                Err(mpsc::TryRecvError::Empty) => return,
                Err(mpsc::TryRecvError::Disconnected) => self.looking = None,
            }
        }
        let all_seen = recent.iter().all(|p| self.seen.contains_key(p));
        if recent.is_empty() || all_seen && self.looked.is_some_and(|t| t.elapsed() < CHECK_EVERY) {
            return;
        }
        let known: Vec<(String, Option<Option<SystemTime>>)> =
            recent.iter().map(|p| (p.clone(), self.seen.get(p).map(|s| s.modified))).collect();
        let (sender, receiver) = mpsc::channel();
        let wake = ctx.clone();
        std::thread::spawn(move || {
            let _ = sender.send(look(known));
            wake.request_repaint();
        });
        self.looking = Some(receiver);
        self.looked = Some(Instant::now());
    }
}

/// Looks at each file of `known` (with when it changed as last seen, none: never seen): when it
/// changed, and its picture when that differs.
#[cfg(not(target_arch = "wasm32"))]
fn look(known: Vec<(String, Option<Option<SystemTime>>)>) -> Vec<Looked> {
    known
        .into_iter()
        .map(|(path, before)| {
            let modified = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
            let changed = before != Some(modified);
            let picture = (changed && modified.is_some())
                .then(|| std::fs::File::open(&path).ok().and_then(|f| skraft_model::Document::file_thumbnail(std::io::BufReader::new(f))))
                .flatten();
            Looked { path, modified, changed, picture }
        })
        .collect()
}

/// The page in `ui`, `recent` the recent files (the web keeps none), as last looked at in
/// `looked` ([`Recent::watch`]); then the community's news, when any was read
/// (docs/ui/community.md).
pub(crate) fn show(
    ui: &mut egui::Ui,
    theme: &Theme,
    recent: &[String],
    looked: &Recent,
    community: (Option<&Data>, &mut Community),
    actions: &mut Vec<Action>,
) {
    grid(ui, ui.max_rect());
    let recent = &recent[..recent.len().min(commands::RECENT_FILES)];
    egui::ScrollArea::vertical().auto_shrink(false).scroll_source(crate::kit::touch::scroll(ui.ctx())).show(ui, |ui| {
        ui.vertical_centered(|ui| {
            ui.add_space((ui.available_height() * 0.18).max(24.0));
            let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(MARK), egui::Sense::hover());
            egui::Image::new(icons::APP).paint_at(ui, egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(MARK / MARK_TILE)));
            ui.add_space(14.0);
            ui.label(egui::RichText::new(t!("start.title")).font(crate::kit::style::semibold(TITLE_SIZE)));
            ui.add_space(2.0);
            ui.label(egui::RichText::new(t!("start.tagline")).size(TAGLINE_SIZE).weak());
            ui.add_space(28.0);
            buttons(ui, actions);
            // Each section only when it has something: the recent files (desktop), the news.
            let files = !cfg!(target_arch = "wasm32") && !recent.is_empty();
            if files {
                ui.add_space(48.0);
                cards(ui, theme, recent, looked, actions);
            }
            if let (Some(data), pictures) = community
                && !data.news.is_empty()
            {
                ui.add_space(if files { 40.0 } else { 48.0 });
                news(ui, theme, data, pictures);
            }
            ui.add_space(24.0);
        })
    });
}

/// The recent files as cards: the picture of each one's model on the view's ground (the app's
/// mark, faint, for a file without one), its name and when it last changed; a click opens it.
/// A missing file's card is dimmed and opens nothing; its × takes it off the list.
fn cards(ui: &mut egui::Ui, theme: &Theme, recent: &[String], looked: &Recent, actions: &mut Vec<Action>) {
    let (width, columns, card_w) = card_grid(ui);
    let picture_h = (card_w * CARD_PICTURE).round();
    let card_h = picture_h + CARD_TEXT;
    let rows = recent.len().div_ceil(columns);
    let heading = 26.0;
    let height = heading + rows as f32 * card_h + (rows - 1) as f32 * CARD_GAP;
    let (area, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let v = ui.visuals().clone();
    let weak = v.weak_text_color();
    let painter = ui.painter();
    section_title(painter, area.min, &t!("start.recent"), weak);
    let view = crate::kit::style::color(theme.ui.view);
    let today = days(SystemTime::now());
    for (k, path) in recent.iter().enumerate() {
        let (row, column) = (k / columns, k % columns);
        let min = area.min + egui::vec2(column as f32 * (card_w + CARD_GAP), heading + row as f32 * (card_h + CARD_GAP));
        let rect = egui::Rect::from_min_size(min, egui::vec2(card_w, card_h));
        let missing = looked.missing(path);
        let mut card = ui.new_child(egui::UiBuilder::new().max_rect(rect).id_salt(k));
        if missing {
            card.multiply_opacity(MISSING_OPACITY);
        }
        let handle = format!("start:recent:{k}");
        let sense = if missing { egui::Sense::hover() } else { egui::Sense::click() };
        let r = card.interact(rect, ui.scope_id().with(&handle), sense);
        crate::kit::handles::publish(|| handle.clone(), rect);
        let name = file_name(path);
        let name = name.strip_suffix(&format!(".{}", crate::system::file::EXTENSION)).unwrap_or(name);
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, !missing, name));
        let lit = !missing && (r.hovered() || r.has_focus() || r.is_pointer_button_down_on());
        let painter = card.painter();
        card_ground(painter, rect, lit, &v);
        let picture = egui::Rect::from_min_size(rect.min, egui::vec2(card_w, picture_h));
        let top = egui::CornerRadius { nw: CARD_RADIUS, ne: CARD_RADIUS, sw: 0, se: 0 };
        painter.rect_filled(picture, top, view);
        let border = v.widgets.noninteractive.bg_stroke;
        painter.hline(picture.x_range(), picture.bottom(), border);
        let seen = looked.seen.get(path);
        match seen.and_then(|s| s.texture.as_ref()) {
            Some(texture) => {
                let size = texture.resolution_vec2();
                let fit = (picture.width() / size.x).min(picture.height() / size.y);
                let shown = egui::Rect::from_center_size(picture.center(), size * fit);
                let uv = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
                painter.image(texture.id(), shown, uv, egui::Color32::WHITE);
            }
            None => faint_mark(&card, picture),
        }
        card_outline(card.painter(), rect, lit, &v);
        let painter = card.painter();
        let text_w = card_w - 24.0;
        let mut job = egui::text::LayoutJob::single_section(
            name.to_owned(),
            egui::TextFormat::simple(crate::kit::style::semibold(13.0), v.text_color()),
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width(text_w);
        let name = painter.layout_job(job);
        let text_top = picture.bottom() + 9.0;
        painter.galley(egui::pos2(rect.left() + 12.0, text_top), name, v.text_color());
        let when = match seen.map(|s| s.modified) {
            None => String::new(),
            Some(None) => t!("start.missing"),
            Some(Some(t)) => day_label(days(t), today),
        };
        let when = painter.layout_no_wrap(when, egui::FontId::proportional(12.0), weak);
        painter.galley(egui::pos2(rect.left() + 12.0, text_top + 20.0), when, weak);
        let id = commands::COMMANDS.iter().find(|c| commands::recent_slot(c.id) == Some(k)).map(|c| c.id);
        if let (true, Some(id)) = (r.tip(path).clicked(), id) {
            actions.push(Action::Command(id));
        }
        if missing {
            let at = egui::pos2(rect.right() - FORGET_INSET - FORGET_SIDE, rect.top() + FORGET_INSET);
            let forget = egui::Rect::from_min_size(at, egui::Vec2::splat(FORGET_SIDE));
            let handle = format!("start:recent:{k}:forget");
            crate::kit::handles::publish(|| handle.clone(), forget);
            let x = IconButton::new(icons::CLOSE, FORGET_SIDE, 12.0).ink(v.text_color()).show_at(ui, forget, ui.scope_id().with(&handle));
            if x.tip(t!("start.forget_tip")).clicked() {
                actions.push(Action::ForgetRecent(k));
            }
        }
    }
}

/// The cards' room: as wide as the page lets them (`CARDS_WIDTH` at most), their columns and
/// one's width: four on a line, two when that would make them narrower than `CARD_MIN`. The
/// news' cards are two of these wide.
fn card_grid(ui: &egui::Ui) -> (f32, usize, f32) {
    let width = (ui.available_width() - 2.0 * STACK_MARGIN).min(CARDS_WIDTH);
    let columns = if (width - CARD_GAP * 3.0) / 4.0 < CARD_MIN { 2 } else { 4 };
    (width, columns, (width - CARD_GAP * (columns - 1) as f32) / columns as f32)
}

/// A section's title over its cards.
fn section_title(painter: &egui::Painter, at: egui::Pos2, text: &str, ink: egui::Color32) -> egui::Rect {
    crate::kit::style::caps_title(painter, at, text, crate::kit::style::semibold(12.0), ink)
}

/// A card's ground: ringed in the accent outside when `lit` (hovered, focused, pressed).
fn card_ground(painter: &egui::Painter, rect: egui::Rect, lit: bool, v: &egui::Visuals) {
    if lit {
        painter.rect_stroke(rect.expand(1.0), CARD_RADIUS + 1, egui::Stroke::new(2.0, v.selection.bg_fill), egui::StrokeKind::Outside);
    }
    painter.rect_filled(rect, CARD_RADIUS, v.extreme_bg_color);
}

/// A card's outline, over its picture: the accent's when `lit`.
fn card_outline(painter: &egui::Painter, rect: egui::Rect, lit: bool, v: &egui::Visuals) {
    let stroke = if lit { egui::Stroke::new(1.0, v.selection.stroke.color) } else { v.widgets.noninteractive.bg_stroke };
    painter.rect_stroke(rect, CARD_RADIUS, stroke, egui::StrokeKind::Inside);
}

/// The app's mark, faint, in a card's picture without one.
fn faint_mark(ui: &egui::Ui, picture: egui::Rect) {
    let mark = egui::Rect::from_center_size(picture.center(), egui::Vec2::splat(36.0 / MARK_TILE));
    egui::Image::new(icons::APP).tint(egui::Color32::from_white_alpha(70)).paint_at(ui, mark);
}

/// A day (counted from 1970-01-01) under a card's title: « Aujourd'hui », « Hier », else its
/// date.
fn day_label(day: i64, today: i64) -> String {
    match today - day {
        0 => t!("start.today"),
        1 => t!("start.yesterday"),
        _ => dates::format(day),
    }
}

/// The news' cards: as many as a line of recent files has pairs, each two of them wide, its
/// picture on the left (cut to its place, the view's ground until it is read), its title, the
/// day it was published under it as the recent files', a line or two of its summary; a click
/// opens it. « Toutes les actualités » at the title's right end.
fn news(ui: &mut egui::Ui, theme: &Theme, data: &Data, community: &mut Community) {
    let (width, columns, card_w) = card_grid(ui);
    let columns = columns / 2;
    let card_w = 2.0 * card_w + CARD_GAP;
    let picture_w = (NEWS_HEIGHT * NEWS_PICTURE).round();
    let heading = 26.0;
    let (area, _) = ui.allocate_exact_size(egui::vec2(width, heading + NEWS_HEIGHT), egui::Sense::hover());
    let v = ui.visuals().clone();
    let weak = v.weak_text_color();
    let title = section_title(ui.painter(), area.min, &t!("start.news"), weak);
    let row = egui::Rect::from_x_y_ranges(area.x_range(), title.y_range());
    ui.scope_builder(egui::UiBuilder::new().max_rect(row).layout(egui::Layout::right_to_left(egui::Align::Center)), |ui| {
        let r = crate::kit::widgets::link(ui, &t!("start.all_news"), &data.all_news(), 12.0, false);
        crate::kit::handles::publish(|| "start:news:all".to_owned(), r.rect);
    });
    let view = crate::kit::style::color(theme.ui.view);
    let today = days(SystemTime::now());
    for (k, n) in data.news.iter().take(columns).enumerate() {
        let min = area.min + egui::vec2(k as f32 * (card_w + CARD_GAP), heading);
        let rect = egui::Rect::from_min_size(min, egui::vec2(card_w, NEWS_HEIGHT));
        let handle = format!("start:news:{k}");
        let r = ui.interact(rect, ui.scope_id().with(&handle), egui::Sense::click());
        crate::kit::handles::publish(|| handle.clone(), rect);
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, &n.title));
        let lit = r.hovered() || r.has_focus() || r.is_pointer_button_down_on();
        card_ground(ui.painter(), rect, lit, &v);
        let picture = egui::Rect::from_min_size(rect.min, egui::vec2(picture_w, NEWS_HEIGHT));
        let left = egui::CornerRadius { nw: CARD_RADIUS, sw: CARD_RADIUS, ne: 0, se: 0 };
        match n.image.as_deref().and_then(|i| community.picture(i)) {
            Some(texture) => {
                let uv = cover(picture.size(), texture.resolution_vec2());
                egui::Image::new((texture.id(), picture.size())).uv(uv).corner_radius(left).paint_at(ui, picture);
            }
            None => {
                ui.painter().rect_filled(picture, left, view);
                faint_mark(ui, picture);
            }
        }
        let painter = ui.painter();
        painter.vline(picture.right(), picture.y_range(), v.widgets.noninteractive.bg_stroke);
        card_outline(painter, rect, lit, &v);
        let x = picture.right() + 14.0;
        let text_w = rect.right() - 14.0 - x;
        let mut y = rect.top() + 12.0;
        let title = lines(painter, &n.title, crate::kit::style::semibold(13.0), v.text_color(), text_w, 2);
        y += title.size().y + 2.0;
        painter.galley(egui::pos2(x, rect.top() + 12.0), title, v.text_color());
        if let Some(day) = dates::parse_iso(&n.date) {
            let published = painter.layout_no_wrap(day_label(day, today), egui::FontId::proportional(12.0), weak);
            painter.galley(egui::pos2(x, y), published, weak);
        }
        y += 22.0;
        let room = ((rect.bottom() - 10.0 - y) / 16.0).floor() as usize;
        if !n.summary.is_empty() && room > 0 {
            let summary = lines(painter, &n.summary, egui::FontId::proportional(12.0), weak, text_w, room.min(2));
            painter.galley(egui::pos2(x, y), summary, weak);
        }
        if r.tip(&n.title).clicked() {
            crate::system::open::url(ui.ctx(), n.url.clone());
        }
    }
}

/// `text` laid out on `rows` lines of `width` at most, an ellipsis ending what does not fit.
fn lines(
    painter: &egui::Painter,
    text: &str,
    font: egui::FontId,
    ink: egui::Color32,
    width: f32,
    rows: usize,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::single_section(text.to_owned(), egui::TextFormat::simple(font, ink));
    job.wrap = egui::text::TextWrapping { max_width: width, max_rows: rows, break_anywhere: false, overflow_character: Some('…') };
    painter.layout_job(job)
}

/// The part of a picture `size` that covers a place `place` (cut to its proportions, centred),
/// as texture coordinates.
fn cover(place: egui::Vec2, size: egui::Vec2) -> egui::Rect {
    let (sx, sy) = (place.x / size.x, place.y / size.y);
    if sx > sy {
        let h = sy / sx;
        egui::Rect::from_min_max(egui::pos2(0.0, 0.5 - h / 2.0), egui::pos2(1.0, 0.5 + h / 2.0))
    } else {
        let w = sx / sy;
        egui::Rect::from_min_max(egui::pos2(0.5 - w / 2.0, 0.0), egui::pos2(0.5 + w / 2.0, 1.0))
    }
}

/// New, Open and Import, the first standing out: on one line, or stacked when the line does
/// not fit.
fn buttons(ui: &mut egui::Ui, actions: &mut Vec<Action>) {
    let buttons = [
        ("file.new", LabelButton::new(ui, icons::ADD, t!("start.new"), true)),
        ("file.open", LabelButton::new(ui, icons::OPEN, t!("start.open"), false)),
        ("file.import", LabelButton::new(ui, icons::IMPORT, t!("start.import"), false)),
    ];
    let gaps = BUTTON_GAP * (buttons.len() - 1) as f32;
    let line = buttons.iter().map(|(_, b)| b.width()).sum::<f32>() + gaps;
    let room = ui.available_width() - 2.0 * STACK_MARGIN;
    let stacked = line > room;
    let size = if stacked {
        egui::vec2(room.min(STACK_WIDTH), BUTTON_HEIGHT * buttons.len() as f32 + gaps)
    } else {
        egui::vec2(line, BUTTON_HEIGHT)
    };
    let (area, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let mut at = area.min;
    for (id, button) in buttons {
        let width = if stacked { area.width() } else { button.width() };
        let rect = egui::Rect::from_min_size(at, egui::vec2(width, BUTTON_HEIGHT));
        if button.show_at(ui, rect, &format!("start:{id}")).clicked() {
            actions.push(Action::Command(id));
        }
        if stacked {
            at.y += BUTTON_HEIGHT + BUTTON_GAP;
        } else {
            at.x += width + BUTTON_GAP;
        }
    }
}

/// The drafting grid over `rect`, as one mesh: each line cut at the grid's steps, its pieces'
/// ends taking the fade's alpha.
pub(crate) fn grid(ui: &egui::Ui, rect: egui::Rect) {
    let accent = ui.visuals().selection.stroke.color;
    let middle = egui::pos2(rect.center().x, rect.top() + rect.height() * GRID_MIDDLE);
    let radii = rect.size() * GRID_RADII;
    let fade = |p: egui::Pos2| {
        let d = ((p - middle) / radii).length();
        1.0 - ((d - GRID_FADE.0) / (GRID_FADE.1 - GRID_FADE.0)).clamp(0.0, 1.0)
    };
    // The lines through the page's centre, every step either side.
    let origin = rect.center().round();
    let span = |from: f32, to: f32, at: f32| ((from - at) / GRID_STEP).ceil() as i32..=((to - at) / GRID_STEP).floor() as i32;
    let mut mesh = egui::Mesh::default();
    for vertical in [true, false] {
        let (lines, along) = if vertical {
            (span(rect.left(), rect.right(), origin.x), rect.y_range())
        } else {
            (span(rect.top(), rect.bottom(), origin.y), rect.x_range())
        };
        for i in lines {
            let alpha = if i % GRID_MAJOR == 0 { GRID_ALPHA.1 } else { GRID_ALPHA.0 };
            let across = if vertical { origin.x } else { origin.y } + i as f32 * GRID_STEP;
            let point = |t: f32| if vertical { egui::pos2(across, t) } else { egui::pos2(t, across) };
            let mut t = along.min;
            while t < along.max {
                let next = (t + GRID_STEP).min(along.max);
                let (a, b) = (point(t), point(next));
                let (fa, fb) = (fade(a), fade(b));
                if fa > 0.0 || fb > 0.0 {
                    let thick = if vertical { egui::vec2(1.0, 0.0) } else { egui::vec2(0.0, 1.0) };
                    let base = mesh.vertices.len() as u32;
                    for (p, f) in [(a, fa), (b, fb), (b + thick, fb), (a + thick, fa)] {
                        mesh.colored_vertex(p, accent.gamma_multiply(alpha * f));
                    }
                    mesh.add_triangle(base, base + 1, base + 2);
                    mesh.add_triangle(base, base + 2, base + 3);
                }
                t = next;
            }
        }
    }
    ui.painter().add(mesh);
}
