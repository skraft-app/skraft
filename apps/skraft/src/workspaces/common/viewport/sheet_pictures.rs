//! The pictures of a sheet's views (docs/ui/drawing.md#rendered-views): drawn by the
//! viewport's renderer within a time budget, kept within a memory budget, read back for the PDF.

use std::collections::HashMap;

use skraft_model::Seen;
use skraft_render as render;
use skraft_theme::Theme;
use skraft_tools::Editor;

use super::{GivenUp, Viewport, batches_of};

/// A view's picture on a sheet, drawn for `stamp` with `images` of its textures ready, last asked
/// for at frame `seen`.
pub(super) struct SheetPicture {
    pub(super) picture: render::Picture,
    pub(super) texture: egui::TextureId,
    /// The margin past its frame it was drawn with.
    margin: f64,
    stamp: u64,
    images: usize,
    seen: u64,
}

impl Viewport {
    /// The views' pictures of document `doc` drawn so far, by view slot.
    pub fn sheet_textures(
        &self,
        doc: u64,
    ) -> HashMap<crate::workspaces::drawing::sheet::ViewSlot, crate::workspaces::drawing::sheet::ReadyPicture> {
        self.sheet
            .iter()
            .filter(|((d, _), _)| *d == doc)
            .map(|((_, v), p)| (*v, crate::workspaces::drawing::sheet::ReadyPicture { texture: p.texture, margin: p.margin }))
            .collect()
    }

    /// Draws the views' pictures a sheet of document `doc` asks for (docs/ui/drawing.md#rendered-views),
    /// those whose stamp changed, within [`SHEET_BUDGET_MS`] (the others the next frame), in the
    /// order asked; within [`SHEET_KEPT_BYTES`], those no longer asked for kept, so that panning
    /// back redraws nothing. The paper's white behind them.
    pub fn sheet_pictures(
        &mut self,
        ctx: &egui::Context,
        frame: &eframe::Frame,
        doc: u64,
        editor: &Editor,
        theme: &Theme,
        wanted: &[crate::workspaces::drawing::sheet::Wanted],
    ) {
        let Some(state) = frame.wgpu_render_state() else { return };
        self.show_document(doc);
        self.sheet_frame += 1;
        let now = self.sheet_frame;
        for w in wanted {
            if let Some(p) = self.sheet.get_mut(&(doc, w.slot)) {
                p.seen = now;
            }
        }
        let sizes = self.sheet.iter().map(|(k, p)| (*k, p.picture.bytes(), p.seen));
        for k in crate::workspaces::drawing::sheet::over_budget(sizes, now, SHEET_KEPT_BYTES) {
            if let Some(p) = self.sheet.remove(&k) {
                self.sheet_freed.push(p.texture);
            }
        }
        if !self.sheet_freed.is_empty() {
            let mut egui_renderer = state.renderer.write();
            for t in self.sheet_freed.drain(..) {
                egui_renderer.free_texture(&t);
            }
        }
        // The thumbnails of the dialog choosing a view's content: no 3D view draws them here.
        if self.thumbnails.pending() {
            let _ = self.sync(state, editor, theme);
            self.render_thumbnails(ctx, state, ctx.pixels_per_point(), editor, theme);
        }
        // Together within the budget too: the largest coarser than asked.
        let sizes = crate::workspaces::drawing::sheet::within_budget(wanted.iter().map(|w| w.size).collect(), SHEET_KEPT_BYTES);
        let todo: Vec<(&crate::workspaces::drawing::sheet::Wanted, [u32; 2])> = wanted
            .iter()
            .zip(sizes)
            .filter(|(w, size)| {
                self.sheet
                    .get(&(doc, w.slot))
                    .is_none_or(|p| p.stamp != w.stamp || p.picture.size() != *size || p.images != images_ready(&self.images, w))
            })
            .collect();
        self.sheet_busy = !todo.is_empty() && self.given_up == GivenUp::Nothing;
        if !self.sheet_busy {
            // All drawn: what they are drawn in goes, kept from one frame to the next until then.
            if let Some(r) = &mut self.renderer {
                r.release_picture_targets();
            }
            return;
        }
        let colours = self.sync(state, editor, theme);
        let Some(renderer) = self.renderer.as_mut() else {
            // Drawn once it is made, or never (`app.wait` `idle` does not wait for them then).
            self.sheet_busy = self.preparing();
            return;
        };
        let scene = editor.scene();
        let start = web_time::Instant::now();
        let ppp = ctx.pixels_per_point();
        for (w, size) in todo {
            if start.elapsed().as_secs_f64() * 1e3 > SHEET_BUDGET_MS {
                break;
            }
            let device = &state.device;
            let key = (doc, w.slot);
            let images = images_ready(&self.images, w);
            let look = SheetLook {
                theme,
                palette: &colours.palette,
                textures: &colours.textures,
                overlays: &colours.overlays,
                slots: &self.slots,
                // Its points as large in the view, its picture coarser.
                ppp: ppp * size[0] as f32 / w.size[0] as f32,
            };
            match self.sheet.get_mut(&key) {
                Some(p) if p.picture.size() == size => {
                    draw_sheet_picture(renderer, state, scene, &look, w, &p.picture);
                    p.stamp = w.stamp;
                    p.images = images;
                    p.margin = w.margin;
                }
                _ => {
                    let picture = renderer.new_picture(device, size);
                    draw_sheet_picture(renderer, state, scene, &look, w, &picture);
                    let texture = state.renderer.write().register_native_texture(device, picture.display_view(), wgpu::FilterMode::Linear);
                    if let Some(old) =
                        self.sheet.insert(key, SheetPicture { picture, texture, margin: w.margin, stamp: w.stamp, images, seen: now })
                    {
                        self.sheet_freed.push(old.texture);
                    }
                }
            }
        }
        // Drawn now, shown at the next frame.
        ctx.request_repaint();
    }

