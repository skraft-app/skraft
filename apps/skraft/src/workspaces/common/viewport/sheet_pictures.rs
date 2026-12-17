//! The pictures of a sheet's views (docs/ui/drawing.md#rendered-views): drawn by the
//! viewport's renderer within a time budget, kept within a memory budget, read back for the PDF.

use std::collections::HashMap;

use glam::DMat4;
use skraft_model::Seen;
use skraft_render as render;
use skraft_theme::{Rgba, Theme};
use skraft_tools::Editor;

use super::{Viewport, slot_of};

/// A view's picture on a sheet, drawn for `stamp` with `images` of its textures ready, last asked
/// for at frame `seen`.
pub(super) struct SheetPicture {
    pub(super) picture: render::Picture,
    pub(super) texture: egui::TextureId,
    stamp: u64,
    images: usize,
    seen: u64,
}

impl Viewport {
    /// The views' pictures of document `doc` drawn so far, by view slot.
    pub fn sheet_textures(&self, doc: u64) -> HashMap<crate::workspaces::drawing::sheet::ViewSlot, egui::TextureId> {
        self.sheet.iter().filter(|((d, _), _)| *d == doc).map(|((_, v), p)| (*v, p.texture)).collect()
    }

    /// Draws the views' pictures a sheet of document `doc` asks for (docs/ui/drawing.md#rendered-views),
    /// those whose stamp changed, within [`SHEET_BUDGET_MS`] (the others the next frame), in the
    /// order asked; those no longer asked for kept within [`SHEET_KEPT_BYTES`], so that panning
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
        let sizes = self.sheet.iter().map(|(k, p)| {
            let [w, h] = p.picture.size();
            (*k, w as u64 * h as u64 * 4, p.seen)
        });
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
        let todo: Vec<&crate::workspaces::drawing::sheet::Wanted> = wanted
            .iter()
            .filter(|w| self.sheet.get(&(doc, w.slot)).is_none_or(|p| p.stamp != w.stamp || p.images != images_ready(&self.images, w)))
            .collect();
        self.sheet_busy = !todo.is_empty();
        if todo.is_empty() {
            return;
        }
        let colours = self.sync(state, editor, theme);
        let Some(renderer) = self.renderer.as_mut() else {
            // None will be drawn (`app.wait` `idle` does not wait for them).
            self.sheet_busy = false;
            return;
        };
        let scene = editor.scene();
        let start = web_time::Instant::now();
        let ppp = ctx.pixels_per_point();
        let mut more = false;
        for w in todo {
            if start.elapsed().as_secs_f64() * 1e3 > SHEET_BUDGET_MS {
                more = true;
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
                ppp,
            };
            match self.sheet.get_mut(&key) {
                Some(p) if p.picture.size() == w.size => {
                    draw_sheet_picture(renderer, state, scene, &look, w, &p.picture);
                    p.stamp = w.stamp;
                    p.images = images;
                }
                _ => {
                    let picture = renderer.new_picture(device, w.size);
                    draw_sheet_picture(renderer, state, scene, &look, w, &picture);
                    let texture = state.renderer.write().register_native_texture(device, picture.display_view(), wgpu::FilterMode::Linear);
                    if let Some(old) = self.sheet.insert(key, SheetPicture { picture, texture, stamp: w.stamp, images, seen: now }) {
                        self.sheet_freed.push(old.texture);
                    }
                }
            }
        }
        // Drawn now, shown at the next frame.
        ctx.request_repaint();
        let _ = more;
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

/// A sheet view's picture `w` drawn into `picture` (docs/ui/drawing.md#rendered-views): its
/// parts, its lines over them, on the paper's white.
/// How many of the texture images picture `w` shows are ready (they stay so once they are).
fn images_ready(images: &crate::system::images::TextureImages, w: &crate::workspaces::drawing::sheet::Wanted) -> usize {
    w.images.iter().filter(|id| images.get(id).is_some()).count()
}

fn draw_sheet_picture(
    renderer: &mut render::Renderer,
    state: &egui_wgpu::RenderState,
    scene: &skraft_tools::DisplayScene,
    look: &SheetLook<'_>,
    w: &crate::workspaces::drawing::sheet::Wanted,
    picture: &render::Picture,
) {
    let (theme, palette, textures, overlays, ppp) = (look.theme, look.palette, look.textures, look.overlays, look.ppp);
    let slot = |m: Seen| slot_of(look.slots, m);
    let rgb = |c: Rgba| [c[0], c[1], c[2]];
    let batches: Vec<render::Batch> = w
        .parts
        .iter()
        .filter(|(p, _)| renderer.has_mesh(p.0, scene.definition_mesh(*p).map_or(u64::MAX, |d| d.revision)))
        .map(|(p, places)| {
            let placements =
                places.iter().map(|(t, m)| render::Placement { material: slot(*m), ..render::Placement::new(DMat4::from(*t)) }).collect();
            render::Batch::new(p.0, placements)
        })
        .collect();
    // Its lines over everything: the visible ones dark, the hidden ones grey and dashed.
    let mut overlay = Vec::new();
    if let Some(pl) = &w.lines {
        let [right, up, forward] = pl.axes;
        let at = |p: glam::DVec2| match pl.eye {
            Some(eye) => eye + (right * p.x + up * p.y + forward) * pl.depth,
            None => right * p.x + up * p.y + forward * pl.depth,
        };
        if pl.hidden {
            let dash = Some(render::Dash { pattern: [pl.dash[0], pl.dash[1], 0.0, 0.0], lay: render::Lay::Screen(0.0) });
            for poly in &pl.lines.hidden {
                for s in poly.windows(2) {
                    overlay.push(render::Line { a: at(s[0]), b: at(s[1]), color: [0.25, 0.25, 0.25, 1.0], dash, width: pl.hidden_width });
                }
            }
        }
        for poly in &pl.lines.visible {
            for s in poly.windows(2) {
                overlay.push(render::Line { a: at(s[0]), b: at(s[1]), color: [0.01, 0.01, 0.01, 1.0], dash: None, width: pl.width });
            }
        }
    }
    let frame = render::Frame {
        view: w.camera.0,
        proj: w.camera.1,
        // The paper's.
        background: [1.0, 1.0, 1.0],
        style: render::Style {
            face_front: rgb(theme.face_front),
            face_back: rgb(theme.face_back),
            edge: rgb(theme.edge),
            grid: rgb(theme.grid),
            palette,
            textures,
            overlays,
            edges: w.edges,
            silhouettes: true,
            section: None,
            ..render::Style::default()
        },
        batches: &batches,
        highlights: &[],
        lines: &[],
        axis_lines: &[],
        faint_lines: &[],
        boxes: &[],
        overlay: &overlay,
        hidden_lines: &[],
        fills: &[],
        grid: None,
        axes: false,
        axes_frame: DMat4::IDENTITY,
        pixels_per_point: ppp,
        model_per_point: 1.0,
    };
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

/// What the views' pictures may keep in memory, those on screen always kept (bytes).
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
