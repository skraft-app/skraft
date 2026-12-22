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

/// What scrolls a flat stage this frame: `fingers` pan it, `wheel` (points, smoothed by egui over
/// the frames after a notch) zooms it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StageScroll {
    pub fingers: Vec2,
    pub wheel: f32,
}

/// The key, in the context's memory, of whether the last scroll was the wheel's.
const WHEEL: &str = "scroll_is_wheel";

/// Read at each frame of a stage. A notch goes on over frames without an event: what gave the
/// last one is kept. `reversed`: the wheel's direction in the navigation style
/// (`NavStyle::wheel_reversed`), the fingers' and a pinch's being the system's.
pub fn stage_scroll(ctx: &egui::Context, reversed: bool) -> StageScroll {
    let (fingers, last, smooth) = ctx.input(|i| {
        let (mut fingers, mut last) = (Vec2::ZERO, None);
        for (s, _) in scrolls(&i.events) {
            if let Scroll::Fingers(d) = s {
                fingers += d;
            }
            last = Some(matches!(s, Scroll::Wheel(_)));
        }
        (fingers, last, i.smooth_scroll_delta)
    });
    let wheel = ctx.data_mut(|d| {
        let kept = d.get_temp_mut_or(egui::Id::unique(WHEEL), true);
        *kept = last.unwrap_or(*kept);
        *kept
    });
    // None left: a gesture begun with ⌘ zooms to its end, ⌘ released or not, or a list took it.
    if smooth == Vec2::ZERO {
        return StageScroll::default();
    }
    let turned = if reversed { -smooth.y } else { smooth.y };
    StageScroll { fingers, wheel: if wheel { turned } else { 0.0 } }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(unit: MouseWheelUnit, delta: Vec2, phase: egui::TouchPhase, modifiers: Modifiers) -> Event {
        Event::MouseWheel { unit, delta, phase, source: egui::MouseWheelSource::Unknown, modifiers }
    }

    fn moved(unit: MouseWheelUnit, delta: Vec2, modifiers: Modifiers) -> Event {
        event(unit, delta, egui::TouchPhase::Move, modifiers)
    }

    /// One frame: what scrolls a stage, and the zoom egui makes of it.
    fn frame(ctx: &egui::Context, time: f64, events: Vec<Event>) -> (StageScroll, f32) {
        let mut out = None;
        let input = egui::RawInput { time: Some(time), events, ..Default::default() };
        ctx.run_ui(input, |ui| {
            out.get_or_insert_with(|| (stage_scroll(ui.ctx(), false), ui.input(|i| i.zoom_delta())));
        })
        .textures_delta
        .clear();
        out.unwrap()
    }

    #[test]
    fn two_fingers_pan_both_ways_whatever_shift_and_alt() {
        for mods in [Modifiers::NONE, Modifiers::SHIFT, Modifiers::ALT] {
            // Slow and fast: egui smooths the fast ones, the pan does not lag.
            for d in [egui::vec2(3.0, -4.0), egui::vec2(30.0, -40.0)] {
                let ctx = egui::Context::default();
                let (s, zoom) = frame(&ctx, 0.0, vec![moved(MouseWheelUnit::Point, d, mods)]);
                assert_eq!((s, zoom), (StageScroll { fingers: d, wheel: 0.0 }, 1.0));
                let (s, _) = frame(&ctx, 0.016, vec![]);
                assert_eq!(s, StageScroll::default(), "nothing after them");
            }
        }
    }

    #[test]
    fn a_notch_zooms_on_over_the_frames_after_it() {
        let ctx = egui::Context::default();
        let (first, _) = frame(&ctx, 0.0, vec![moved(MouseWheelUnit::Line, egui::vec2(0.0, 1.0), Modifiers::NONE)]);
        let (next, _) = frame(&ctx, 0.016, vec![]);
        for s in [first, next] {
            assert!(s.fingers == Vec2::ZERO && s.wheel > 0.0, "{s:?}");
        }
    }

    #[test]
    fn fingers_with_command_zoom_to_the_end_of_their_gesture() {
        let ctx = egui::Context::default();
        let d = egui::vec2(0.0, 5.0);
        let start = event(MouseWheelUnit::Point, Vec2::ZERO, egui::TouchPhase::Start, Modifiers::COMMAND);
        let (s, zoom) = frame(&ctx, 0.0, vec![start, moved(MouseWheelUnit::Point, d, Modifiers::COMMAND)]);
        assert!(s == StageScroll::default() && zoom > 1.0);
        let (s, zoom) = frame(&ctx, 0.016, vec![moved(MouseWheelUnit::Point, d, Modifiers::NONE)]);
        assert!(s == StageScroll::default() && zoom > 1.0, "released, it goes on");
    }
}
