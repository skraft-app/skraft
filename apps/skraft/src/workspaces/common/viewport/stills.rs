//! The still pictures the viewport's renderer draws besides the view: the components'
//! thumbnails and a box's view (docs/ui/components-library.md#thumbnails), the file's picture
//! of its model (docs/io/file-format.md); framed by a parallel camera, in the view's colours.

use std::collections::HashMap;

use glam::{DMat4, DVec3};
use skraft_model::Seen;
use skraft_render as render;
use skraft_theme::Theme;
use skraft_tools::Editor;

use super::{Viewport, rgb, slot_of};

impl Viewport {
    /// Draws the thumbnails the library asked for (docs/ui/components-library.md#thumbnails),
    /// the shown document's, within [`THUMBNAIL_BUDGET_MS`]: the others the next frame. Each a
    /// parallel iso view of the component's meshes framed on their box, in the view's colours
    /// and with its palette, registered as an egui texture; those evicted freed.
    pub(super) fn render_thumbnails(
        &mut self,
        ctx: &egui::Context,
        state: &egui_wgpu::RenderState,
        ppp: f32,
        editor: &Editor,
        theme: &Theme,
    ) {
        let freed = self.thumbnails.evict();
        if !freed.is_empty() {
            let mut egui_renderer = state.renderer.write();
            for t in freed {
                egui_renderer.free_texture(&t);
            }
        }
        if !self.thumbnails.pending() {
            return;
        }
        let Some(renderer) = self.renderer.as_mut() else { return };
        let side = ((crate::system::thumbnails::TILE * ppp).round() as u32).clamp(16, 512);
        let size = [side, side];
        let scene = editor.scene();
        let start = web_time::Instant::now();
        let mut rest = Vec::new();
        for w in self.thumbnails.take_wanted() {
            if w.doc != self.document {
                continue;
            }
            if start.elapsed().as_secs_f64() * 1e3 > THUMBNAIL_BUDGET_MS {
                rest.push(w);
                continue;
            }
            let Some((bounds, batches)) = content_batches(renderer, &self.slots, scene, &w.content) else { continue };
            let (view, proj) = framed_camera(bounds, 1.0, ISO_EYE, ISO_EYE, 1.0, glam::DVec2::ZERO);
            let colours = (&self.palette[..], &self.textures[..], &self.overlays[..]);
            // Edges and silhouettes finer than the view's, at the thumbnail's small scale.
            let frame = still_frame(theme, colours, view, proj, &batches, ppp * THUMBNAIL_EDGE_SCALE);
            let device = &state.device;
            if let Some(picture) = self.thumbnails.picture_for(&w, size) {
                renderer.render_picture(device, &state.queue, &frame, picture);
                self.thumbnails.redrawn(&w);
            } else {
                let picture = renderer.new_picture(device, size);
                renderer.render_picture(device, &state.queue, &frame, &picture);
                let mut egui_renderer = state.renderer.write();
                let texture = egui_renderer.register_native_texture(device, picture.display_view(), wgpu::FilterMode::Linear);
                if let Some(old) = self.thumbnails.drawn(&w, picture, texture) {
                    egui_renderer.free_texture(&old);
                }
            }
        }
        let more = !rest.is_empty();
        self.thumbnails.defer(rest);
        // The view of a component's box (decision 0069), at the view's scale.
        if let Some(w) = self.thumbnails.take_preview()
            && let Some((bounds, batches)) = content_batches(renderer, &self.slots, scene, &w.content)
        {
            let aspect = f64::from(w.size[0]) / f64::from(w.size[1].max(1));
            let (view, proj) = framed_camera(bounds, aspect, w.eye, w.framed, w.zoom, w.pan);
            let colours = (&self.palette[..], &self.textures[..], &self.overlays[..]);
            let mut frame = still_frame(theme, colours, view, proj, &batches, ppp);
            // On the box's ground: no frame of its own.
            frame.background = w.ground;
            let device = &state.device;
            if let Some(picture) = self.thumbnails.preview_picture(w.size) {
                renderer.render_picture(device, &state.queue, &frame, picture);
                self.thumbnails.preview_drawn(&w, None);
            } else {
                let picture = renderer.new_picture(device, w.size);
                renderer.render_picture(device, &state.queue, &frame, &picture);
                let mut egui_renderer = state.renderer.write();
                let texture = egui_renderer.register_native_texture(device, picture.display_view(), wgpu::FilterMode::Linear);
                if let Some(old) = self.thumbnails.preview_drawn(&w, Some((picture, texture))) {
                    egui_renderer.free_texture(&old);
                }
                ctx.request_repaint();
            }
        }
        if more {
            ctx.request_repaint();
        }
    }

