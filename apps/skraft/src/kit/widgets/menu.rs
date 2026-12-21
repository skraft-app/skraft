//! The rows of the menus (docs/ui/interface.md#widgets).

use crate::commands::CommandView;
use crate::kit::icons;
use crate::kit::style::Tip;

/// Whether a command is shown in a menu as a check box (a display toggle).
pub fn is_toggle(v: &CommandView) -> bool {
    v.checked.is_some() && v.id.starts_with("view.")
}

/// A menu item: a check box for a toggle, else a button with its shortcut; no hover text but,
/// disabled, why when it is known (`CommandView::why_off`). `column` when the menu has check
/// boxes: the label after their column. True when clicked.
pub fn command_item(ui: &mut egui::Ui, v: &CommandView, column: bool) -> bool {
    let mut button = if is_toggle(v) {
        crate::kit::style::menu_item(&v.label, v.checked, column)
    } else {
        crate::kit::style::menu_item(&v.label, None, column).selected(v.checked == Some(true))
    };
    if let Some(s) = &v.shortcut {
        button = button.shortcut_text(s);
    }
    let mut r = ui.add_enabled(v.enabled, button);
    crate::kit::handles::publish_enabled(|| format!("menu:{}", v.id), r.rect, v.enabled);
    if let Some(why) = v.why_off() {
        r = r.tip_off(&why);
    }
    r.clicked()
}

/// An entry of a menu that is not a command's (a right click's on a row, a card's item): its
/// label, as [`command_item`] draws a command's — the menus' look in one place. Enabled or not,
/// published under a handle when it has one, its tip when it needs one; clicked?
pub(crate) struct MenuEntry {
    label: String,
    /// Its label laid out already (a name in two inks), in place of `label`.
    job: Option<egui::text::LayoutJob>,
    icon: Option<egui::ImageSource<'static>>,
    /// What it is for: a second line under its label, smaller and weak.
    about: Option<String>,
    shortcut: Option<String>,
    /// Lit as the one shown (the workspace open).
    selected: bool,
    enabled: bool,
    handle: Option<String>,
    tip: Option<String>,
    /// While disabled, why: beside it.
    off_tip: Option<String>,
}

impl MenuEntry {
    pub(crate) fn new(label: impl Into<String>) -> Self {
        MenuEntry {
            label: label.into(),
            job: None,
            icon: None,
            about: None,
            shortcut: None,
            selected: false,
            enabled: true,
            handle: None,
            tip: None,
            off_tip: None,
        }
    }

    /// Disabled when there is a reason, said beside it (« Dégrouper » refused by the model).
    pub(crate) fn refused(mut self, why: Option<String>) -> Self {
        self.enabled &= why.is_none();
        self.off_tip = why.as_deref().map(crate::kit::style::upper_first);
        self
    }

    /// An entry whose label is laid out already (the tree drop-up's names, their inks and
    /// their level's indent).
    pub(crate) fn job(job: egui::text::LayoutJob) -> Self {
        MenuEntry { job: Some(job), ..MenuEntry::new("") }
    }

    pub(crate) fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// An icon before its label (the view bar's views, as the ▾ menu's rows).
    pub(crate) fn icon(mut self, icon: egui::ImageSource<'static>) -> Self {
        self.icon = Some(icon);
        self
    }

    /// What it is for, a second line under its label, smaller and weak; its icon as high as
    /// both (the workspaces' menu).
    pub(crate) fn about(mut self, about: impl Into<String>) -> Self {
        self.about = Some(about.into());
        self
    }

    /// Lit as the one shown among its menu's (the workspace open).
    pub(crate) fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Its shortcut, at the row's right end.
    pub(crate) fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Its handle for the control protocol (`navigator:menu:rename`).
    pub(crate) fn handle(mut self, handle: impl Into<String>) -> Self {
        self.handle = Some(handle.into());
        self
    }

