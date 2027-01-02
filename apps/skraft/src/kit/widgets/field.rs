//! The text fields of the interface (docs/ui/interface.md#widgets).

use skraft_i18n::t;

use super::badges::{self, Badge};
use super::input::{Addon, Shown, TextInput, Tool, ToolKind};
use super::menu::MenuEntry;
use crate::kit::icons;
use crate::kit::style::Tip;

/// A value of the entity info cut short (…) at `width` rather than widening the panel; whole
/// in its tool tip (egui's, when cut).
///
/// One line high, not a `ui.scope`: in a `Grid` cell a scope spans the whole height the row had
/// the frame before (its centred row layout), so the row never shrank back — the « Dimensions »
/// row kept the three position fields' height of the row it replaced (a module's).
pub(crate) fn cut_label(ui: &mut egui::Ui, text: impl Into<egui::WidgetText>, width: f32) {
    let size = egui::vec2(width, ui.spacing().interact_size.y);
    ui.allocate_ui_with_layout(size, egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.add(egui::Label::new(text).truncate());
    });
}

/// What a field's « × » does, if it has one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Reset<'a> {
    /// No « × »: nothing to go back to, neither a default worth a click nor an empty value (a
    /// count of sides, a colour's code).
    None,
    /// It empties the field, to type in (a text's).
    Empty,
    /// It puts this text back, at once (a number's default, else `0`).
    To(&'a str),
}

/// How a framed field looks, whatever it does with what is typed ([`framed_field`],
/// [`live_field`]).
pub(crate) struct FieldLook<'a> {
    /// Shown faint while it is empty (a value it would inherit).
    pub(crate) hint: Option<&'a str>,
    pub(crate) tip: Option<&'a str>,
    /// The whole width, its add-on's included.
    pub(crate) width: f32,
    /// A number's to the right, a name's to the left.
    pub(crate) align: egui::Align2,
    /// Outlined with the selection's colour (a tool option's value set).
    pub(crate) lit: bool,
    /// What is typed cannot be used: outlined with the error colour (a modal box's field).
    pub(crate) bad: bool,
    /// A letter or an icon in a box on the left (an axis' `X`).
    pub(crate) addon: Option<Addon<'a>>,
    /// After the text, faint, within the frame (`mm`); none when empty.
    pub(crate) unit: &'a str,
    /// Its name among the named handles (docs/control-protocol.md), if published.
    pub(crate) handle: Option<String>,
    pub(crate) reset: Reset<'a>,
}

/// How a [`framed_field`] looks and applies.
pub(crate) struct Field<'a> {
    /// Shown faint while it is empty (a value it would inherit).
    pub(crate) hint: Option<&'a str>,
    pub(crate) tip: Option<&'a str>,
    /// The whole width, its add-on's included.
    pub(crate) width: f32,
    /// A number's to the right, a name's to the left.
    pub(crate) align: egui::Align2,
    /// Outlined with the selection's colour (a tool option's value set).
    pub(crate) lit: bool,
    /// In the error's colour: a value refused (a tool option the kernel cannot build with).
    pub(crate) bad: bool,
    /// A letter or an icon in a box on the left (an axis' `X`).
    pub(crate) addon: Option<Addon<'a>>,
    /// A click away applies what was typed (Entity Info), else puts the value back (the tool
    /// options, applied by Enter only).
    pub(crate) blur_applies: bool,
    /// An empty text applies too (a body's name cleared, docs/model/bodies.md#body-names), else it puts the
    /// value back.
    pub(crate) empty_applies: bool,
    /// One of several in a [`joined_fields`](super::joined_fields)' frame ([`Field::joined`]).
    pub(crate) joined: bool,
    /// Its name among the named handles (docs/control-protocol.md), if published.
    pub(crate) handle: Option<String>,
    pub(crate) reset: Reset<'a>,
}

impl<'a> Field<'a> {
    /// A number's field, `width` wide: to the right, applied by a click away too, its « × »
    /// applying `reset`.
    pub(crate) fn number(width: f32, reset: &'a str) -> Field<'a> {
        Field { align: egui::Align2::RIGHT_CENTER, reset: Reset::To(reset), ..Field::text(width) }
    }

    /// A number's field in a [`joined_fields`](super::joined_fields)' frame, `width` wide: after
    /// its letter `addon`, to the left, its « × » applying `reset`, there under the pointer only.
    pub(crate) fn joined(width: f32, addon: Addon<'a>, reset: &'a str) -> Field<'a> {
        Field { align: egui::Align2::LEFT_CENTER, addon: Some(addon), joined: true, ..Field::number(width, reset) }
    }

    /// A text's field, `width` wide: to the left, applied by a click away too (an empty text
    /// puts the value back), its « × » emptying it.
    pub(crate) fn text(width: f32) -> Field<'a> {
        Field {
            hint: None,
            tip: None,
            width,
            align: egui::Align2::LEFT_CENTER,
            lit: false,
            bad: false,
            addon: None,
            blur_applies: true,
            empty_applies: false,
            joined: false,
            handle: None,
            reset: Reset::Empty,
        }
    }
}

