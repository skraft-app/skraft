//! Keeps macOS from napping the app while the control channel is on (docs/control-protocol.md).
//!
//! A window wholly covered by others, in an app that is not frontmost, gets App Nap: its
//! timers are put off, eframe's tick of `App::logic` with them, so a call waits until the
//! user brings the window back. An activity (`NSProcessInfo`), held as long as the channel is
//! on, keeps the app's timers on time; it lets the Mac sleep when idle.

use objc2::rc::Retained;
use objc2::runtime::{NSObjectProtocol, ProtocolObject};
use objc2_foundation::{NSActivityOptions, NSProcessInfo, NSString};

/// The activity, ended when dropped.
pub struct Awake(Retained<ProtocolObject<dyn NSObjectProtocol>>);

impl Awake {
    pub fn begin() -> Self {
        let reason = NSString::from_str("Skraft control channel");
        let activity =
            NSProcessInfo::processInfo().beginActivityWithOptions_reason(NSActivityOptions::UserInitiatedAllowingIdleSystemSleep, &reason);
        Awake(activity)
    }
}

impl Drop for Awake {
    fn drop(&mut self) {
        // SAFETY: the object `beginActivityWithOptions:reason:` returned, ended once.
        unsafe { NSProcessInfo::processInfo().endActivity(&self.0) };
    }
}
