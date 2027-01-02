//! The nine points of a box to choose one of (docs/ui/interface.md#widgets).

use crate::kit::handles;
use crate::kit::style::Tip;

/// The side of a point, and of the one chosen (points).
const DOT: f32 = 5.0;
const CHOSEN: f32 = 9.0;

/// How the point of a [`point_grid`] in use is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PointUse {
    /// Chosen: full.
    Chosen,
    /// Taken for want of a choice: hollow.
    Default,
}

/// The nine points of a box — its corners, its sides' middles, its center —, `side` wide, row by
/// row from the top: `used` the one in use, each named by `tip` under the pointer and published
/// as `<handle>:<k>`. The one clicked.
pub(crate) fn point_grid(
    ui: &mut egui::Ui,
    side: f32,
    used: (usize, PointUse),
    tip: impl Fn(usize) -> String,
    handle: &str,
) -> Option<usize> {
    let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(side), egui::Sense::hover());
    let v = ui.visuals().clone();
    let cell = side / 3.0;
    // Through the points of the edges.
    let frame = rect.shrink(cell / 2.0);
    ui.painter().rect(frame, 0.0, v.extreme_bg_color, v.widgets.noninteractive.bg_stroke, egui::StrokeKind::Middle);
    let accent = v.selection.stroke.color;
    let mut clicked = None;
    for k in 0..9 {
        let at = rect.min + egui::vec2((k % 3) as f32 + 0.5, (k / 3) as f32 + 0.5) * cell;
        let zone = egui::Rect::from_center_size(at, egui::Vec2::splat(cell));
        let r = ui.interact(zone, ui.make_persistent_id((handle, k)), egui::Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        handles::publish(|| format!("{handle}:{k}"), zone);
        let square = |s: f32| egui::Rect::from_center_size(at, egui::Vec2::splat(s));
        match used {
            (u, PointUse::Chosen) if u == k => {
                ui.painter().rect_filled(square(CHOSEN), 1.0, accent);
            }
            (u, PointUse::Default) if u == k => {
                ui.painter().rect(square(CHOSEN - 1.0), 1.0, v.extreme_bg_color, egui::Stroke::new(1.5, accent), egui::StrokeKind::Inside);
            }
            _ if r.hovered() => {
                ui.painter().rect_filled(square(CHOSEN), 1.0, v.text_color());
            }
            _ => {
                ui.painter().rect_filled(square(DOT), 0.0, v.weak_text_color());
            }
        }
        if r.clicked() {
            clicked = Some(k);
        }
        // Over them all: under one, it would hide the next ones.
        r.tip_by(rect, egui::RectAlign::TOP, &tip(k));
    }
    clicked
}
