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
/// its `zoom_delta` (read by [`zoom`]).
pub fn scrolls(events: &[Event]) -> impl Iterator<Item = (Scroll, Modifiers)> {
    events.iter().filter_map(|e| scroll(e).filter(|(_, modifiers)| !modifiers.command && !modifiers.ctrl))
}

/// The scroll an event is, whatever the modifiers.
fn scroll(e: &Event) -> Option<(Scroll, Modifiers)> {
    let Event::MouseWheel { unit, delta, modifiers, .. } = e else { return None };
    let scroll = match unit {
        MouseWheelUnit::Point => Scroll::Fingers(*delta),
        MouseWheelUnit::Line | MouseWheelUnit::Page => Scroll::Wheel(delta.y),
    };
    Some((scroll, *modifiers))
}

/// Which scrolls zoom the other way (`prefs::Navigation::zoom_reversed`). A pinch never does:
/// what is under the fingers follows them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Reversed {
    /// The wheel, with Ctrl or ⌘ or without.
    pub wheel: bool,
    /// Two fingers sliding with Ctrl or ⌘.
    pub fingers: bool,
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

/// Is what scrolls this frame the wheel? egui goes on with a scroll over frames without an event:
/// what gave the last one is kept.
fn by_wheel(ctx: &egui::Context) -> bool {
    let last = ctx.input(|i| i.events.iter().filter_map(scroll).next_back()).map(|(s, _)| matches!(s, Scroll::Wheel(_)));
    ctx.data_mut(|d| {
        let kept = d.get_temp_mut_or(egui::Id::unique(WHEEL), true);
        *kept = last.unwrap_or(*kept);
        *kept
    })
}

/// The frame's zoom factor (over 1: closer) from a pinch and from the scrolls with Ctrl or ⌘,
/// these in their direction: egui's `zoom_delta`, which mixes them. Read at each frame.
pub fn zoom(ctx: &egui::Context, reversed: Reversed) -> f32 {
    let turned = if by_wheel(ctx) { reversed.wheel } else { reversed.fingers };
    ctx.input(|i| {
        let zoom = i.zoom_delta();
        if !turned || i.multi_touch().is_some() {
            return zoom;
        }
        let pinch: f32 = i.events.iter().map(|e| if let Event::Zoom(f) = e { *f } else { 1.0 }).product();
        // zoom = pinch * scrolled: the scroll's part alone the other way.
        pinch * pinch / zoom
    })
}

/// Read at each frame of a stage.
pub fn stage_scroll(ctx: &egui::Context, reversed: Reversed) -> StageScroll {
    let wheel = by_wheel(ctx);
    let (fingers, smooth) = ctx.input(|i| {
        let slid = scrolls(&i.events).map(|(s, _)| if let Scroll::Fingers(d) = s { d } else { Vec2::ZERO });
        (slid.fold(Vec2::ZERO, |sum, d| sum + d), i.smooth_scroll_delta)
    });
    // None left: a gesture begun with ⌘ zooms to its end, ⌘ released or not, or a list took it.
    if smooth == Vec2::ZERO {
        return StageScroll::default();
    }
    let turned = if reversed.wheel { -smooth.y } else { smooth.y };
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
            out.get_or_insert_with(|| (stage_scroll(ui.ctx(), Reversed::default()), zoom(ui.ctx(), Reversed::default())));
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

    /// The zoom of `events`, then of the frame after them, without an event.
    fn zooms(events: Vec<Event>, reversed: Reversed) -> [f32; 2] {
        let ctx = egui::Context::default();
        [(0.0, events), (0.016, vec![])].map(|(time, events)| {
            let mut out = None;
            let input = egui::RawInput { time: Some(time), events, ..Default::default() };
            ctx.run_ui(input, |ui| {
                out.get_or_insert_with(|| zoom(ui.ctx(), reversed));
            })
            .textures_delta
            .clear();
            out.unwrap()
        })
    }

    #[test]
    fn each_scroll_with_command_zooms_in_its_own_direction_smoothing_included() {
        let (wheel, fingers) = (Reversed { wheel: true, fingers: false }, Reversed { wheel: false, fingers: true });
        // Fast fingers: egui smooths them over the next frame too.
        for (unit, d, its, other) in [(MouseWheelUnit::Line, 1.0, wheel, fingers), (MouseWheelUnit::Point, 40.0, fingers, wheel)] {
            let events = || vec![moved(unit, egui::vec2(0.0, d), Modifiers::COMMAND)];
            let plain = zooms(events(), Reversed::default());
            assert!(plain.iter().all(|z| *z > 1.0), "{unit:?} {plain:?}");
            assert_eq!(zooms(events(), other), plain, "{unit:?}");
            for (z, p) in zooms(events(), its).into_iter().zip(plain) {
                assert!((z * p - 1.0).abs() < 1e-5, "{unit:?} {z} {p}");
            }
        }
    }

    #[test]
    fn a_pinch_is_never_reversed() {
        let all = Reversed { wheel: true, fingers: true };
        assert!((zooms(vec![Event::Zoom(1.2)], all)[0] - 1.2).abs() < 1e-5);
        // With a scroll in the same frame, only the scroll's part turns.
        let both = || vec![Event::Zoom(1.2), moved(MouseWheelUnit::Point, egui::vec2(0.0, 5.0), Modifiers::COMMAND)];
        let (plain, turned) = (zooms(both(), Reversed::default())[0], zooms(both(), all)[0]);
        assert!(plain > 1.2 && turned < 1.2 && (plain * turned - 1.44).abs() < 1e-4, "{plain} {turned}");
    }
}
