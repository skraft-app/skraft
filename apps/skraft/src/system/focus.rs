//! Whether the app's window is the active one, asked of Windows itself: winit's `Focused` event
//! may never come after the launch (issue #69), and egui, told by it alone, would take the window
//! for an inactive one until the user leaves it and comes back — no caret in the text fields,
//! `Response::has_focus` false (docs/ui/interface.md#window-focus).

use windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow;

/// The app's window, to compare with the active one.
pub(crate) struct WindowFocus {
    /// Its `HWND`.
    window: isize,
    /// winit was found wrong: said once in the log.
    corrected: bool,
}

impl WindowFocus {
    /// The window the app is created in.
    pub fn new(cc: &eframe::CreationContext<'_>) -> Option<Self> {
        use raw_window_handle::{HasWindowHandle as _, RawWindowHandle};
        match cc.window_handle().ok()?.as_raw() {
            RawWindowHandle::Win32(h) => Some(Self { window: h.hwnd.get(), corrected: false }),
            _ => None,
        }
    }

    /// Puts in `raw`, the frame's input, whether the window is the active one.
    pub fn correct(&mut self, raw: &mut egui::RawInput) {
        // SAFETY: no argument, nothing kept of the handle returned but its value.
        let focused = unsafe { GetForegroundWindow() } as isize == self.window;
        if focused && !raw.focused && !self.corrected {
            self.corrected = true;
            log::warn!("window active without winit's Focused event");
        }
        raw.focused = focused;
    }
}
