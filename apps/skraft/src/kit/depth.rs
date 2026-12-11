//! The app's depths (docs/ui/interface.md#depths): the egui layer each kind of element is drawn
//! on, so that a modal box is over all the screen, whatever showed or was clicked last. Within a
//! layer egui stacks by recency (an area showing again or clicked goes to its top): the screen's
//! furniture and what comes over it are therefore never on the same layer.

use egui::{Context, Id, LayerId, Order};

/// Marks drawn under the cards: where a dragged card or pin would land.
pub(crate) const MARKS: Order = Order::Background;

/// The screen's furniture: the cards, docked or floating, the windows, the steps bar, the
/// validation, the drawing sheet's view framer bar.
pub(crate) const FURNITURE: Order = Order::Middle;

/// What comes and goes over the furniture: the modal boxes, the menus and popups, the keypad,
/// the loupe, the toasts.
pub(crate) const TRANSIENT: Order = Order::Foreground;

/// Over all: the tips, a dragged row's ghost, the zoom label, a dropped file's mark.
pub(crate) const TIPS: Order = Order::Tooltip;

/// Whether a layer leaves what is under it to be pointed at: a mark's or a tip's.
pub(crate) fn lets_through(order: Order) -> bool {
    order == MARKS || order == TIPS
}

/// Keeps the area `id` of the layer `order` over the others of its layer that are not kept so,
/// however recently they showed: a floating card or a window over the docked cards and the
/// steps bar, the toasts over a modal box. To call at each pass the area is shown, and only then
/// (it counts the area as shown). Those kept so stack by recency among themselves.
pub(crate) fn keep_on_top(ctx: &Context, order: Order, id: Id) {
    ctx.memory_mut(|m| m.areas_mut().move_to_top(LayerId::new(order, id)));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The layer on top at the screen's centre after a pass showing a modal box there, and
    /// `furniture` (an area that was not shown before) and / or the toasts kept on top.
    fn top_after(furniture: bool, toasts: bool) -> LayerId {
        let ctx = Context::default();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0));
        let center = screen.center();
        let area = |ctx: &Context, order: Order, id: &str| {
            egui::Area::new(Id::unique(id))
                .order(order)
                .fixed_pos(center - egui::vec2(50.0, 50.0))
                .show(ctx, |ui| ui.allocate_space(egui::vec2(100.0, 100.0)));
        };
        let pass = |more: bool| {
            let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
            ctx.run_ui(input, |ui| {
                egui::Modal::new(Id::unique("box")).show(ui.ctx(), |ui| ui.allocate_space(egui::vec2(300.0, 300.0)));
                if more && furniture {
                    area(ui.ctx(), FURNITURE, "steps");
                }
                if more && toasts {
                    keep_on_top(ui.ctx(), TRANSIENT, Id::unique("toasts"));
                    area(ui.ctx(), TRANSIENT, "toasts");
                }
            })
            .textures_delta
            .clear();
        };
        // The box opened (a sizing pass, then shown), then what shows after it.
        for more in [false, false, true, true] {
            pass(more);
        }
        ctx.layer_id_at(center).unwrap()
    }

    #[test]
    fn the_furniture_shown_after_a_modal_box_stays_under_it() {
        assert_eq!(top_after(true, false).id, Id::unique("box"));
    }

    #[test]
    fn the_toasts_are_over_a_modal_box() {
        assert_eq!(top_after(true, true).id, Id::unique("toasts"));
    }
}
