//! The modifier keys as the tools read them, the same on every screen: which one copies on
//! this platform; which of egui's buttons a navigation style names.

use skraft_tools::Modifiers;
use skraft_tools::navigation::Button;

/// What the copy modifier is on this platform (SketchUp: Option on macOS, Ctrl elsewhere).
pub fn modifiers(ctx: &egui::Context, m: egui::Modifiers) -> Modifiers {
    let mac = ctx.os() == egui::os::OperatingSystem::Mac;
    Modifiers { toggle: m.shift, copy: if mac { m.alt } else { m.ctrl } }
}

/// The buttons a navigation style may use, and egui's.
pub(crate) const BUTTONS: [(Button, egui::PointerButton); 4] = [
    (Button::Middle, egui::PointerButton::Middle),
    (Button::Right, egui::PointerButton::Secondary),
    (Button::Back, egui::PointerButton::Extra1),
    (Button::Forward, egui::PointerButton::Extra2),
];
