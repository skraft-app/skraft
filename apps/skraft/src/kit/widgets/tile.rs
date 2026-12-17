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
    let pad = egui::vec2(6.0, 2.0);
    let (rect, r) = ui.allocate_exact_size(galley.size() + 2.0 * pad, sense);
    ui.painter().rect_filled(rect, 4.0, fill[usize::from(r.hovered())]);
    ui.painter().galley(rect.min + pad, galley, ink);
    r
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