/// The outline of a [`framed_field`] (and of a [`material_choice`]): the border's colour at rest,
/// the hovered ink's when hovered, the selection's when lit, twice as thick when focused (or open).
pub(crate) fn field_stroke(visuals: &egui::Visuals, focused: bool, lit: bool, hovered: bool) -> egui::Stroke {
    if focused {
        egui::Stroke::new(2.0, visuals.selection.stroke.color)
    } else if lit {
        egui::Stroke::new(1.0, visuals.selection.stroke.color)
    } else if hovered {
        egui::Stroke::new(1.0, visuals.widgets.hovered.fg_stroke.color)
    } else {
        visuals.widgets.noninteractive.bg_stroke
    }
}

/// The outline of what is not typed in but takes Tab in a form (a colour box, a texture's),
/// drawn over it at `rect` with corners of `radius` while it holds the keyboard's focus: a
/// focused field's ([`field_stroke`]). Clicks do not focus it; Tab does.
pub(crate) fn focus_ring(ui: &egui::Ui, r: &egui::Response, rect: egui::Rect, radius: f32) {
    if ui.memory(|m| m.has_focus(r.id)) {
        let stroke = field_stroke(ui.visuals(), true, false, false);
        ui.painter().rect_stroke(rect, radius, stroke, egui::StrokeKind::Inside);
    }
}

/// The one text field of the interface, as it is drawn: a [`TextInput`] — its outline telling
/// its state, an add-on on its left, a « × » on its right unless it has no [`Reset`], always shown
/// (OpenCutList's reset button: a number's puts back its default, a text's empties it) —, `text` in the egui field
/// `field_id` between them. Its response, and whether its « × » was clicked (what it does, the
/// caller's).
fn draw_field(ui: &mut egui::Ui, field_id: egui::Id, text: &mut String, f: FieldLook) -> (egui::Response, bool) {
    let (shown, cleared) = draw_field_as(ui, field_id, text, f, Kind::Line);
    (shown.inner, cleared)
}

/// What a [`draw_field`] holds: a line, lines, a link.
#[derive(Clone, Copy)]
enum Kind<'a> {
    Line,
    /// A line in a frame it shares ([`Field::joined`]).
    Joined,
    /// So many lines high, Enter starting a new one.
    Lines(usize),
    /// A web address, its « ↗ » opening it.
    Link,
    /// A line holding badges, its « + » laying one.
    Badges(&'a [Badge]),
    /// A line, its chevron listing the usual values.
    Listed,
}

