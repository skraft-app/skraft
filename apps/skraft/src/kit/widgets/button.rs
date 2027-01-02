//! The buttons of the interface (docs/ui/interface.md#widgets).

use crate::kit::icons;
use crate::kit::style::Tip;

/// A frameless button's corner radius.
pub const VEIL_RADIUS: f32 = 5.0;

/// A frameless button's background: a veil of the text's colour when hovered, darker when
/// pressed — seen on any ground, in either theme. None at rest.
pub fn veil(ui: &egui::Ui, resp: &egui::Response) -> Option<egui::Color32> {
    veil_of(ui.visuals().text_color(), resp)
}

/// A frameless area of a bar laid out by hand, `size` (the title bar's mark and name, its
/// search): a [`veil`] when hovered or pressed if `sense` clicks, painted under what is drawn in
/// it after.
pub(crate) fn veiled_area(ui: &mut egui::Ui, size: egui::Vec2, sense: egui::Sense) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(size, sense);
    if sense.senses_click()
        && let Some(fill) = veil(ui, &r)
    {
        ui.painter().rect_filled(rect, VEIL_RADIUS, fill);
    }
    r
}

/// A [`veil`] of `ink`.
fn veil_of(ink: egui::Color32, resp: &egui::Response) -> Option<egui::Color32> {
    let alpha = if resp.is_pointer_button_down_on() {
        0.22
    } else if resp.hovered() {
        0.12
    } else {
        return None;
    };
    Some(ink.gamma_multiply(alpha))
}

/// A text's underline in `ink`, under `rect`: a link hovered ([`link`], a donor's name in the
/// support box).
pub(crate) fn underline(painter: &egui::Painter, rect: egui::Rect, ink: egui::Color32) {
    painter.hline(rect.x_range(), rect.bottom() - 1.0, egui::Stroke::new(1.0, ink));
}

/// A link opening `url` in the browser, `size` points high: in the links' colour, or the weak
/// text's when `weak` (an action offered beside the main ones); the pointing hand and an
/// underline in its colour when hovered. ` ↗` ends it: it leaves the app.
pub(crate) fn link(ui: &mut egui::Ui, text: &str, url: &str, size: f32, weak: bool) -> egui::Response {
    let color = if weak { ui.visuals().weak_text_color() } else { ui.visuals().hyperlink_color };
    let label =
        egui::Label::new(egui::RichText::new(format!("{text}  ↗")).size(size).color(color)).sense(egui::Sense::click()).selectable(false);
    let r = ui.add(label).on_hover_cursor(egui::CursorIcon::PointingHand);
    if r.hovered() || r.has_focus() {
        underline(ui.painter(), r.rect, color);
    }
    if r.clicked() {
        crate::system::open::url(ui.ctx(), url.to_owned());
    }
    r
}

/// Which of a modal box's [`confirm_buttons`] was clicked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Confirm {
    Ok,
    Cancel,
}

/// The buttons closing a modal box, from the right edge of the row they end: `ok`, filled with
/// the selection's colour and clickable while `enabled`, then `cancel`. Tab reaches `cancel`
/// first, as it reads left to right. Published as `<handle>.ok` and `<handle>.cancel`. Enter
/// and Esc stay the box's to answer.
pub(crate) fn confirm_buttons(ui: &mut egui::Ui, handle: &str, ok: String, enabled: bool, cancel: String) -> Option<Confirm> {
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let ok_button = || TextButton::new(ok.as_str()).lit(true);
        // Tab follows the order widgets are added in: `ok`'s place is kept, measured in an
        // invisible (so unfocusable) child, and `ok` put there after `cancel`.
        let size = ok_button().show(&mut ui.new_child(egui::UiBuilder::new().invisible())).rect.size();
        let (place, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        let cancel = TextButton::new(cancel).show(ui);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(place));
        let ok = ok_button().enabled(enabled).show(&mut child);
        crate::kit::handles::publish_enabled(|| format!("{handle}.ok"), ok.rect, enabled);
        crate::kit::handles::publish(|| format!("{handle}.cancel"), cancel.rect);
        if ok.clicked() {
            Some(Confirm::Ok)
        } else if cancel.clicked() {
            Some(Confirm::Cancel)
        } else {
            None
        }
    })
    .inner
}

/// A [`LabelButton`]'s side margins, its icon's width and the room between icon and label.
const LABEL_PAD: f32 = 18.0;
const LABEL_ICON: f32 = 16.0;
const LABEL_GAP: f32 = 8.0;
const LABEL_TEXT: f32 = 14.0;

/// A large button, an icon before its label (the start page's). The main one is filled and
/// outlined with the selection's colours, as [`confirm_buttons`]' ok; the others are framed as
/// a field. Hovered, pressed or focused, outlined in the accent, as every widget. Measured
/// first ([`LabelButton::width`]), then drawn where its caller lays it out.
pub(crate) struct LabelButton {
    icon: egui::ImageSource<'static>,
    label: std::sync::Arc<egui::Galley>,
    main: bool,
}