    pub(crate) fn tip(mut self, tip: impl Into<String>) -> Self {
        self.tip = Some(tip.into());
        self
    }

    /// Laid out in the menu `ui`: clicked?
    pub(crate) fn show(self, ui: &mut egui::Ui) -> bool {
        self.response(ui).clicked()
    }

    /// Laid out in the menu `ui`: its response (hovered, clicked).
    pub(crate) fn response(self, ui: &mut egui::Ui) -> egui::Response {
        let side = if self.about.is_some() { ABOUT_ICON } else { ICON };
        let image = |icon| egui::Image::new(icon).fit_to_exact_size(egui::Vec2::splat(side)).tint(ui.visuals().text_color());
        let job = match (self.job, &self.about) {
            (Some(job), _) => Some(job),
            (None, Some(about)) => Some(about_job(ui, &self.label, about)),
            (None, None) => None,
        };
        let mut button = match (job, self.icon) {
            (Some(job), Some(icon)) => egui::Button::new((image(icon), job)),
            (Some(job), None) => egui::Button::new(job),
            (None, Some(icon)) => egui::Button::new((image(icon), self.label)),
            (None, None) => crate::kit::style::menu_item(self.label, None, false),
        };
        if let Some(s) = self.shortcut {
            button = button.shortcut_text(s);
        }
        if self.about.is_some() {
            button = button.min_size(egui::vec2(0.0, ABOUT_HEIGHT));
        }
        let r = ui.add_enabled(self.enabled, button.selected(self.selected));
        if let Some(handle) = self.handle {
            crate::kit::handles::publish_enabled(|| handle, r.rect, self.enabled);
        }
        let r = match self.off_tip.filter(|_| !self.enabled) {
            Some(why) => r.tip_off(&why),
            None => r,
        };
        match self.tip {
            Some(tip) => r.tip(tip),
            None => r,
        }
    }
}

/// The side of a menu entry's icon; of one with a second line ([`MenuEntry::about`]).
const ICON: f32 = 16.0;
const ABOUT_ICON: f32 = 22.0;
/// The least height of an entry with a second line: room around its two lines, the rows apart.
const ABOUT_HEIGHT: f32 = 40.0;

/// A label over what it is for, smaller and weak ([`MenuEntry::about`]).
fn about_job(ui: &egui::Ui, label: &str, about: &str) -> egui::text::LayoutJob {
    let body = egui::TextStyle::Body.resolve(ui.style());
    let small = egui::FontId::proportional(body.size - 2.0);
    let mut job = egui::text::LayoutJob::default();
    job.append(label, 0.0, egui::TextFormat::simple(body.clone(), ui.visuals().text_color()));
    job.append("\n", 0.0, egui::TextFormat::simple(body, ui.visuals().text_color()));
    job.append(about, 0.0, egui::TextFormat::simple(small, ui.visuals().weak_text_color()));
    job
}

/// A menu at a point of the view rather than under a button (OCL's tree drop-up, a body
/// node's menu): its `pivot` corner on `at`, kept inside `view`, in the menus' frame and
/// style, above the view's other floating cards, its rows as wide as it, a `title` over them if it has one (a caption, at the rows'
/// margin), each row on one line. Its response tells a press elsewhere, which the caller takes to close it.
pub(crate) fn drop_up<R>(
    ctx: &egui::Context,
    id: &'static str,
    (view, at, pivot): (egui::Rect, egui::Pos2, egui::Align2),
    title: Option<&str>,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> DropUp<R> {
    let shown =
        egui::Area::new(egui::Id::unique(id)).fixed_pos(at).pivot(pivot).constrain_to(view).order(crate::kit::depth::TRANSIENT).show(
            ctx,
            |ui| {
                crate::kit::style::menu(ui.style_mut());
                // Its rows on one line each, the menu as wide as the longest.
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Extend);
                egui::Frame::menu(ui.style())
                    .show(ui, |ui| {
                        if let Some(title) = title {
                            let pad = ui.spacing().button_padding;
                            ui.horizontal(|ui| {
                                ui.add_space(pad.x);
                                ui.label(crate::kit::style::caption(title));
                            });
                            ui.add_space(pad.y);
                        }
                        ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT), add).inner
                    })
                    .inner
            },
        );
    // Above the cards the view floats (the quick tools'), however long these have been shown.
    ctx.move_to_top(shown.response.layer_id);
    let rect = shown.response.rect;
    let pressed_off = ctx.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| !rect.contains(p)));
    DropUp { inner: shown.inner, pressed_off }
}

