//! The window's title, where the OS shows it (Window menu, Mission Control, task bar), or the
//! page's in a browser (docs/ui/title-bar.md).

/// The one place that sets it, desktop and web: given every frame, it goes to the platform when
/// it differs from the last one. The window's rest depends on it (`send_viewport_cmd` repaints).
#[derive(Default)]
pub struct WindowTitle {
    /// As last set; none before the first.
    shown: Option<String>,
}

impl WindowTitle {
    /// Called every frame.
    pub fn show(&mut self, ctx: &egui::Context, title: String) {
        if self.shown.as_deref() == Some(title.as_str()) {
            return;
        }
        set(ctx, &title);
        self.shown = Some(title);
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn set(ctx: &egui::Context, title: &str) {
    ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.to_owned()));
}

/// The page's: eframe's web backend ignores the command, with a console warning.
#[cfg(target_arch = "wasm32")]
fn set(_ctx: &egui::Context, title: &str) {
    if let Some(page) = web_sys::window().and_then(|w| w.document()) {
        page.set_title(title);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame showing `title`: the titles sent, and whether egui wants another frame.
    fn frame(ctx: &egui::Context, shown: &mut WindowTitle, title: &str) -> (Vec<String>, bool) {
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| shown.show(ui.ctx(), title.to_owned()));
        // Nothing draws them: egui wants them dropped on purpose.
        out.textures_delta.clear();
        let root = &out.viewport_output[&egui::ViewportId::ROOT];
        let sent =
            root.commands.iter().filter_map(|c| if let egui::ViewportCommand::Title(t) = c { Some(t.clone()) } else { None }).collect();
        (sent, root.repaint_delay < std::time::Duration::MAX)
    }

    #[test]
    fn an_unchanged_title_lets_the_window_rest() {
        let (ctx, mut shown) = (egui::Context::default(), WindowTitle::default());
        for title in ["Skraft", "Skraft — Table", "Skraft — Table •"] {
            assert_eq!(frame(&ctx, &mut shown, title).0, [title], "a new title is sent at once");
            // egui settles in a few frames after a request.
            let after: Vec<_> = (0..5).map(|_| frame(&ctx, &mut shown, title)).collect();
            assert!(after.iter().all(|(sent, _)| sent.is_empty()), "sent again: {after:?}");
            assert!(!after[4].1, "a frame is still asked for: {title}");
        }
    }
}