/// [`draw_field`], holding `kind`.
fn draw_field_as(ui: &mut egui::Ui, field_id: egui::Id, text: &mut String, f: FieldLook, kind: Kind) -> (Shown<egui::Response>, bool) {
    // The outline from the state of the last frame (the field's is only known once drawn).
    let focused = ui.memory(|m| m.has_focus(field_id));
    let hovered = ui.ctx().read_response(field_id).is_some_and(|r| r.hovered());
    let clear = skraft_i18n::t!("common.clear");
    let mut input = TextInput::new(field_id, f.width).state(focused, hovered).lit(f.lit).bad(f.bad).handle(f.handle);
    if let Some(addon) = f.addon {
        input = input.left(Tool::Addon(addon));
    }
    if matches!(kind, Kind::Joined) {
        input = input.joined();
    }
    // In a shared frame, under the pointer only, and where it hides nothing of the value.
    let crossed = match kind {
        Kind::Joined => {
            let font = egui::TextStyle::Body.resolve(ui.style());
            let value = ui.painter().layout_no_wrap(text.clone(), font, egui::Color32::PLACEHOLDER).size().x;
            let at = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(f.width, super::button::OPTION_HEIGHT));
            f.width >= super::input::JOINED_AROUND + value + super::input::TOOL_SIDE && ui.rect_contains_pointer(at)
        }
        _ => true,
    };
    let mut input = if f.reset == Reset::None || !crossed { input } else { input.right(Tool::Clear { tip: &clear }) };
    let (open, url) = (skraft_i18n::t!("common.open_link"), text.trim().to_owned());
    let insert = skraft_i18n::t!("common.insert_badge");
    if let Kind::Badges(badges) = kind
        && badges.iter().any(|b| b.offered)
    {
        input = input.right(Tool::Insert { tip: &insert });
    }
    if matches!(kind, Kind::Listed) {
        input = input.right(Tool::List);
    }
    if matches!(kind, Kind::Link) {
        input = input.right(Tool::Link { url: &url, tip: &open });
    }
    if let Kind::Lines(rows) = kind {
        // Enter is a new line here, not the box's (`ModalShown::entered`).
        ui.data_mut(|d| d.insert_temp(field_id.with(MULTILINE), true));
        let row = ui.text_style_height(&egui::TextStyle::Body);
        input = input.height((rows as f32 * row + 2.0 * LINES_PAD).max(super::button::OPTION_HEIGHT));
    }
    let weak = ui.visuals().weak_text_color();
    let cell = ui.max_rect().x_range();
    let shown = input.show(ui, |ui, at| {
        let (field, layout, at) = match kind {
            Kind::Lines(rows) => (
                egui::TextEdit::multiline(text).desired_rows(rows),
                egui::Layout::top_down(egui::Align::Min),
                at.shrink2(egui::vec2(0.0, LINES_PAD)),
            ),
            // Raised to the frame's middle, as a button's label.
            _ => (
                egui::TextEdit::singleline(text),
                egui::Layout::left_to_right(egui::Align::Center),
                at.translate(egui::vec2(0.0, -super::button::TEXT_RISE)),
            ),
        };
        let mut field = field.id(field_id).frame(egui::Frame::NONE).desired_width(at.width()).min_size(at.size()).align(f.align);
        if let Some(hint) = f.hint {
            field = field.hint_text(hint);
        }
        if !f.unit.is_empty() {
            field = field.suffix(egui::RichText::new(f.unit).color(weak));
        }
        let builder = egui::UiBuilder::new().id_salt(field_id).max_rect(at).layout(layout);
        let mut child = ui.new_child(builder);
        let r = if let Kind::Badges(badges) = kind {
            let mut laid = |ui: &egui::Ui, text: &dyn egui::TextBuffer, _: f32| badges::layout(ui, text.as_str(), badges);
            let out = field.layouter(&mut laid).show(&mut child);
            badges::paint(&child, &out, text, badges);
            out.response.response
        } else {
            child.add(field)
        };
        match f.tip {
            // Beside it: under it, the next one of its frame.
            Some(tip) if matches!(kind, Kind::Joined) => {
                // Its cell's, its « × » included.
                let beside = egui::Rect::from_x_y_ranges(cell, r.rect.y_range());
                r.tip_by(beside, egui::RectAlign::RIGHT, tip)
            }
            Some(tip) => r.tip(tip),
            None => r,
        }
    });
    // A click on the frame beside the text types in it.
    if shown.frame.clicked() {
        ui.memory_mut(|m| m.request_focus(field_id));
    }
    let cleared = shown.clicked(ToolKind::Clear);
    (shown, cleared)
}

/// A value set elsewhere, `width` wide, looking as a number's field not typed in: `text` to the
/// right with its `unit`, faint; with `edit` (its tip), a pencil. Whether it was clicked, to open
/// where the value is set.
pub(super) fn fixed_field(ui: &mut egui::Ui, id: egui::Id, text: &str, unit: &str, width: f32, edit: Option<&str>, handle: &str) -> bool {
    let mut input = TextInput::new(id, width).fixed().handle(Some(handle.to_owned()));
    if let Some(tip) = edit {
        input = input.right(Tool::Edit { tip });
    }
    let shown = input.show(ui, |ui, at| {
        let text = if unit.is_empty() { text.to_owned() } else { format!("{text} {unit}") };
        let at = at.translate(egui::vec2(0.0, -super::button::TEXT_RISE));
        let layout = egui::Layout::right_to_left(egui::Align::Center);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(at).layout(layout));
        let ink = child.visuals().weak_text_color();
        child.add(egui::Label::new(egui::RichText::new(text).color(ink)).selectable(false).truncate());
    });
    shown.clicked(ToolKind::Edit)
}

/// The key, under a field's id, telling a modal box that Enter is the field's (a new line).
pub(super) const MULTILINE: &str = "multiline";
/// The room above and under a field's lines (points).
const LINES_PAD: f32 = 5.0;

/// The characters `range` of the field `id`'s text selected, a caret when it is empty.
fn select(ui: &egui::Ui, id: egui::Id, range: std::ops::Range<usize>) {
    let mut state = egui::TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
    let at = egui::text::CCursor::new;
    state.cursor.set_char_range(Some(egui::text::CCursorRange::two(at(range.start), at(range.end))));
    state.store(ui.ctx(), id);
    ui.ctx().request_repaint();
}

/// All of the field `r`'s text selected, to be typed over.
pub(super) fn select_all(ui: &egui::Ui, r: &egui::Response, text: &str) {
    select(ui, r.id, 0..text.chars().count());
}

/// The field of a value applied once typed (the tool options', Entity Info's, the materials'):
/// [`draw_field`]'s look. Focused, all of it is selected to be typed over: the `exact` text, as
/// shown as `shown` (`~ 12` edited as `12,346`), Enter on it unchanged applying nothing; Esc puts
/// the value back. The text typed, when applied.
pub(crate) fn framed_field(ui: &mut egui::Ui, id: egui::Id, shown: &str, exact: &str, f: Field) -> Option<String> {
    let kind = if f.joined { Kind::Joined } else { Kind::Line };
    framed_field_as(ui, id, shown, exact, f, kind).0
}