/// What [`drop_up`] gives back.
pub(crate) struct DropUp<R> {
    pub(crate) inner: R,
    /// A press off it this frame.
    pub(crate) pressed_off: bool,
}

/// A row of a menu listing commands to pin (the ribbon's groups, the view bar's and the quick
/// tools' ▾).
pub(crate) struct PinItem<'a> {
    pub(crate) id: &'static str,
    pub(crate) icon: Option<egui::ImageSource<'static>>,
    pub(crate) label: &'a str,
    pub(crate) shortcut: Option<&'a str>,
    pub(crate) enabled: bool,
    /// A toggle's state, or whether a tool is the active one.
    pub(crate) checked: Option<bool>,
    pub(crate) pinned: bool,
    /// A click on the row runs it (not a row whose menu is its button's).
    pub(crate) runs: bool,
    /// It starts a section: a line above it.
    pub(crate) separated: bool,
    /// What it does, said in the note's stead while it is hovered.
    pub(crate) about: Option<String>,
    /// While disabled, where it acts: said after `about`.
    pub(crate) off_tip: Option<&'a str>,
}

impl<'a> PinItem<'a> {
    /// A command's row, as the command shows now.
    pub(crate) fn command(c: &'a CommandView, pinned: bool) -> PinItem<'a> {
        PinItem {
            id: c.id,
            icon: icons::command(c.id),
            label: &c.label,
            shortcut: c.shortcut.as_deref(),
            enabled: c.enabled,
            checked: c.checked,
            pinned,
            runs: true,
            separated: false,
            about: crate::commands::about(c.id),
            off_tip: None,
        }
    }
}

/// A pin menu's texts: the pin's tip (its row pinned or not) and the note under the rows.
pub(crate) struct PinTexts {
    pub(crate) tip: fn(bool) -> String,
    pub(crate) note: fn() -> String,
}

/// How a pin menu opens and shows its rows.
pub(crate) struct PinMenu {
    pub(crate) id: egui::Id,
    /// Where it opens from its button (egui's default: below).
    pub(crate) align: Option<egui::RectAlign>,
    /// A column of check boxes every row keeps, each toggle's state in it (the View menu's), in
    /// place of lighting the checked rows.
    pub(crate) checks: bool,
    pub(crate) texts: PinTexts,
}

/// What was done in a pin menu: a row run (the menu then closes), a pin clicked (it stays open).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PinEvent {
    Run(&'static str),
    Pin(&'static str),
}

/// A pin menu opened by `response`: every row with its pin, then the note. Its rows are built
/// only while it is open.
pub(crate) fn pin_menu<'a>(response: &egui::Response, menu: &PinMenu, items: impl FnOnce() -> Vec<PinItem<'a>>) -> Option<PinEvent> {
    let mut popup = egui::Popup::menu(response)
        .id(menu.id)
        .style(crate::kit::style::menu)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside);
    if let Some(align) = menu.align {
        popup = popup.align(align);
    }
    popup.show(|ui| pin_list(ui, &items(), menu.checks, &menu.texts)).and_then(|r| r.inner)
}