impl LabelButton {
    pub(crate) fn new(ui: &egui::Ui, icon: egui::ImageSource<'static>, label: String, main: bool) -> Self {
        let font = if main { crate::kit::style::semibold(LABEL_TEXT) } else { egui::FontId::proportional(LABEL_TEXT) };
        let label = ui.painter().layout_no_wrap(label, font, egui::Color32::PLACEHOLDER);
        LabelButton { icon, label, main }
    }

    /// Its width at rest: its margins, its icon and its label.
    pub(crate) fn width(&self) -> f32 {
        2.0 * LABEL_PAD + LABEL_ICON + LABEL_GAP + self.label.size().x
    }

    /// Drawn in `rect` (wider than [`width`](Self::width): its content centred), published as
    /// `handle`.
    pub(crate) fn show_at(self, ui: &mut egui::Ui, rect: egui::Rect, handle: &str) -> egui::Response {
        let r = ui.interact(rect, ui.scope_id().with(("label_button", handle)), egui::Sense::click());
        crate::kit::handles::publish(|| handle.to_owned(), rect);
        let text = self.label.text().to_owned();
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &text));
        let v = ui.visuals();
        let pressed = r.is_pointer_button_down_on();
        let (mut fill, mut stroke) =
            if self.main { (v.selection.bg_fill, v.selection.stroke) } else { (v.extreme_bg_color, v.widgets.noninteractive.bg_stroke) };
        if r.hovered() || pressed || r.has_focus() {
            stroke.color = v.widgets.hovered.bg_stroke.color;
        }
        if pressed {
            if self.main {
                stroke.width += 1.0;
            } else {
                fill = v.widgets.active.weak_bg_fill;
            }
        }
        let ink = v.text_color();
        ui.painter().rect(rect, v.window_corner_radius, fill, stroke, egui::StrokeKind::Inside);
        let size = self.label.size();
        let left = rect.center().x - (LABEL_ICON + LABEL_GAP + size.x) / 2.0;
        let icon = egui::Rect::from_center_size(egui::pos2(left + LABEL_ICON / 2.0, rect.center().y), egui::Vec2::splat(LABEL_ICON));
        egui::Image::new(self.icon).tint(ink).paint_at(ui, icon);
        ui.painter().galley(egui::pos2(left + LABEL_ICON + LABEL_GAP, rect.center().y - size.y / 2.0), self.label, ink);
        r
    }
}

/// A button whose frame is not drawn ([`backed`] draws its background) but keeps its margins.
pub(crate) fn unframed(button: egui::Button) -> egui::Button {
    button.fill(egui::Color32::TRANSPARENT).stroke(egui::Stroke::NONE)
}

/// Draws a frameless button with `add`, and behind it the tabs' + button's background: none
/// at rest, the [`veil`] when hovered or pressed, the selection's when `lit` (asked once
/// the button is drawn: a menu's button is lit while its menu is open).
pub(crate) fn backed(
    ui: &mut egui::Ui,
    lit: impl FnOnce(&egui::Response) -> bool,
    add: impl FnOnce(&mut egui::Ui) -> egui::Response,
) -> egui::Response {
    let behind = ui.painter().add(egui::Shape::Noop);
    let r = add(ui);
    let fill = if lit(&r) { Some(ui.visuals().selection.bg_fill) } else { veil(ui, &r) };
    if let Some(fill) = fill {
        ui.painter().set(behind, egui::Shape::rect_filled(r.rect, VEIL_RADIUS, fill));
    }
    r
}

/// A [`TextButton`]'s icon's width; a small one's, its text's size (between the body's and the
/// small text's, too small to press), its height and its side margins (points).
const TEXT_ICON: f32 = 14.0;
const SMALL_ICON: f32 = 12.0;
const SMALL_TEXT: f32 = 11.0;
const SMALL_HEIGHT: f32 = 20.0;
const SMALL_PAD: f32 = 6.0;
/// How far above its box's middle a line of text is painted (points), a button's label, a
/// `choice_bar`'s segment's or what a field holds: its capitals and digits sit low in that box
/// (0.34 pt at the body's size, Plex Sans' metrics), egui's centring then sets them under the
/// frame's middle and its icon's. Half a point, a pixel at 2x: a whole one sets them too high.
pub(crate) const TEXT_RISE: f32 = 0.5;

/// The one text button: egui's framed button, its label, an icon before it when it has one
/// (the « + » of a list's « add »). Enabled or not, lit (a toggle on), small, at least or
/// exactly a size (its label then cut with « … »).
pub(crate) struct TextButton {
    label: String,
    icon: Option<egui::ImageSource<'static>>,
    menu: bool,
    enabled: bool,
    lit: bool,
    small: bool,
    bare: bool,
    min_size: egui::Vec2,
    size: Option<egui::Vec2>,
}

impl TextButton {
    pub(crate) fn new(label: impl Into<String>) -> Self {
        TextButton {
            label: label.into(),
            icon: None,
            menu: false,
            enabled: true,
            lit: false,
            small: false,
            bare: false,
            min_size: egui::Vec2::ZERO,
            size: None,
        }
    }