/// [`framed_field`] whose chevron lists its usual `values`, any other typed: the text typed or
/// chosen, when it is another.
pub(crate) fn listed_field(ui: &mut egui::Ui, id: egui::Id, shown: &str, values: &[String], f: Field) -> Option<String> {
    let handle = f.handle.clone();
    let width = f.width;
    let (typed, field) = framed_field_as(ui, id, shown, shown, f, Kind::Listed);
    let mut chosen = None;
    if let Some(list) = field.tool(ToolKind::List) {
        egui::Popup::menu(list).anchor(field.frame.rect).style(crate::kit::style::menu).show(|ui| {
            crate::kit::style::menu_under(ui, width);
            for (k, value) in values.iter().enumerate() {
                let r = super::choice_item(ui, value == shown, value);
                if let Some(name) = &handle {
                    crate::kit::handles::publish(|| format!("{name}:{k}"), r.rect);
                }
                if r.clicked() && value != shown {
                    chosen = Some(value.clone());
                }
            }
        });
    }
    chosen.or(typed)
}

/// [`framed_field`] on several lines, as high as what is typed (two at least). Enter starts a new
/// line, a click puts the caret where it is; a click away applies.
pub(crate) fn framed_area(ui: &mut egui::Ui, id: egui::Id, shown: &str, f: Field) -> Option<String> {
    /// What the frame, its margins and its « × » take of the width.
    const AROUND: f32 = 40.0;
    let typed = ui.data(|d| d.get_temp::<String>(id)).unwrap_or_else(|| shown.to_owned());
    let font = egui::TextStyle::Body.resolve(ui.style());
    let laid = ui.painter().layout(typed, font, egui::Color32::PLACEHOLDER, (f.width - AROUND).max(1.0));
    let f = Field { align: egui::Align2::LEFT_TOP, ..f };
    framed_field_as(ui, id, shown, shown, f, Kind::Lines(laid.rows.len().max(2))).0
}

/// [`framed_field`] holding `kind`, and what it drew.
fn framed_field_as(
    ui: &mut egui::Ui,
    id: egui::Id,
    shown: &str,
    exact: &str,
    f: Field,
    kind: Kind,
) -> (Option<String>, Shown<egui::Response>) {
    let field_id = id.with("field");
    // Its « × » clicked the frame before: focused now, when no click takes the focus away again
    // (in the click's frame, a widget the card closes on gave it up: the value came back).
    let emptied = id.with("emptied");
    if ui.data_mut(|d| d.remove_temp::<bool>(id.with("focus_next"))).unwrap_or(false) {
        match ui.memory(|m| m.has_focus(field_id)) {
            // Kept, emptied already.
            true => ui.data_mut(|d| d.remove::<bool>(emptied)),
            false => ui.memory_mut(|m| m.request_focus(field_id)),
        }
    }
    let focused = ui.memory(|m| m.has_focus(field_id));
    // While focused, the text typed (kept across frames); else the value.
    let mut text: String = focused.then(|| ui.data(|d| d.get_temp(id))).flatten().unwrap_or_else(|| shown.to_owned());
    let look = FieldLook {
        hint: f.hint,
        tip: f.tip,
        width: f.width,
        align: f.align,
        lit: f.lit,
        bad: f.bad,
        addon: f.addon,
        unit: "",
        handle: f.handle,
        reset: f.reset,
    };
    let (drawn, cleared) = draw_field_as(ui, field_id, &mut text, look, kind);
    let r = drawn.inner.clone();
    // A number's « × »: its default applied at once (nothing when it is the value already).
    if cleared && let Reset::To(reset) = f.reset {
        ui.data_mut(|d| d.remove::<String>(id));
        ui.memory_mut(|m| m.surrender_focus(field_id));
        let reset = reset.trim();
        return ((reset != exact && reset != shown).then(|| reset.to_owned()), drawn);
    }
    // A text's « × »: emptied and typed in, the value kept until something is applied. Focused
    // at the next frame (above); focused already, emptied at once.
    if cleared {
        text.clear();
        ui.data_mut(|d| d.insert_temp(emptied, true));
        ui.data_mut(|d| d.insert_temp(id.with("focus_next"), true));
        ui.ctx().request_repaint();
    }
    // Just focused (clicked, tabbed into): the real value, all of it selected, to be typed over
    // — empty when its « × » focused it.
    if r.gained_focus() {
        if ui.data_mut(|d| d.remove_temp::<bool>(emptied)).unwrap_or(false) {
            text.clear();
        } else {
            text = exact.to_owned();
            if !matches!(kind, Kind::Lines(_)) {
                select_all(ui, &r, &text);
            }
        }
    }
    // Left as soon as the button is pressed elsewhere: let go on the stage, the click changes what is
    // picked, and the card no longer shows this field to apply it.
    let frame = drawn.frame.rect;
    let away =
        focused && f.blur_applies && ui.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| !frame.contains(p)));
    if away {
        ui.memory_mut(|m| m.surrender_focus(field_id));
    }
    if r.lost_focus() || away {
        ui.data_mut(|d| d.remove::<String>(id));
        let applied =
            ui.input(|i| if i.key_pressed(egui::Key::Escape) { false } else { f.blur_applies || i.key_pressed(egui::Key::Enter) });
        let unchanged = text.trim() == exact || text.trim() == shown;
        return ((applied && (f.empty_applies || !text.trim().is_empty()) && !unchanged).then(|| text.trim().to_owned()), drawn);
    }
    // egui's focus, not `Response::has_focus`: that one is also false while the window is not
    // the system's focused one, and the text typed then (control channel, docs/control-protocol.md) was lost.
    if ui.memory(|m| m.has_focus(r.id)) {
        ui.data_mut(|d| d.insert_temp(id, text));
    }
    (None, drawn)
}

