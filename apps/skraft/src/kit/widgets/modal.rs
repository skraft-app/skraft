//! A modal box's frame (docs/ui/interface.md#modal-boxes): its title's band, its body, its foot;
//! where it stands, and the keys and clicks that answer it.

use crate::kit::style;

/// A form's box's content width (points): an action's settings, « Empreindre »'s clearances.
pub(crate) const FORM_WIDTH: f32 = 540.0;
/// The room around what a modal box's band and foot hold, the same on every side (points).
const MARGIN: i8 = 16;
/// The room around its body, the same on every side (points).
const BODY: i8 = 24;
/// The padding of a modal box's buttons (points).
const BUTTON_PADDING: egui::Vec2 = egui::vec2(14.0, 5.0);
/// The room above a row of tabs, what they rise above it: their tops are [`MARGIN`] under what
/// is above (points).
const TABS_TOP: f32 = 3.0;
/// The room under a message, above the foot's line (points).
const MESSAGE: f32 = 6.0;
/// The height of a row of tabs with tools at its end ([`ModalParts::tabs_with`]): its tools'
/// button with room above and under it (points).
const TABS_TOOLS_HEIGHT: f32 = 28.0;
/// The height of what is under the body until it has been drawn once (points).
const FOOT: f32 = 60.0;

/// The backdrop's darkness once faded in (egui's), and how long it takes (seconds).
const BACKDROP_ALPHA: u8 = 100;
const BACKDROP_FADE: f64 = 0.15;

/// How far the backdrop of the box `id` has faded in, 0 to 1: from the first frame it is shown
/// again (not shown the frame before), a repaint asked until it has.
fn backdrop_in(ctx: &egui::Context, id: egui::Id) -> f32 {
    let (now, frame) = (ctx.input(|i| i.time), ctx.cumulative_frame_nr());
    let key = id.with("backdrop_in");
    let start = match ctx.data(|d| d.get_temp::<(f64, u64)>(key)) {
        Some((start, last)) if frame.saturating_sub(last) <= 1 => start,
        _ => now,
    };
    ctx.data_mut(|d| d.insert_temp(key, (start, frame)));
    let t = ((now - start) / BACKDROP_FADE).clamp(0.0, 1.0) as f32;
    if t < 1.0 {
        ctx.request_repaint();
    }
    t
}

/// What every modal box stands on: `area`, shown at once, no fade in (a form fading in shows its
/// fields' frames late), over the backdrop, which alone fades in.
fn over_backdrop(
    ctx: &egui::Context,
    id: egui::Id,
    area: egui::Area,
    frame: egui::Frame,
    add: impl FnOnce(&mut egui::Ui),
) -> egui::ModalResponse<()> {
    let backdrop = egui::Color32::from_black_alpha((f32::from(BACKDROP_ALPHA) * backdrop_in(ctx, id)).round() as u8);
    egui::Modal::new(id).area(area.fade_in(false)).backdrop_color(backdrop).frame(frame).show(ctx, |ui| {
        // Shown for the first time: laid out where it is not yet (its handles not kept).
        if ui.is_sizing_pass() {
            crate::kit::handles::unsettled();
        }
        add(ui);
    })
}

/// A modal list to pick from (the command palette): a window's frame and no band nor foot,
/// `width` wide, its frame included, or less in a narrow window, its top `top` points under the
/// screen's. A click beside it cancels, as a question's ([`ModalShown::cancelled`]).
pub(crate) fn modal_list(ctx: &egui::Context, id: egui::Id, width: f32, top: f32, add: impl FnOnce(&mut egui::Ui)) -> ModalShown {
    let area = egui::Modal::default_area(id).anchor(egui::Align2::CENTER_TOP, egui::vec2(0.0, top));
    let frame = egui::Frame::window(&ctx.global_style());
    let margin = frame.total_margin().sum().x;
    let width = style::fit_width(ctx, width - margin, &frame);
    let shown = over_backdrop(ctx, id, area, frame, |ui| {
        ui.set_width(width);
        add(ui);
    });
    ModalShown { shown, form: false }
}

/// One of the app's modal boxes: a **form**, to be filled in — its top stays where it is as its
/// height changes, and a click beside it does nothing, what was typed would be lost — or a
/// **question** (a confirmation, a progress), centred, a click beside it cancelling.
pub(crate) struct ModalBox {
    id: egui::Id,
    width: f32,
    title: egui::RichText,
    form: bool,
}