/// A pin menu's content, in a menu opened otherwise (a submenu).
pub(crate) fn pin_list(ui: &mut egui::Ui, items: &[PinItem], checks: bool, texts: &PinTexts) -> Option<PinEvent> {
    let mut event = None;
    // The rows one width, the widest one's as drawn the frame before (a menu's first frame is
    // a sizing pass, not shown), at least `PIN_ROW_WIDTH`: the pins in one column.
    let key = ui.scope_id().with("pin_row_width");
    let width = ui.ctx().data(|d| d.get_temp::<f32>(key)).unwrap_or(PIN_ROW_WIDTH).max(PIN_ROW_WIDTH);
    let mut widest = PIN_ROW_WIDTH;
    // The row hovered says what it does in the note's place (disabled, where it acts), not in
    // a tip over the next rows.
    let mut said: Option<String> = None;
    for item in items {
        if item.separated {
            ui.separator();
        }
        let (run, pin) = pin_row(ui, item, checks, texts, width);
        widest = widest.max(run.rect.width());
        if run.contains_pointer() {
            let off = item.off_tip.filter(|_| !item.enabled);
            said = match (&item.about, off) {
                (Some(a), Some(o)) => Some(format!("{a}\n{o}")),
                (a, o) => a.clone().or(o.map(str::to_owned)),
            };
        }
        if run.clicked() && item.runs {
            event = Some(PinEvent::Run(item.id));
            ui.close();
        }
        if pin {
            event = Some(PinEvent::Pin(item.id));
        }
    }
    ui.ctx().data_mut(|d| d.insert_temp(key, widest));
    // The note wraps within the rows' width: the rows set the menu's, never the note.
    let width = ui.min_rect().width();
    ui.separator();
    ui.set_max_width(width);
    // As tall as the longest it may say: a menu opened upwards hangs from its foot, and would
    // jump as the rows are hovered.
    let tallest = items
        .iter()
        .flat_map(|i| [i.about.clone(), i.about.as_ref().zip(i.off_tip).map(|(a, o)| format!("{a}\n{o}"))])
        .flatten()
        .chain([(texts.note)()])
        .map(|text| {
            let text = egui::WidgetText::from(crate::kit::style::caption(text));
            text.into_galley(ui, Some(egui::TextWrapMode::Wrap), width, egui::TextStyle::Small).size().y
        })
        .fold(0.0, f32::max);
    let note = said.unwrap_or_else(texts.note);
    ui.allocate_ui_with_layout(egui::vec2(width, tallest), egui::Layout::top_down(egui::Align::Min), |ui| {
        ui.set_min_height(tallest);
        ui.add(egui::Label::new(crate::kit::style::caption(note)).wrap());
    });
    // The whole list, pins and note included, for an image framing the menu.
    crate::kit::handles::publish(|| "pin_menu".into(), ui.min_rect());
    event
}

/// Right click on a pinned button: its menu, « Retirer de… » (the pin's tip when pinned), then
/// `more`, the bar's own items, after a separator. True when it was chosen.
pub(crate) fn unpin_menu(response: &egui::Response, texts: &PinTexts, more: Option<&mut dyn FnMut(&mut egui::Ui)>) -> bool {
    let mut unpin = false;
    egui::Popup::context_menu(response).style(crate::kit::style::menu).show(|ui| {
        // Its label in the check boxes' column the bar's items may have.
        let column = more.is_some();
        unpin = ui.add(crate::kit::style::menu_item((texts.tip)(true), None, column)).clicked();
        if let Some(more) = more {
            ui.separator();
            more(ui);
        }
    });
    unpin
}

/// The least width of a pin row's button, the same in every pin menu; a menu's rows all take
/// the widest one's, so that the pins line up in a column.
const PIN_ROW_WIDTH: f32 = 240.0;