/// The field of a text checked as it is typed (a modal box's name, its lengths): [`draw_field`]'s
/// look, `text` changed at each keystroke, in the egui field `id`. Focused, all of it is selected
/// to be typed over. Enter and Esc are the box's.
pub(crate) fn live_field(ui: &mut egui::Ui, id: egui::Id, text: &mut String, look: FieldLook) -> egui::Response {
    let reset = look.reset;
    let (r, cleared) = draw_field(ui, id, text, look);
    // A number's « × »: its default back; a text's: emptied to type in.
    if cleared && let Reset::To(reset) = reset {
        *text = reset.to_owned();
    } else if cleared {
        text.clear();
        ui.memory_mut(|m| m.request_focus(id));
    } else if r.gained_focus() {
        select_all(ui, &r, text);
    }
    r
}

/// A text of several lines (a material's description), `rows` high, as a [`live_field`]: `text`
/// changed at each keystroke, its « × » at its top right. Enter starts a new line; Esc is the
/// box's.
pub(crate) fn live_area(ui: &mut egui::Ui, id: egui::Id, text: &mut String, look: FieldLook, rows: usize) -> egui::Response {
    let (shown, cleared) = draw_field_as(ui, id, text, look, Kind::Lines(rows));
    let r = shown.inner;
    if cleared {
        text.clear();
        ui.memory_mut(|m| m.request_focus(id));
    }
    r
}

/// A web address (a supplier's page), as a [`live_field`]: its « ↗ » opens it in the browser
/// while it is not empty, OpenCutList's `textinput-url`.
pub(crate) fn live_link(ui: &mut egui::Ui, id: egui::Id, text: &mut String, look: FieldLook) -> egui::Response {
    let (shown, cleared) = draw_field_as(ui, id, text, look, Kind::Link);
    let r = shown.inner;
    if cleared {
        text.clear();
        ui.memory_mut(|m| m.request_focus(id));
    } else if r.gained_focus() {
        select_all(ui, &r, text);
    }
    r
}

/// A text holding variables (a layer's name), as a [`live_field`]: each of `badges` shows as one
/// badge, laid by the « + »'s menu at the caret or by typing its key. A click puts the caret
/// where it is, nothing selected.
pub(crate) fn badge_field(ui: &mut egui::Ui, id: egui::Id, text: &mut String, badges: &[Badge], look: FieldLook) -> egui::Response {
    let handle = look.handle.clone();
    let mut typed = badges::edited(text, badges);
    let (shown, cleared) = draw_field_as(ui, id, &mut typed, look, Kind::Badges(badges));
    if cleared {
        typed.clear();
        ui.memory_mut(|m| m.request_focus(id));
    }
    let caret = |ui: &egui::Ui, at: usize| select(ui, id, at..at);
    let selection = |ui: &egui::Ui, typed: &str| {
        let len = typed.chars().count();
        let range = egui::TextEdit::load_state(ui.ctx(), id).and_then(|s| s.cursor.char_range()).map(|r| r.as_sorted_char_range());
        range.map_or((len, len), |r| (usize::from(r.start).min(len), usize::from(r.end).min(len)))
    };
    // A key typed whole became a badge: the caret after it.
    let again = badges::edited(&badges::kept(&typed, badges), badges);
    if again != typed {
        let before: String = typed.chars().take(selection(ui, &typed).1).collect();
        caret(ui, badges::edited(&badges::kept(&before, badges), badges).chars().count());
        typed = again;
    }
    if let Some(insert) = shown.tool(ToolKind::Insert) {
        egui::Popup::menu(insert).style(crate::kit::style::menu).show(|ui| {
            for (k, badge) in badges.iter().enumerate().filter(|(_, b)| b.offered) {
                let entry = handle.iter().fold(MenuEntry::new(&badge.label), |e, h| e.handle(format!("{h}:insert:{k}")));
                if entry.show(ui) {
                    let (from, to) = selection(ui, &typed);
                    let chars = typed.chars();
                    typed = chars.clone().take(from).chain([badges::stand_in(k)]).chain(chars.skip(to)).collect();
                    caret(ui, from + 1);
                    ui.memory_mut(|m| m.request_focus(id));
                }
            }
        });
    }
    // Copied: the keys, not what stands for them.
    if shown.inner.has_focus() {
        ui.output_mut(|o| {
            for command in &mut o.commands {
                if let egui::OutputCommand::CopyText(copied) = command {
                    *copied = badges::kept(copied, badges);
                }
            }
        });
    }
    *text = badges::kept(&typed, badges);
    shown.inner
}