impl ModalBox {
    /// A form under `id`, its content `width` wide, or less in a narrow window.
    pub(crate) fn form(id: egui::Id, width: f32, title: impl Into<egui::RichText>) -> Self {
        ModalBox { id, width, title: title.into(), form: true }
    }

    /// A question under `id`, its content `width` wide, or less in a narrow window.
    pub(crate) fn question(id: egui::Id, width: f32, title: impl Into<egui::RichText>) -> Self {
        ModalBox { form: false, ..ModalBox::form(id, width, title) }
    }

    /// Draws the box: `add` draws its parts, in order ([`ModalParts`]).
    pub(crate) fn show(self, ctx: &egui::Context, add: impl FnOnce(&mut ModalParts)) -> ModalShown {
        let ModalBox { id, width, title, form } = self;
        let frame = egui::Frame::popup(&ctx.global_style()).inner_margin(0);
        let sides = frame.inner_margin(egui::Margin::symmetric(MARGIN, 0));
        let width = style::fit_width(ctx, width, &sides);
        let (area, room) = style::modal_place(ctx, id, form);
        let room = room - frame.total_margin().sum().y;
        let shown = over_backdrop(ctx, id, area, frame, |ui| {
            ui.set_width(width + 2.0 * f32::from(MARGIN));
            // The parts touch; each one's content keeps the app's spacing.
            let spacing = std::mem::take(&mut ui.spacing_mut().item_spacing);
            ui.spacing_mut().button_padding = BUTTON_PADDING;
            let top = ui.cursor().top();
            let mut parts = ModalParts { ui, id, title: Some(title), edge: None, under_body: None, spacing, width, top, room };
            add(&mut parts);
            parts.plain_head();
            parts.close_head();
            parts.keep_under();
        });
        // The box shown, whichever: one at a time (the user guide's images frame it).
        crate::kit::handles::publish(|| "modal".into(), shown.response.rect);
        ModalShown { shown, form }
    }
}

/// The parts of a [`ModalBox`] being drawn, from its top: [`head`](Self::head) when its band
/// holds more than the title, [`command`](Self::command) if a setting commands the body, [`tabs`](Self::tabs) if any, [`body`](Self::body),
/// [`message`](Self::message) if what is typed may be wrong, then [`foot`](Self::foot).
pub(crate) struct ModalParts<'u> {
    ui: &'u mut egui::Ui,
    id: egui::Id,
    /// The title, until its band is drawn.
    title: Option<egui::RichText>,
    /// The band's bottom, until the line under it is drawn: the tabs' own, if any.
    edge: Option<f32>,
    /// The body's bottom, once drawn.
    under_body: Option<f32>,
    spacing: egui::Vec2,
    width: f32,
    /// The box's top, and how high it may be.
    top: f32,
    room: f32,
}

