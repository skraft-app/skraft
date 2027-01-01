//! The frame every text field of the kit is drawn in (docs/ui/interface.md#widgets), OpenCutList's
//! `jquery.ladb.abstract-textinput.js`: its outline telling its state, tools on its left (an
//! axis' letter, a list row's grip, a unit's pill) and on its right (the « × » resetting it, a
//! menu's chevron), what is typed between them. [`framed_field`](super::framed_field),
//! [`live_field`](super::live_field), a [`size_list`](super::size_list)'s rows and a
//! [`std_attributes`](super::std_attributes)' values are drawn in it.

use super::button::{OPTION_HEIGHT, TEXT_RISE, faded};
use super::field::field_stroke;
use crate::kit::handles;

/// The room around a tool within the frame, above, under and beside it, and the side of a
/// square tool (points).
pub(super) const TOOL_MARGIN: f32 = 4.0;
pub(super) const TOOL_SIDE: f32 = OPTION_HEIGHT - 2.0 * TOOL_MARGIN;
/// The room between the text and the frame, or a tool on its left (points); a tool on its right
/// has its own [`TOOL_MARGIN`] there, as on its other sides.
pub(super) const TEXT_PAD: f32 = 6.0;
/// A grip's width (points).
const GRIP_WIDTH: f32 = 12.0;
/// A pill's room around its text, and its triangle's (points).
const PILL_PAD: f32 = 6.0;
const TRIANGLE: f32 = 8.0;
/// An add-on's width in a shared frame, and all that is around a value there (points).
const JOINED_ADDON: f32 = 22.0;
pub(super) const JOINED_AROUND: f32 = JOINED_ADDON + TEXT_PAD + 4.0;
/// An add-on's icon's side (points).
const ADDON_ICON: f32 = 14.0;
/// Half the « × »'s arms (points).
const CROSS: f32 = 4.0;

/// What is before a field's value, on a box along its frame's left edge, in a colour.
#[derive(Clone, Copy)]
pub(crate) enum Addon<'a> {
    /// An axis' `X`.
    Letter(&'a str, egui::Color32),
    /// What no letter says (an angle).
    Icon(&'a egui::ImageSource<'static>, egui::Color32),
}

