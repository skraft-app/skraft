//! The wheel and a trackpad's two fingers told apart (docs/ui/interface.md): the platforms give
//! both as wheel events, a mouse's wheel in lines, fingers sliding in points.

use egui::{Event, Modifiers, MouseWheelUnit, Vec2};

/// What a wheel event is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Scroll {
    /// Two fingers slid by this much on a trackpad (points; what is under them follows).
    Fingers(Vec2),
    /// The wheel turned by this many notches, forward > 0.
    Wheel(f32),
}

/// The frame's scrolls with the modifiers held, but those with Ctrl or ⌘, which egui turns into
/// its `zoom_delta`.
pub fn scrolls(events: &[Event]) -> impl Iterator<Item = (Scroll, Modifiers)> {
    events.iter().filter_map(|e| {
        let Event::MouseWheel { unit, delta, modifiers, .. } = e else { return None };
        let scroll = match unit {
            MouseWheelUnit::Point => Scroll::Fingers(*delta),
            MouseWheelUnit::Line | MouseWheelUnit::Page => Scroll::Wheel(delta.y),
        };
        (!modifiers.command && !modifiers.ctrl).then_some((scroll, *modifiers))
    })
}