impl ModalParts<'_> {
    /// The title's band, on the windows' title bars' ground: `tools` at its right end, right to
    /// left.
    pub(crate) fn head(&mut self, tools: impl FnOnce(&mut egui::Ui)) {
        let Some(title) = self.title.take() else { return };
        let (spacing, width) = (self.spacing, self.width);
        let radius = self.ui.visuals().menu_corner_radius;
        let band = egui::Frame::new()
            .fill(style::window_title_frame(self.ui.ctx()).fill)
            .corner_radius(egui::CornerRadius { sw: 0, se: 0, ..radius })
            .inner_margin(egui::Margin::same(MARGIN))
            .show(self.ui, |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing = spacing;
                let row = egui::vec2(width, ui.text_style_height(&egui::TextStyle::Heading).max(ui.spacing().interact_size.y));
                // The tools first: a long title is cut before them.
                ui.allocate_ui_with_layout(row, egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.scope(|ui| {
                        style::buttons_on_band(ui);
                        tools(ui);
                    });
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.add(egui::Label::new(title.heading()).truncate());
                    });
                });
            });
        self.edge = Some(band.response.rect.bottom());
    }

    /// What commands the whole body (a cutting diagram's type), on the band under the title: as
    /// much room above it as under it, to the tabs' tops.
    pub(crate) fn command(&mut self, add: impl FnOnce(&mut egui::Ui)) {
        self.plain_head();
        let (spacing, width) = (self.spacing, self.width);
        let band = egui::Frame::new()
            .fill(style::window_title_frame(self.ui.ctx()).fill)
            .inner_margin(egui::Margin { top: 0, ..egui::Margin::same(MARGIN) })
            .show(self.ui, |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing = spacing;
                add(ui);
            });
        self.edge = Some(band.response.rect.bottom());
    }

    /// The band with the title alone, unless it is drawn.
    fn plain_head(&mut self) {
        self.head(|_| {});
    }

    /// The line under the band, unless tabs end it.
    fn close_head(&mut self) {
        if let Some(y) = self.edge.take() {
            self.line(y);
        }
    }

    /// A row of tabs ending the band, the Preferences' ([`TabStrip`](super::TabStrip)):
    /// the one clicked, other than the one `shown`. Those `wrong`, holding
    /// what cannot be read, have the warning sign. Each is published as `handle(index)`.
    pub(crate) fn tabs(&mut self, labels: &[String], shown: usize, wrong: &[bool], handle: impl Fn(usize) -> String) -> Option<usize> {
        self.plain_head();
        self.edge = None;
        let ids: Vec<egui::Id> = (0..labels.len()).map(|k| self.id.with(("tab", k))).collect();
        let handles: Vec<String> = (0..labels.len()).map(handle).collect();
        let handles: Vec<&str> = handles.iter().map(String::as_str).collect();
        // One for each: the room of its mark is kept.
        let marked: Vec<bool> = (0..labels.len()).map(|k| wrong.get(k) == Some(&true)).collect();
        self.ui.add_space(TABS_TOP);
        let inset = egui::Margin { top: TABS_TOP as i8, ..egui::Margin::ZERO };
        let width = self.width + 2.0 * f32::from(MARGIN);
        super::TabStrip::new(labels, &ids, Some(shown)).width(width).inset(inset).handles(&handles).marked(&marked).show(self.ui)
    }

    /// What the tabs depend on, between the band and them, on the body's ground (a material's
    /// name, look and category): not scrolled.
    pub(crate) fn intro<R>(&mut self, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
        self.plain_head();
        self.close_head();
        let (spacing, width) = (self.spacing, self.body_width());
        let sides = egui::Margin { bottom: MARGIN, ..egui::Margin::same(BODY) };
        egui::Frame::new()
            .inner_margin(sides)
            .show(self.ui, |ui| {
                ui.set_width(width);
                ui.spacing_mut().item_spacing = spacing;
                add(ui)
            })
            .inner
    }

    /// A row of tabs from the left, `tools` at its right end, over what the tabs hold (their
    /// presets), between the [`intro`](Self::intro) and the body: otherwise as [`tabs`](Self::tabs).
    pub(crate) fn tabs_with(
        &mut self,
        labels: &[String],
        shown: usize,
        wrong: &[bool],
        handle: impl Fn(usize) -> String,
        tools: impl FnOnce(&mut egui::Ui),
    ) -> Option<usize> {
        self.plain_head();
        self.edge = None;
        let ids: Vec<egui::Id> = (0..labels.len()).map(|k| self.id.with(("tabs_with", k))).collect();
        let handles: Vec<String> = (0..labels.len()).map(handle).collect();
        let handles: Vec<&str> = handles.iter().map(String::as_str).collect();
        let marked: Vec<bool> = (0..labels.len()).map(|k| wrong.get(k) == Some(&true)).collect();
        self.ui.add_space(TABS_TOP);
        let inset = egui::Margin { top: TABS_TOP as i8, ..egui::Margin::ZERO };
        let width = self.width + 2.0 * f32::from(MARGIN);
        let spacing = self.spacing;
        super::TabStrip::new(labels, &ids, Some(shown))
            .width(width)
            .align(super::TabsAlign::Left)
            .ground(super::TabsGround::Clear)
            // Its presets' button as high as in a title's band.
            .height(TABS_TOOLS_HEIGHT)
            .inset(inset)
            .handles(&handles)
            .marked(&marked)
            .tools(f32::from(MARGIN), move |ui| {
                ui.spacing_mut().item_spacing = spacing;
                tools(ui)
            })
            .show(self.ui)
    }

    /// The body: as high as its content, scrolled when the screen has no room for it between
    /// the band and the foot.
    pub(crate) fn body<R>(&mut self, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
        self.plain_head();
        self.close_head();
        let foot = self.ui.data(|d| d.get_temp::<f32>(self.under_id())).unwrap_or(FOOT);
        let height = (self.room - (self.ui.cursor().top() - self.top) - foot).max(0.0);
        let (spacing, width) = (self.spacing, self.body_width());
        let r = egui::ScrollArea::vertical()
            .id_salt(self.id.with("body"))
            .auto_shrink([false, true])
            .max_height(height)
            // The area's own room, from where the box stood, would keep it from growing.
            .min_scrolled_height(height)
            .scroll_source(crate::kit::touch::scroll(self.ui.ctx()))
            .show(self.ui, |ui| {
                egui::Frame::new()
                    .inner_margin(egui::Margin::same(BODY))
                    .show(ui, |ui| {
                        ui.set_width(width);
                        ui.spacing_mut().item_spacing = spacing;
                        add(ui)
                    })
                    .inner
            })
            .inner;
        self.under_body = Some(self.ui.cursor().top());
        r
    }

    /// What is wrong in the body, if anything: a small line in the error colour above the foot,
    /// in sight whatever the body's scroll, its place kept so that the box does not jump.
    pub(crate) fn message(&mut self, text: Option<&str>) {
        let height = self.ui.text_style_height(&egui::TextStyle::Small);
        let (spacing, width) = (self.spacing, self.body_width());
        let sides = egui::Margin { bottom: MESSAGE as i8, ..egui::Margin::symmetric(BODY, 0) };
        egui::Frame::new().inner_margin(sides).show(self.ui, |ui| {
            ui.spacing_mut().item_spacing = spacing;
            let row = egui::vec2(width, height);
            ui.allocate_ui_with_layout(row, egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.set_min_size(row);
                if let Some(text) = text {
                    ui.add(egui::Label::new(egui::RichText::new(text).small().color(ui.visuals().error_fg_color)).truncate());
                }
            });
        });
    }

    /// The foot, under a line: a row of buttons, the ones closing the box against its right
    /// edge ([`confirm_buttons`](super::confirm_buttons)).
    pub(crate) fn foot<R>(&mut self, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
        let (spacing, width) = (self.spacing, self.width);
        let foot = egui::Frame::new().inner_margin(egui::Margin::same(MARGIN)).show(self.ui, |ui| {
            ui.set_width(width);
            ui.spacing_mut().item_spacing = spacing;
            ui.horizontal(add).inner
        });
        self.line(foot.response.rect.top());
        foot.inner
    }

    /// The body's content's width, between its wider margins.
    fn body_width(&self) -> f32 {
        self.width - 2.0 * f32::from(BODY - MARGIN)
    }

    /// Keeps the height of what is under the body (the message, the foot), its room the next
    /// time it is drawn.
    fn keep_under(&mut self) {
        if let Some(body) = self.under_body {
            let (id, height) = (self.under_id(), self.ui.cursor().top() - body);
            self.ui.data_mut(|d| d.insert_temp(id, height));
        }
    }

    fn under_id(&self) -> egui::Id {
        self.id.with("under_body")
    }

    /// A line across the box at `y`.
    fn line(&self, y: f32) {
        let x = self.ui.min_rect().x_range();
        self.ui.painter().hline(x, y, self.ui.visuals().widgets.noninteractive.bg_stroke);
    }
}

