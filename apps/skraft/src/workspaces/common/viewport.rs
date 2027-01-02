//! The 3D viewport: input to the editor (SketchUp navigation, tool clicks), the editor's view
//! to the renderer, the renderer's off-screen target shown as an egui image.

use std::collections::HashMap;

use glam::{DMat4, DVec2};
use skraft_i18n::t;
use skraft_model::{Coat, Id, MaterialKind, Seen, compose};
use skraft_render as render;
use skraft_theme::{Rgba, Theme};
use skraft_tools::draw;
use skraft_tools::navigation::{Button, NavAction, Trigger};
use skraft_tools::texture::core_look;
use skraft_tools::{Editor, Look, Mark, Modifiers, ToolInput};

use crate::kit::keys::modifiers;
use crate::kit::overlay;
use crate::kit::style::color;
use crate::prefs::Navigation;
use marks::{
    CURSOR_CLEAR, body_tags_input, paint_body_tags, paint_inference, paint_labels, paint_marks, paint_overlay_points, paint_tool_markers,
};
use sheet_pictures::SheetPicture;

/// How long without wheel or pinch zooming ends a burst of them: the next one is another step
/// of the views gone through (seconds).
const VIEW_BURST_GAP: f64 = 0.5;

use crate::kit::keys::{BUTTONS, nav_mods};
use crate::kit::navigate::{GESTURE_GAP, ZOOM_DRAG_PX, steps_of};

/// A navigation gesture under way (docs/ui/navigation-styles.md).
struct Gesture {
    button: Button,
    egui: egui::PointerButton,
    /// Where the button went down, and the pointer now.
    from: egui::Pos2,
    at: egui::Pos2,
    /// What it does with the modifiers held now (none: they match no binding).
    action: Option<NavAction>,
    /// The modifiers the tool had when it began: it keeps them till it ends.
    tool_mods: egui::Modifiers,
}

/// A touch on the view (docs/ui/touch.md). The first finger drives egui's pointer, as a mouse's
/// left button: what it does is the tool's, unless the touch navigates.
#[derive(Default)]
struct Touch {
    /// Two fingers pan and pinch ([`crate::kit::touch`]).
    two: crate::kit::touch::TwoFingers,
    /// This frame, the pointer is two fingers' gesture's: the tool gets nothing of it.
    fingers: bool,
    /// The select tool's one-finger drag: an orbit, not a selection rectangle.
    orbit: bool,
    /// The select tool's long press: a selection rectangle the finger draws, driven here (egui
    /// gives a long-pressed widget no drag), till it is lifted.
    marquee: Option<egui::Pos2>,
    /// A long press held still, from where it came down: lifted there, the object's menu
    /// opens; moved, with the select tool, it draws a selection rectangle
    /// (docs/ui/touch.md#gestures-in-the-view).
    long_press: Option<egui::Pos2>,
    /// The tool was given a drag by a finger, not yet ended: given up (Esc) if the touch
    /// turns into navigation.
    tool_drag: bool,
}

impl Touch {
    /// The pointer is the touch's navigation's, not the tool's.
    fn navigates(&self) -> bool {
        self.fingers || self.orbit || self.marquee.is_some() || self.long_press.is_some()
    }
}

/// The keyboard's modifiers lit by a finger in the tool's card (docs/ui/touch.md#modifiers): held
/// for the tool until its operation ends — an operation done, the tool changed.
#[derive(Clone, Copy, Debug, Default)]
pub struct Latched {
    /// Shift held: with the select tool, add to the selection or take away; with the others,
    /// the line inferred locked — the one a finger touches next, none being under it when lit.
    pub shift: bool,
    /// A finger came down on the view since Shift was lit.
    armed: bool,
    /// The document's revision and the tool when one was lit.
    since: Option<(u64, skraft_tools::ToolKind)>,
}

impl Latched {
    /// Lights Shift or puts it out, for the operation under way.
    pub fn toggle_shift(&mut self, editor: &Editor) {
        let since = (editor.history().revision(), editor.tool_kind());
        if self.since.is_some_and(|s| s != since) {
            *self = Latched::default();
        }
        self.shift = !self.shift;
        self.armed = false;
        self.since = self.shift.then_some(since);
    }

    /// Put out once the operation they were lit for is done or the tool changed.
    fn follow(&mut self, editor: &Editor) {
        if self.since.is_some_and(|s| s != (editor.history().revision(), editor.tool_kind())) {
            *self = Latched::default();
        }
    }
}

/// The magnifier's side (points), how much it magnifies, its gap to the finger.
const LOUPE_SIDE: f32 = 120.0;
const LOUPE_ZOOM: f32 = 2.0;
const LOUPE_GAP: f32 = 40.0;

#[derive(Default)]
pub struct Viewport {
    renderer: Option<render::Renderer>,
    /// The one being made, while there is none ([`Viewport::prepare`]).
    #[cfg(not(target_arch = "wasm32"))]
    making: Option<making::Making>,
    /// Since when the view shows without its first picture (egui's clock).
    unready_since: Option<f64>,
    /// How finely its renderer draws: the preference's ([`Viewport::set_quality`]).
    quality: render::Quality,
    /// The device cannot draw with the renderer ([`render::missing`]): the view says so in
    /// place of its picture, and no renderer is made (docs/render/display.md#desktop).
    unsupported: bool,
    /// The GPU drawn with, for the render statistics: its name and wgpu's backend; empty where
    /// its name is not known (in a browser).
    gpu: String,
    texture: Option<(egui::TextureId, u64)>,
    /// The tags of the open part's bodies shown this frame.
    tags: Vec<skraft_tools::BodyTag>,
    /// The body whose tag the pointer is on.
    tag_hovered: Option<Id>,
    last_hover: Option<egui::Pos2>,
    last_trackpad: f64,
    /// The last wheel or pinch zoom (egui's clock).
    last_zoom: f64,
    gesture: Option<Gesture>,
    touch: Touch,
    /// The modifiers a finger lit (docs/ui/touch.md#modifiers).
    pub latched: Latched,
    /// The modifiers the tool saw last, and those hidden from it till released (Shift, Ctrl,
    /// Alt, Command), pressed during a gesture.
    tool_mods: egui::Modifiers,
    hidden: [bool; 4],
    /// Each material's palette entry, for the session: an entry is never given to another
    /// material, so meshes with painted faces stay valid when materials come and go.
    /// They are the shown document's: ids are a document's own.
    slots: HashMap<Seen, u32>,
    /// The document shown ([`crate::docs::DocId`]), and the others' palette entries, kept
    /// while they are not shown.
    document: u64,
    parked_slots: HashMap<u64, HashMap<Seen, u32>>,
    /// The textures' images, prepared off the interface's thread.
    images: crate::system::images::TextureImages,
    /// The size of the last frame drawn (pixels).
    size: [u32; 2],
    /// What the render statistics overlay shows.
    timing: Timing,
    /// A component dragged from the library is carried (docs/ui/components-library.md#placing):
    /// the card's row holds the drag, the view follows the pointer and puts it down where the
    /// button is released.
    pub dragged_in: bool,
    /// The components' thumbnails (docs/ui/components-library.md#thumbnails), drawn by its renderer.
    pub thumbnails: crate::system::thumbnails::Thumbnails,
    /// The colours the still pictures are drawn in ([`Viewport::render_thumbnails`]): the last
    /// [`Viewport::sync`]'s, whether a 3D view or a sheet asked for it.
    still: Colours,
    /// The pictures of the drawing's views (docs/ui/drawing.md#rendered-views), by document
    /// and view slot, and the textures of those dropped, freed at the next frame.
    sheet: HashMap<(u64, crate::workspaces::drawing::sheet::ViewSlot), SheetPicture>,
    sheet_freed: Vec<egui::TextureId>,
    /// Counts the frames a sheet asked for pictures: how recently each was seen.
    sheet_frame: u64,
    /// Pictures of a sheet still to draw at the last frame (`app.wait` `idle`).
    sheet_busy: bool,
    /// What is no longer drawn, the GPU having no room for it, until the quality changes.
    given_up: GivenUp,
}

/// What the view stops drawing when the GPU is out of memory (docs/render/display.md#out-of-memory).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[cfg_attr(target_arch = "wasm32", expect(dead_code, reason = "the web page tells it, over an app that stops"))]
pub enum GivenUp {
    #[default]
    Nothing,
    /// The sheets' views.
    Sheets,
    /// Every picture, the 3D view's too: no renderer is made.
    All,
}

impl GivenUp {
    /// After one more allocation refused, drawing in the `light` quality or not: a step further
    /// each time, so that trying again ends.
    #[cfg(not(target_arch = "wasm32"))]
    fn next(self, light: bool) -> Self {
        match self {
            // The light quality is tried first.
            GivenUp::Nothing if !light => GivenUp::Nothing,
            GivenUp::Nothing => GivenUp::Sheets,
            GivenUp::Sheets | GivenUp::All => GivenUp::All,
        }
    }
}

/// Measured on every frame, for the render statistics overlay.
#[derive(Default)]
struct Timing {
    /// When the last frames were painted (egui's clock, seconds), over the last second.
    frames: std::collections::VecDeque<f64>,
    /// Between the last two frames.
    interval: f64,
    /// Building the editor's view, then preparing and encoding the picture (milliseconds).
    view_ms: f64,
    render_ms: f64,
    /// The picture was drawn again (else the target kept it).
    redrawn: bool,
}