/// A tool of a [`TextInput`].
#[derive(Clone, Copy)]
pub(super) enum Tool<'a> {
    /// A letter or an icon on a box along the frame's left edge (an axis' `X`).
    Addon(Addon<'a>),
    /// A list row's grip, dragged to move the row ([`list_frame`](super::size::list_frame)).
    Grip,
    /// A unit, its pill clicked to list the others (the caller's menu, on its response).
    Pill(&'a str),
    /// The « × » putting a number's default back or emptying a text, always shown.
    Clear { tip: &'a str },
    /// A chevron: the field opens a menu.
    Chevron,
    /// A chevron clicked to list the usual values of a field typed in (the caller's menu, on its
    /// response).
    List,
    /// « + »: a menu of what goes in the text (the caller's, on its response).
    Insert { tip: &'a str },
    /// « ↗ » opening `url` in the browser, shown while it is not empty.
    Link { url: &'a str, tip: &'a str },
    /// A pencil: what is shown is set elsewhere, opened there (the caller's, on its response).
    Edit { tip: &'a str },
}

/// Which tool a response is a [`Shown`]'s.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ToolKind {
    Addon,
    Grip,
    Pill,
    Clear,
    Chevron,
    List,
    Insert,
    Link,
    Edit,
}

impl Tool<'_> {
    fn kind(&self) -> ToolKind {
        match self {
            Tool::Addon(..) => ToolKind::Addon,
            Tool::Grip => ToolKind::Grip,
            Tool::Pill(_) => ToolKind::Pill,
            Tool::Clear { .. } => ToolKind::Clear,
            Tool::Chevron => ToolKind::Chevron,
            Tool::List => ToolKind::List,
            Tool::Insert { .. } => ToolKind::Insert,
            Tool::Link { .. } => ToolKind::Link,
            Tool::Edit { .. } => ToolKind::Edit,
        }
    }
}

/// A text field's frame, its tools laid from its edges inwards.
pub(super) struct TextInput<'a> {
    /// What its tools' ids derive from.
    id: egui::Id,
    width: f32,
    /// What its outline tells: typed in or its menu open, lit (a tool option's value set), what
    /// is typed cannot be read.
    focused: bool,
    lit: bool,
    bad: bool,
    hovered: bool,
    /// Not typed in: its ground the card's, its outline as at rest.
    fixed: bool,
    /// In a frame it shares with others, which draws it.
    joined: bool,
    /// Its height: a line's, or more for lines (its tools at its top).
    height: f32,
    left: Vec<Tool<'a>>,
    right: Vec<Tool<'a>>,
    /// Its name among the named handles, and its tools' (`<handle>:clear`, `<handle>:unit`, `<handle>:list`).
    handle: Option<String>,
}

/// A [`TextInput`] as drawn: what its content returned, its frame's response, its tools'.
pub(super) struct Shown<R> {
    pub(super) inner: R,
    pub(super) frame: egui::Response,
    tools: Vec<(ToolKind, egui::Response)>,
}

impl<R> Shown<R> {
    /// The response of its tool of `kind`, if shown.
    pub(super) fn tool(&self, kind: ToolKind) -> Option<&egui::Response> {
        self.tools.iter().find(|(k, _)| *k == kind).map(|(_, r)| r)
    }

    /// Whether its tool of `kind` was clicked.
    pub(super) fn clicked(&self, kind: ToolKind) -> bool {
        self.tool(kind).is_some_and(|r| r.clicked())
    }
}

impl<'a> TextInput<'a> {
    pub(super) fn new(id: egui::Id, width: f32) -> Self {
        TextInput {
            id,
            width,
            focused: false,
            lit: false,
            bad: false,
            hovered: false,
            fixed: false,
            joined: false,
            height: OPTION_HEIGHT,
            left: Vec::new(),
            right: Vec::new(),
            handle: None,
        }
    }

    /// Its state: typed in (or its menu open), hovered (its text, which the frame lies under).
    pub(super) fn state(mut self, focused: bool, hovered: bool) -> Self {
        (self.focused, self.hovered) = (focused, hovered);
        self
    }

    pub(super) fn lit(mut self, lit: bool) -> Self {
        self.lit = lit;
        self
    }

    /// Taller than a line (a text of several), its tools staying at its top.
    pub(super) fn height(mut self, height: f32) -> Self {
        self.height = height;
        self
    }

    pub(super) fn bad(mut self, bad: bool) -> Self {
        self.bad = bad;
        self
    }

    /// Shown, not typed in.
    pub(super) fn fixed(mut self) -> Self {
        self.fixed = true;
        self
    }

    /// In a frame drawn by the caller, around others too ([`joined_fields`](super::joined_fields)).
    pub(super) fn joined(mut self) -> Self {
        self.joined = true;
        self
    }

    /// A tool on the left, after those before it.
    pub(super) fn left(mut self, tool: Tool<'a>) -> Self {
        self.left.push(tool);
        self
    }

    /// A tool on the right, before those before it (the first the rightmost).
    pub(super) fn right(mut self, tool: Tool<'a>) -> Self {
        self.right.push(tool);
        self
    }

    pub(super) fn handle(mut self, handle: Option<String>) -> Self {
        self.handle = handle;
        self
    }

    /// Draws it: `content` lays what is typed in the room left between the tools.
    pub(super) fn show<R>(self, ui: &mut egui::Ui, content: impl FnOnce(&mut egui::Ui, egui::Rect) -> R) -> Shown<R> {
        // Neither the frame nor its tools take Tab, which goes from a field's text to the next
        // one's (docs/ui/interface.md#forms): `Sense::CLICK`, `Sense::DRAG`, not focusable.
        let (rect, frame) = ui.allocate_exact_size(egui::vec2(self.width, self.height), egui::Sense::CLICK);
        if let Some(name) = &self.handle {
            handles::publish(|| name.clone(), rect);
        }
        let v = ui.visuals().clone();
        // Faded with its card while it is translucent (the option bar's), its text not.
        let alpha = crate::kit::style::fill_alpha(ui);
        let mut stroke = field_stroke(&v, self.focused, self.lit, !self.fixed && (self.hovered || frame.hovered()));
        if self.bad {
            stroke.color = v.error_fg_color;
        }
        let stroke = faded(stroke, alpha);
        let radius = v.widgets.inactive.corner_radius;
        let ground = if self.fixed { v.widgets.inactive.weak_bg_fill } else { v.extreme_bg_color };
        if !self.joined {
            ui.painter().rect_filled(rect, radius, ground.gamma_multiply(alpha));
        }

        // The tools' places, from the edges inwards.
        let font = egui::TextStyle::Body.resolve(ui.style());
        let mut left = rect.left();
        let mut places = Vec::new();
        for tool in &self.left {
            let (at, next) = match tool {
                Tool::Addon(..) if self.joined => {
                    (egui::Rect::from_min_size(rect.min, egui::vec2(JOINED_ADDON, OPTION_HEIGHT)), JOINED_ADDON)
                }
                Tool::Addon(..) => (egui::Rect::from_min_size(rect.min, egui::Vec2::splat(OPTION_HEIGHT)), OPTION_HEIGHT),
                Tool::Grip => {
                    let at = egui::Rect::from_min_size(egui::pos2(left + TOOL_MARGIN, rect.top()), egui::vec2(GRIP_WIDTH, OPTION_HEIGHT));
                    (at, TOOL_MARGIN + GRIP_WIDTH)
                }
                Tool::Pill(text) => {
                    let w = ui.painter().layout_no_wrap(text.to_string(), font.clone(), egui::Color32::PLACEHOLDER).size().x;
                    let at = egui::Rect::from_min_size(
                        egui::pos2(left + TOOL_MARGIN, rect.top() + TOOL_MARGIN),
                        egui::vec2(w + 2.0 * PILL_PAD + TRIANGLE, TOOL_SIDE),
                    );
                    (at, TOOL_MARGIN + at.width())
                }
                Tool::Clear { .. } | Tool::Chevron | Tool::List | Tool::Insert { .. } | Tool::Link { .. } | Tool::Edit { .. } => {
                    let at =
                        egui::Rect::from_min_size(egui::pos2(left + TOOL_MARGIN, rect.top() + TOOL_MARGIN), egui::Vec2::splat(TOOL_SIDE));
                    (at, TOOL_MARGIN + TOOL_SIDE)
                }
            };
            left += next;
            places.push((*tool, at));
        }
        let mut right = rect.right();
        for tool in &self.right {
            // A square each, the same room above, under and beside it.
            let at = egui::Rect::from_min_size(
                egui::pos2(right - TOOL_MARGIN - TOOL_SIDE, rect.top() + TOOL_MARGIN),
                egui::Vec2::splat(TOOL_SIDE),
            );
            right -= TOOL_MARGIN + TOOL_SIDE;
            places.push((*tool, at));
        }
        // The add-ons' boxes, then the outline over them, whole whatever its state.
        for (tool, at) in &places {
            if let Tool::Addon(..) = tool
                && !self.joined
            {
                let corners = egui::CornerRadius { nw: radius.nw, sw: radius.sw, ne: 0, se: 0 };
                let ground = v.widgets.inactive.bg_fill.lerp_to_gamma(v.text_color(), 0.04).gamma_multiply(alpha);
                ui.painter().rect_filled(*at, corners, ground);
                ui.painter().vline(at.right(), at.y_range(), faded(v.widgets.noninteractive.bg_stroke, alpha));
            }
        }
        if !self.joined {
            ui.painter().rect_stroke(rect, radius, stroke, egui::StrokeKind::Inside);
        }
        // A tool as far from the text as from the frame's edge.
        let right_pad = if self.right.is_empty() { TEXT_PAD } else { TOOL_MARGIN };
        let left = if self.joined { left } else { left + TEXT_PAD };
        let text = egui::Rect::from_x_y_ranges(left..=(right - right_pad).max(left), rect.y_range());
        let inner = content(ui, text);

        // The tools over what is typed: theirs the pointer where they are.
        let mut tools = Vec::new();
        for (tool, at) in places {
            let key = self.id.with(("text_input_tool", tool.kind() as u8));
            match tool {
                Tool::Addon(Addon::Icon(icon, color)) => {
                    let at = egui::Rect::from_center_size(at.center(), egui::Vec2::splat(ADDON_ICON));
                    egui::Image::new(icon.clone()).tint(color).paint_at(ui, at);
                }
                Tool::Addon(Addon::Letter(letter, color)) => {
                    let font = egui::TextStyle::Button.resolve(ui.style());
                    ui.painter().text(at.center() - egui::vec2(0.0, TEXT_RISE), egui::Align2::CENTER_CENTER, letter, font, color);
                }
                Tool::Grip => {
                    let r = ui.interact(at, key, egui::Sense::DRAG).on_hover_cursor(egui::CursorIcon::Grab);
                    paint_grip(ui, at, r.hovered() || r.dragged());
                    tools.push((ToolKind::Grip, r));
                }
                Tool::Pill(label) => {
                    let r = ui.interact(at, key, egui::Sense::CLICK).on_hover_cursor(egui::CursorIcon::PointingHand);
                    let fill = if r.hovered() { v.widgets.hovered.weak_bg_fill } else { v.widgets.inactive.weak_bg_fill };
                    ui.painter().rect_filled(at, radius, fill);
                    let galley = ui.painter().layout_no_wrap(label.to_owned(), font.clone(), v.text_color());
                    let text_at = egui::pos2(at.left() + PILL_PAD, at.center().y - galley.size().y / 2.0 - TEXT_RISE);
                    ui.painter().galley(text_at, galley, v.text_color());
                    let tip = egui::pos2(at.right() - PILL_PAD - TRIANGLE / 2.0 + 2.0, at.center().y);
                    triangle(ui, tip, v.text_color());
                    if let Some(name) = &self.handle {
                        handles::publish(|| format!("{name}:unit"), at);
                    }
                    tools.push((ToolKind::Pill, r));
                }
                Tool::Clear { tip } => {
                    let r = ui.interact(at, key, egui::Sense::CLICK).on_hover_cursor(egui::CursorIcon::PointingHand);
                    // Always there, so faint at rest; the text's ink when hovered.
                    let ink = if r.hovered() { v.text_color() } else { v.weak_text_color().gamma_multiply(0.55) };
                    let (c, d) = (at.center(), CROSS);
                    let stroke = egui::Stroke::new(1.2, ink);
                    ui.painter().line_segment([c + egui::vec2(-d, -d), c + egui::vec2(d, d)], stroke);
                    ui.painter().line_segment([c + egui::vec2(-d, d), c + egui::vec2(d, -d)], stroke);
                    if let Some(name) = &self.handle {
                        handles::publish(|| format!("{name}:clear"), at);
                    }
                    let r = if tip.is_empty() { r } else { r.on_hover_text(tip) };
                    tools.push((ToolKind::Clear, r));
                }
                Tool::Chevron => {
                    let ink = ui.visuals().text_color();
                    crate::kit::icons::chevron(ui, at.center(), 14.0, ink, 0.0);
                }
                Tool::List => {
                    let r = ui.interact(at, key, egui::Sense::CLICK).on_hover_cursor(egui::CursorIcon::PointingHand);
                    crate::kit::icons::chevron(ui, at.center(), 14.0, v.text_color(), 0.0);
                    if let Some(name) = &self.handle {
                        handles::publish(|| format!("{name}:list"), at);
                    }
                    tools.push((ToolKind::List, r));
                }
                Tool::Insert { tip } => {
                    let r = ui.interact(at, key, egui::Sense::CLICK).on_hover_cursor(egui::CursorIcon::PointingHand);
                    let ink = if r.hovered() || super::menu_open(&r) { v.text_color() } else { v.weak_text_color() };
                    let icon = egui::Rect::from_center_size(at.center(), egui::Vec2::splat(12.0));
                    egui::Image::new(crate::kit::icons::ADD).tint(ink).paint_at(ui, icon);
                    if let Some(name) = &self.handle {
                        handles::publish(|| format!("{name}:insert"), at);
                    }
                    tools.push((ToolKind::Insert, r.on_hover_text(tip)));
                }
                Tool::Edit { tip } => {
                    let r = ui.interact(at, key, egui::Sense::CLICK).on_hover_cursor(egui::CursorIcon::PointingHand);
                    let ink = if r.hovered() { v.text_color() } else { v.weak_text_color() };
                    let icon = egui::Rect::from_center_size(at.center(), egui::Vec2::splat(14.0));
                    egui::Image::new(crate::kit::icons::EDIT).tint(ink).paint_at(ui, icon);
                    if let Some(name) = &self.handle {
                        handles::publish(|| format!("{name}:edit"), at);
                    }
                    tools.push((ToolKind::Edit, r.on_hover_text(tip)));
                }
                Tool::Link { url, tip } => {
                    if url.is_empty() {
                        continue;
                    }
                    let r = ui.interact(at, key, egui::Sense::CLICK).on_hover_cursor(egui::CursorIcon::PointingHand);
                    let ink = if r.hovered() { v.text_color() } else { v.weak_text_color() };
                    let icon = egui::Rect::from_center_size(at.center(), egui::Vec2::splat(12.0));
                    egui::Image::new(crate::kit::icons::LINK_OUT).tint(ink).paint_at(ui, icon);
                    if let Some(name) = &self.handle {
                        handles::publish(|| format!("{name}:open"), at);
                    }
                    let r = r.on_hover_text(tip);
                    if r.clicked() {
                        // The app's own command: egui's `open_url` needs eframe's links, off here.
                        crate::system::open::url(ui.ctx(), url.to_owned());
                    }
                    tools.push((ToolKind::Link, r));
                }
            }
        }
        Shown { inner, frame, tools }
    }
}

/// A grip, OpenCutList's: a small triangle up over one down, `lit` while hovered or dragged.
pub(super) fn paint_grip(ui: &egui::Ui, at: egui::Rect, lit: bool) {
    let v = ui.visuals();
    let ink = if lit { v.text_color() } else { v.weak_text_color() };
    let c = at.center();
    let (w, h, gap) = (3.5, 3.5, 1.5);
    let up = vec![c + egui::vec2(-w, -gap), c + egui::vec2(w, -gap), c + egui::vec2(0.0, -gap - h)];
    let down = vec![c + egui::vec2(-w, gap), c + egui::vec2(w, gap), c + egui::vec2(0.0, gap + h)];
    for points in [up, down] {
        ui.painter().add(egui::Shape::convex_polygon(points, ink, egui::Stroke::NONE));
    }
}

/// A small downward triangle centred on `at`: a pill's menu.
fn triangle(ui: &egui::Ui, at: egui::Pos2, ink: egui::Color32) {
    let s = 3.0;
    let points = vec![at + egui::vec2(-s, -s / 2.0), at + egui::vec2(s, -s / 2.0), at + egui::vec2(0.0, s)];
    ui.painter().add(egui::Shape::convex_polygon(points, ink, egui::Stroke::NONE));
}

/// A grip alone, before what is not a [`TextInput`] (a [`std_attributes`](super::std_attributes)
/// row's standard), `width` wide: its response, to drag.
pub(super) fn grip(ui: &mut egui::Ui, width: f32) -> egui::Response {
    let (at, r) = ui.allocate_exact_size(egui::vec2(width, OPTION_HEIGHT), egui::Sense::DRAG);
    let r = r.on_hover_cursor(egui::CursorIcon::Grab);
    paint_grip(ui, at, r.hovered() || r.dragged());
    r
}