    /// An icon before its label, as wide as the text is high.
    pub(crate) fn icon(mut self, icon: egui::ImageSource<'static>) -> Self {
        self.icon = Some(icon);
        self
    }

    pub(crate) fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// It opens a menu: the chevron after its label (« Préréglages »).
    pub(crate) fn menu(mut self) -> Self {
        self.menu = true;
        self
    }

    /// The selection's fill: a toggle on (a modifier key of a gesture, the keypad open).
    pub(crate) fn lit(mut self, lit: bool) -> Self {
        self.lit = lit;
        self
    }

    /// The mini button, beside a title or under a list (« Purger », « Aide », « + Ajouter »):
    /// a smaller text and icon, a height and side margins of its own, the same wherever it is
    /// (a modal box's buttons are roomier).
    pub(crate) fn small(mut self) -> Self {
        self.small = true;
        self
    }

    /// Its icon alone, where its label has no room: its tip then says it.
    pub(crate) fn bare(mut self, bare: bool) -> Self {
        self.bare = bare;
        self
    }

    /// How wide a [`TextButton::small`] with an icon and this label is.
    pub(crate) fn small_width(ui: &egui::Ui, label: &str) -> f32 {
        let font = egui::FontId::new(SMALL_TEXT, egui::TextStyle::Button.resolve(ui.style()).family);
        let text = ui.painter().layout_no_wrap(label.to_owned(), font, egui::Color32::PLACEHOLDER);
        2.0 * SMALL_PAD + SMALL_ICON + ui.spacing().icon_spacing + text.size().x
    }

    pub(crate) fn min_size(mut self, size: egui::Vec2) -> Self {
        self.min_size = size;
        self
    }

    /// Exactly `size`, its label cut with « … » when it is longer: a value shown as a button in
    /// a row of fields.
    pub(crate) fn size(mut self, size: egui::Vec2) -> Self {
        self.size = Some(size);
        self
    }

    /// Laid out in `ui`.
    pub(crate) fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let label = self.label.clone();
        // Its fill faded with its card while it is translucent (`style::fill_alpha`), its ink not.
        let (style, alpha) = (ui.style().clone(), crate::kit::style::fill_alpha(ui));
        if alpha < 1.0 {
            let w = &mut ui.visuals_mut().widgets;
            for state in [&mut w.inactive, &mut w.hovered, &mut w.active, &mut w.noninteractive] {
                state.weak_bg_fill = state.weak_bg_fill.gamma_multiply(alpha);
            }
        }
        let (mut text, mut icon_size) = (egui::RichText::new(self.label), TEXT_ICON);
        if self.small {
            (text, icon_size) = (text.size(SMALL_TEXT), SMALL_ICON);
        }
        // The label's colour, its state's (a button on a band has its own:
        // `style::buttons_on_band`); egui's would be the text's whatever the button's ground.
        let ink = ui.visuals().widgets.inactive.text_color();
        text = text.color(ink);
        // The icon's room and the label's in the button, painted there after, the label raised
        // to the button's middle; cut to a size, egui's label (it cuts it).
        let (icon_id, text_id) = (egui::IdSalt::new("text_button_icon"), egui::IdSalt::new("text_button_text"));
        let galley = self.size.is_none().then(|| {
            egui::WidgetText::from(text.clone()).into_galley(ui, Some(egui::TextWrapMode::Extend), f32::INFINITY, egui::TextStyle::Button)
        });
        let mut button = match (&self.icon, &galley) {
            (Some(icon), None) => {
                let image = egui::Image::new(icon.clone()).fit_to_exact_size(egui::Vec2::splat(icon_size)).tint(ink);
                egui::Button::image_and_text(image, text)
            }
            (Some(_), Some(_)) if self.bare => egui::Button::new(egui::Atom::custom(icon_id, egui::Vec2::splat(icon_size))),
            (None, None) => egui::Button::new(text),
            (Some(_), Some(g)) => {
                egui::Button::new((egui::Atom::custom(icon_id, egui::Vec2::splat(icon_size)), egui::Atom::custom(text_id, g.size())))
            }
            (None, Some(g)) => egui::Button::new(egui::Atom::custom(text_id, g.size())),
        };
        if self.menu {
            button = button
                .right_text(egui::Image::new(crate::kit::icons::CHEVRON_DOWN).fit_to_exact_size(egui::Vec2::splat(icon_size)).tint(ink));
        }
        button = button.selected(self.lit);
        let mut min_size = self.min_size;
        if self.small {
            // egui's takes off the margins above and below alone.
            button = button.small();
            min_size.y = min_size.y.max(SMALL_HEIGHT);
            ui.spacing_mut().button_padding.x = SMALL_PAD;
        }
        button = button.min_size(min_size);
        let r = match self.size {
            Some(size) => ui.add_enabled_ui(self.enabled, |ui| ui.add_sized(size, button.truncate())).inner,
            None => {
                ui.add_enabled_ui(self.enabled, |ui| {
                    let shown = button.atom_ui(ui);
                    if let (Some(icon), Some(rect)) = (self.icon, shown.rect(icon_id)) {
                        egui::Image::new(icon).tint(ink).paint_at(ui, rect);
                    }
                    if let (Some(galley), Some(rect)) = (galley, shown.rect(text_id)) {
                        ui.painter().galley(rect.min - egui::vec2(0.0, TEXT_RISE), galley, ink);
                    }
                    // Its name, the label painted being no text of egui's.
                    let enabled = ui.is_enabled();
                    shown.response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, &label));
                    shown.response
                })
                .inner
            }
        };
        ui.set_style(style);
        r
    }
}