/// A row and its pin, side by side: the row's response (no tip: it would say its label again),
/// and whether the pin was clicked.
fn pin_row(ui: &mut egui::Ui, row: &PinItem, checks: bool, texts: &PinTexts, width: f32) -> (egui::Response, bool) {
    ui.horizontal(|ui| {
        let ink = ui.visuals().text_color();
        let image = row.icon.clone().map(|icon| egui::Image::new(icon).fit_to_exact_size(egui::vec2(16.0, 16.0)).tint(ink));
        let check = crate::kit::style::menu_check(row.checked.filter(|_| checks));
        let button = match (checks, image) {
            (true, Some(image)) => egui::Button::new((check, image, row.label)),
            (true, None) => egui::Button::new((check, row.label)),
            (false, Some(image)) => egui::Button::image_and_text(image, row.label),
            (false, None) => egui::Button::new(row.label),
        };
        // Lit when checked, but a check box tells a toggle's state.
        let selected = !checks && row.checked == Some(true);
        // Always a shortcut, if empty: it pushes the label to the left (else centred).
        let button = button.selected(selected).min_size(egui::vec2(width, 22.0)).shortcut_text(row.shortcut.unwrap_or(""));
        let run = ui.add_enabled(row.enabled, button);
        crate::kit::handles::publish_enabled(|| format!("pin_menu:{}", row.id), run.rect, row.enabled);
        // Pinned: a filled pin in the accent; unpinned: a faint outline.
        let (icon, tint) = if row.pinned {
            (icons::PIN_FILLED, ui.visuals().selection.stroke.color)
        } else {
            (icons::PIN, ui.visuals().weak_text_color().gamma_multiply(0.55))
        };
        let pin = egui::Button::image(egui::Image::new(icon).fit_to_exact_size(egui::vec2(14.0, 14.0)).tint(tint)).frame(false);
        let pin = ui.add(pin).tip((texts.tip)(row.pinned)).clicked();
        (run, pin)
    })
    .inner
}

/// A section's title in a list of commands (the command palette, the Raccourcis tab): a menu's
/// name, or the shortcut a search typed, in small capitals, dimmed. Where it went.
pub(crate) fn command_header(ui: &mut egui::Ui, title: &str) -> egui::Rect {
    let mut font = egui::TextStyle::Small.resolve(ui.style());
    font.size = font.size.max(11.0);
    let weak = ui.visuals().weak_text_color();
    let height = ui.fonts_mut(|f| f.row_height(&font));
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), height + 8.0), egui::Sense::hover());
    crate::kit::style::caps_title(ui.painter(), egui::pos2(rect.left() + COMMAND_PAD, rect.bottom() - height - 2.0), title, font, weak);
    rect
}

/// A command row's height, its margins, its icon's side (points).
const COMMAND_ROW: f32 = 30.0;
const COMMAND_PAD: f32 = 8.0;
const COMMAND_ICON: f32 = 16.0;

/// A row of a list of commands, as wide as the list (the command palette, the Raccourcis tab):
/// an icon's column if it has one, the command's label, truncated, on the left; at the right its
/// shortcut dimmed, or what the screen draws there. Filled when hovered; **chosen** (the row
/// Enter runs: the palette's, moved by the arrows), filled in the selection's colour, its texts
/// in its ink; **waiting** (for the key typed: the Raccourcis tab's), half that fill, its texts
/// their own, so that the lit key caps in the selection's ink still read. Inert (a key that
/// cannot be changed), neither clicked nor filled.
pub(crate) struct CommandRow<'a> {
    label: &'a str,
    /// An icon's column, kept when the command has none so that the labels line up.
    icon: Option<Option<egui::ImageSource<'static>>>,
    shortcut: Option<&'a str>,
    chosen: bool,
    waiting: bool,
    inert: bool,
    handle: Option<String>,
}

impl<'a> CommandRow<'a> {
    pub(crate) fn new(label: &'a str) -> Self {
        CommandRow { label, icon: None, shortcut: None, chosen: false, waiting: false, inert: false, handle: None }
    }

