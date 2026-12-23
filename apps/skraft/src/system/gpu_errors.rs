//! The errors the GPU's device reports on the desktop (docs/render/display.md#out-of-memory).
//! wgpu panics on them, and most deserve it: a fault of ours. Out of memory is not one: the
//! allocation refused leaves its resource unusable, but the app lives, and can free some and draw
//! lighter. The web's are the page's to tell (`system::web_crash`).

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
pub struct GpuErrors(Arc<Seen>);

impl GpuErrors {
    /// Takes the errors `state`'s device reports from now on.
    pub fn watch(state: &egui_wgpu::RenderState, ctx: &egui::Context) -> Self {
        crate::system::crash::set_gpu(&state.adapter.get_info());
        let errors = GpuErrors::default();
        let (seen, ctx) = (errors.0.clone(), ctx.clone());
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
        self.0.fresh.swap(false, Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_follows_an_out_of_memory_is_forgiven() {
        let errors = GpuErrors::default();
        let invalid = || wgpu::Error::Validation { source: "invalid".into(), description: String::new() };
        assert!(!errors.0.note(&invalid()), "a fault of ours");
        assert!(!errors.take_out_of_memory());
        assert!(errors.0.note(&wgpu::Error::OutOfMemory { source: "full".into() }));
        assert!(errors.0.note(&invalid()), "its consequence");
        assert!(errors.take_out_of_memory());
        assert!(!errors.take_out_of_memory(), "told once");
    }
}