/// A [`TextButton`] in colours of its own, of a stable size, laid out by hand (a toast's
/// actions): on the window's plain fill, framed by `border`, its label in `ink`; under the
/// pointer, the fill tinted towards the border and the pointing hand. Drawn by the kit: egui's
/// button restyles a hovered button (margins, stroke, swelling), and what holds it moved with it.
pub(crate) struct TintedButton {
    label: std::sync::Arc<egui::Galley>,
    ink: egui::Color32,
    border: egui::Color32,
    radius: u8,
}

impl TintedButton {
    pub(crate) fn new(ui: &egui::Ui, label: String, ink: egui::Color32, border: egui::Color32, radius: u8) -> Self {
        let label = ui.painter().layout_no_wrap(label, egui::TextStyle::Button.resolve(ui.style()), ink);
        TintedButton { label, ink, border, radius }
    }

    /// Its size: its label and egui's button margins, at least a widget's height.
    pub(crate) fn size(&self, ui: &egui::Ui) -> egui::Vec2 {
        (self.label.size() + 2.0 * ui.spacing().button_padding).max(egui::vec2(0.0, ui.spacing().interact_size.y))
    }

    /// At `rect` (its [`size`](Self::size)), under the key `id`.
    pub(crate) fn show_at(self, ui: &mut egui::Ui, rect: egui::Rect, id: egui::Id) -> egui::Response {
        let r = ui.interact(rect, id, egui::Sense::click());
        let plain = ui.visuals().window_fill;
        let fill = if r.hovered() { plain.lerp_to_gamma(self.border, 0.15) } else { plain };
        let p = ui.painter();
        p.rect(rect, self.radius, fill, egui::Stroke::new(1.0, self.border), egui::StrokeKind::Inside);
        p.galley(rect.center() - self.label.size() / 2.0 - egui::vec2(0.0, TEXT_RISE), self.label, self.ink);
        if r.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        r
    }
}

/// What a bar's menu button shows: its label, with side margins of its own, or an icon `glyph`
/// wide in `ink`.
pub(crate) enum MenuFace {
    Text {
        label: String,
        padding: f32,
    },
    Icon {
        icon: egui::ImageSource<'static>,
        glyph: f32,
        ink: egui::Color32,
    },
    /// A table row's mini-tool ([`Look::Mini`]), in `ink` when it tells something.
    Mini {
        icon: egui::ImageSource<'static>,
        glyph: f32,
        ink: Option<egui::Color32>,
    },
}

/// A bar's menu button (the title bar's « Fichier », its remote control mark), `height` high
/// (an icon's a square): frameless, lit while its menu is open, its menu in the app's style
/// filled by `content`, closed by a click in it or out of it. Its response.
pub(crate) fn bar_menu(ui: &mut egui::Ui, face: MenuFace, height: f32, content: impl FnOnce(&mut egui::Ui)) -> egui::Response {
    bar_menu_closed_by(ui, face, height, egui::PopupCloseBehavior::CloseOnClick, content)
}

/// A [`bar_menu`] that a click in it leaves open, a field of it typed in (the option bar's « » »):
/// closed by a click out of it, Esc, or its rows themselves (`ui.close()`).
pub(crate) fn bar_menu_kept_open(ui: &mut egui::Ui, face: MenuFace, height: f32, content: impl FnOnce(&mut egui::Ui)) -> egui::Response {
    bar_menu_closed_by(ui, face, height, egui::PopupCloseBehavior::CloseOnClickOutside, content)
}

fn bar_menu_closed_by(
    ui: &mut egui::Ui,
    face: MenuFace,
    height: f32,
    close: egui::PopupCloseBehavior,
    content: impl FnOnce(&mut egui::Ui),
) -> egui::Response {
    let style = crate::kit::style::menu;
    match face {
        MenuFace::Text { label, padding } => {
            let button = egui::Button::new(label).min_size(egui::vec2(0.0, height));
            ui.scope(|ui| {
                ui.spacing_mut().button_padding.x = padding;
                backed(ui, menu_open, |ui| {
                    egui::containers::menu::MenuButton::from_button(unframed(button))
                        .config(egui::containers::menu::MenuConfig::new().style(style).close_behavior(close))
                        .ui(ui, content)
                        .0
                })
            })
            .inner
        }
        // The icon button of the kit, not egui's image button: its margins change with its state
        // (2 pt narrower hovered), and the menu hung from it moved. Lit while its menu is open:
        // the popup's id is known from the id the button takes.
        MenuFace::Icon { icon, glyph, ink } => {
            let open = egui::Popup::is_id_open(ui.ctx(), ui.next_auto_id().with("popup"));
            let r = IconButton::new(icon, height, glyph).look(Look::Veil).ink(ink).lit(open).show(ui);
            egui::Popup::menu(&r).style(style).close_behavior(close).show(content);
            r
        }
        MenuFace::Mini { icon, glyph, ink } => {
            let hot = egui::Popup::is_id_open(ui.ctx(), ui.next_auto_id().with("popup"));
            let mut button = IconButton::new(icon, height, glyph).look(Look::Mini { hot });
            button.ink = ink;
            let r = button.show(ui);
            egui::Popup::menu(&r).style(style).close_behavior(close).show(content);
            r
        }
    }
}