    /// The picture of the whole model a file carries for the start page
    /// (docs/io/file-format.md): a parallel iso view framed on it, [`FILE_PICTURE`] pixels, on
    /// a clear ground — drawn on black then on white, each pixel's coverage read from their
    /// difference —, in `theme`'s look. As a PNG; None when `doc` is not the document shown or
    /// it has nothing drawn yet. Waits for the GPU.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn file_picture(&mut self, state: &egui_wgpu::RenderState, doc: u64, editor: &Editor, theme: &Theme) -> Option<Vec<u8>> {
        if doc != self.document {
            return None;
        }
        let renderer = self.renderer.as_mut()?;
        let content = crate::system::thumbnails::Content::model(editor.document());
        let (bounds, batches) = content_batches(renderer, &self.slots, editor.scene(), &content)?;
        let [w, h] = FILE_PICTURE;
        let (view, proj) = framed_camera(bounds, f64::from(w) / f64::from(h), ISO_EYE, ISO_EYE, 1.0, glam::DVec2::ZERO);
        let picture = renderer.new_picture(&state.device, FILE_PICTURE);
        let colours = (&self.palette[..], &self.textures[..], &self.overlays[..]);
        let mut shot = |background: [f32; 3]| {
            let frame = render::Frame { background, ..still_frame(theme, colours, view, proj, &batches, FILE_PICTURE_EDGES) };
            renderer.render_picture(&state.device, &state.queue, &frame, &picture);
            render::Readback::wait(&state.device, &state.queue, picture.texture()).map(|(_, px)| px)
        };
        let black = shot([0.0; 3])?;
        let white = shot([1.0; 3])?;
        crate::system::driving::png(w, h, &super::unblend(&black, &white)).ok()
    }
}

/// The batches drawing `content` (the part meshes the renderer holds, at their placements, each
/// with its material's slot) and their box, in its axes: its meshes' boxes at their
/// placements. None when there is nothing to draw.
fn content_batches(
    renderer: &render::Renderer,
    slots: &HashMap<Seen, u32>,
    scene: &skraft_tools::DisplayScene,
    content: &crate::system::thumbnails::Content,
) -> Option<((DVec3, DVec3), Vec<render::Batch>)> {
    let mut bounds: Option<(DVec3, DVec3)> = None;
    for (p, places) in &content.parts {
        let Some(dm) = scene.definition_mesh(*p) else { continue };
        for pm in &dm.parts {
            let Some((lo, hi)) = pm.bounds else { continue };
            for (t, _) in places {
                let (c, d) = skraft_model::kernel::placed_bounds(t, lo, hi);
                bounds = Some(bounds.map_or((c, d), |(a, b)| (a.min(c), b.max(d))));
            }
        }
    }
    let bounds = bounds?;
    let slot = |m: Seen| slot_of(slots, m);
    let batches: Vec<render::Batch> = content
        .parts
        .iter()
        .filter(|(p, _)| renderer.has_mesh(p.0, scene.definition_mesh(*p).map_or(u64::MAX, |d| d.revision)))
        .map(|(p, places)| {
            let placements =
                places.iter().map(|(t, m)| render::Placement { material: slot(*m), ..render::Placement::new(DMat4::from(*t)) }).collect();
            render::Batch::new(p.0, placements)
        })
        .collect();
    (!batches.is_empty()).then_some((bounds, batches))
}

/// A file's picture of its model, in pixels (the start page's cards, at twice their size), and
/// how wide its edges are (`render::EDGE_WIDTH` times this).
#[cfg(not(target_arch = "wasm32"))]
const FILE_PICTURE: [u32; 2] = [480, 270];
#[cfg(not(target_arch = "wasm32"))]
const FILE_PICTURE_EDGES: f32 = 1.0;

