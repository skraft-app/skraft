//! Named handles (docs/control-protocol.md, after SolidCraft's `ui-registry`): widgets
//! publish where they were drawn, under a stable name (`ribbon:tool.cuboid`, `tab:0`,
//! `viewport`…), so a script clicks a name, not a pixel (`ui.handles`, `ui.click` with
//! `handle`).
//!
//! Per thread (the UI's), double-buffered: what the frame draws, and what the last whole frame
//! drew, which is what is answered. A frame that laid a box out at a place not yet its own (an
//! egui sizing pass: a box shown for the first time) is not whole: its handles are dropped, the
//! last whole frame's kept, and the handles are not [`settled`] until a whole frame follows —
//! a click by name there would land where the box is not. Off — nothing kept, nothing costs —
//! unless the control channel is on ([`set_enabled`]).

use std::cell::{Cell, RefCell};

/// An item's path from the root in a handle's name: its ids joined by `/` (`5/12/30`,
/// docs/control-protocol.md), unique where an id alone is not — a module or a part placed
/// twice shows its rows twice, under the same ids.
pub fn path(ids: impl IntoIterator<Item = skraft_model::Id>) -> String {
    ids.into_iter().map(|id| id.0.to_string()).collect::<Vec<_>>().join("/")
}

/// A widget where it was drawn (points, window coordinates), and whether it takes a click.
#[derive(Clone, Debug, PartialEq)]
pub struct Handle {
    pub name: String,
    pub rect: egui::Rect,
    pub enabled: bool,
}

thread_local! {
    static ENABLED: Cell<bool> = const { Cell::new(false) };
    static FRAME: RefCell<Vec<Handle>> = const { RefCell::new(Vec::new()) };
    static LAST: RefCell<Vec<Handle>> = const { RefCell::new(Vec::new()) };
    /// The frame drawing now laid a box out at a place not yet its own ([`unsettled`]).
    static SIZING: Cell<bool> = const { Cell::new(false) };
    /// The last frame kept was whole, none dropped since.
    static SETTLED: Cell<bool> = const { Cell::new(true) };
}

/// Keeps handles (the control channel on) or not.
pub fn set_enabled(on: bool) {
    ENABLED.with(|e| e.set(on));
    if !on {
        FRAME.with(|f| f.borrow_mut().clear());
        LAST.with(|f| f.borrow_mut().clear());
    }
}

pub fn enabled() -> bool {
    ENABLED.with(Cell::get)
}

/// A frame starts: the one before is the last whole one, unless it laid a box out at a place
/// not yet its own ([`unsettled`]): then its handles are dropped.
pub fn frame_start() {
    let sizing = SIZING.with(|s| s.replace(false));
    SETTLED.with(|s| s.set(!sizing));
    if !enabled() {
        return;
    }
    let frame = FRAME.with(|f| std::mem::take(&mut *f.borrow_mut()));
    if !sizing {
        LAST.with(|l| *l.borrow_mut() = frame);
    }
}

/// The frame drawing now lays a box out at a place not yet its own: an egui sizing pass, the
/// first frame of a box shown for the first time (its size unknown, it is placed as if empty).
pub fn unsettled() {
    SIZING.with(|s| s.set(true));
}

/// The handles answered are where things are: no frame since the last whole one laid a box out
/// at a place not yet its own. `app.wait`'s `idle` waits for it.
pub fn settled() -> bool {
    !SIZING.with(Cell::get) && SETTLED.with(Cell::get)
}

/// `name` drawn at `rect` this frame, clickable.
pub fn publish(name: impl FnOnce() -> String, rect: egui::Rect) {
    publish_enabled(name, rect, true);
}

/// `name` drawn at `rect` this frame, clickable or not. The name is only made when kept.
pub fn publish_enabled(name: impl FnOnce() -> String, rect: egui::Rect, enabled: bool) {
    if self::enabled() {
        FRAME.with(|f| f.borrow_mut().push(Handle { name: name(), rect, enabled }));
    }
}

/// The handles the last whole frame drew, those starting with `prefix`. A name drawn twice:
/// the last one.
pub fn last(prefix: &str) -> Vec<Handle> {
    LAST.with(|l| {
        let l = l.borrow();
        let mut out: Vec<Handle> = Vec::new();
        for h in l.iter().filter(|h| h.name.starts_with(prefix)) {
            match out.iter_mut().find(|o| o.name == h.name) {
                Some(o) => *o = h.clone(),
                None => out.push(h.clone()),
            }
        }
        out
    })
}

/// The handle named `name` the last whole frame drew.
pub fn find(name: &str) -> Option<Handle> {
    LAST.with(|l| l.borrow().iter().rev().find(|h| h.name == name).cloned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_are_kept_only_when_on_and_answered_from_the_last_frame() {
        let r = egui::Rect::from_min_size(egui::pos2(10.0, 20.0), egui::vec2(30.0, 40.0));
        publish(|| "ribbon:tool.cuboid".into(), r);
        frame_start();
        assert!(last("").is_empty());
        set_enabled(true);
        publish(|| "ribbon:tool.cuboid".into(), r);
        publish_enabled(|| "ribbon:tool.move".into(), r, false);
        // Not answered before its frame is whole.
        assert!(find("ribbon:tool.cuboid").is_none());
        frame_start();
        assert_eq!(find("ribbon:tool.cuboid").map(|h| h.rect), Some(r));
        assert_eq!(last("ribbon:").len(), 2);
        assert!(!find("ribbon:tool.move").unwrap().enabled);
        set_enabled(false);
        assert!(find("ribbon:tool.cuboid").is_none());
    }

    #[test]
    fn a_frame_laying_a_box_out_where_it_is_not_yet_is_not_answered() {
        let at = |x: f32| egui::Rect::from_min_size(egui::pos2(x, 0.0), egui::vec2(10.0, 10.0));
        set_enabled(true);
        frame_start();
        publish(|| "ok".into(), at(0.0));
        frame_start();
        assert!(settled());
        // A box shown for the first time: egui's sizing pass, its button drawn off its place.
        publish(|| "ok".into(), at(100.0));
        unsettled();
        assert!(!settled(), "not while the frame draws");
        frame_start();
        assert_eq!(find("ok").unwrap().rect, at(0.0), "the last whole frame's");
        assert!(!settled(), "until a whole frame follows");
        publish(|| "ok".into(), at(200.0));
        frame_start();
        assert_eq!(find("ok").unwrap().rect, at(200.0));
        assert!(settled());
        set_enabled(false);
    }
}
