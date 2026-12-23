//! The errors the GPU's device reports on the desktop (docs/render/display.md#out-of-memory).
//! wgpu panics on them, and most deserve it: a fault of ours. Out of memory is not one: the
//! allocation refused leaves its resource unusable, but the app lives, and can free some and draw
//! lighter. The device lost, nothing can be drawn any more: the app ends, saying so. The web's
//! are the page's to tell (`system::web_crash`).

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// What the device reported since the app started.
#[derive(Default)]
struct Seen {
    /// Out of memory, not taken yet ([`GpuErrors::take_out_of_memory`]).
    fresh: AtomicBool,
    /// Out of memory once.
    ever: AtomicBool,
}

impl Seen {
    /// Notes `error`, the first out of memory in the crash log too; false when it is a fault to
    /// panic on. Once out of memory, what uses the resource refused is invalid too: a
    /// consequence, only logged.
    fn note(&self, error: &wgpu::Error) -> bool {
        if matches!(error, wgpu::Error::OutOfMemory { .. }) {
            if !self.ever.swap(true, Ordering::Relaxed) {
                #[cfg(not(test))]
                crate::system::crash::note(&format!("wgpu error: {error}"));
            }
            self.fresh.store(true, Ordering::Relaxed);
        }
        self.ever.load(Ordering::Relaxed)
    }
}

/// Watches the device the app draws with.
#[derive(Default)]
pub struct GpuErrors {
    seen: Arc<Seen>,
    device: Option<wgpu::Device>,
}

impl GpuErrors {
    /// Takes the errors `state`'s device reports from now on.
    pub fn watch(state: &egui_wgpu::RenderState, ctx: &egui::Context) -> Self {
        crate::system::crash::set_gpu(&state.adapter.get_info());
        let errors = GpuErrors { seen: Arc::default(), device: Some(state.device.clone()) };
        // Only noted: wgpu calls it in the middle of a call of ours, its locks maybe held.
        let repaint = ctx.clone();
        state.device.set_device_lost_callback(move |_, message| {
            log::error!("GPU lost: {message}");
            crate::system::crash::note_gpu_lost(&message);
            repaint.request_repaint();
        });
        let (seen, ctx) = (errors.seen.clone(), ctx.clone());
        state.device.on_uncaptured_error(Arc::new(move |error: wgpu::Error| {
            if !seen.note(&error) {
                panic!("wgpu error: {error}");
            }
            log::error!("GPU error: {error}");
            ctx.request_repaint();
        }));
        errors
    }

    /// The device ran out of memory since the last call.
    pub fn take_out_of_memory(&self) -> bool {
        self.seen.fresh.swap(false, Ordering::Relaxed)
    }

    /// Why the device was lost, if it was: wgpu's words, and Direct3D's reason, which wgpu does
    /// not tell (the GPU hung, its driver updated or at fault…).
    pub fn lost(&self) -> Option<String> {
        let message = crate::system::crash::gpu_lost()?;
        Some(match self.device.as_ref().and_then(removed_reason) {
            Some(reason) => format!("{message} ({reason})"),
            None => message.to_owned(),
        })
    }
}

/// Why Direct3D 12 removed `device`.
#[cfg(windows)]
fn removed_reason(device: &wgpu::Device) -> Option<String> {
    // SAFETY: the device is only asked its state, nothing of it kept nor destroyed.
    unsafe { device.as_hal::<wgpu::hal::api::Dx12>()?.raw_device().GetDeviceRemovedReason() }.err().map(|e| e.to_string())
}

#[cfg(not(windows))]
fn removed_reason(_device: &wgpu::Device) -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_follows_an_out_of_memory_is_forgiven() {
        let errors = GpuErrors::default();
        let invalid = || wgpu::Error::Validation { source: "invalid".into(), description: String::new() };
        assert!(!errors.seen.note(&invalid()), "a fault of ours");
        assert!(!errors.take_out_of_memory());
        assert!(errors.seen.note(&wgpu::Error::OutOfMemory { source: "full".into() }));
        assert!(errors.seen.note(&invalid()), "its consequence");
        assert!(errors.take_out_of_memory());
        assert!(!errors.take_out_of_memory(), "told once");
    }

    #[test]
    fn a_device_lost_says_why() {
        let errors = GpuErrors::default();
        assert_eq!(errors.lost(), None);
        crate::system::crash::note_gpu_lost("gone");
        assert_eq!(errors.lost().as_deref(), Some("gone"));
    }
}