/// Is the menu of the button `r` open?
pub(crate) fn menu_open(r: &egui::Response) -> bool {
    egui::Popup::is_id_open(&r.ctx, egui::Popup::default_response_id(r))
}

/// How much fainter than the faint text a [`Look::Mini`]'s icon is at rest.
const MINI_FAINT: f32 = 0.55;
/// How far a [`Look::Mini`]'s own ink goes to the strong text's when hovered.
const MINI_DARKER: f32 = 0.5;

/// How an [`IconButton`] shows itself.
#[derive(Clone, Copy)]
pub(crate) enum Look {
    /// No frame at rest (a navigator row's): a [`veil`] of its ink when hovered or pressed;
    /// disabled, its icon dimmed, its tip still shown.
    Plain,
    /// A table row's mini-tool: no frame, its icon fainter than the text, darker hovered — or
    /// while its row is (`hot`: the tool a click on the row runs), as OpenCutList's.
    Mini { hot: bool },
    /// egui's button frame (the entity info's).
    Framed,
    /// A [`veil`] when hovered or pressed, the selection's fill when lit (the title bar, the tabs).
    Veil,
    /// A floating bar's: the widgets' frame when hovered, the selection's fill when lit. It
    /// senses drags even when it cannot run (a drag moves it), so it is dimmed, not disabled.
    Bar,
}

/// The one icon button of the interface: `side` points square, its icon `glyph` wide.
pub(crate) struct IconButton {
    icon: egui::ImageSource<'static>,
    side: f32,
    /// Not square: a [`Look::Bar`]'s ▾.
    size: Option<egui::Vec2>,
    glyph: f32,
    look: Look,
    ink: Option<egui::Color32>,
    natural: bool,
    lit: bool,
    enabled: bool,
    inert: bool,
    /// Tab stops on it.
    tab: bool,
}

impl IconButton {
    pub(crate) fn new(icon: egui::ImageSource<'static>, side: f32, glyph: f32) -> Self {
        let (ink, natural, lit, enabled, inert, tab) = (None, false, false, true, false, true);
        IconButton { icon, side, size: None, glyph, look: Look::Plain, ink, natural, lit, enabled, inert, tab }
    }

    /// `size` rather than a square: a floating bar's ▾, narrower than its buttons (the
    /// [`icons::CHEVRON_DOWN`] [`icons::SMALL_CHEVRON`] wide). A [`Look::Bar`] only.
    pub(crate) fn size(mut self, size: egui::Vec2) -> Self {
        self.size = Some(size);
        self
    }

    /// Tab passes it by, going from a field to the next (a form's list's « − » and « + »,
    /// docs/ui/interface.md#forms; a picture's badges). Not a [`Look::Plain`] nor a [`Look::Bar`].
    pub(crate) fn untabbed(mut self) -> Self {
        self.tab = false;
        self
    }

    /// What it senses: clicks while enabled, focusable unless [`untabbed`](Self::untabbed).
    fn sense(&self) -> egui::Sense {
        match (self.enabled, self.tab) {
            (false, _) => egui::Sense::hover(),
            (true, true) => egui::Sense::click(),
            (true, false) => egui::Sense::CLICK,
        }
    }

    /// Not clickable but not dimmed either: a mark that only tells (a linked body's sign); its
    /// tip still shows. A [`Look::Plain`] only.
    pub(crate) fn inert(mut self, inert: bool) -> Self {
        self.inert = inert;
        self
    }

    pub(crate) fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    /// Its icon's colour; by default the text's.
    pub(crate) fn ink(mut self, ink: egui::Color32) -> Self {
        self.ink = Some(ink);
        self
    }

    /// Its icon in its own colours, neither tinted nor dimmed when disabled (the app's mark);
    /// a [`Look::Veil`] only.
    pub(crate) fn natural(mut self) -> Self {
        self.natural = true;
        self
    }

    pub(crate) fn lit(mut self, lit: bool) -> Self {
        self.lit = lit;
        self
    }

    pub(crate) fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Laid out in `ui`.
    pub(crate) fn show(self, ui: &mut egui::Ui) -> egui::Response {
        match self.look {
            Look::Plain => self.plain(ui),
            Look::Mini { hot } => self.mini(ui, hot),
            Look::Framed => self.framed(ui),
            Look::Veil => self.veiled(ui),
            Look::Bar => self.bar(ui),
        }
    }

