//! A tile of a grid or a strip of pictures (docs/ui/interface.md#widgets): the catalog cards'
//! components and materials, a cutting diagram's sheets and bars.

/// A tile's outline around its picture `rect`: the selection's colour, 2 pt, when `selected`;
/// egui's hovered stroke when `hovered`; else the outlines' colour.
pub(crate) fn tile_outline(ui: &egui::Ui, rect: egui::Rect, selected: bool, hovered: bool) {
    let v = ui.visuals();
    let stroke = if selected {
        egui::Stroke::new(2.0, v.selection.stroke.color)
    } else if hovered {
        v.widgets.hovered.bg_stroke
    } else {
        egui::Stroke::new(1.0, v.widgets.noninteractive.bg_stroke.color)
    };
    ui.painter().rect_stroke(rect, 4.0, stroke, egui::StrokeKind::Inside);
}

/// A pill of `text`, small, in `ink`, laid out in a row (the title bar's badges: a newer
/// version, a dev build): on `fill[0]`, `fill[1]` while hovered — the same for one only hovered
/// for its tip.
pub(crate) fn pill(ui: &mut egui::Ui, text: String, fill: [egui::Color32; 2], ink: egui::Color32, sense: egui::Sense) -> egui::Response {
    let font = egui::TextStyle::Small.resolve(ui.style());
    let galley = ui.painter().layout_no_wrap(text, font, ink);
    let (rect, r) = ui.allocate_exact_size(galley.size() + 2.0 * PILL_PAD, sense);
    paint_pill(ui.painter(), rect, galley, Some(fill[usize::from(r.hovered())]), ink, 4.0);
    r
}

/// The room around a pill's text (points).
const PILL_PAD: egui::Vec2 = egui::vec2(6.0, 2.0);

/// A [`pill`] painted over what is drawn, not laid out: `text` in `font` and `ink`, `anchor`
/// its point `align` (the middle of its top: over a tile's edge), on `fill`, or ringed in `ink`
/// when none; fully round (the support box's « Suggéré », « Mécène »). Its place.
pub(crate) fn pill_at(
    painter: &egui::Painter,
    anchor: egui::Pos2,
    align: egui::Align2,
    text: String,
    font: egui::FontId,
    fill: Option<egui::Color32>,
    ink: egui::Color32,
) -> egui::Rect {
    let galley = painter.layout_no_wrap(text, font, ink);
    let rect = align.anchor_size(anchor, galley.size() + 2.0 * PILL_PAD);
    paint_pill(painter, rect, galley, fill, ink, rect.height() / 2.0);
    rect
}

/// A pill's look in `rect`: `fill`, or its outline in `ink`; its text inside.
fn paint_pill(
    painter: &egui::Painter,
    rect: egui::Rect,
    galley: std::sync::Arc<egui::Galley>,
    fill: Option<egui::Color32>,
    ink: egui::Color32,
    radius: f32,
) {
    match fill {
        Some(fill) => painter.rect_filled(rect, radius, fill),
        None => painter.rect_stroke(rect, radius, egui::Stroke::new(1.0, ink), egui::StrokeKind::Inside),
    };
    painter.galley(rect.min + PILL_PAD, galley, ink);
}

/// A [`pill`] as a button of a bar, `height` high: `icon` and `text` in `ink`, semibold, on a
/// rounded fill, `fill[1]` while hovered (the title bar's « Soutenir »). Published as `handle`.
pub(crate) fn icon_pill(
    ui: &mut egui::Ui,
    icon: egui::ImageSource<'static>,
    text: String,
    fill: [egui::Color32; 2],
    ink: egui::Color32,
    height: f32,
    handle: &str,
) -> egui::Response {
    const ICON: f32 = 15.0;
    const PAD: f32 = 10.0;
    const GAP: f32 = 6.0;
    let galley = ui.painter().layout_no_wrap(text, crate::kit::style::semibold(13.0), ink);
    let size = egui::vec2(PAD + ICON + GAP + galley.size().x + PAD + 2.0, height);
    let (rect, r) = ui.allocate_exact_size(size, egui::Sense::click());
    crate::kit::handles::publish(|| handle.to_owned(), rect);
    ui.painter().rect_filled(rect, height / 2.0, fill[usize::from(r.hovered())]);
    let at = egui::Rect::from_center_size(egui::pos2(rect.left() + PAD + ICON / 2.0, rect.center().y), egui::Vec2::splat(ICON));
    egui::Image::new(icon).tint(ink).paint_at(ui, at);
    ui.painter().galley(egui::pos2(at.right() + GAP, rect.center().y - galley.size().y / 2.0), galley, ink);
    r.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// « ×n » over a tile's top right corner, on a pill of the card's colour, in `ink`.
pub(crate) fn count_badge(ui: &egui::Ui, rect: egui::Rect, n: u64, ink: egui::Color32) {
    let font = egui::TextStyle::Small.resolve(ui.style());
    let galley = ui.painter().layout_no_wrap(format!("×{n}"), font, ink);
    let pad = egui::vec2(4.0, 1.0);
    let min = egui::pos2(rect.max.x - galley.size().x - 2.0 * pad.x - 3.0, rect.min.y + 3.0);
    let r = egui::Rect::from_min_size(min, galley.size() + 2.0 * pad);
    ui.painter().rect_filled(r, r.height() / 2.0, ui.visuals().window_fill.gamma_multiply(0.85));
    ui.painter().galley(r.min + pad, galley, ink);
}
