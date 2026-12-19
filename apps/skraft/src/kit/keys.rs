//! The modifier keys and the mouse's buttons, the same on every screen: which one copies on this
//! platform, how each is named and in which order, which of egui's buttons a navigation style
//! names.

use skraft_i18n::t;
use skraft_tools::Modifiers;
use skraft_tools::navigation::Button;

/// What the copy modifier is on this platform (SketchUp: Option on macOS, Ctrl elsewhere).
pub fn modifiers(ctx: &egui::Context, m: egui::Modifiers) -> Modifiers {
    let mac = ctx.os() == egui::os::OperatingSystem::Mac;
    Modifiers { toggle: m.shift, copy: if mac { m.alt } else { m.ctrl } }
}

/// A modifier key, as the interface names it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Modifier {
    Ctrl,
    Alt,
    Shift,
    /// ⌘, on macOS only (elsewhere egui's command is Ctrl).
    Cmd,
}

impl Modifier {
    /// The one order the modifiers are named and shown in, Apple's: ⌃ ⌥ ⇧ ⌘ on macOS,
    /// Ctrl Alt Maj elsewhere (`Ctrl+Shift+Z`, docs/ui/texts.md).
    pub const ORDER: [Modifier; 4] = [Modifier::Ctrl, Modifier::Alt, Modifier::Shift, Modifier::Cmd];

    /// Its name on this platform: its symbol on macOS, its word elsewhere.
    pub fn name(self, mac: bool) -> String {
        match (self, mac) {
            (Modifier::Ctrl, true) => "⌃".to_owned(),
            (Modifier::Alt, true) => "⌥".to_owned(),
            (Modifier::Shift, true) => "⇧".to_owned(),
            (Modifier::Cmd, true) => "⌘".to_owned(),
            (Modifier::Ctrl | Modifier::Cmd, false) => t!("key.ctrl"),
            (Modifier::Alt, false) => t!("key.alt"),
            (Modifier::Shift, false) => t!("key.shift"),
        }
    }

    /// The modifiers of this platform (⌘ on macOS only), in [`ORDER`](Self::ORDER).
    pub fn all(mac: bool) -> impl Iterator<Item = Modifier> {
        Modifier::ORDER.into_iter().filter(move |m| mac || *m != Modifier::Cmd)
    }
}

/// The names of the modifiers `on` says are held, in [`Modifier::ORDER`].
pub fn modifier_names(mac: bool, on: impl Fn(Modifier) -> bool) -> Vec<String> {
    Modifier::all(mac).filter(|m| on(*m)).map(|m| m.name(mac)).collect()
}

/// The buttons a navigation style may use, and egui's.
pub(crate) const BUTTONS: [(Button, egui::PointerButton); 4] = [
    (Button::Middle, egui::PointerButton::Middle),
    (Button::Right, egui::PointerButton::Secondary),
    (Button::Back, egui::PointerButton::Extra1),
    (Button::Forward, egui::PointerButton::Extra2),
];