/// One tint `a` then another `b`, as one: mixing `rgb` by `a` (what a tint does) twice is one
/// mix, by `1 - (1 - a.a)(1 - b.a)` towards their weighted `rgb`.
fn then_fade(a: render::Tint, b: render::Tint) -> render::Tint {
    let k = 1.0 - (1.0 - a[3]) * (1.0 - b[3]);
    if k <= 0.0 {
        return render::NO_TINT;
    }
    let mix = |i: usize| (a[i] * a[3] * (1.0 - b[3]) + b[i] * b[3]) / k;
    [mix(0), mix(1), mix(2), k]
}

/// The meshes of the open part's bodies, the part's own, and from the world to the coordinates its texture is
/// projected in when it is closed (its axes, about the centre of its mesh): a body's texture
/// stays where the part shows it (docs/render/look.md#textures).
fn open_part_texture(editor: &Editor) -> Option<(std::collections::HashSet<u64>, u64, DMat4)> {
    let scene = editor.scene();
    let recipe = scene.recipe()?;
    let path = editor.open_part_path()?.part_path();
    let (_, _, to_world) = editor.document().resolve_part(&path).ok()?;
    let origin = scene.definition_mesh(recipe.part).and_then(|d| d.parts.first()).map_or(glam::DVec3::ZERO, |p| p.mesh.origin);
    let keys = recipe.blanks.iter().chain(&recipe.tools).map(|b| b.key.0).collect();
    Some((keys, recipe.part.0, DMat4::from_translation(-origin) * DMat4::from(to_world.inverse())))
}

impl Viewport {
    pub fn new() -> Self {
        Viewport::default()
    }

    /// Draws at `quality` from now on (docs/render/display.md#light-mode): a quality changed, its
    /// renderer goes, and the next frame's sends the meshes and the textures again (it has none
    /// of them); the view's texture is pointed at the new target.
    pub fn set_quality(&mut self, quality: render::Quality) {
        if quality != self.quality {
            self.quality = quality;
            self.given_up = GivenUp::Nothing;
            self.drop_renderer();
            self.texture = self.texture.map(|(id, _)| (id, u64::MAX));
        }
    }

