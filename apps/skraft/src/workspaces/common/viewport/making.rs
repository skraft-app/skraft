//! The viewport's renderer made off the interface's thread, from the app's launch
//! (docs/render/display.md#the-renderer-made-at-launch), and what the view shows until it is there.

use skraft_i18n::t;
use skraft_render as render;
use skraft_theme::Theme;

use super::{GivenUp, Viewport};
use crate::app::LOAD_WINDOW_AFTER;
use crate::kit::overlay;
use crate::kit::style::color;

/// A renderer being made on a thread of its own.
#[cfg(not(target_arch = "wasm32"))]
pub(super) struct Making(std::sync::mpsc::Receiver<render::Renderer>);

#[cfg(not(target_arch = "wasm32"))]
impl Making {
    fn start(device: &wgpu::Device, quality: render::Quality, ctx: &egui::Context) -> Self {
        let (sender, receiver) = std::sync::mpsc::channel();
        let (device, ctx) = (device.clone(), ctx.clone());
        let spawned = std::thread::Builder::new().name("renderer".into()).spawn(move || {
            // A panic is not lost: the renderer is made again on the interface's thread, whose
            // death is told (docs/ui/loading.md#when-the-app-dies).
            let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| render::Renderer::with_quality(&device, quality)));
            if let Ok(renderer) = made {
                let _ = sender.send(renderer);
            }
            drop(sender);
            ctx.request_repaint();
        });
        if let Err(e) = spawned {
            log::warn!("no thread to make the renderer: {e}");
        }
        Making(receiver)
    }
}

/// Waits for its thread: the driver is not left compiling while the app ends.
#[cfg(not(target_arch = "wasm32"))]
impl Drop for Making {
    fn drop(&mut self) {
        let _ = self.0.recv();
    }
}

impl Viewport {
    /// Has the renderer made in the background when there is none, and takes it once made: at
    /// launch, then every frame, the window hidden too.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn prepare(&mut self, state: &egui_wgpu::RenderState, ctx: &egui::Context) {
        use std::sync::mpsc::TryRecvError;
        if self.renderer.is_some() || !self.supported(state) {
            return;
        }
        match self.making.as_ref().map(|m| m.0.try_recv()) {
            None => self.making = Some(Making::start(&state.device, self.quality, ctx)),
            Some(Err(TryRecvError::Empty)) => {}
            Some(Ok(renderer)) => {
                self.renderer = Some(renderer);
                self.making = None;
            }
            Some(Err(TryRecvError::Disconnected)) => self.need_renderer(state),
        }
    }

    /// The renderer there on return, unless the device cannot draw: the one being made waited
    /// for, else made now. For a picture that cannot come later (a PDF's), and on the web, which
    /// has no thread to make it on.
    pub(super) fn need_renderer(&mut self, state: &egui_wgpu::RenderState) {
        if self.renderer.is_some() || !self.supported(state) {
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(making) = self.making.take() {
            self.renderer = making.0.recv().ok();
        }
        let quality = self.quality;
        self.renderer.get_or_insert_with(|| render::Renderer::with_quality(&state.device, quality));
    }

    /// No renderer yet, but one to come (`app.wait` `idle` waits for it).
    pub fn preparing(&self) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        return self.making.is_some();
        #[cfg(target_arch = "wasm32")]
        false
    }

    /// The device can draw with the renderer, and has the room; the log says what it lacks, once.
    fn supported(&mut self, state: &egui_wgpu::RenderState) -> bool {
        if self.unsupported || self.given_up == GivenUp::All {
            return false;
        }
        let info = state.adapter.get_info();
        self.gpu = crate::system::gpu::label(&info);
        let downlevel = state.adapter.get_downlevel_capabilities().flags;
        if let Some(lacks) = render::missing(&state.device.limits(), downlevel) {
            log::error!("the GPU cannot draw the 3D view, {}: it lacks {lacks}", crate::system::gpu::details(&info));
            self.unsupported = true;
        }
        !self.unsupported
    }

    /// The 3D view shown still waits for its first picture.
    pub fn awaiting_picture(&self) -> bool {
        self.unready_since.is_some()
    }

    /// The view without a picture: its ground, and why in its middle — at once when the device
    /// cannot draw or has no room left; when the renderer is being made, only once that has lasted.
    pub(super) fn paint_no_picture(&mut self, ui: &egui::Ui, rect: egui::Rect, theme: &Theme) {
        // No picture paints the view's ground: the theme's, and its text's colour on it.
        ui.painter().rect_filled(rect, 0.0, color(theme.ui.view));
        let text = if self.unsupported {
            t!("error.gpu.unsupported")
        } else if self.given_up == GivenUp::All {
            format!("{}\n\n{}", t!("error.gpu.memory_title"), t!("error.gpu.memory_view"))
        } else {
            let now = ui.input(|i| i.time);
            let left = LOAD_WINDOW_AFTER - (now - *self.unready_since.get_or_insert(now));
            if left > 0.0 {
                ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(left));
                return;
            }
            format!("{}…", t!("loading.view"))
        };
        overlay::stage_note(ui.painter(), rect, egui::Align2::CENTER_CENTER, text, theme);
    }

    /// Over a sheet whose views are no longer drawn for lack of memory, why, at the top of `room`.
    pub fn paint_sheets_given_up(&self, ui: &egui::Ui, room: egui::Rect, theme: &Theme) {
        if self.given_up != GivenUp::Nothing {
            let text = format!("{}\n\n{}", t!("error.gpu.memory_title"), t!("error.gpu.memory_light"));
            overlay::stage_note(ui.painter(), room, egui::Align2::CENTER_TOP, text, theme);
        }
    }
}