/// How high a [`slider`] is: its figures' box.
fn slider_height(ui: &egui::Ui) -> f32 {
    let figures = ui.text_style_height(&egui::TextStyle::Button) + 2.0 * ui.spacing().button_padding.y;
    figures.max(ui.spacing().interact_size.y)
}

/// The room of a [`slider`]'s figures.
const FIGURES: f32 = 36.0;

/// A value slid between two bounds by tenths, its figures beside, `width` wide in all.
pub(crate) fn slider(ui: &mut egui::Ui, value: &mut f64, range: std::ops::RangeInclusive<f64>, width: f32) -> egui::Response {
    ui.scope(|ui| {
        let gap = ui.spacing().item_spacing.x;
        ui.spacing_mut().slider_width = (width - FIGURES - gap).max(40.0);
        // Its figures' box as wide whatever the buttons' margins are there.
        ui.spacing_mut().button_padding.x = 4.0;
        // The bar as high as them, on their middle.
        ui.spacing_mut().interact_size = egui::vec2(FIGURES, slider_height(ui));
        ui.add(
            egui::Slider::new(value, range).step_by(0.1).fixed_decimals(1).custom_formatter(|v, _| skraft_i18n::number(&format!("{v:.1}"))),
        )
    })
    .inner
}

/// [`slider`] from 0 to `max` for a value along each axis, `width` wide in all: one for the three,
/// or, `apart` (or as they differ), one an axis. The link at its right end sets which; linked
/// again, the three take the largest. Published as `handle` (`:y` and `:z` for the other axes,
/// `:link` for the link, `:value` for the first one's figures). The sliders' response, the link's left out.
pub(crate) fn axes_slider(
    ui: &mut egui::Ui,
    value: &mut glam::DVec3,
    apart: &mut bool,
    max: f64,
    width: f32,
    handle: &str,
) -> egui::Response {
    /// The link's side and its icon's, the axes' letters' room.
    const LINK: f32 = 20.0;
    const LINK_ICON: f32 = 16.0;
    const LETTER: f32 = 10.0;
    let split = *apart || value.x != value.y || value.y != value.z;
    let published = |suffix: &str, r: &egui::Response| crate::kit::handles::publish(|| format!("{handle}{suffix}"), r.rect);
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        let row = |ui: &mut egui::Ui, value: &mut f64, letter: Option<&str>, link: bool| {
            ui.horizontal(|ui| {
                let mut room = width - LINK - 4.0;
                if let Some(letter) = letter {
                    room -= LETTER + 4.0;
                    ui.add_sized([LETTER, slider_height(ui)], egui::Label::new(letter).selectable(false));
                }
                let r = slider(ui, value, 0.0..=max, room);
                let link = link.then(|| {
                    let (icon, tip) =
                        if split { (icons::UNLINK, t!("kit.axes.link_tip")) } else { (icons::LINK, t!("kit.axes.unlink_tip")) };
                    super::IconButton::new(icon, LINK, LINK_ICON).look(super::Look::Veil).show(ui).tip(tip)
                });
                (r, link)
            })
            .inner
        };
        let figures = |r: &egui::Response| {
            let figures = egui::Rect::from_min_max(egui::pos2(r.rect.right() - FIGURES, r.rect.top()), r.rect.max);
            crate::kit::handles::publish(|| format!("{handle}:value"), figures);
        };
        let (mut all, link) = if split {
            let (x, link) = row(ui, &mut value.x, Some("X"), true);
            let (y, _) = row(ui, &mut value.y, Some("Y"), false);
            let (z, _) = row(ui, &mut value.z, Some("Z"), false);
            published("", &x);
            figures(&x);
            published(":y", &y);
            published(":z", &z);
            (x | y | z, link)
        } else {
            let mut one = value.x;
            let (r, link) = row(ui, &mut one, None, true);
            *value = glam::DVec3::splat(one);
            published("", &r);
            figures(&r);
            (r, link)
        };
        if let Some(link) = link {
            published(":link", &link);
            if link.clicked() {
                *apart = !split;
                if split {
                    *value = glam::DVec3::splat(value.max_element());
                }
                all.mark_changed();
            }
        }
        all
    })
    .inner
}