    /// An icon before its label, in a column kept when it is none.
    pub(crate) fn icon(mut self, icon: Option<egui::ImageSource<'static>>) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Its shortcut, dimmed at the right end.
    pub(crate) fn shortcut(mut self, shortcut: Option<&'a str>) -> Self {
        self.shortcut = shortcut;
        self
    }

    pub(crate) fn chosen(mut self, chosen: bool) -> Self {
        self.chosen = chosen;
        self
    }

    pub(crate) fn waiting(mut self, waiting: bool) -> Self {
        self.waiting = waiting;
        self
    }

    /// Neither clicked nor filled when hovered: hovered for its tip only.
    pub(crate) fn inert(mut self, inert: bool) -> Self {
        self.inert = inert;
        self
    }

    /// Its handle for the control protocol (`prefs.shortcut:<command>`).
    pub(crate) fn handle(mut self, handle: impl Into<String>) -> Self {
        self.handle = Some(handle.into());
        self
    }

    /// Laid out in `ui`: its response (the pointing hand over it unless inert).
    pub(crate) fn show(self, ui: &mut egui::Ui) -> egui::Response {
        self.show_with(ui, |_, _, right, _| right)
    }

    /// [`Self::show`], with `right` drawing what goes at the row's right end after its shortcut,
    /// from right to left: given the row's response, the x it may end at and its middle's y,
    /// the x the label must stop at.
    pub(crate) fn show_with(
        self,
        ui: &mut egui::Ui,
        right: impl FnOnce(&mut egui::Ui, &egui::Response, f32, f32) -> f32,
    ) -> egui::Response {
        let sense = if self.inert { egui::Sense::hover() } else { egui::Sense::click() };
        let (rect, r) = ui.allocate_exact_size(egui::vec2(ui.available_width(), COMMAND_ROW), sense);
        if let Some(handle) = self.handle {
            crate::kit::handles::publish(|| handle, rect);
        }
        let visuals = ui.visuals().clone();
        let fill = if self.chosen {
            Some(visuals.selection.bg_fill)
        } else if self.waiting {
            Some(visuals.selection.bg_fill.gamma_multiply(0.5))
        } else if r.hovered() && !self.inert {
            Some(visuals.widgets.hovered.weak_bg_fill)
        } else {
            None
        };
        if let Some(fill) = fill {
            ui.painter().rect_filled(rect, visuals.widgets.hovered.corner_radius, fill);
        }
        let ink = if self.chosen { visuals.selection.stroke.color } else { visuals.text_color() };
        let weak = if self.chosen { ink } else { visuals.weak_text_color() };
        let font = egui::TextStyle::Body.resolve(ui.style());
        let y = rect.center().y;
        let mut end = rect.right() - COMMAND_PAD;
        if let Some(s) = self.shortcut {
            let g = ui.painter().layout_no_wrap(s.to_owned(), font.clone(), weak);
            end -= g.size().x;
            ui.painter().galley(egui::pos2(end, y - g.size().y / 2.0), g, weak);
            end -= 2.0 * COMMAND_PAD;
        }
        let end = right(ui, &r, end, y);
        let mut left = rect.left() + COMMAND_PAD;
        if let Some(icon) = self.icon {
            if let Some(icon) = icon {
                let at = egui::Rect::from_center_size(egui::pos2(left + COMMAND_ICON / 2.0, y), egui::Vec2::splat(COMMAND_ICON));
                egui::Image::new(icon).tint(weak).paint_at(ui, at);
            }
            left += COMMAND_ICON + COMMAND_PAD;
        }
        let label =
            egui::WidgetText::from(self.label).color(ink).into_galley(ui, Some(egui::TextWrapMode::Truncate), (end - left).max(0.0), font);
        ui.painter().galley(egui::pos2(left, y - label.size().y / 2.0), label, ink);
        if self.inert { r } else { r.on_hover_cursor(egui::CursorIcon::PointingHand) }
    }
}