    /// Were a sheet's pictures still to draw at the last frame?
    pub fn sheet_busy(&self) -> bool {
        self.sheet_busy
    }

    /// A sheet view's picture `w` drawn now and read back (RGBA, rows top first, colours
    /// straight): the PDF's (docs/ui/drawing.md#pdf). `ppp`: the picture's pixels per point (its lines' widths).
    pub fn picture_rgba(
        &mut self,
        frame: &eframe::Frame,
        doc: u64,
        editor: &Editor,
        theme: &Theme,
        w: &crate::workspaces::drawing::sheet::Wanted,
        ppp: f32,
    ) -> Option<(u32, u32, Vec<u8>)> {
        let state = frame.wgpu_render_state()?;
        self.show_document(doc);
        self.need_renderer(state);
        let colours = self.sync(state, editor, theme);
        let renderer = self.renderer.as_mut()?;
        let look = SheetLook {
            theme,
            palette: &colours.palette,
            textures: &colours.textures,
            overlays: &colours.overlays,
            slots: &self.slots,
            ppp,
        };
        let picture = renderer.new_picture(&state.device, w.size);
        draw_sheet_picture(renderer, state, editor.scene(), &look, w, &picture);
        renderer.release_picture_targets();
        let ([pw, ph], mut px) = render::Readback::wait(&state.device, &state.queue, picture.texture())?;
        if w.clear {
            unpremultiply(&mut px);
        }
        Some((pw, ph, px))
    }
}

/// What a sheet view's picture is drawn with: the theme, the palette, its textures and
/// finishes, what is seen's entries, its points' pixels.
struct SheetLook<'a> {
    theme: &'a Theme,
    palette: &'a [[f32; 4]],
    textures: &'a [[f32; 4]],
    overlays: &'a [[f32; 4]],
    slots: &'a HashMap<Seen, u32>,
    ppp: f32,
}

/// How many of the texture images picture `w` shows are ready (they stay so once they are).
fn images_ready(images: &crate::system::images::TextureImages, w: &crate::workspaces::drawing::sheet::Wanted) -> usize {
    w.images.iter().filter(|id| images.get(id).is_some()).count()
}