/// A [`ModalBox`] or a [`modal_list`] as shown this frame: whether the user answers it other than
/// by its buttons.
pub(crate) struct ModalShown {
    shown: egui::ModalResponse<()>,
    form: bool,
}

impl ModalShown {
    /// Where the box is.
    pub(crate) fn rect(&self) -> egui::Rect {
        self.shown.response.rect
    }

    /// Esc, on the box above the others, no menu of it open; on a question, a click beside it too.
    pub(crate) fn cancelled(&self) -> bool {
        if !self.form {
            return self.shown.should_close();
        }
        let ctx = &self.shown.response.ctx;
        self.shown.response.should_close() || (self.above() && ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape)))
    }

    /// Enter, on the box above the others, no menu of it open: typed in a field too, but not
    /// on a button or a list holding the focus, which it presses.
    pub(crate) fn entered(&self) -> bool {
        let ctx = &self.shown.response.ctx;
        let pressing = ctx.memory(|m| m.focused().is_some()) && !ctx.text_edit_focused();
        // Typed in a text of several lines, Enter starts a new one.
        let lines =
            ctx.memory(|m| m.focused()).is_some_and(|f| ctx.data(|d| d.get_temp::<bool>(f.with(super::field::MULTILINE))).unwrap_or(false));
        self.above() && !pressing && !lines && ctx.input(|i| i.key_pressed(egui::Key::Enter))
    }

    fn above(&self) -> bool {
        self.shown.is_top_modal && !self.shown.any_popup_open
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: egui::Vec2 = egui::vec2(1200.0, 800.0);

    /// One frame on `SCREEN`, a box of `rows` rows of 30 points: its rectangle, what it answers
    /// (cancelled, entered).
    fn frame(ctx: &egui::Context, form: bool, rows: usize, text: &mut String, events: Vec<egui::Event>) -> (egui::Rect, bool, bool) {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN)), events, ..Default::default() };
        let mut out = None;
        ctx.run_ui(input, |ui| {
            let id = egui::Id::unique("test_modal");
            let b = if form { ModalBox::form(id, 300.0, "Title") } else { ModalBox::question(id, 300.0, "Title") };
            let shown = b.show(ui.ctx(), |m| {
                m.body(|ui| {
                    ui.add(egui::TextEdit::singleline(text).id(field()));
                    for _ in 0..rows {
                        ui.allocate_space(egui::vec2(10.0, 30.0));
                    }
                });
                m.message(Some("wrong"));
                m.foot(|ui| ui.label("foot"));
            });
            out = Some((shown.shown.response.rect, shown.cancelled(), shown.entered()));
        })
        .textures_delta
        .clear();
        out.unwrap()
    }

    fn field() -> egui::Id {
        egui::Id::unique("test_modal_field")
    }

    /// The box's rectangle once settled.
    fn settled(ctx: &egui::Context, form: bool, rows: usize) -> egui::Rect {
        for _ in 0..4 {
            frame(ctx, form, rows, &mut String::new(), Vec::new());
        }
        frame(ctx, form, rows, &mut String::new(), Vec::new()).0
    }

    fn key(key: egui::Key) -> egui::Event {
        egui::Event::Key { key, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }
    }

    #[test]
    fn a_form_keeps_its_top_and_a_question_its_middle() {
        let ctx = egui::Context::default();
        let (small, tall) = (settled(&ctx, true, 2), settled(&ctx, true, 8));
        assert!(tall.height() > small.height() + 100.0, "{small:?} {tall:?}");
        assert!((small.top() - tall.top()).abs() < 1.0, "{small:?} {tall:?}");
        let ctx = egui::Context::default();
        let (small, tall) = (settled(&ctx, false, 2), settled(&ctx, false, 8));
        assert!((small.center().y - tall.center().y).abs() < 1.5, "{small:?} {tall:?}");
    }

    #[test]
    fn a_box_taller_than_the_screen_stays_within_it() {
        for form in [true, false] {
            let r = settled(&egui::Context::default(), form, 60);
            assert!(r.top() >= 0.0 && r.bottom() <= SCREEN.y && r.height() > 500.0, "{form}: {r:?}");
        }
    }

    #[test]
    fn a_click_beside_cancels_a_question_not_a_form() {
        for form in [true, false] {
            let ctx = egui::Context::default();
            settled(&ctx, form, 2);
            let pos = egui::pos2(5.0, 5.0);
            let button =
                |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
            let text = &mut String::new();
            frame(&ctx, form, 2, text, vec![egui::Event::PointerMoved(pos)]);
            let down = frame(&ctx, form, 2, text, vec![button(true)]).1;
            let up = frame(&ctx, form, 2, text, vec![button(false)]).1;
            assert_eq!(down || up, !form);
            assert!(frame(&ctx, form, 2, text, vec![key(egui::Key::Escape)]).1, "Esc cancels both");
        }
    }

    #[test]
    fn a_click_beside_a_list_cancels_it_not_one_on_it() {
        let ctx = egui::Context::default();
        let frame = |events: Vec<egui::Event>| {
            let input =
                egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN)), events, ..Default::default() };
            let mut out = None;
            ctx.run_ui(input, |ui| {
                let shown = modal_list(ui.ctx(), egui::Id::unique("test_list"), 300.0, 90.0, |ui| {
                    ui.allocate_space(egui::vec2(10.0, 200.0));
                });
                out = Some((shown.rect(), shown.cancelled()));
            })
            .textures_delta
            .clear();
            out.unwrap()
        };
        for _ in 0..4 {
            frame(Vec::new());
        }
        let rect = frame(Vec::new()).0;
        assert!((rect.top() - 90.0).abs() < 1.0, "{rect:?}");
        let click = |pos| {
            let button =
                |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
            frame(vec![egui::Event::PointerMoved(pos)]);
            frame(vec![button(true)]).1 || frame(vec![button(false)]).1
        };
        assert!(!click(rect.center()));
        assert!(click(egui::pos2(5.0, 5.0)));
    }

    #[test]
    fn enter_in_a_field_runs_a_form() {
        let ctx = egui::Context::default();
        settled(&ctx, true, 2);
        ctx.memory_mut(|m| m.request_focus(field()));
        let text = &mut String::new();
        assert!(!frame(&ctx, true, 2, text, Vec::new()).2);
        assert!(ctx.text_edit_focused());
        assert!(frame(&ctx, true, 2, text, vec![key(egui::Key::Enter)]).2);
    }
}