    /// The renderer goes, with all it holds on the GPU: the next frame's is made.
    fn drop_renderer(&mut self) {
        self.renderer = None;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.making = None;
        }
    }

    /// Frees the renderer and every picture, the view's too, after the GPU refused some memory
    /// (docs/render/display.md#out-of-memory): any may be the one refused, and a window drawn
    /// with it would not show at all. Gives what is not drawn again, `light` being the quality
    /// it was refused in.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn free_pictures(&mut self, state: &egui_wgpu::RenderState, light: bool) -> GivenUp {
        self.drop_renderer();
        self.given_up = self.given_up.next(light);
        self.unready_since = None;
        let kept = self.sheet.drain().map(|(_, p)| p.texture).chain(self.sheet_freed.drain(..));
        let view = self.texture.take().map(|(id, _)| id);
        let mut egui_renderer = state.renderer.write();
        for t in kept.chain(self.thumbnails.free()).chain(view) {
            egui_renderer.free_texture(&t);
        }
        drop(egui_renderer);
        // The GPU gives the memory back once done with it: waited for, else what is made again
        // could be refused for what is on its way out.
        if let Err(e) = state.device.poll(wgpu::PollType::wait_indefinitely()) {
            log::warn!("waiting for the GPU's memory: {e}");
        }
        self.given_up
    }

    /// Shows document `doc` (docs/ui/file-tabs.md): its palette entries and its
    /// meshes, the other documents' kept for when they are shown again.
    fn show_document(&mut self, doc: u64) {
        if doc != self.document {
            let shown = std::mem::replace(&mut self.slots, self.parked_slots.remove(&doc).unwrap_or_default());
            if !shown.is_empty() {
                self.parked_slots.insert(self.document, shown);
            }
            self.document = doc;
        }
        if let Some(r) = &mut self.renderer {
            r.set_document(doc);
        }
    }

    /// Forgets document `doc` (closed): its palette entries and its meshes.
    pub fn drop_document(&mut self, doc: u64) {
        if doc == self.document {
            self.slots.clear();
        } else {
            self.parked_slots.remove(&doc);
        }
        if let Some(r) = &mut self.renderer {
            r.drop_document(doc);
        }
        self.thumbnails.drop_document(doc);
        let gone: Vec<_> = self.sheet.keys().filter(|(d, _)| *d == doc).copied().collect();
        for k in gone {
            if let Some(p) = self.sheet.remove(&k) {
                self.sheet_freed.push(p.texture);
            }
        }
    }

    /// Draws document `doc`, edited by `editor`, and feeds it the view's input; `typed` is the
    /// text typed in the measurements box (shown in the lengths it is for).
    #[allow(clippy::too_many_arguments)]
    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        frame: &eframe::Frame,
        doc: u64,
        editor: &mut Editor,
        typed: &str,
        nav: &Navigation,
        theme: &Theme,
        stats: bool,
    ) {
        self.show_document(doc);
        let rect = ui.available_rect_before_wrap();
        let response = ui.allocate_rect(rect, egui::Sense::click_and_drag());
        crate::kit::handles::publish(|| "viewport".into(), rect);
        editor.set_viewport_size(DVec2::new(rect.width() as f64, rect.height() as f64));
        editor.set_pixels_per_point(f64::from(ui.ctx().pixels_per_point()));
        self.input(ui, &response, rect, editor, nav);
        // Where the input left the view; not under a gesture, which moves it.
        self.tags = editor.body_tags(f64::from(crate::kit::widgets::TAG), &self.tags);
        let free = self.gesture.is_none() && !self.touch.navigates();
        self.tag_hovered = if free { body_tags_input(ui, rect, editor, &self.tags) } else { None };
        // Drawn after the input, the editor shared: the tool's preview made once for the frame.
        let editor: &Editor = editor;
        editor.holding_preview(|| self.draw(ui, frame, &response, rect, editor, typed, theme, stats));
    }

    /// [`Viewport::ui`]'s drawing, its input taken: the cursor, the picture, and over it what the
    /// tool and the editor mark.
    #[allow(clippy::too_many_arguments)]
    fn draw(
        &mut self,
        ui: &mut egui::Ui,
        frame: &eframe::Frame,
        response: &egui::Response,
        rect: egui::Rect,
        editor: &Editor,
        typed: &str,
        theme: &Theme,
        stats: bool,
    ) {
        // The tool's own cursor at its step (docs/ui/cursors.md); the system's while the kernel
        // is at work, and over « Capturer »'s handle, hovered or dragged: resizing
        // (docs/ui/capture.md).
        let capture = editor.capture_frame();
        let (own, cursor) = match capture.as_ref().and_then(|c| c.hovered) {
            _ if editor.busy() => (None, egui::CursorIcon::Progress),
            Some(c) if c.right == c.below => (None, egui::CursorIcon::ResizeNwSe),
            Some(_) => (None, egui::CursorIcon::ResizeNeSw),
            None => (editor.tool_cursor(), egui::CursorIcon::Default),
        };
        // The cursor shown over the view: the tool's own, else the system's.
        let mut shown = None;
        if response.hovered() {
            let navigating = match self.gesture.as_ref().map(|g| g.action) {
                Some(Some(NavAction::Orbit | NavAction::FreeOrbit | NavAction::Pan)) => Some(egui::CursorIcon::Grabbing),
                Some(Some(NavAction::ZoomDrag | NavAction::ZoomWindow)) => Some(egui::CursorIcon::ZoomIn),
                _ => None,
            };
            // Navigating: the system's hand or magnifier.
            shown = own.filter(|_| navigating.is_none());
            if let Some(own) = shown {
                crate::kit::cursors::ask(ui.ctx(), own);
            }
            ui.ctx().set_cursor_icon(navigating.unwrap_or(cursor));
        }
        // What it draws about the pointer: the system's, a square about its hotspot.
        let footprint =
            shown.map_or(egui::Rect::from_center_size(egui::Pos2::ZERO, egui::Vec2::splat(CURSOR_CLEAR)), crate::kit::cursors::footprint);

        let ppp = ui.ctx().pixels_per_point();
        let size = [(rect.width() * ppp).round().max(1.0) as u32, (rect.height() * ppp).round().max(1.0) as u32];
        let Some(state) = frame.wgpu_render_state() else {
            ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, t!("status.no_wgpu"), Default::default(), egui::Color32::RED);
            return;
        };
        let start = web_time::Instant::now();
        self.render(state, size, ppp, editor, theme);
        // A frame once the view stands still, for a display tier to change: what it draws
        // was just seen (docs/decisions/0088-display-meshes-refined-by-the-view.md).
        if let Some(wait) = editor.display_wake() {
            ui.ctx().request_repaint_after(wait);
        }
        // Nothing to show yet; a renderer made again (its quality changed) keeps the last picture.
        if self.unsupported || self.given_up == GivenUp::All || self.texture.is_none() {
            self.paint_no_picture(ui, rect, theme);
            return;
        }
        self.unready_since = None;
        self.render_thumbnails(ui.ctx(), state, ppp, editor, theme);
        self.timing.render_ms = start.elapsed().as_secs_f64() * 1e3 - self.timing.view_ms;
        let now = ui.input(|i| i.time);
        self.timing.interval = self.timing.frames.back().map_or(0.0, |t| now - t);
        self.timing.frames.push_back(now);
        while self.timing.frames.front().is_some_and(|t| now - t > 1.0) {
            self.timing.frames.pop_front();
        }
        if let Some((id, _)) = self.texture {
            let uv = egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
            ui.painter().image(id, rect, uv, egui::Color32::WHITE);
        }
        // « Capturer »'s frame, under what the tool draws (docs/ui/capture.md).
        if let Some(c) = &capture {
            let at = |p: DVec2| rect.min + egui::vec2(p.x as f32, p.y as f32);
            let handles = c.handles.then_some(c.hovered.map(|h| (h.right, h.below)));
            overlay::capture_frame(ui.painter(), rect, egui::Rect::from_min_max(at(c.min), at(c.max)), handles, &c.label, theme);
        }
        paint_body_tags(ui, rect, editor, &self.tags, self.tag_hovered);
        paint_overlay_points(ui.painter(), rect, editor, theme);
        paint_tool_markers(ui.painter(), rect, editor, theme);
        paint_marks(ui.painter(), rect, editor, theme);
        // The steps' numbers on the parts picked (docs/ui/interface.md#steps-bar).
        let mut clear = Vec::new();
        // What the cursor draws, which only the lengths following the pointer keep clear of.
        let mut by_cursor = Vec::new();
        for b in editor.badges() {
            if let Some(at) = editor.camera.project(b.at, editor.viewport_size()) {
                clear.push(steps::badge(ui.painter(), ui.visuals(), rect.min + egui::vec2(at.x as f32, at.y as f32), &b.name));
            }
        }
        if let Some(cursor) = response.hover_pos() {
            by_cursor.push(footprint.translate(cursor.to_vec2()));
            by_cursor.extend(paint_inference(ui.painter(), rect, cursor, footprint, editor, theme));
        }
        if let Some(m) = editor.marquee() {
            let at = |p: DVec2| rect.min + egui::vec2(p.x as f32, p.y as f32);
            overlay::marquee(ui.painter(), egui::Rect::from_two_pos(at(m.from), at(m.to)), m.crossing, theme);
        }
        // The zoom window's rectangle, dashed.
        if let Some(g) = self.gesture.as_ref().filter(|g| g.action == Some(NavAction::ZoomWindow)) {
            let r = egui::Rect::from_two_pos(g.from, g.at);
            overlay::dashed_rect(ui.painter(), r, egui::Stroke::new(1.0, color(theme.marquee_stroke)), overlay::SELECTION);
        }
        // Last: the lengths stay above everything (markers, tooltip, marquee), placed clear of
        // the cursor, the markers, the tooltip and the crosses.
        let pointer = response.hover_pos().map(|at| (at, footprint));
        paint_labels(ui.painter(), rect, editor, typed, clear, by_cursor, pointer, theme);
        // Under a finger, what it hides, magnified above it.
        if let Some(finger) = response.hover_pos().filter(|_| self.loupe_shown(ui, editor)) {
            self.paint_loupe(ui, rect, finger, footprint, editor, theme);
        }
        paint_grid_step(ui.painter(), rect, response.hover_pos(), editor, theme);
        if stats {
            self.paint_stats(ui, rect, editor);
        }
    }

    /// The magnifier is shown: a finger is down for the tool (not navigating), with any tool but
    /// select (docs/ui/touch.md#the-magnifier).
    fn loupe_shown(&self, ui: &egui::Ui, editor: &Editor) -> bool {
        ui.input(|i| i.any_touches() && i.pointer.primary_down())
            && !self.touch.navigates()
            && editor.tool_kind() != skraft_tools::ToolKind::Select
            && self.texture.is_some()
    }

    /// The magnifier (docs/ui/touch.md#the-magnifier): what is under the finger at `finger`,
    /// magnified, in a card above it (beside it near the view's top) — the view's picture, and
    /// the points, marks and inference drawn over it, through a scaled layer.
    fn paint_loupe(&self, ui: &egui::Ui, rect: egui::Rect, finger: egui::Pos2, footprint: egui::Rect, editor: &Editor, theme: &Theme) {
        let Some((texture, _)) = self.texture else { return };
        let side = LOUPE_SIDE;
        let seen = egui::Rect::from_center_size(finger, egui::Vec2::splat(side / LOUPE_ZOOM));
        // Above the finger, clear of it; beside it, on the roomier side, when the view's top is
        // too near.
        let above = finger - egui::vec2(0.0, LOUPE_GAP + side / 2.0);
        let center = if above.y - side / 2.0 >= rect.top() {
            above
        } else {
            let dx = LOUPE_GAP + side / 2.0;
            let x = if finger.x - rect.left() > rect.right() - finger.x { finger.x - dx } else { finger.x + dx };
            egui::pos2(x, finger.y.max(rect.top() + side / 2.0))
        };
        // Within the view, near its edges too.
        let room = rect.shrink(4.0);
        let center = egui::pos2(
            center.x.clamp(room.left() + side / 2.0, (room.right() - side / 2.0).max(room.left() + side / 2.0)),
            center.y.clamp(room.top() + side / 2.0, (room.bottom() - side / 2.0).max(room.top() + side / 2.0)),
        );
        let card = egui::Rect::from_center_size(center, egui::Vec2::splat(side));
        let ctx = ui.ctx();
        let frame_layer = egui::LayerId::new(crate::kit::depth::TRANSIENT, egui::Id::unique("loupe"));
        let marks_layer = egui::LayerId::new(crate::kit::depth::TRANSIENT, egui::Id::unique("loupe_marks"));
        let painter = ctx.layer_painter(frame_layer);
        let radius = 10.0;
        painter.add(
            egui::epaint::Shadow { offset: [0, 3], blur: 12, spread: 0, color: egui::Color32::from_black_alpha(60) }.as_shape(card, radius),
        );
        // The view's picture under the finger, its part `seen`.
        let uv = egui::Rect::from_min_max(((seen.min - rect.min) / rect.size()).to_pos2(), ((seen.max - rect.min) / rect.size()).to_pos2());
        let mut image = egui::epaint::RectShape::filled(card, radius, egui::Color32::WHITE);
        image.brush = Some(std::sync::Arc::new(egui::epaint::Brush { fill_texture_id: texture, uv }));
        painter.add(image);
        // The overlays, drawn as over the view but magnified onto the card.
        let scale = egui::emath::TSTransform::new(card.center().to_vec2() - finger.to_vec2() * LOUPE_ZOOM, LOUPE_ZOOM);
        ctx.set_transform_layer(marks_layer, scale);
        ctx.move_to_top(frame_layer);
        ctx.move_to_top(marks_layer);
        let marks = ctx.layer_painter(marks_layer).with_clip_rect(seen.shrink(1.0 / LOUPE_ZOOM));
        paint_overlay_points(&marks, rect, editor, theme);
        paint_tool_markers(&marks, rect, editor, theme);
        paint_marks(&marks, rect, editor, theme);
        paint_inference(&marks, rect, finger, footprint, editor, theme);
        painter.rect_stroke(card, radius, egui::Stroke::new(1.5, ui.visuals().window_stroke.color), egui::StrokeKind::Outside);
    }

    /// The GPU memory of the pictures kept here: the drawing's views, the thumbnails.
    fn pictures_bytes(&self) -> u64 {
        self.sheet.values().map(|s| s.picture.bytes()).sum::<u64>() + self.thumbnails.gpu_bytes()
    }

    /// The render statistics, in the top right corner of what the floating cards leave free.
    fn paint_stats(&self, ui: &egui::Ui, rect: egui::Rect, editor: &Editor) {
        let Some(renderer) = &self.renderer else { return };
        let r = renderer.stats();
        let (meshes, mesh_bytes) = renderer.mesh_memory();
        // What the GPU holds (docs/render/display.md#gpu-memory): the renderer's, and the
        // pictures kept here.
        let gpu = renderer.gpu_memory();
        let kept = self.pictures_bytes();
        let tm = &self.timing;
        let occurrences: usize = editor.scene().placements().map(|(_, p)| p.len()).sum();
        // The parts drawn from a finer mesh (docs/render/display.md#display-tiers).
        let refined = match editor.scene().refined() {
            (0, _) => skraft_i18n::integer(0),
            (n, finest) => t!("render_stats.refined_value", n = skraft_i18n::integer(n as u64), k = finest),
        };
        let rows = [
            (t!("render_stats.fps"), format!("{}", tm.frames.len())),
            (t!("render_stats.interval"), format!("{:.1} ms", tm.interval * 1e3)),
            (t!("render_stats.view_cpu"), format!("{:.2} ms", tm.view_ms)),
            (t!("render_stats.render_cpu"), format!("{:.2} ms", tm.render_ms)),
            (t!("render_stats.picture"), if tm.redrawn { t!("render_stats.redrawn") } else { t!("render_stats.kept") }),
            (t!("render_stats.draw_calls"), skraft_i18n::integer(r.draw_calls as u64)),
            (t!("render_stats.triangles"), skraft_i18n::integer(r.triangles)),
            (t!("render_stats.instances"), skraft_i18n::integer(r.instances as u64)),
            (t!("render_stats.culled"), skraft_i18n::integer(r.culled as u64)),
            (t!("render_stats.refined"), refined),
            (t!("render_stats.lines"), skraft_i18n::integer(r.lines as u64)),
            (t!("render_stats.boxes"), skraft_i18n::integer(r.boxes as u64)),
            (t!("render_stats.upload"), bytes(r.upload_bytes)),
            (t!("render_stats.meshes"), format!("{} · {}", skraft_i18n::integer(meshes as u64), bytes(mesh_bytes))),
            (t!("render_stats.gpu_total"), bytes(gpu.total() + kept)),
            (t!("render_stats.gpu_target"), bytes(gpu.target)),
            (t!("render_stats.gpu_textures"), bytes(gpu.textures)),
            (t!("render_stats.gpu_pictures"), bytes(gpu.pictures + kept)),
            (t!("render_stats.gpu_frame"), bytes(gpu.frame_buffers)),
            (t!("render_stats.occurrences"), skraft_i18n::integer(occurrences as u64)),
            (t!("render_stats.selection"), skraft_i18n::integer(editor.selection().len() as u64)),
            (t!("render_stats.size"), format!("{} × {}", self.size[0], self.size[1])),
        ];
        let label_width = rows.iter().map(|(l, _)| l.chars().count()).max().unwrap_or(0);
        let value_width = rows.iter().map(|(_, v)| v.chars().count()).max().unwrap_or(0);
        // The GPU above the figures, on a line of its own: its name is longer than any of them.
        let named = (!self.gpu.is_empty()).then(|| self.gpu.clone());
        let figures = rows.iter().map(|(l, v)| format!("{l:<label_width$}  {v:>value_width$}"));
        let text: Vec<String> = named.into_iter().chain(figures).collect();
        let visuals = ui.visuals();
        let font = egui::FontId::monospace(11.0);
        let galley = ui.painter().layout_no_wrap(text.join("\n"), font, visuals.text_color());
        let margin = crate::kit::style::FLOAT_GAP;
        let pad = egui::vec2(8.0, 6.0);
        let size = galley.size() + 2.0 * pad;
        // Under the ribbon, beside the docked cards (as the last frame left them).
        let corner = match editor.free_area() {
            Some(_) => free_rect(rect, editor).right_top() - egui::vec2(0.0, margin),
            None => rect.right_top(),
        };
        let card = egui::Rect::from_min_size(corner + egui::vec2(-size.x - margin, margin), size);
        let painter = ui.painter();
        painter.rect_filled(card, 6.0, visuals.window_fill.gamma_multiply(0.88));
        painter.rect_stroke(card, 6.0, visuals.window_stroke, egui::StrokeKind::Inside);
        painter.galley(card.min + pad, galley, visuals.text_color());
        crate::kit::handles::publish(|| "render_stats".into(), card);
    }

    fn input(&mut self, ui: &egui::Ui, response: &egui::Response, rect: egui::Rect, editor: &mut Editor, nav: &Navigation) {
        let ctx = ui.ctx();
        let mac = ctx.os() == egui::os::OperatingSystem::Mac;
        let local = |p: egui::Pos2| in_view(rect, p);
        let style = &nav.style;
        // The preferences: orbit direction and speed per device, zoom speed and target.
        let (mouse_orbit, trackpad_orbit) = (nav.mouse_orbit(), nav.trackpad_orbit());
        let zoom_at =
            |p: egui::Pos2| if nav.zoom_to_cursor { local(p) } else { DVec2::new(rect.width() as f64, rect.height() as f64) / 2.0 };
        let zoom_steps = nav.wheel_steps();
        let (mods, events, time) = ui.input(|i| (i.modifiers, i.events.clone(), i.time));
        let zoom = crate::kit::scroll::zoom(ctx, nav.zoom_reversed());
        let nav_mods = nav_mods(ctx, mods);

        // The style's gestures (docs/ui/navigation-styles.md). A drag starts past egui's threshold: a right
        // button released before it is a click, kept for a context menu.
        if self.gesture.is_none() {
            for (b, eb) in BUTTONS {
                if response.drag_started_by(eb) && style.drags_with(b) {
                    let from = ui.input(|i| i.pointer.press_origin()).or(response.interact_pointer_pos()).unwrap_or_default();
                    editor.nav_begin_about(local(from), style.pivot);
                    self.gesture = Some(Gesture { button: b, egui: eb, from, at: from, action: None, tool_mods: self.tool_mods });
                    break;
                }
            }
        }
        if let Some(g) = &mut self.gesture {
            // Live modifiers: the action is resolved again at every frame, the pivot kept.
            let action = style.resolve(Trigger::Drag(g.button), nav_mods);
            if response.dragged_by(g.egui) {
                let d = response.drag_delta();
                let d = DVec2::new(d.x as f64, d.y as f64);
                match action {
                    Some(NavAction::Orbit) => editor.orbit(d * mouse_orbit),
                    Some(NavAction::FreeOrbit) => editor.free_orbit(d * mouse_orbit),
                    Some(NavAction::Pan) => editor.pan(d),
                    Some(NavAction::ZoomDrag) => editor.zoom(zoom_at(g.from), -d.y / ZOOM_DRAG_PX * zoom_steps),
                    _ => {}
                }
                if let Some(p) = response.interact_pointer_pos() {
                    g.at = p;
                }
            }
            g.action = action;
            if response.drag_stopped_by(g.egui) || !ui.input(|i| i.pointer.button_down(g.egui)) {
                if g.action == Some(NavAction::ZoomWindow) {
                    let r = egui::Rect::from_two_pos(g.from, g.at);
                    if r.width().max(r.height()) > ctx.options(|o| o.input_options.max_click_dist) {
                        editor.zoom_window(local(g.from), local(g.at));
                    }
                }
                self.gesture = None;
            }
        }
        if self.gesture.is_none()
            && let Some(p) = response.interact_pointer_pos()
        {
            for (b, eb) in BUTTONS {
                // A double-click the style has nothing for is a click (back, back, quickly).
                let double = response.double_clicked_by(eb).then(|| style.resolve(Trigger::DoubleClick(b), nav_mods)).flatten();
                let action = double.or_else(|| response.clicked_by(eb).then(|| style.resolve(Trigger::Click(b), nav_mods)).flatten());
                match action {
                    Some(NavAction::Recentre) => editor.recenter(local(p)),
                    Some(NavAction::ZoomExtents) => editor.zoom_extents(),
                    Some(NavAction::PreviousView) => {
                        editor.previous_view();
                    }
                    Some(NavAction::NextView) => {
                        editor.next_view();
                    }
                    _ => {}
                }
            }
            // A right click the style leaves free: the object's menu (docs/tools/interaction.md#object-menu).
            if response.clicked_by(egui::PointerButton::Secondary) && style.resolve(Trigger::Click(Button::Right), nav_mods).is_none() {
                editor.open_object_menu(local(p));
            }
        }

        self.touch_input(ui, response, rect, editor, nav);

        // Priority to the button: during a gesture the tool keeps the modifiers it had; one
        // pressed then stays hidden from it until released.
        let tool_mods = self.tool_modifiers(mods, mac);
        // The modifiers a finger lit: Shift locks the line the finger touches next.
        self.latched.follow(editor);
        if self.latched.shift && response.is_pointer_button_down_on() {
            self.latched.armed = true;
        }
        let latched = self.latched;
        // Shift held locks the line inferred (docs/tools/inferences.md); a point hovered a while is tracked: the
        // editor needs the time, every frame while it waits.
        editor.set_shift(tool_mods.shift || (latched.shift && latched.armed));
        editor.set_copy(modifiers(ctx, tool_mods).copy);
        editor.set_alt(if mac { tool_mods.mac_cmd } else { tool_mods.alt });
        if editor.tick(time) {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }
        if self.dragged_in {
            return self.dragged_in_input(ctx, rect, editor, modifiers(ctx, tool_mods));
        }
        let hover = response.hover_pos();
        // A touch navigating: the tool sees nothing of it, and the touch's own end must not
        // reach it either (the first finger lifted would be a click).
        if self.touch.navigates() {
            if !ui.input(|i| i.any_touches() || i.pointer.primary_down()) {
                self.touch.orbit = false;
                self.touch.tool_drag = false;
            }
            return;
        }

        // Hover: tools follow the cursor; off the view or over a panel, they hide what follows it.
        match hover {
            Some(p) if self.last_hover != Some(p) => {
                self.last_hover = Some(p);
                editor.input(ToolInput::Hover { px: local(p) });
            }
            None if self.last_hover.take().is_some() => editor.leave(),
            _ => {}
        }

        // Primary button: the tool (clicks; drags from where the button went down).
        use egui::PointerButton::Primary;
        if let Some(p) = response.interact_pointer_pos() {
            let mut m = modifiers(ctx, tool_mods);
            m.toggle |= latched.shift;
            if response.double_clicked_by(Primary) {
                editor.input(ToolInput::DoubleClick { px: local(p), mods: m });
            } else if response.clicked_by(Primary) {
                editor.input(ToolInput::Click { px: local(p), mods: m });
            } else if response.drag_started_by(Primary) {
                let from = ui.input(|i| i.pointer.press_origin()).unwrap_or(p);
                self.touch.tool_drag = ui.input(|i| i.any_touches());
                editor.input(ToolInput::DragStart { px: local(from), mods: m });
                editor.input(ToolInput::Drag { px: local(p) });
            } else if response.dragged_by(Primary) && response.drag_delta() != egui::Vec2::ZERO {
                editor.input(ToolInput::Drag { px: local(p) });
            }
            // Started and released in the same frame: ended too.
            if response.drag_stopped_by(Primary) {
                self.touch.tool_drag = false;
                editor.input(ToolInput::DragEnd { px: local(p), mods: m });
            }
        }

        // Wheel = zoom; trackpad scroll = the style's (orbit or pan, Shift: the other); pinch =
        // zoom. A burst of them is one step of the views gone through.
        use crate::kit::scroll::{Scroll, scrolls};
        let Some(p) = hover else { return };
        let burst = |editor: &mut Editor, last: &mut f64| {
            if time - *last > VIEW_BURST_GAP {
                editor.view_changing();
            }
            *last = time;
        };
        for (scroll, modifiers) in scrolls(&events) {
            match scroll {
                Scroll::Fingers(delta) => {
                    if time - self.last_trackpad > GESTURE_GAP {
                        editor.nav_begin_about(local(p), style.pivot);
                    }
                    self.last_trackpad = time;
                    let d = DVec2::new(-delta.x as f64, -delta.y as f64);
                    match style.trackpad.resolve(modifiers.shift, modifiers.alt) {
                        NavAction::Pan => editor.pan(-d),
                        NavAction::FreeOrbit => editor.free_orbit(d * trackpad_orbit),
                        _ => editor.orbit(d * trackpad_orbit),
                    }
                }
                Scroll::Wheel(notches) => {
                    burst(editor, &mut self.last_zoom);
                    editor.zoom(zoom_at(p), notches as f64 * zoom_steps);
                }
            }
        }
        if (zoom - 1.0).abs() > 1e-4 && !ui.input(|i| i.any_touches()) {
            burst(editor, &mut self.last_zoom);
            editor.zoom(zoom_at(p), steps_of(zoom as f64) * nav.zoom_rate());
        }
    }

    /// The touch's navigation (docs/ui/touch.md): two fingers pan and pinch, wherever the tool
    /// is; one finger orbits with the select tool. A touch that turns into navigation gives up
    /// the drag the tool had from it.
    fn touch_input(&mut self, ui: &egui::Ui, response: &egui::Response, rect: egui::Rect, editor: &mut Editor, nav: &Navigation) {
        let local = |p: egui::Pos2| in_view(rect, p);
        let give_up = |touch: &mut Touch, editor: &mut Editor| {
            if std::mem::take(&mut touch.tool_drag) {
                editor.input(ToolInput::Key { key: skraft_tools::Key::Escape, mods: Modifiers::default() });
            }
            editor.leave();
        };
        let (hidden, pinch) = self.touch.two.update(ui, rect);
        self.touch.fingers = hidden;
        if let Some(m) = pinch {
            if m.began {
                give_up(&mut self.touch, editor);
                self.touch.orbit = false;
                self.last_hover = None;
                editor.nav_begin_about(local(m.center), nav.style.pivot);
            }
            let d = m.translation;
            editor.pan(DVec2::new(d.x as f64, d.y as f64));
            if (m.zoom - 1.0).abs() > 1e-4 {
                // Exact: the model follows the fingers.
                editor.zoom(local(m.center), steps_of(m.zoom as f64));
            }
            return;
        }
        // A long press: lifted where it came down, the object's menu (the right click's); moved,
        // with the select tool, the finger draws a selection rectangle from where it came down,
        // given to the tool as a drag, till it is lifted.
        let mods = Modifiers { toggle: self.latched.shift, ..Modifiers::default() };
        let (down, at) = ui.input(|i| (i.pointer.primary_down(), i.pointer.latest_pos()));
        if self.touch.marquee.is_none()
            && self.touch.long_press.is_none()
            && response.long_touched()
            && let Some(from) = ui.input(|i| i.pointer.press_origin())
        {
            self.touch.long_press = Some(from);
        }
        if let Some(from) = self.touch.long_press {
            match at.filter(|_| down) {
                Some(at) if at.distance(from) > crate::kit::touch::TAP_SLOP => {
                    self.touch.long_press = None;
                    if editor.tool_kind() == skraft_tools::ToolKind::Select {
                        self.touch.marquee = Some(from);
                        editor.input(ToolInput::DragStart { px: local(from), mods });
                    }
                }
                Some(_) => return,
                None => {
                    self.touch.long_press = None;
                    self.last_hover = None;
                    editor.open_object_menu(local(from));
                    return;
                }
            }
        }
        if let Some(last) = self.touch.marquee {
            let at = at.unwrap_or(last);
            if down {
                if at != last {
                    editor.input(ToolInput::Drag { px: local(at) });
                    self.touch.marquee = Some(at);
                }
            } else {
                editor.input(ToolInput::DragEnd { px: local(at), mods });
                self.touch.marquee = None;
            }
            return;
        }
        if hidden || !ui.input(|i| i.any_touches()) {
            return;
        }
        use egui::PointerButton::Primary;
        // A finger held still first (a long press): the drag is the tool's, a selection rectangle.
        let (dist, duration) = ui.ctx().options(|o| (o.input_options.max_click_dist, o.input_options.max_click_duration));
        let held = ui.input(|i| {
            let still = i.pointer.press_origin().zip(i.pointer.latest_pos()).is_some_and(|(a, b)| a.distance(b) <= dist);
            still && i.pointer.press_start_time().is_some_and(|t| i.time - t >= duration)
        });
        if !held && !self.touch.orbit && editor.tool_kind() == skraft_tools::ToolKind::Select && response.drag_started_by(Primary) {
            let from = ui.input(|i| i.pointer.press_origin()).unwrap_or_default();
            give_up(&mut self.touch, editor);
            self.last_hover = None;
            self.touch.orbit = true;
            editor.nav_begin_about(local(from), nav.style.pivot);
        }
        if self.touch.orbit && response.dragged_by(Primary) {
            let d = response.drag_delta();
            editor.orbit(DVec2::new(d.x as f64, d.y as f64) * nav.mouse_orbit());
        }
    }

    /// A component dragged in from the library (docs/ui/components-library.md#placing): no
    /// widget of the view is hovered while the card's row holds the drag, so the pointer is
    /// followed here over the view (not over a card floating on it); released there, it is put
    /// down — a click —, elsewhere given up (Esc).
    fn dragged_in_input(&mut self, ctx: &egui::Context, rect: egui::Rect, editor: &mut Editor, mods: Modifiers) {
        let local = |p: egui::Pos2| in_view(rect, p);
        let (pos, down) = ctx.input(|i| (i.pointer.latest_pos(), i.pointer.primary_down()));
        // Not over a card floating on the view; a tooltip following the pointer does not count.
        let over = pos.filter(|p| rect.contains(*p) && ctx.layer_id_at(*p).is_none_or(|l| crate::kit::depth::lets_through(l.order)));
        if !editor.carrying() {
            self.dragged_in = false;
            return;
        }
        match over {
            Some(p) if self.last_hover != Some(p) => {
                self.last_hover = Some(p);
                editor.input(ToolInput::Hover { px: local(p) });
            }
            None if self.last_hover.take().is_some() => editor.leave(),
            _ => {}
        }
        if down {
            return;
        }
        self.dragged_in = false;
        match over {
            Some(p) => editor.input(ToolInput::Click { px: local(p), mods }),
            None => editor.input(ToolInput::Key { key: skraft_tools::Key::Escape, mods: Modifiers::default() }),
        }
    }

    /// The modifiers the tool sees (docs/ui/navigation-styles.md, priority to the button): the ones it had
    /// when a navigation gesture began, as long as it lasts; after it, a modifier pressed
    /// during it stays hidden until released.
    fn tool_modifiers(&mut self, mods: egui::Modifiers, mac: bool) -> egui::Modifiers {
        let keys = |m: &egui::Modifiers| [m.shift, m.ctrl, m.alt, m.mac_cmd];
        let now = keys(&mods);
        let seen = if let Some(g) = &self.gesture {
            let before = keys(&g.tool_mods);
            for ((hidden, now), before) in self.hidden.iter_mut().zip(now).zip(before) {
                *hidden |= now && !before;
            }
            g.tool_mods
        } else {
            for (hidden, now) in self.hidden.iter_mut().zip(now) {
                *hidden &= now;
            }
            let mut m = mods;
            m.shift &= !self.hidden[0];
            m.ctrl &= !self.hidden[1];
            m.alt &= !self.hidden[2];
            m.mac_cmd &= !self.hidden[3];
            m.command = if mac { m.mac_cmd } else { m.ctrl };
            m
        };
        self.tool_mods = seen;
        seen
    }

    /// Is a navigation gesture under way? (A modifier tapped meanwhile is not a tap.)
    pub fn navigating(&self) -> bool {
        self.gesture.is_some()
    }

    /// Goes on preparing the textures of `doc`, whatever draws it or not, and says how many of
    /// its images are done, out of all (docs/ui/loading.md).
    pub fn textures_progress(&mut self, ctx: &egui::Context, doc: &skraft_model::Document) -> (usize, usize) {
        let mut ids: Vec<String> = doc.materials().flat_map(|(_, m)| m.textures()).map(|t| t.image.clone()).collect();
        ids.sort();
        ids.dedup();
        self.images.update(ctx, doc, ids.iter());
        (ids.iter().filter(|id| self.images.settled(id)).count(), ids.len())
    }

    /// The palette entry of what is seen, `seen`, given on first use (docs/render/look.md).
    fn slot(&mut self, seen: Seen) -> u32 {
        if seen.is_none() {
            return render::NO_MATERIAL;
        }
        let next = self.slots.len() as u32;
        *self.slots.entry(seen).or_insert(next)
    }

    /// The palette, its entries' textures and finishes (docs/render/look.md#palette-and-materials):
    /// each pair seen at its entry — what is under (its colour, its texture once ready; the
    /// theme's default under nothing), the finish over it as `A·x + B`, its coats composed —
    /// then an open part's tools' colours, from the returned slot; and the textures' layers.
    fn colours(&self, doc: &skraft_model::Document, theme: &Theme) -> Colours {
        let mut layers: Vec<String> = doc.materials().flat_map(|(_, m)| m.textures()).map(|t| t.image.clone()).collect();
        layers.sort();
        layers.dedup();
        // Those not ready yet ([`Viewport::textures_progress`], every frame): their colour meanwhile.
        layers.retain(|id| self.images.get(id).is_some());
        let texture = |t: &skraft_model::Texture| {
            let layer = layers.iter().position(|l| *l == t.image)?;
            Some(render::texture_entry(layer as u32, t.size, t.rotation))
        };
        let linear = |c: [u8; 3]| skraft_theme::srgb(c[0], c[1], c[2]);
        let n = self.slots.len();
        let mut palette = vec![[0.0f32; 4]; n];
        let mut textures = vec![render::NO_TEXTURE; n];
        let mut cores = vec![render::NO_CORE; n];
        let mut overlays = vec![render::NO_OVERLAY[0]; 2 * n];
        for (i, slot) in overlays.iter_mut().enumerate() {
            *slot = render::NO_OVERLAY[i % 2];
        }
        for (seen, &k) in &self.slots {
            let k = k as usize;
            match seen.under.and_then(|m| doc.material(m).ok()) {
                Some(m) => {
                    palette[k] = linear(m.color);
                    textures[k] = m.texture().and_then(texture).unwrap_or(render::NO_TEXTURE);
                    if let (Some(c), Some(look)) = (m.core(), core_look(m)) {
                        // A sheet's core, solid wood's end grain (docs/render/look.md#cores).
                        let place = if m.kind() == MaterialKind::Solid { render::CORE_END_GRAIN } else { render::CORE_SHEET };
                        let [r, g, b] = rgb(linear(look.color));
                        let [gr, gg, gb] = look.gain;
                        cores[k] = [
                            c.texture.as_ref().and_then(texture).unwrap_or(render::NO_TEXTURE),
                            [r, g, b, place],
                            [gr, gg, gb, f32::from(c.uniform)],
                        ];
                    }
                }
                None => palette[k] = theme.face_front,
            }
            // The coats over it, composed (docs/decisions/0057-materials-on-the-definition-typed-sources.md).
            let coats = seen.over.map(|o| doc.coats_of(o)).unwrap_or_default();
            let layers: Vec<Coat> = coats
                .iter()
                .filter_map(|(_, m)| m.coat().map(|(blend, intensity)| Coat { blend, intensity, color: rgb(linear(m.color)) }))
                .collect();
            let (a, b) = compose(&layers);
            overlays[2 * k] = [a[0], a[1], a[2], 1.0];
            overlays[2 * k + 1] = [b[0], b[1], b[2], 0.0];
        }
        let tool_slot = palette.len() as u32;
        palette.push(theme.machining);
        palette.push(theme.machining_failed);
        palette.push(theme.intersect);
        palette.push(theme.blank);
        Colours { palette, textures, cores, overlays, tool_slot, layers }
    }

    /// What every picture of the shown document needs, kept up to date: each part's and face's
    /// palette entry, the meshes uploaded, the textures' layers; then its colours
    /// ([`Viewport::colours`]). Without a renderer, the colours alone.
    fn sync(&mut self, state: &egui_wgpu::RenderState, editor: &Editor, theme: &Theme) -> Colours {
        // On the desktop, made in the background ([`Viewport::prepare`]).
        #[cfg(target_arch = "wasm32")]
        self.need_renderer(state);
        let device = &state.device;
        let doc = editor.document();
        // Every part's entry, placed or not (a thumbnail draws those not placed).
        let shown: Vec<Seen> = doc.components().filter_map(|c| c.as_part()).map(|p| p.shown()).collect();
        for seen in shown {
            self.slot(seen);
        }

        // Meshes: one per definition, re-uploaded when its revision (faces' paint included)
        // changes.
        let scene = editor.scene();
        let mut uploads = Vec::new();
        for dm in scene.definition_meshes() {
            if self.renderer.as_ref().is_some_and(|r| r.has_mesh(dm.definition.0, dm.revision)) {
                continue;
            }
            let len = dm.faces.keys().next_back().map_or(0, |f| *f as usize + 1);
            let mut paint = vec![render::NO_MATERIAL; len];
            for (f, m) in &dm.faces {
                paint[*f as usize] = self.slot(*m);
            }
            uploads.push((dm, paint));
        }
        let document = self.document;
        let Some(renderer) = self.renderer.as_mut() else { return self.colours(doc, theme) };
        renderer.set_document(document);
        for (dm, paint) in &uploads {
            let parts: Vec<render::Part<'_>> =
                dm.parts.iter().map(|p| render::Part { id: p.solid.0, mesh: p.drawn(), face_paint: paint }).collect();
            renderer.set_mesh(device, dm.definition.0, dm.revision, &parts);
        }
        let colours = self.colours(doc, theme);
        let Some(renderer) = self.renderer.as_mut() else { return colours };
        let layer_images: Vec<(u64, &[Vec<u8>])> = colours
            .layers
            .iter()
            .filter_map(|id| self.images.get(id).map(|l| (u64::from_str_radix(&id[..16], 16).unwrap_or(0), l)))
            .collect();
        renderer.set_textures(device, &state.queue, &layer_images);
        renderer.retain_meshes(|k| scene.definition_mesh(skraft_model::Id(k)).is_some());
        self.still.clone_from(&colours);
        colours
    }

    fn render(&mut self, state: &egui_wgpu::RenderState, size: [u32; 2], pixels_per_point: f32, editor: &Editor, theme: &Theme) {
        let device = &state.device;
        let drawn = self.with_frame(state, size, pixels_per_point, editor, theme, |renderer, frame| {
            let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("viewport") });
            // A still view draws nothing: the target keeps its picture (docs/render/look.md).
            let redrawn = renderer.render(device, &state.queue, &mut encoder, size, frame);
            if redrawn {
                state.queue.submit([encoder.finish()]);
            }
            redrawn
        });
        let (Some(redrawn), Some(renderer)) = (drawn, self.renderer.as_ref()) else { return };
        // What is drawn and what the GPU holds, for a crash's report (docs/ui/loading.md).
        #[cfg(target_arch = "wasm32")]
        if redrawn {
            let kept = self.pictures_bytes();
            crate::system::web_crash::note_drawn(crate::system::web_crash::Drawn {
                size,
                quality: self.quality,
                grid: editor.grid().is_some(),
                gpu_bytes: renderer.gpu_memory().total() + kept,
            });
        }
        self.timing.redrawn = redrawn;
        self.size = size;

        // Show the target through egui: (re-)register it when it was recreated.
        if let Some((target, generation)) = renderer.target() {
            let mut egui_renderer = state.renderer.write();
            match self.texture {
                Some((_, g)) if g == generation => {}
                Some((id, _)) => {
                    egui_renderer.update_egui_texture_from_wgpu_texture(device, target, wgpu::FilterMode::Linear, id);
                    self.texture = Some((id, generation));
                }
                None => {
                    let id = egui_renderer.register_native_texture(device, target, wgpu::FilterMode::Linear);
                    self.texture = Some((id, generation));
                }
            }
        }
    }

    /// The view's frame at `size` pixels (`pixels_per_point` of them a point) handed to `draw`
    /// with the renderer: what the viewport shows, and « Capturer » renders again
    /// (docs/ui/capture.md). None without a renderer.
    fn with_frame<R>(
        &mut self,
        state: &egui_wgpu::RenderState,
        size: [u32; 2],
        pixels_per_point: f32,
        editor: &Editor,
        theme: &Theme,
        draw: impl FnOnce(&mut render::Renderer, &render::Frame<'_>) -> R,
    ) -> Option<R> {
        let doc = editor.document();
        let mut colours = self.sync(state, editor, theme);

        let display = &doc.settings().display;
        // The palette's, not the document's (docs/render/look.md).
        let [r, g, b, _] = theme.ui.view;
        let background = [r, g, b];
        let start = web_time::Instant::now();
        let view = editor.view();
        self.timing.view_ms = start.elapsed().as_secs_f64() * 1e3;
        // What only a preview shows (a paint's): its entries, then the colours again.
        let before = self.slots.len();
        let previewed: Vec<Seen> = view
            .batches
            .iter()
            .flat_map(|(_, ps)| ps.iter().map(|p| p.material))
            .chain(view.highlights.iter().map(|h| h.material))
            .collect();
        for seen in previewed {
            self.slot(seen);
        }
        if self.slots.len() != before {
            colours = self.colours(doc, theme);
        }
        let Colours { palette, textures, cores, overlays, tool_slot, .. } = colours;
        let renderer = self.renderer.as_mut()?;
        let fade: render::Tint = [background[0], background[1], background[2], theme.fade];
        let slots = &self.slots;
        let slot = |m: Seen| slot_of(slots, m);
        // A machining's ghost, a little more opaque than a blank's.
        let machining = (theme.machining_opacity - theme.ghost_opacity).max(0.0);
        let in_part = open_part_texture(editor);
        let batches: Vec<render::Batch> =
            view.batches
                .iter()
                .map(|(def, places)| render::Batch {
                    key: def.0,
                    placements: places
                        .iter()
                        .map(|p| render::Placement {
                            transform: DMat4::from(p.transform),
                            tint: if p.faded { fade } else { render::NO_TINT },
                            // Not what the eraser would take: that one as faint as any.
                            opacity: if matches!(p.look, Look::Tool | Look::LinkedTool | Look::Intersect) && p.ghost && !p.faint_edges {
                                machining
                            } else {
                                0.0
                            },
                            texture: in_part.as_ref().filter(|(keys, ..)| keys.contains(&def.0)).map(|(_, part, to_part)| {
                                render::TextureFrame { to_part: *to_part * DMat4::from(p.transform), part: *part }
                            }),
                            material: match p.look {
                                Look::Tool | Look::LinkedTool => tool_slot,
                                Look::FailedTool => tool_slot + 1,
                                Look::Intersect => tool_slot + 2,
                                Look::Shape => slot(p.material),
                                Look::Blank | Look::LinkedBlank => tool_slot + 3,
                            },
                        })
                        .collect(),
                    ghost: places.iter().any(|p| p.ghost),
                    faint_edges: places.iter().any(|p| p.faint_edges),
                    dashed_edges: places.iter().any(|p| matches!(p.look, Look::LinkedTool | Look::LinkedBlank) && !p.faint_edges),
                    // The body a drawing tool makes: its faces, the tool drawing its lines.
                    faces_only: *def == skraft_tools::scene::BODY_GHOST_KEY,
                    // The body hovered in the navigator, its part closed, or the body a drawing tool
                    // makes inside the result drawn whole: its faces over everything.
                    over: places.iter().any(|p| p.over),
                })
                .collect();
        let highlights: Vec<render::Highlight> = view
            .highlights
            .iter()
            .map(|h| {
                let colors = mark_colors(theme, h.mark, fade);
                render::Highlight {
                    key: h.definition.0,
                    part: h.solid.0,
                    transform: DMat4::from(h.transform),
                    face_tint: colors.face,
                    edge_tint: colors.edge,
                    material: slot(h.material),
                    ghost: h.ghost,
                    face: h.face,
                    texture: in_part
                        .as_ref()
                        .filter(|(keys, ..)| keys.contains(&h.definition.0))
                        .map(|(_, part, to_part)| render::TextureFrame { to_part: *to_part * DMat4::from(h.transform), part: *part }),
                }
            })
            .collect();
        // An open part always shows its axes (docs/model/opening-a-part.md): the grid leaves out its
        // lines along them. « Capturer » may leave both out (docs/ui/capture.md).
        let axes = (display.axes || editor.open_part().is_some()) && !view.left_out.axes;
        let grid = editor.grid().filter(|_| !view.left_out.axes);
        let (mut lines, mut axis_lines, mut faint_lines, mut overlay, mut hidden_lines, mut boxes, mut fills) =
            (Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        // Everything drawn over the model, through the drawer (docs/render/drawer.md).
        let out = Translated {
            lines: &mut lines,
            axis_lines: &mut axis_lines,
            faint_lines: &mut faint_lines,
            overlay: &mut overlay,
            hidden_lines: &mut hidden_lines,
            boxes: &mut boxes,
            fills: &mut fills,
        };
        out.push(&view.drawing, background, |c| theme_color(theme, c));
        // The section's cut lines, bold in the edges' ink (docs/render/look.md): a highlighted part's in
        // its mark's edge colour, a faded part's faded. A mark with no edge colour (hovered) leaves
        // them as drawn under it, as its edges.
        let [er, eg, eb, _] = theme.edge;
        lines.extend(view.section_cuts.iter().filter_map(|c| {
            let color = match c.mark {
                // Over the ink, as a highlight's edges.
                Some(m) => match mark_colors(theme, m, fade).edge {
                    [_, _, _, a] if a <= 0.0 => return None,
                    [r, g, b, a] => [er + (r - er) * a, eg + (g - eg) * a, eb + (b - eb) * a, 1.0],
                },
                None if c.faded => [er, eg, eb, 1.0 - theme.fade],
                None => [er, eg, eb, 1.0],
            };
            Some(render::Line { a: c.a, b: c.b, color, dash: None, width: render::BOLD_WIDTH })
        }));

        let aspect = size[0] as f64 / size[1] as f64;
        let cam = &editor.camera;
        let rgb = |c: Rgba| [c[0], c[1], c[2]];
        let (edge_soft, hide_tangent) = tangent_ink(theme, display.tangent_edges);
        let style = render::Style {
            edge_soft,
            hide_tangent,
            face_front: rgb(theme.face_front),
            face_back: rgb(theme.face_back),
            edge: rgb(theme.edge),
            grid: rgb(theme.grid),
            palette: &palette,
            textures: &textures,
            cores: &cores,
            overlays: &overlays,
            edges: true,
            silhouettes: display.silhouettes,
            shadows: display.shadows,
            section: view.section.map(|s| render::Section { origin: s.origin, normal: s.normal }),
            cap_shade: theme.cap_shade,
            hatch_opacity: theme.hatch_opacity,
            ghost_opacity: theme.ghost_opacity,
            ghost_edge_opacity: theme.ghost_edge_opacity,
        };
        let frame = render::Frame {
            view: cam.view(),
            proj: cam.proj(aspect, view.bounds),
            background,
            style,
            batches: &batches,
            highlights: &highlights,
            lines: &lines,
            axis_lines: &axis_lines,
            faint_lines: &faint_lines,
            boxes: &boxes,
            overlay: &overlay,
            hidden_lines: &hidden_lines,
            fills: &fills,
            grid: grid.map(|grid| {
                let points = DVec2::new(size[0] as f64, size[1] as f64) / pixels_per_point as f64;
                let p = skraft_tools::grid::placement(cam, points, &grid);
                render::Grid { centre: p.centre, radius: p.radius, levels: p.levels, fade: skraft_tools::grid::FADE as f32 }
            }),
            axes,
            axes_frame: DMat4::from(editor.axes_transform()),
            pixels_per_point,
            model_per_point: {
                let points = DVec2::new(size[0] as f64, size[1] as f64) / pixels_per_point as f64;
                cam.world_per_pixel(points, cam.eye + cam.forward() * cam.focus)
            },
        };
        Some(draw(renderer, &frame))
    }
}

/// The grid's step, when shown, in the bottom right corner of the view clear of the docked
/// cards: the one snapped to under the cursor, else at the middle (docs/render/look.md#grid).
fn paint_grid_step(painter: &egui::Painter, rect: egui::Rect, cursor: Option<egui::Pos2>, editor: &Editor, theme: &Theme) {
    let Some(grid) = editor.grid() else { return };
    let size = editor.viewport_size();
    let px = cursor.map(|p| in_view(rect, p));
    let Some(step) = skraft_tools::grid::step(&editor.camera, size, &grid, px) else { return };
    let units = &editor.document().settings().units;
    let margin = crate::kit::style::FLOAT_GAP;
    let text = t!("view.grid_step", step = skraft_tools::grid::label(step, units));
    overlay::view_note(painter, free_rect(rect, editor).right_bottom() - egui::vec2(margin, margin), text, theme);
}

/// `p`, a point of the screen, in the view `rect` (points from its top left corner).
fn in_view(rect: egui::Rect, p: egui::Pos2) -> DVec2 {
    DVec2::new((p.x - rect.min.x) as f64, (p.y - rect.min.y) as f64)
}

/// The part of the view `rect` clear of the docked cards, on screen (as the last frame left
/// it); the whole view when it has none.
fn free_rect(rect: egui::Rect, editor: &Editor) -> egui::Rect {
    editor.free_area().map_or(rect, |(min, max)| {
        egui::Rect::from_min_max(rect.min + egui::vec2(min.x as f32, min.y as f32), rect.min + egui::vec2(max.x as f32, max.y as f32))
    })
}

fn rgb(c: Rgba) -> [f32; 3] {
    [c[0], c[1], c[2]]
}

/// A picture on a clear ground from the same one drawn on black and on white (sRGB RGBA
/// rows): where they differ, the ground showed through. Each pixel's coverage is one less
/// that difference (linear light, its channels' mean), its colour the black one's divided
/// by it.
fn unblend(black: &[u8], white: &[u8]) -> Vec<u8> {
    use skraft_theme::{linear, srgb_byte};
    let mut out = Vec::with_capacity(black.len());
    for (b, w) in black.chunks_exact(4).zip(white.chunks_exact(4)) {
        let lb = [linear(b[0]), linear(b[1]), linear(b[2])];
        let lw = [linear(w[0]), linear(w[1]), linear(w[2])];
        let alpha = (1.0 - (0..3).map(|i| lw[i] - lb[i]).sum::<f32>() / 3.0).clamp(0.0, 1.0);
        if alpha <= 1.0 / 255.0 {
            out.extend_from_slice(&[0, 0, 0, 0]);
            continue;
        }
        for c in lb {
            out.push(srgb_byte((c / alpha).min(1.0)));
        }
        out.push((alpha * 255.0).round() as u8);
    }
    out
}

/// The palette of a picture and what goes with it ([`Viewport::colours`]).
#[derive(Clone, Default)]
struct Colours {
    palette: Vec<[f32; 4]>,
    textures: Vec<[f32; 4]>,
    cores: Vec<render::Core>,
    overlays: Vec<[f32; 4]>,
    /// The first of an open part's bodies' entries: a machining, one that failed, an
    /// intersection, a blank.
    tool_slot: u32,
    /// The textures' images ready, a layer each.
    layers: Vec<String>,
}

/// The batches drawing `parts` (part meshes, each at its placements with its material) whose
/// meshes the renderer holds as the scene has them now: a still picture's, a sheet view's.
fn batches_of(
    renderer: &render::Renderer,
    slots: &HashMap<Seen, u32>,
    scene: &skraft_tools::DisplayScene,
    parts: &[crate::system::thumbnails::PartPlaces],
) -> Vec<render::Batch> {
    parts
        .iter()
        .filter(|(p, _)| renderer.has_mesh(p.0, scene.definition_mesh(*p).map_or(u64::MAX, |d| d.revision)))
        .map(|(p, places)| {
            let placements = places
                .iter()
                .map(|(t, m)| render::Placement { material: slot_of(slots, *m), ..render::Placement::new(DMat4::from(*t)) })
                .collect();
            render::Batch::new(p.0, placements)
        })
        .collect()
}

/// The palette entry of `seen` among `slots`, none when it has none.
fn slot_of(slots: &HashMap<Seen, u32>, seen: Seen) -> u32 {
    slots.get(&seen).copied().unwrap_or(render::NO_MATERIAL)
}

/// How a highlight's mark colours its faces and edges (`fade`: the tint of what lies outside
/// the context being edited).
fn mark_colors(theme: &Theme, mark: Mark, fade: render::Tint) -> skraft_theme::MarkColors {
    match mark {
        Mark::Selected => theme.selected,
        // Hovered: its faces tinted, its edges left as they are (a selection's stay blue).
        Mark::Hover => skraft_theme::MarkColors { face: theme.hover.face, edge: [0.0; 4] },
        Mark::HoverFaded => skraft_theme::MarkColors { face: then_fade(theme.hover.face, fade), edge: [0.0; 4] },
        Mark::Picked => theme.picked,
        Mark::PickedRelated => theme.picked_related,
        Mark::Measured => skraft_theme::MarkColors { face: theme.hover.face, edge: theme.selected.edge },
        // As a face measured is, in the mode's ink.
        Mark::HoverFaces => skraft_theme::MarkColors { face: theme.ink(skraft_tools::tools::HOVERED), edge: [0.0; 4] },
        Mark::MeasuredFaces => skraft_theme::MarkColors { face: theme.ink(skraft_tools::tools::MEASURED), edge: [0.0; 4] },
        Mark::Ghost => theme.ghost,
        // The other copies a change reaches.
        Mark::Related => theme.related,
        // In the colour the paint would give: no tint over it.
        Mark::Painted => skraft_theme::MarkColors { face: [0.0; 4], edge: theme.hover.edge },
    }
}

/// The unit cube to the box `b`: scaled to its bounds, placed by its frame.
fn box_transform(b: &skraft_tools::OrientedBox) -> DMat4 {
    DMat4::from(b.frame) * DMat4::from_translation(b.lo) * DMat4::from_scale(b.hi - b.lo)
}

/// A colour of a drawing in the theme shown (linear RGBA).
fn theme_color(theme: &Theme, c: draw::Color) -> Rgba {
    match c {
        // A tool's ink, the mode's (docs/render/look.md#view-background).
        draw::Color::Rgba(c) => theme.ink(c),
        draw::Color::Theme(t) => match t {
            draw::ThemeColor::Edge => theme.edge,
            draw::ThemeColor::Guide => theme.guide,
            draw::ThemeColor::FadedGuide => [theme.guide[0], theme.guide[1], theme.guide[2], theme.guide[3] * (1.0 - theme.fade)],
            draw::ThemeColor::Hover => theme.hover.edge,
            draw::ThemeColor::Selected => theme.selected.edge,
            draw::ThemeColor::ContextBox => theme.context_box,
        },
    }
}

/// The renderer's lists a [`draw::Drawing`] goes into.
struct Translated<'a> {
    lines: &'a mut Vec<render::Line>,
    axis_lines: &'a mut Vec<render::Line>,
    faint_lines: &'a mut Vec<render::Line>,
    overlay: &'a mut Vec<render::Line>,
    hidden_lines: &'a mut Vec<render::Line>,
    boxes: &'a mut Vec<render::BoxOutline>,
    fills: &'a mut Vec<render::Fill>,
}