/// A sheet view's picture `w` drawn into `picture` (docs/ui/drawing.md#rendered-views): its
/// parts, its lines over them, on the paper's white.
fn draw_sheet_picture(
    renderer: &mut render::Renderer,
    state: &egui_wgpu::RenderState,
    scene: &skraft_tools::DisplayScene,
    look: &SheetLook<'_>,
    w: &crate::workspaces::drawing::sheet::Wanted,
    picture: &render::Picture,
) {
    let (theme, palette, textures, overlays, ppp) = (look.theme, look.palette, look.textures, look.overlays, look.ppp);
    let batches = batches_of(renderer, look.slots, scene, &w.parts);
    // Its lines over everything: the visible ones dark, the hidden ones grey and dashed.
    let mut overlay = Vec::new();
    if let Some(pl) = &w.lines {
        let [right, up, forward] = pl.axes;
        let at = |p: glam::DVec2| match pl.eye {
            Some(eye) => eye + (right * p.x + up * p.y + forward) * pl.depth,
            None => right * p.x + up * p.y + forward * pl.depth,
        };
        for (stroke, poly) in pl.lines.strokes(w.tangent_edges, pl.hidden) {
            let look = crate::workspaces::drawing::sheet::StrokeLook::of(stroke);
            let (color, width) = ([look.ink, look.ink, look.ink, 1.0], if look.thin { pl.hidden_width } else { pl.width });
            if look.dashed {
                let phases = crate::workspaces::drawing::sheet::dash_phases(poly, pl.per_unit, pl.dash);
                for (s, phase) in poly.windows(2).zip(phases) {
                    let dash = Some(render::Dash { pattern: [pl.dash[0], pl.dash[1], 0.0, 0.0], lay: render::Lay::Screen(phase) });
                    overlay.push(render::Line { a: at(s[0]), b: at(s[1]), color, dash, width });
                }
            } else {
                for s in poly.windows(2) {
                    overlay.push(render::Line { a: at(s[0]), b: at(s[1]), color, dash: None, width });
                }
            }
        }
    }
    let mut frame = super::stills::still_frame(theme, (palette, textures, overlays), w.camera.0, w.camera.1, &batches, ppp);
    // The paper's ground; its lines over the picture.
    frame.background = [1.0, 1.0, 1.0];
    frame.style.edges = w.edges;
    (frame.style.edge_soft, frame.style.hide_tangent) = super::tangent_ink(theme, w.tangent_edges);
    frame.overlay = &overlay;
    if w.clear {
        renderer.render_picture_clear(&state.device, &state.queue, &frame, picture);
    } else {
        renderer.render_picture(&state.device, &state.queue, &frame, picture);
    }
}

/// A picture drawn on a clear ground ([`render::Renderer::render_picture_clear`]: sRGB-encoded
/// colours premultiplied in linear light) with its colours straight, as images take them.
fn unpremultiply(px: &mut [u8]) {
    use skraft_theme::{linear, srgb_byte};
    for p in px.chunks_exact_mut(4) {
        let alpha = p[3] as f32 / 255.0;
        if alpha <= 0.0 {
            p[..3].fill(0);
        } else if alpha < 1.0 {
            for c in &mut p[..3] {
                *c = srgb_byte((linear(*c) / alpha).min(1.0));
            }
        }
    }
}

/// The time the views' pictures of a sheet may take per frame (milliseconds): the others wait
/// for the next.
const SHEET_BUDGET_MS: f64 = 40.0;

/// What the views' pictures may keep in memory (bytes): those on screen, coarser if need be, then
/// those gone off it.
const SHEET_KEPT_BYTES: u64 = if cfg!(target_arch = "wasm32") { 64 << 20 } else { 256 << 20 };

#[cfg(test)]
mod tests {
    /// A picture on a clear ground read back for the PDF: its colours straight again.
    #[test]
    fn a_clear_picture_is_unpremultiplied() {
        use skraft_theme::{linear, srgb_byte};
        // A mid grey half covering: stored premultiplied in linear light.
        let grey = 128u8;
        let half = srgb_byte(linear(grey) * 0.5);
        let mut px = vec![half, half, half, 128, 9, 9, 9, 0, 30, 60, 90, 255];
        super::unpremultiply(&mut px);
        assert!(px[..3].iter().all(|c| c.abs_diff(grey) <= 1), "{:?}", &px[..4]);
        assert_eq!(&px[4..8], &[0, 0, 0, 0], "nothing: no colour");
        assert_eq!(&px[8..], &[30, 60, 90, 255], "opaque: unchanged");
    }
}