    /// At `rect`, under the key `id`, with a [`veil`] of its ink: a button of a strip laid out by
    /// hand (the tabs'), which keeps its key as the others move.
    pub(crate) fn show_at(self, ui: &mut egui::Ui, rect: egui::Rect, id: egui::Id) -> egui::Response {
        let sense = if self.tab { egui::Sense::click() } else { egui::Sense::CLICK };
        let response = ui.interact(rect, id, sense);
        let ink = self.ink.unwrap_or_else(|| ui.visuals().text_color());
        if let Some(fill) = veil_of(ink, &response) {
            ui.painter().rect_filled(rect, VEIL_RADIUS, fill);
        }
        egui::Image::new(self.icon).tint(ink).paint_at(ui, egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(self.glyph)));
        response
    }

    /// A [`Look::Plain`]: its icon alone, as large as egui's button around it (its margins
    /// kept); a [`veil`] of its ink when hovered or pressed; disabled, dimmed but still sensing
    /// the pointer, so that its tip says why; inert, neither.
    fn plain(self, ui: &mut egui::Ui) -> egui::Response {
        let pad = ui.spacing().button_padding;
        let size = egui::vec2(self.side.max(self.glyph + 2.0 * pad.x), self.side.max(self.glyph + 2.0 * pad.y));
        let live = self.enabled && !self.inert;
        let (rect, response) = ui.allocate_exact_size(size, if live { self.sense() } else { egui::Sense::hover() });
        let enabled = self.enabled;
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, ""));
        let mut ink = self.ink.unwrap_or_else(|| ui.visuals().text_color());
        if live && let Some(fill) = veil_of(ink, &response) {
            ui.painter().rect_filled(rect, VEIL_RADIUS, fill);
        }
        if !self.enabled {
            ink = ink.gamma_multiply(0.35);
        }
        egui::Image::new(self.icon).tint(ink).paint_at(ui, egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(self.glyph)));
        response
    }

    /// A [`Look::Mini`]: its icon alone, in the faint text's colour, the strong text's when it
    /// or its row (`hot`) is hovered; one with an ink of its own (a warning), in it, then darker.
    fn mini(self, ui: &mut egui::Ui, hot: bool) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(egui::Vec2::splat(self.side), self.sense());
        let response = if self.enabled { response.on_hover_cursor(egui::CursorIcon::PointingHand) } else { response };
        let visuals = ui.visuals();
        let strong = visuals.strong_text_color();
        let (rest, lit) = match self.ink {
            Some(ink) => (ink, ink.lerp_to_gamma(strong, MINI_DARKER)),
            None => (visuals.weak_text_color().gamma_multiply(MINI_FAINT), strong),
        };
        let mut ink = if self.enabled && (hot || response.hovered()) { lit } else { rest };
        if !self.enabled {
            ink = ink.gamma_multiply(0.35);
        }
        egui::Image::new(self.icon).tint(ink).paint_at(ui, egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(self.glyph)));
        response
    }

    /// Drawn here, not as egui's button, which puts its image at the top left of a button larger
    /// than it and its margins (the compact title bar's): the icon always in the middle.
    fn veiled(self, ui: &mut egui::Ui) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(egui::Vec2::splat(self.side), self.sense());
        let fill = if self.lit { Some(ui.visuals().selection.bg_fill) } else { veil(ui, &response).filter(|_| self.enabled) };
        if let Some(fill) = fill {
            ui.painter().rect_filled(rect, VEIL_RADIUS, fill);
        }
        let mut ink = self.ink.unwrap_or_else(|| ui.visuals().text_color());
        if !self.enabled {
            ink = ink.gamma_multiply(0.35);
        }
        let image = if self.natural { egui::Image::new(self.icon) } else { egui::Image::new(self.icon).tint(ink) };
        image.paint_at(ui, egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(self.glyph)));
        response
    }

    /// egui's button frame, drawn here: egui's button aligns its image on the layout's (at the
    /// top of a row laid out top-down), the icon here always in the middle. Lit, it looks as a
    /// segmented control's segment chosen (a toggle on: the grid / list one's): the selection's
    /// frame, its icon in the accent.
    fn framed(self, ui: &mut egui::Ui) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(egui::Vec2::splat(self.side), self.sense());
        let visuals = match (self.enabled, self.lit) {
            (false, _) => ui.visuals().widgets.inactive,
            (true, false) => *ui.style().interact(&response),
            (true, true) => ui.style().interact_selectable(&response, true),
        };
        ui.painter().rect(rect, visuals.corner_radius, visuals.weak_bg_fill, visuals.bg_stroke, egui::StrokeKind::Inside);
        let accent = self.lit.then(|| ui.visuals().selection.stroke.color);
        let mut ink = self.ink.or(accent).unwrap_or_else(|| ui.visuals().text_color());
        if !self.enabled {
            ink = ink.gamma_multiply(0.35);
        }
        egui::Image::new(self.icon).tint(ink).paint_at(ui, egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(self.glyph)));
        response
    }

    fn bar(self, ui: &mut egui::Ui) -> egui::Response {
        let size = self.size.unwrap_or(egui::Vec2::splat(self.side));
        let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());
        let visuals = ui.style().interact(&response);
        if self.lit {
            ui.painter().rect_filled(rect, visuals.corner_radius, ui.visuals().selection.bg_fill);
        } else if self.enabled && response.hovered() {
            bar_frame(ui, rect, visuals);
        }
        let mut ink = self.ink.unwrap_or_else(|| if self.lit { ui.visuals().selection.stroke.color } else { ui.visuals().text_color() });
        if !self.enabled {
            ink = ink.gamma_multiply(0.35);
        }
        egui::Image::new(self.icon).tint(ink).paint_at(ui, egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(self.glyph)));
        response
    }
}

