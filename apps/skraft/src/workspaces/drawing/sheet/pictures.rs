//! The views' pictures: what is asked of the renderer, and printed.

use super::*;

/// What a view's picture and lines are kept by: the view and, for a projected one, the projection
/// of the presentation it is drawn in. A composition's projected view may so look two ways on the
/// board at once, and a view whose direction changes keeps its last picture until the next.
pub type ViewSlot = (Id, Option<Projection>);

/// The slot of view `id` (`view`) drawn with `projection`.
pub(super) fn slot_of(id: Id, view: &View, projection: Projection) -> ViewSlot {
    (id, matches!(view.kind, ViewKind::Projected { .. }).then_some(projection))
}

/// Of pictures (key, bytes, the frame they were last asked for), those to free for the rest to
/// fit in `budget`, the least recently asked first; none asked at frame `now`.
pub fn over_budget<K: Copy>(pictures: impl Iterator<Item = (K, u64, u64)>, now: u64, budget: u64) -> Vec<K> {
    let mut all: Vec<(K, u64, u64)> = pictures.collect();
    let mut total: u64 = all.iter().map(|p| p.1).sum();
    all.sort_by_key(|p| p.2);
    let mut out = Vec::new();
    for (key, bytes, seen) in all {
        if total <= budget || seen >= now {
            break;
        }
        total -= bytes;
        out.push(key);
    }
    out
}

/// The sizes to draw pictures asked for at `sizes` pixels, to take `budget` bytes together: the
/// largest halved on each side, the last asked first, until they fit.
pub fn within_budget(mut sizes: Vec<[u32; 2]>, budget: u64) -> Vec<[u32; 2]> {
    let bytes = |s: &[u32; 2]| s[0] as u64 * s[1] as u64 * 4;
    let mut total: u64 = sizes.iter().map(bytes).sum();
    while total > budget
        && let Some(largest) = sizes.iter_mut().max_by_key(|s| bytes(s))
        && largest[0].max(largest[1]) > 1
    {
        total -= bytes(largest);
        *largest = largest.map(|side| side.div_ceil(2));
        total += bytes(largest);
    }
    sizes
}

/// A view's picture the 3D renderer is asked for: its subject's parts seen in its frame (the
/// *Rendered* and *Hybrid* styles) and its lines over them (*Lines*, *Hybrid*), framed exactly
/// on its box (what its frame on the sheet shows), at `size` pixels; drawn again when `stamp`
/// changes.
pub struct Wanted {
    pub slot: ViewSlot,
    pub size: [u32; 2],
    /// Subject axes to eye, and the projection (reversed depth).
    pub camera: (DMat4, glam::Mat4),
    /// Per part (its definition): its placements in the subject's axes and their materials.
    pub parts: Vec<(Id, Vec<Placed>)>,
    pub lines: Option<PictureLines>,
    /// The texture images it shows: it is drawn again when one more of them is ready.
    pub images: Arc<[String]>,
    /// On a clear ground, else on the paper's white.
    pub clear: bool,
    /// Its parts' edges drawn: not when its lines are drawn on screen instead.
    pub edges: bool,
    /// How its lines and its parts' edges draw its tangent joins (docs/ui/drawing.md#tangent-edges).
    pub tangent_edges: skraft_model::TangentEdges,
    /// How far it runs past its frame on each side (paper millimetres, [`picture_margin`]): it is
    /// laid on its frame grown by as much.
    pub margin: f64,
    pub stamp: u64,
}

/// A view's picture drawn and ready to show: its texture, and the margin past its frame it was
/// drawn with ([`Wanted::margin`]) — laid by it, not by the margin a newer picture on its way
/// will have.
#[derive(Clone, Copy, Debug)]
pub struct ReadyPicture {
    pub texture: egui::TextureId,
    pub margin: f64,
}