impl Translated<'_> {
    /// `drawing`'s lines, boxes and fills, each to the list of its layer; `color` resolves the
    /// theme's colours, `background` the view's (a lifted line not blended is mixed with it, as a
    /// scene line). (Its grips, marks and lengths are drawn by the app over the view.)
    fn push(self, drawing: &draw::Drawing, background: [f32; 3], color: impl Fn(draw::Color) -> Rgba) {
        let dash = |stipple: draw::Stipple, lay: draw::Lay, phase: f64| {
            let lay = match lay {
                draw::Lay::Model => render::Lay::Model(phase),
                draw::Lay::Anchored => render::Lay::Anchored,
                draw::Lay::Screen => render::Lay::Screen(phase as f32),
            };
            stipple.pattern().map(|pattern| render::Dash { pattern, lay })
        };
        for l in &drawing.lines {
            let p = l.pen;
            let line = render::Line { a: l.a, b: l.b, color: color(p.color), dash: dash(p.stipple, p.lay, l.phase), width: p.width };
            match (p.layer, p.blended) {
                (draw::Layer::Over, _) => self.overlay.push(line),
                (draw::Layer::Lifted, true) => self.axis_lines.push(line),
                // Drawn blended in its pass: mixed with the background first, opaque.
                (draw::Layer::Lifted, false) => {
                    let [r, g, b, a] = line.color;
                    let mix = |bg: f32, c: f32| bg + (c - bg) * a;
                    let color = [mix(background[0], r), mix(background[1], g), mix(background[2], b), 1.0];
                    self.axis_lines.push(render::Line { color, ..line })
                }
                (draw::Layer::Scene, true) => self.faint_lines.push(line),
                (draw::Layer::Scene, false) => self.lines.push(line),
            }
            if let (draw::Layer::Scene | draw::Layer::Lifted, Some(h)) = (p.layer, p.hidden) {
                let [r, g, b, a] = h.color.map_or(line.color, &color);
                // Its dashes those of the part seen when they are the same (anchored on the
                // whole segment: they run on through what hides them).
                let lay = match p.lay {
                    draw::Lay::Anchored if h.stipple == p.stipple => draw::Lay::Anchored,
                    draw::Lay::Screen => draw::Lay::Screen,
                    _ => draw::Lay::Model,
                };
                self.hidden_lines.push(render::Line {
                    color: [r, g, b, a * h.alpha],
                    width: h.width.unwrap_or(line.width),
                    dash: dash(h.stipple, lay, l.phase),
                    ..line
                });
            }
        }
        for b in &drawing.boxes {
            self.boxes.push(render::BoxOutline {
                transform: box_transform(&b.bounds),
                color: color(b.pen.color),
                width: b.pen.width,
                dash: dash(b.pen.stipple, draw::Lay::Anchored, 0.0),
                corners: b.corners,
                shell_on_top: b.shell_on_top,
                over: b.pen.layer == draw::Layer::Over,
                grow: b.grow,
            });
        }
        for f in &drawing.fills {
            self.fills.push(render::Fill {
                corners: f.corners.clone(),
                color: color(f.brush.color),
                triangles: f.triangles,
                over: f.brush.layer == draw::Layer::Over,
                cull_back: f.brush.cull_back,
            });
        }
    }
}