/// A bar's button's frame in `rect`, in its state's `visuals` (hovered, or chosen): a
/// [`Look::Bar`]'s, the ribbon's buttons laid out by hand.
pub(crate) fn bar_frame(ui: &egui::Ui, rect: egui::Rect, visuals: &egui::style::WidgetVisuals) {
    ui.painter().rect(rect, visuals.corner_radius, visuals.weak_bg_fill, visuals.bg_stroke, egui::StrokeKind::Inside);
}

/// The height of the option bar's buttons; an icon's button is a square of it.
pub(crate) const OPTION_HEIGHT: f32 = crate::kit::style::BAR_BUTTON;
pub(crate) const OPTION_ICON: f32 = crate::kit::style::BAR_ICON;
/// The side margins of a text button.
const OPTION_PAD: f32 = 8.0;

/// What a button of the option bar shows: its icon (its label then in the tip), else its label.
pub(super) enum Face {
    Icon(egui::ImageSource<'static>),
    Text(std::sync::Arc<egui::Galley>),
}

impl Face {
    pub(super) fn new(ui: &egui::Ui, label: &str, icon: Option<egui::ImageSource<'static>>) -> Self {
        match icon {
            Some(icon) => Face::Icon(icon),
            None => Face::Text(ui.painter().layout_no_wrap(
                label.to_owned(),
                egui::TextStyle::Button.resolve(ui.style()),
                egui::Color32::PLACEHOLDER,
            )),
        }
    }

    /// Its button's width at `height`: a square for an icon.
    pub(super) fn width(&self, height: f32) -> f32 {
        match self {
            Face::Icon(_) => height,
            Face::Text(g) => g.size().x + 2.0 * OPTION_PAD,
        }
    }

    /// Painted in `rect`, an icon `icon` points wide.
    pub(super) fn paint(&self, ui: &egui::Ui, rect: egui::Rect, icon: f32, ink: egui::Color32) {
        match self {
            Face::Icon(image) => {
                egui::Image::new(image.clone()).tint(ink).paint_at(ui, egui::Rect::from_center_size(rect.center(), egui::Vec2::splat(icon)))
            }
            Face::Text(g) => ui.painter().galley(rect.center() - g.size() / 2.0 - egui::vec2(0.0, TEXT_RISE), g.clone(), ink),
        }
    }
}

/// The tip of a button, and what it adds smaller under it: an icon's is its label, then its tip.
pub(super) fn face_tip<'a>(face: &Face, label: &'a str, tip: &'a str) -> (&'a str, &'a str) {
    match face {
        Face::Icon(_) => (label, tip),
        Face::Text(_) => (tip, ""),
    }
}

/// A toggle of the option bar, drawn like a ribbon button: no frame until hovered, the
/// selection's fill and outline when on — faded with its card while it is translucent
/// (`style::fill_alpha`, docs/ui/interface.md#look), its ink not. True when clicked.
pub(crate) fn option_button(
    ui: &mut egui::Ui,
    handle: &str,
    selected: bool,
    label: &str,
    tip: &str,
    icon: Option<&str>,
    swatch: Option<[u8; 3]>,
) -> bool {
    let face = Face::new(ui, label, icon.and_then(icons::option));
    let (rect, response) = ui.allocate_exact_size(egui::vec2(face.width(OPTION_HEIGHT), OPTION_HEIGHT), egui::Sense::click());
    crate::kit::handles::publish(|| handle.to_owned(), rect);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, selected, label));
    let visuals = ui.style().interact_selectable(&response, selected);
    let alpha = crate::kit::style::fill_alpha(ui);
    let stroke = faded(visuals.bg_stroke, alpha);
    // On, filled with its colour (« Pipette »'s material, docs/tools/draw-options.md), as OCL's
    // button: the toggle's value, not faded.
    let swatch = swatch.filter(|_| selected).map(|[r, g, b]| egui::Color32::from_rgb(r, g, b));
    if let Some(fill) = swatch {
        ui.painter().rect(rect, visuals.corner_radius, fill, stroke, egui::StrokeKind::Inside);
    } else if selected || response.hovered() {
        ui.painter().rect(rect, visuals.corner_radius, visuals.weak_bg_fill.gamma_multiply(alpha), stroke, egui::StrokeKind::Inside);
    }
    let ink = match swatch {
        Some(fill) => crate::kit::style::ink_on(fill),
        None if selected => visuals.text_color(),
        None => ui.visuals().text_color(),
    };
    face.paint(ui, rect, OPTION_ICON, ink);
    let (text, more) = face_tip(&face, label, tip);
    response.tip_more(text, more).clicked()
}