/// A view's lines in its picture: in its frame (`right`, `up`, model units), laid at `depth`
/// along `forward`; the widths and dashes in points.
pub struct PictureLines {
    pub lines: Arc<skraft_tools::hidden_lines::ViewLines>,
    pub axes: [DVec3; 3],
    pub depth: f64,
    /// In perspective, the eye: the lines are tangents off its axis, laid `depth` from it.
    pub eye: Option<DVec3>,
    /// The hidden ones drawn too (*Lines*), dashed.
    pub hidden: bool,
    pub width: f32,
    pub hidden_width: f32,
    /// The hidden ones' dash and gap.
    pub dash: [f32; 2],
    /// Points per unit of its lines, for the dashes to run on along each polyline.
    pub per_unit: f64,
}

/// The widest the lines get on screen (points): visible, hidden. Zoomed in past their width on
/// paper, they stay this fine, for what is aimed at to show (the PDF keeps the paper's).
const LINE_PT: f64 = 1.5;

const HIDDEN_PT: f64 = 0.75;

/// The lines' widths on screen (points), `on_screen` points a paper millimetre: their paper
/// width, capped: visible, hidden.
pub(super) fn screen_widths(on_screen: f64) -> (f32, f32) {
    ((LINE_MM * on_screen).min(LINE_PT) as f32, (HIDDEN_MM * on_screen).min(HIDDEN_PT) as f32)
}

/// Where the hidden lines' pattern (`dash`, points) stands at each segment's start of `poly`
/// (`per_unit` points a unit of it): the length before it, modulo the pattern, for the dashes to
/// run on along the polyline rather than start again at each segment.
pub fn dash_phases(poly: &[DVec2], per_unit: f64, dash: [f32; 2]) -> impl Iterator<Item = f32> + '_ {
    let period = (dash[0] + dash[1]) as f64;
    poly.windows(2).scan(0.0, move |along: &mut f64, s| {
        let phase = if period > 0.0 { (*along % period) as f32 } else { 0.0 };
        *along += s[0].distance(s[1]) * per_unit;
        Some(phase)
    })
}

/// Is a view's picture, its frame `frame` points on screen, stretched over it, past its largest
/// size? Its lines are then drawn on screen rather than in it (docs/ui/drawing.md#rendered-views).
pub(super) fn stretched(frame: egui::Vec2, ppp: f32) -> bool {
    (frame.x.max(frame.y) * ppp) as f64 > MAX_PICTURE
}

/// How far (paper millimetres) view `r`'s picture runs past its frame on each side, its pixels
/// `px_per_mm` a paper millimetre and `ppp` a point: half its widest stroke (an edge's, a line's:
/// 1.5 points at most) and a pixel, so that a line on the frame's edge — its subject's outline,
/// the frame being the subject's box — keeps its whole width (docs/ui/drawing.md#rendered-views).
/// None when its frame is cropped: it cuts the subject there, what lies past it not shown.
fn picture_margin(r: &Resolved<'_>, px_per_mm: f64, ppp: f64) -> f64 {
    if r.crop.is_some() {
        return 0.0;
    }
    (skraft_render::EDGE_WIDTH as f64 * ppp / 2.0 + 1.0) / px_per_mm.max(1e-9)
}

/// `camera`, whose picture spans the frame `lo`–`hi` (paper millimetres), seeing `margin`
/// millimetres more on each side.
pub(super) fn grown(camera: (DMat4, glam::Mat4), (lo, hi): (DVec2, DVec2), margin: f64) -> (DMat4, glam::Mat4) {
    if margin <= 0.0 {
        return camera;
    }
    let g = DVec2::splat(margin) / ((hi - lo) / 2.0).max(DVec2::splat(1e-9));
    (camera.0, skraft_render::window_matrix(-DVec2::ONE - g, DVec2::ONE + g) * camera.1)
}

/// The largest side of a view's picture, in pixels.
const MAX_PICTURE: f64 = 4096.0;

/// A perspective view's near plane, short of its subject's box (`r`'s frame: x, y, depth).
fn lens_near(r: &Resolved<'_>, (lo, hi): (DVec3, DVec3)) -> f64 {
    let from_eye = r.perspective.map_or(0.0, |p| lo.z - p.eye.dot(r.frame.forward));
    skraft_model::Perspective::near(from_eye, hi.z - lo.z)
}