/// A row's name (a body's, a component's) edited in place in its navigator row (docs/model/bodies.md#body-names), under the key
/// `id`: the name `current` wholly selected as it opens, to be typed over. Enter or a click away
/// gives the text typed — empty: the name cleared —, Esc nothing: `Some` once done, `Some(None)`
/// when nothing changes; None while it is edited.
pub(crate) fn rename_field(ui: &mut egui::Ui, id: egui::Id, current: &str) -> Option<Option<String>> {
    let (text_id, started) = (id.with("text"), id.with("started"));
    let first = !ui.data(|d| d.get_temp::<bool>(started).unwrap_or(false));
    let mut text = ui.data(|d| d.get_temp::<String>(text_id)).unwrap_or_else(|| current.to_owned());
    // Centred in the row as the name it replaces: egui's theme gives the field the row's height
    // (`interact_size`), taller than a line of text, and would keep the text at its top.
    let edit = egui::TextEdit::singleline(&mut text)
        .id(id.with("edit"))
        .desired_width(ui.available_width())
        .margin(egui::vec2(2.0, 0.0))
        .align(egui::Align2::LEFT_CENTER);
    let r = ui.add(edit);
    let done = |ui: &mut egui::Ui| ui.data_mut(|d| (d.remove::<String>(text_id), d.remove::<bool>(started)));
    // Focused and all of it selected as it opens (and whenever focus comes back to it).
    if first || r.gained_focus() {
        if first {
            r.request_focus();
            ui.data_mut(|d| d.insert_temp(started, true));
        }
        select_all(ui, &r, &text);
    }
    // egui's focus, as `framed_field`'s (the window not the system's focused one).
    let focused = ui.memory(|m| m.has_focus(r.id));
    if r.lost_focus() || (!first && !focused && !r.gained_focus()) {
        done(ui);
        let escaped = ui.input(|i| i.key_pressed(egui::Key::Escape));
        let name = text.trim();
        return Some((!escaped && name != current).then(|| name.to_owned()));
    }
    ui.data_mut(|d| d.insert_temp(text_id, text));
    None
}

#[cfg(test)]
mod clear_tests {
    use super::*;
    use crate::kit::handles;

    /// One frame of a length field showing `shown`, the events given; what it applied.
    fn frame(ctx: &egui::Context, events: Vec<egui::Event>, shown: &str) -> (Option<String>, String, bool) {
        frame_reset(ctx, events, shown, Reset::Empty)
    }