/// `stroke` faded by `alpha`.
pub(super) fn faded(mut stroke: egui::Stroke, alpha: f32) -> egui::Stroke {
    stroke.color = stroke.color.gamma_multiply(alpha);
    stroke
}

/// How far apart a [`warning_flag`]'s icon and text are, and how wide its action's part is
/// (points).
const FLAG_GAP: f32 = 4.0;
const FLAG_ACTION: f32 = 24.0;

/// A warning and the action that clears it, one rounded zone (OpenCutList's « Épaisseur non
/// standard | + »): the warning's icon and `text` in the warning's colour on a faint ground of
/// it, a mini button high; then, after a thin line, `action`'s icon, a [`veil`] of that colour
/// when hovered, its tip under the pointer. The action's response, when it has one.
pub(crate) fn warning_flag(ui: &mut egui::Ui, text: &str, action: Option<(egui::ImageSource<'static>, String)>) -> Option<egui::Response> {
    let warn = ui.visuals().warn_fg_color;
    let galley = egui::WidgetText::from(egui::RichText::new(text).size(SMALL_TEXT).color(warn)).into_galley(
        ui,
        Some(egui::TextWrapMode::Extend),
        f32::INFINITY,
        egui::TextStyle::Button,
    );
    let warning = SMALL_PAD + SMALL_ICON + FLAG_GAP + galley.size().x + SMALL_PAD;
    let width = warning + if action.is_some() { FLAG_ACTION } else { 0.0 };
    let (rect, zone) = ui.allocate_exact_size(egui::vec2(width, SMALL_HEIGHT), egui::Sense::hover());
    let radius = ui.visuals().widgets.inactive.corner_radius;
    let painter = ui.painter().clone();
    painter.rect_filled(rect, radius, warn.gamma_multiply(0.14));
    let icon = egui::Rect::from_center_size(
        egui::pos2(rect.left() + SMALL_PAD + SMALL_ICON / 2.0, rect.center().y),
        egui::Vec2::splat(SMALL_ICON),
    );
    egui::Image::new(icons::WARNING).tint(warn).paint_at(ui, icon);
    let at = egui::pos2(icon.right() + FLAG_GAP, rect.center().y - galley.size().y / 2.0 - TEXT_RISE);
    painter.galley(at, galley, warn);
    let (glyph, tip) = action?;
    let part = egui::Rect::from_min_max(egui::pos2(rect.left() + warning, rect.top()), rect.max);
    let r = ui.interact(part, zone.id.with("action"), egui::Sense::click());
    if let Some(fill) = veil_of(warn, &r) {
        let right = egui::CornerRadius { nw: 0, sw: 0, ..radius };
        painter.rect_filled(part, right, fill);
    }
    painter.vline(part.left(), part.y_range().shrink(4.0), egui::Stroke::new(1.0, warn.gamma_multiply(0.5)));
    egui::Image::new(glyph).tint(warn).paint_at(ui, egui::Rect::from_center_size(part.center(), egui::Vec2::splat(SMALL_ICON)));
    Some(r.tip(tip))
}

/// An icon of a title bar's.
pub(crate) fn title_button(ui: &mut egui::Ui, icon: egui::ImageSource<'static>, tip: &str, handle: String) -> egui::Response {
    let r = IconButton::new(icon, 18.0, 14.0).show(ui).tip(tip);
    crate::kit::handles::publish(|| handle, r.rect);
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tab_reaches_cancel_before_ok() {
        let ctx = egui::Context::default();
        let field = egui::Id::unique("field");
        let mut text = String::new();
        let mut frame = || {
            let tab = egui::Event::Key {
                key: egui::Key::Tab,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            };
            for events in [vec![tab], Vec::new()] {
                let input = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 200.0))),
                    events,
                    ..Default::default()
                };
                ctx.run_ui(input, |ui| {
                    ui.add(egui::TextEdit::singleline(&mut text).id(field));
                    ui.horizontal(|ui| confirm_buttons(ui, "box", "Créer".into(), true, "Annuler".into()));
                })
                .textures_delta
                .clear();
            }
            let focused = ctx.memory(|m| m.focused()).expect("a widget has the focus");
            ctx.read_response(focused).expect("the focused widget is drawn").rect
        };
        frame();
        ctx.memory_mut(|m| m.request_focus(field));
        let first = frame();
        let second = frame();
        assert!(first.right() < second.left(), "Tab goes left to right: {first:?} then {second:?}");
        assert!(second.right() > 350.0, "ok stays against the right edge: {second:?}");
    }
}