/// The camera of a perspective view looking along `frame` through `lens`, from its near plane
/// `near`, seeing `window` of the paper (millimetres from its frame's middle), its own frame by
/// default: the sheet's, the PDF's and the framing's.
pub fn lens_camera(
    frame: &skraft_model::Frame,
    lens: &skraft_model::Perspective,
    near: f64,
    window: Option<skraft_model::Crop>,
) -> (DMat4, glam::Mat4) {
    let view = glam::dcamera::rh::view::look_to_mat4(lens.eye, frame.forward, frame.up);
    let aspect = lens.size.x / lens.size.y;
    let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(lens.fov_y as f32, aspect as f32, near as f32);
    (view, cropped_proj(window, proj, lens.size / 2.0))
}

/// The camera seeing the box `(lo, hi)` (in `r`'s frame: x, y, depth) exactly across, parallel.
fn picture_camera(r: &Resolved<'_>, (lo, hi): (DVec3, DVec3)) -> (DMat4, glam::Mat4) {
    let f = &r.frame;
    if let Some(p) = r.perspective {
        return lens_camera(f, &p, lens_near(r, (lo, hi)), r.crop);
    }
    let c = (lo + hi) / 2.0;
    let half = ((hi - lo) / 2.0).max(DVec3::splat(1e-3));
    let centre = f.right * c.x + f.up * c.y + f.forward * c.z;
    let back = half.z + half.x.max(half.y) + 1.0;
    let eye = centre - f.forward * back;
    let view = glam::dcamera::rh::view::look_to_mat4(eye, f.forward, f.up);
    let (near, far) = ((back - half.z * 1.05 - 1.0).max(1e-3), back + half.z * 1.05 + 1.0);
    // Reversed depth: near → 1, far → 0.
    let proj = glam::camera::rh::proj::directx::orthographic(
        -half.x as f32,
        half.x as f32,
        -half.y as f32,
        half.y as f32,
        far as f32,
        near as f32,
    );
    (view, cropped_proj(r.crop, proj, half.truncate() * r.scale))
}

/// `proj`, whose picture is `half` wide and high about its centre on the paper, seeing `crop` alone.
fn cropped_proj(crop: Option<skraft_model::Crop>, proj: glam::Mat4, half: DVec2) -> glam::Mat4 {
    crop.map_or(proj, |c| skraft_render::window_matrix(c.lo / half, c.hi / half) * proj)
}

/// A side of a picture in pixels, in steps of a fifth (a zoom redraws it only past a step).
fn picture_side(px: f64) -> u32 {
    let step = 1.2f64;
    let q = step.powf((px.max(8.0).ln() / step.ln()).round());
    q.min(MAX_PICTURE).round() as u32
}