/// How much finer a thumbnail's edges are than the view's (`render::EDGE_WIDTH` times this).
const THUMBNAIL_EDGE_SCALE: f32 = 0.5;

/// The time the thumbnails may take per frame (milliseconds): the others wait for the next.
const THUMBNAIL_BUDGET_MS: f64 = 6.0;

/// Where a thumbnail looks from: the front, right and above (an iso view).
pub const ISO_EYE: DVec3 = DVec3::new(1.0, -1.0, 1.0);

/// The palette's colours, their textures and overlays, as [`render::Style`] takes them.
type StillColours<'a> = (&'a [[f32; 4]], &'a [[f32; 4]], &'a [[f32; 4]]);

/// A still picture's frame (a thumbnail, a box's view, the file's picture): the view's colours
/// and palette, its meshes `batches` alone, its edges at `pixels_per_point`; a caller wanting
/// another ground sets its `background`.
fn still_frame<'a>(
    theme: &Theme,
    (palette, textures, overlays): StillColours<'a>,
    view: DMat4,
    proj: glam::Mat4,
    batches: &'a [render::Batch],
    pixels_per_point: f32,
) -> render::Frame<'a> {
    let [r, g, b, _] = theme.ui.view;
    render::Frame {
        view,
        proj,
        background: [r, g, b],
        style: render::Style {
            face_front: rgb(theme.face_front),
            face_back: rgb(theme.face_back),
            edge: rgb(theme.edge),
            grid: rgb(theme.grid),
            palette,
            textures,
            overlays,
            silhouettes: true,
            section: None,
            ..render::Style::default()
        },
        batches,
        highlights: &[],
        lines: &[],
        axis_lines: &[],
        faint_lines: &[],
        boxes: &[],
        overlay: &[],
        hidden_lines: &[],
        fills: &[],
        grid: None,
        axes: false,
        axes_frame: DMat4::IDENTITY,
        pixels_per_point,
        model_per_point: 1.0,
    }
}

/// A still picture's camera: a parallel view looking from the direction `eye` (from `bounds`'
/// centre), its scale the one framing `bounds` tight as seen from `framed` (their corners'
/// extent across that view, a margin around) at `zoom` 1, closer above — turned about them, a
/// box's view keeps its scale —, moved across the picture by `pan` (in its widths and heights,
/// down positive); `aspect` (width over height) the picture's. Seen from straight
/// above or below, the up of the picture is the model's Y.
fn framed_camera((lo, hi): (DVec3, DVec3), aspect: f64, eye: DVec3, framed: DVec3, zoom: f64, pan: glam::DVec2) -> (DMat4, glam::Mat4) {
    let basis = |eye: DVec3| {
        let forward = -eye.normalize();
        let right = if forward.cross(DVec3::Z).length() < 1e-6 { DVec3::X } else { forward.cross(DVec3::Z).normalize() };
        (forward, right, right.cross(forward))
    };
    let (forward, right, up) = basis(eye);
    let (_, fit_right, fit_up) = basis(framed);
    let center = (lo + hi) * 0.5;
    let (mut w, mut h, mut d) = (0.0f64, 0.0f64, 0.0f64);
    for c in skraft_model::kernel::box_corners(lo, hi) {
        let c = c - center;
        w = w.max(c.dot(fit_right).abs());
        h = h.max(c.dot(fit_up).abs());
        d = d.max(c.dot(forward).abs());
    }
    let half = (w.max(h * aspect) * 1.12 / zoom.max(1e-3)).max(1e-3);
    let half_h = half / aspect;
    // Panned: what it looks at moved across the picture by `pan`, in its widths and heights.
    let center = center - right * (pan.x * 2.0 * half) + up * (pan.y * 2.0 * half_h);
    let eye = center - forward * (2.0 * d + half + 1.0);
    let view = glam::dcamera::rh::view::look_to_mat4(eye, forward, up);
    let dist = (center - eye).dot(forward);
    let (near, far) = ((dist - d * 1.1 - 1.0).max(1e-3), dist + d * 1.1 + 1.0);
    // Reversed depth: near → 1, far → 0.
    let proj =
        glam::camera::rh::proj::directx::orthographic(-half as f32, half as f32, -half_h as f32, half_h as f32, far as f32, near as f32);
    (view, proj)
}