    /// [`frame`], its « × » putting `reset` back (a number's).
    fn frame_reset(ctx: &egui::Context, events: Vec<egui::Event>, shown: &str, reset: Reset) -> (Option<String>, String, bool) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 100.0))),
            events,
            ..Default::default()
        };
        handles::frame_start();
        let mut out = None;
        let id = egui::Id::unique("t");
        ctx.run_ui(input, |ui| {
            let f = Field { lit: true, blur_applies: false, handle: Some("option:t".into()), reset, ..Field::number(80.0, "0") };
            out = framed_field(ui, id, shown, shown, f);
        })
        .textures_delta
        .clear();
        let text = ctx.data(|d| d.get_temp::<String>(id)).unwrap_or_default();
        let focused = ctx.memory(|m| m.has_focus(id.with("field")));
        (out, text, focused)
    }

    fn click(ctx: &egui::Context, at: egui::Pos2, shown: &str) -> Vec<(Option<String>, String, bool)> {
        let press =
            |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        vec![
            frame(ctx, vec![egui::Event::PointerMoved(at)], shown),
            frame(ctx, vec![press(true)], shown),
            frame(ctx, vec![press(false)], shown),
            frame(ctx, vec![], shown),
            frame(ctx, vec![], shown),
        ]
    }

    #[test]
    fn its_cross_empties_the_field_to_type_in() {
        handles::set_enabled(true);
        let ctx = egui::Context::default();
        frame(&ctx, vec![], "20");
        frame(&ctx, vec![], "20");
        let cross = handles::find("option:t:clear").expect("the cross drawn").rect.center();
        let field = handles::find("option:t").expect("the field").rect.center();
        // Not focused: the cross empties it, focused.
        let steps = click(&ctx, cross, "20");
        assert_eq!(steps.last().unwrap(), &(None, String::new(), true), "{steps:?}");
        // Focused first, then the cross.
        frame(
            &ctx,
            vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Default::default(),
            }],
            "20",
        );
        click(&ctx, field, "20");
        let steps = click(&ctx, cross, "20");
        assert_eq!(steps.last().unwrap(), &(None, String::new(), true), "{steps:?}");
    }

    /// Lines typed are applied as the button is pressed elsewhere, once, before a click there is one.
    #[test]
    fn pressing_elsewhere_applies_the_lines_typed() {
        let ctx = egui::Context::default();
        let id = egui::Id::unique("area");
        let mut heights = Vec::new();
        let mut run = |events: Vec<egui::Event>, shown: &str| {
            let screen_rect = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0)));
            let input = egui::RawInput { screen_rect, events, ..Default::default() };
            let mut out = None;
            ctx.run_ui(input, |ui| {
                let r = ui.scope(|ui| framed_area(ui, id, shown, Field::text(160.0)));
                heights.push(r.response.rect.height());
                out = r.inner;
            })
            .textures_delta
            .clear();
            out
        };
        run(vec![], "a");
        ctx.memory_mut(|m| m.request_focus(id.with("field")));
        run(vec![], "a");
        let enter =
            |pressed| egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed, repeat: false, modifiers: Default::default() };
        for text in ["b", "c"] {
            assert_eq!(run(vec![enter(true), enter(false), egui::Event::Text(text.into())], "a"), None);
        }
        run(vec![], "a");
        let at = egui::pos2(380.0, 280.0);
        let button =
            |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        run(vec![egui::Event::PointerMoved(at)], "a");
        let typed = run(vec![button(true)], "a").expect("applied at the press");
        let mut lines: Vec<&str> = typed.lines().collect();
        lines.sort_unstable();
        assert_eq!(lines, ["a", "b", "c"]);
        assert_eq!((run(vec![button(false)], &typed), run(vec![], &typed)), (None, None), "once");
        assert!(heights.last() > heights.first(), "as high as its lines");
    }

    #[test]
    fn its_cross_is_as_far_from_the_text_as_from_the_edge() {
        handles::set_enabled(true);
        let ctx = egui::Context::default();
        frame(&ctx, vec![], "20");
        frame(&ctx, vec![], "20");
        let cross = handles::find("option:t:clear").expect("the cross drawn").rect;
        let field = handles::find("option:t").expect("the field").rect;
        let text = ctx.read_response(egui::Id::unique("t").with("field")).expect("the text").rect;
        assert_eq!(cross.left() - text.right(), field.right() - cross.right());
    }

    #[test]
    fn a_field_without_reset_has_no_cross() {
        handles::set_enabled(true);
        let ctx = egui::Context::default();
        frame_reset(&ctx, vec![], "20", Reset::None);
        frame_reset(&ctx, vec![], "20", Reset::None);
        assert!(handles::find("option:t:clear").is_none());
        let field = handles::find("option:t").expect("the field").rect;
        let text = ctx.read_response(egui::Id::unique("t").with("field")).expect("the text").rect;
        // Its text as far from both edges.
        assert_eq!(field.right() - text.right(), text.left() - field.left());
    }

    /// The outline goes over the add-on's box, at rest, hovered and focused.
    #[test]
    fn its_outline_is_over_its_add_on() {
        let ctx = egui::Context::default();
        let id = egui::Id::unique("a");
        let mut widths = Vec::new();
        let mut run = |events: Vec<egui::Event>| {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 100.0))),
                events,
                ..Default::default()
            };
            let mut field = egui::Rect::NOTHING;
            let mut out = ctx.run_ui(input, |ui| {
                let f = Field { addon: Some(Addon::Letter("X", egui::Color32::RED)), ..Field::number(120.0, "0") };
                field = ui.scope(|ui| framed_field(ui, id, "20", "20", f)).response.rect;
            });
            out.textures_delta.clear();
            let rects: Vec<_> = out
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    egui::Shape::Rect(r) => Some(r),
                    _ => None,
                })
                .collect();
            let side = crate::kit::widgets::OPTION_HEIGHT;
            let addon = rects.iter().position(|r| r.rect.size() == egui::Vec2::splat(side)).expect("the add-on's box");
            let outline = rects.iter().position(|r| r.stroke.width > 0.0 && r.rect.width() == 120.0).expect("the outline");
            assert!(outline > addon, "the outline under the add-on");
            widths.push(rects[outline].stroke);
            field.center()
        };
        run(vec![]);
        let at = run(vec![]);
        run(vec![egui::Event::PointerMoved(at)]);
        run(vec![]);
        ctx.memory_mut(|m| m.request_focus(id.with("field")));
        run(vec![]);
        // The three states were seen: at rest, hovered, focused.
        assert_ne!(widths[1], widths[3]);
        assert_eq!(widths[4].width, 2.0);
    }

    #[test]
    fn a_number_s_cross_puts_its_default_back() {
        handles::set_enabled(true);
        let ctx = egui::Context::default();
        let run = |events| frame_reset(&ctx, events, "20", Reset::To("2"));
        run(vec![]);
        run(vec![]);
        let cross = handles::find("option:t:clear").expect("the cross drawn").rect.center();
        let press = |pressed| egui::Event::PointerButton {
            pos: cross,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        run(vec![egui::Event::PointerMoved(cross)]);
        run(vec![press(true)]);
        // Applied at once, not focused.
        assert_eq!(run(vec![press(false)]), (Some("2".into()), String::new(), false));
        // At its default already: shown still, applying nothing.
        let at = |events| frame_reset(&ctx, events, "2", Reset::To("2"));
        at(vec![]);
        assert!(handles::find("option:t:clear").is_some(), "always shown");
        at(vec![press(true)]);
        assert_eq!(at(vec![press(false)]).0, None);
    }
}