/// The picture of view slot `slot` (`style`, on a clear ground if `clear`, showing `data`) asks
/// for, its frame `frame` points wide and high on screen (turned or not), its lines (`lines`, as
/// last computed) over its parts — or, `apart`, neither its lines nor its parts' edges: its lines
/// are drawn on screen (*Lines*, *Hybrid*, its picture stretched).
#[allow(clippy::too_many_arguments)]
pub(super) fn wanted_picture(
    slot: ViewSlot,
    style: ViewStyle,
    clear: bool,
    tangent_edges: skraft_model::TangentEdges,
    r: &Resolved<'_>,
    data: &ViewData,
    lines: Option<Arc<skraft_tools::hidden_lines::ViewLines>>,
    apart: bool,
    frame: egui::Vec2,
    ppp: f32,
) -> Option<Wanted> {
    let b = data.bx3?;
    let apart = apart && style.lines();
    let edges = !apart;
    let lines = lines.filter(|_| !apart);
    let on_paper = frame_of(r, Some((b.0.truncate(), b.1.truncate())));
    let frame_mm = (on_paper.1.x - on_paper.0.x).max(1e-9);
    let on_screen = (frame.x as f64 / frame_mm).max(1e-9);
    // Past its frame by its margin, its pixels as dense.
    let margin = picture_margin(r, on_screen * ppp as f64, ppp as f64);
    let grow = (2.0 * margin * on_screen) as f32;
    let size = [picture_side(((frame.x + grow) * ppp) as f64), picture_side(((frame.y + grow) * ppp) as f64)];
    // Points per paper millimetre in the picture.
    let ppm = size[0] as f64 / ppp as f64 / (frame_mm + 2.0 * margin);
    // A line's width in the picture: its paper width on screen, `cap` points at most; in steps
    // of a fifth, as the picture's size, so that a zoom redraws it only past a step (also when
    // the picture is at its largest, stretched over its frame).
    let line = |mm: f64, cap: f64| {
        let screen = (mm * on_screen).min(cap);
        let picture = screen * ppm / on_screen;
        1.2f64.powf((picture.max(1e-3).ln() / 1.2f64.ln()).round())
    };
    let hidden_width = line(HIDDEN_MM, HIDDEN_PT).max(1.0 / ppp as f64);
    let f = &r.frame;
    let lines = lines.filter(|_| style.lines()).map(|l| PictureLines {
        lines: l,
        axes: [f.right, f.up, f.forward],
        // In front of every part; in perspective, in the middle of them, drawn over all the same.
        depth: r.perspective.map_or(b.0.z - 1.0, |p| ((b.0.z + b.1.z) / 2.0 - p.eye.dot(f.forward)).max(lens_near(r, b) * 1.5)),
        eye: r.perspective.map(|p| p.eye),
        hidden: style.hidden_lines(),
        // A pixel at least.
        width: line(LINE_MM, LINE_PT).max(1.0 / ppp as f64) as f32,
        hidden_width: hidden_width as f32,
        dash: hidden_dash(hidden_width).map(|l| l as f32),
        per_unit: ppm * r.perspective.map_or(r.scale, |p| p.to_paper()),
    });
    let (parts, images) = if !style.picture() { (Vec::new(), Arc::default()) } else { (data.parts.clone(), data.images.clone()) };
    let camera = grown(picture_camera(r, b), on_paper, margin);
    let mut h = std::collections::hash_map::DefaultHasher::new();
    (e_key(r), size, slot.0.0, style as u8, clear, lines.as_ref().map(|l| Arc::as_ptr(&l.lines) as usize)).hash(&mut h);
    lines.as_ref().map(|l| (l.width.to_bits(), l.hidden_width.to_bits())).hash(&mut h);
    (edges, tangent_edges as u8).hash(&mut h);
    // Its box moves the camera; a picture of lines alone does not show the parts' look.
    (camera.0.to_cols_array().map(f64::to_bits), camera.1.to_cols_array().map(f32::to_bits)).hash(&mut h);
    if style.picture() {
        data.looks.hash(&mut h);
    }
    data.parts.len().hash(&mut h);
    for (p, places) in &data.parts {
        p.0.hash(&mut h);
        for (t, m) in places {
            t.to_cols_array().map(f64::to_bits).hash(&mut h);
            m.hash(&mut h);
        }
    }
    Some(Wanted { slot, size, camera, parts, lines, images, clear, edges, tangent_edges, margin, stamp: h.finish() })
}

/// What a view puts on paper (the PDF's, docs/ui/drawing.md#pdf): its frame (sheet
/// millimetres), its picture asked for (its parts, no lines: *Rendered*, *Hybrid*), its lines
/// computed now (*Lines*, *Hybrid*) in its frame, the centre of its box there.
pub struct Printed {
    pub frame: (DVec2, DVec2),
    pub picture: Option<Wanted>,
    pub lines: Option<skraft_tools::hidden_lines::ViewLines>,
    pub centre: DVec2,
    /// Paper millimetres per unit of its lines, from `centre`.
    pub to_paper: f64,
}