/// A size in bytes, in the largest unit that keeps it above 1.
pub(crate) fn bytes(n: u64) -> String {
    match n {
        n if n >= 1 << 20 => t!("render_stats.mebibytes", n = format!("{:.1}", n as f64 / (1u64 << 20) as f64)),
        n if n >= 1 << 10 => t!("render_stats.kibibytes", n = format!("{:.1}", n as f64 / (1u64 << 10) as f64)),
        n => t!("render_stats.bytes", n = n),
    }
}

impl Viewport {
    /// The picture last drawn, as RGBA rows (sRGB): the control channel's screenshot. Waits
    /// for the GPU.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn capture(&self, state: &egui_wgpu::RenderState) -> Option<(u32, u32, Vec<u8>)> {
        let texture = self.renderer.as_ref()?.target_texture()?;
        let ([w, h], px) = render::Readback::wait(&state.device, &state.queue, texture)?;
        Some((w, h, px))
    }
}

pub(crate) mod capture;
pub(crate) mod drop_up;
mod making;
mod marks;
pub(crate) mod node_menu;
pub(crate) mod options;
pub(crate) mod pins;
mod sheet_pictures;
pub(crate) mod steps;
mod stills;
pub(crate) mod view_bar;

/// The ink of the edges joining two faces tangentially as `mode` draws them, and whether
/// they are left out (of what is opaque only, [`render::Style::hide_tangent`]: seen through,
/// they are softened) (docs/render/look.md#tangent-edges).
pub(super) fn tangent_ink(theme: &Theme, mode: skraft_model::TangentEdges) -> ([f32; 4], bool) {
    match mode {
        skraft_model::TangentEdges::Visible => ([theme.edge[0], theme.edge[1], theme.edge[2], 1.0], false),
        skraft_model::TangentEdges::Soft => (theme.edge_soft, false),
        skraft_model::TangentEdges::Hidden => (theme.edge_soft, true),
    }
}

#[cfg(test)]
mod tests {
    use super::GivenUp;

    #[test]
    fn out_of_memory_again_and_again_ends_by_drawing_nothing() {
        let lightened = GivenUp::Nothing.next(false);
        assert_eq!(lightened, GivenUp::Nothing, "the light quality first");
        let steps: Vec<_> = std::iter::successors(Some(lightened), |g| Some(g.next(true))).take(4).collect();
        assert_eq!(steps, [GivenUp::Nothing, GivenUp::Sheets, GivenUp::All, GivenUp::All]);
    }
}