/// What view `id` (`r`, drawn in `style`, on a clear ground if `clear`, its tangent joins as
/// `tangent_edges` says) puts on paper at `dpi`;
/// none while its box is not known.
pub fn printed(
    e: &Editor,
    id: Id,
    style: ViewStyle,
    clear: bool,
    tangent_edges: skraft_model::TangentEdges,
    r: &Resolved<'_>,
    dpi: f64,
) -> Option<Printed> {
    let placed = e.document().subject_parts(r.subject);
    let b = box_of(e, r, &placed)?;
    let frame = frame_of(r, Some((b.0.truncate(), b.1.truncate())));
    let picture = style.picture().then(|| {
        let px = |mm: f64| (mm * dpi / 25.4).round().clamp(8.0, 8192.0) as u32;
        let mut by_part: HashMap<Id, Vec<Placed>> = HashMap::new();
        for p in &placed {
            by_part.entry(p.part).or_default().push((p.transform, p.shown()));
        }
        let mut parts: Vec<_> = by_part.into_iter().collect();
        parts.sort_by_key(|(p, _)| *p);
        let margin = picture_margin(r, dpi / 25.4, crate::workspaces::drawing::pdf::picture_ppp(dpi) as f64);
        let size = [px(frame.1.x - frame.0.x + 2.0 * margin), px(frame.1.y - frame.0.y + 2.0 * margin)];
        Wanted {
            slot: (id, None),
            size,
            camera: grown(picture_camera(r, b), frame, margin),
            parts,
            lines: None,
            images: Arc::default(),
            clear,
            edges: true,
            tangent_edges,
            margin,
            stamp: 0,
        }
    });
    let lines =
        if !style.lines() { None } else { crate::workspaces::drawing::sheet::lines::LinesJob::of(e, r, &placed).map(|job| job.run()) };
    // A perspective's lines are tangents about its axis, on the frame's height.
    let (centre, to_paper) = match r.perspective {
        Some(p) => (DVec2::ZERO, p.to_paper()),
        None => (((b.0 + b.1) / 2.0).truncate(), r.scale),
    };
    // A parallel view's lines are the whole subject's: on paper, what its frame holds.
    let lines = match (r.crop, r.perspective) {
        (Some(c), None) => lines.map(|l| l.clipped(centre + c.lo / r.scale, centre + c.hi / r.scale)),
        _ => lines,
    };
    Some(Printed { frame, picture, lines, centre, to_paper })
}

/// What of a view's look changes its picture and lines: its direction, and a perspective's eye,
/// opening and frame.
pub(super) fn e_key(r: &Resolved<'_>) -> [u64; 19] {
    let f = &r.frame;
    let mut k = [0u64; 19];
    for (i, v) in [f.right, f.up, f.forward].iter().enumerate() {
        k[3 * i..3 * i + 3].copy_from_slice(&v.to_array().map(f64::to_bits));
    }
    if let Some(p) = r.perspective {
        k[9..15].copy_from_slice(&[p.eye.x, p.eye.y, p.eye.z, p.fov_y, p.size.x, p.size.y].map(f64::to_bits));
    }
    if let Some(c) = r.crop {
        k[15..19].copy_from_slice(&[c.lo.x, c.lo.y, c.hi.x, c.hi.y].map(f64::to_bits));
    }
    k
}

/// A picture on the four corners `quad` (its top left first, clockwise on screen).
pub(super) fn draw_picture(painter: &egui::Painter, texture: egui::TextureId, quad: [egui::Pos2; 4]) {
    let mut mesh = egui::Mesh::with_texture(texture);
    let uvs = [egui::pos2(0.0, 0.0), egui::pos2(1.0, 0.0), egui::pos2(1.0, 1.0), egui::pos2(0.0, 1.0)];
    for (pos, uv) in quad.into_iter().zip(uvs) {
        mesh.vertices.push(egui::epaint::Vertex { pos, uv, color: egui::Color32::WHITE });
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    painter.add(mesh);
}
