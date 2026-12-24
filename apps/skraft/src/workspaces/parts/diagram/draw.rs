//! A diagram's sheets and bars drawn (docs/ui/parts-list.md#a-groups-cutting-diagram), as
//! OpenCutList's `cutlist_packing_worker.rb` draws them: mirrored to the origin the group's
//! settings choose, each part in its letter's colour, its letter in its middle and its
//! dimensions along its edges on the origin's side, at their far ends; the saw's cuts at their
//! kerf, lit and told when hovered. Drawn on a [`Canvas`]: the screen's, or a printed page's
//! (docs/io/printing.md).

use egui::{Align2, Color32, FontId, Pos2, Rect, Stroke, Vec2, pos2, vec2};
use glam::{DMat2, DVec2};
use skraft_model::cutting::{FirstCuts, Origin};
use skraft_packing::sheet::guillotine::SawCut;
use skraft_theme::{Mode, part_colors, to_srgba8};
use skraft_tools::{FlatArea, FlatPart};

use crate::kit::paper::{Canvas, ink_of};

/// The solver's lengths (tenths of a millimetre) in mm.
pub(super) fn mm(x: i64) -> f64 {
    x as f64 / 10.0
}

/// A sheet or a bar on the screen: the solver's rectangles (from its own corner) mirrored to
/// the origin. A bar has no width: its pieces take its height.
pub(super) struct Frame {
    pub rect: Rect,
    /// Points per mm.
    pub scale: f32,
    pub length: i64,
    pub width: Option<i64>,
    pub origin: Origin,
}

impl Frame {
    /// A rectangle of the solver's, `l` along the length, `w` along the width.
    pub fn rect(&self, x: i64, y: i64, l: i64, w: i64) -> Rect {
        let (x, y) = from_origin(self.origin, (self.length, self.width.unwrap_or(w)), (x, y), (l, w));
        let left = self.rect.left() + mm(x) as f32 * self.scale;
        let size_x = mm(l) as f32 * self.scale;
        match self.width {
            Some(_) => {
                let top = self.rect.top() + mm(y) as f32 * self.scale;
                Rect::from_min_size(pos2(left, top), vec2(size_x, mm(w) as f32 * self.scale))
            }
            None => Rect::from_min_max(pos2(left, self.rect.top()), pos2(left + size_x, self.rect.bottom())),
        }
    }

    /// The origin's corner on the screen.
    pub fn corner(&self) -> Pos2 {
        let r = self.rect;
        let x = if self.origin.right() { r.right() } else { r.left() };
        let y = if self.origin.bottom() { r.bottom() } else { r.top() };
        pos2(x, y)
    }
}

/// The upper left corner of a rectangle of the solver's, `size` large at `at` from its own corner,
/// on a sheet `stock` large mirrored to `origin`.
pub(super) fn from_origin(origin: Origin, stock: (i64, i64), at: (i64, i64), size: (i64, i64)) -> (i64, i64) {
    let x = if origin.right() { stock.0 - at.0 - size.0 } else { at.0 };
    let y = if origin.bottom() { stock.1 - at.1 - size.1 } else { at.1 };
    (x, y)
}

/// The colours a diagram is drawn with, in the theme's mode.
pub(super) struct Look {
    pub mode: Mode,
    pub ink: Color32,
    pub weak: Color32,
    pub strong: Color32,
    /// A cutting dimension that is not the part's (its allowances added).
    pub error: Color32,
    pub accent: Color32,
    pub ground: Color32,
    /// Printed in black and white: the parts not filled, outlined in the ink.
    pub mono: bool,
    /// Its lines' width: the parts' outlines, the hatches, the origin's cross; a cut's, drawn
    /// that thin on paper rather than at its kerf (`kerf`).
    pub line: f32,
    pub kerf: Option<f32>,
    /// Its dimensions' size, as a share of the screen's.
    pub dims: f32,
}

/// A trim cut hovered: grey (OpenCutList's).
const TRIM_LIGHT: Color32 = Color32::from_rgb(0x55, 0x55, 0x55);
const TRIM_DARK: Color32 = Color32::from_rgb(0xaa, 0xaa, 0xaa);
/// A first cut hovered or highlighted: OpenCutList's rose.
const FIRST: Color32 = Color32::from_rgb(0xf5, 0x48, 0x6e);

impl Look {
    pub fn of(ui: &egui::Ui) -> Look {
        let v = ui.visuals();
        Look {
            mode: if v.dark_mode { Mode::Dark } else { Mode::Light },
            ink: v.text_color(),
            weak: v.weak_text_color(),
            strong: v.strong_text_color(),
            error: v.error_fg_color,
            accent: v.selection.stroke.color,
            ground: v.faint_bg_color,
            mono: false,
            line: 1.0,
            kerf: None,
            dims: 1.0,
        }
    }

    /// On paper (docs/io/printing.md#cutting-diagrams): the light theme's colours on white, or
    /// black and white.
    pub fn paper(colours: bool) -> Look {
        let ink = crate::kit::paper::Inks::PAPER;
        Look {
            mode: Mode::Light,
            ink: ink.ink,
            weak: ink.weak,
            strong: Color32::BLACK,
            error: Color32::from_rgb(0xd0, 0x20, 0x20),
            accent: Color32::from_rgb(0x20, 0x60, 0xd0),
            ground: Color32::WHITE,
            mono: !colours,
            // Finer than the screen's pixels: a point is a third of a millimetre on paper.
            line: 0.5,
            kerf: Some(0.6),
            dims: 0.8,
        }
    }

    /// A part's fill and outline, by its number in its group.
    pub fn part(&self, number: usize) -> (Color32, Color32) {
        if self.mono {
            return (Color32::WHITE, self.ink);
        }
        let c = part_colors(number, self.mode);
        (color(c.fill), color(c.outline))
    }
}

fn color(c: skraft_theme::Rgba) -> Color32 {
    let [r, g, b, _] = to_srgba8(c);
    Color32::from_rgb(r, g, b)
}

/// The room between a dimension and its rectangle's edges (points).
const PAD: f32 = 4.5;
/// A dimension's text, as OpenCutList's: 8 to 11 points, as the room allows.
const DIM_MAX: f32 = 11.0;
const DIM_MIN: f32 = 8.0;
/// A part's letter: 8 to 18 points.
const LABEL_MAX: f32 = 18.0;
const LABEL_MIN: f32 = 8.0;

/// A text's size within `room` (along it) and `across` (its height's room), as OpenCutList
/// sizes it: about 0.6 of a point per character and point.
fn fit(text: &str, room: f32, across: f32, max: f32, min: f32) -> f32 {
    let chars = text.chars().count().max(1) as f32;
    (room / (chars * 0.6)).min(across).min(max).max(min)
}

/// Where a rectangle's two dimensions go (OpenCutList's `_compute_dim_x_bounds` and
/// `_compute_dim_y_bounds`): `x` (its size along the screen's x: `[text length, text height]`)
/// along the edge on the origin's side, at the far end; `y`, turned a quarter, along the
/// other edge on the origin's side, at its far end. Centred across a side too short for it.
pub(super) fn dim_spots(r: Rect, x: Vec2, y: Vec2, origin: Origin) -> (Rect, Rect) {
    let along = |start: f32, end: f32, size: f32, far_end: bool| {
        if size + 2.0 * PAD > end - start {
            (start + end - size) / 2.0
        } else if far_end {
            end - PAD - size
        } else {
            start + PAD
        }
    };
    // `x`: at the far end of the length, on the origin's edge of the width.
    let x_left = along(r.left(), r.right(), x.x, !origin.right());
    let x_top = along(r.top(), r.bottom(), x.y, origin.bottom());
    let dim_x = Rect::from_min_size(pos2(x_left, x_top), x);
    // `y`, turned: its height across the length, its length along the width.
    let y_size = vec2(y.y, y.x);
    let y_left = along(r.left(), r.right(), y_size.x, origin.right());
    let y_top = along(r.top(), r.bottom(), y_size.y, !origin.bottom());
    let dim_y = Rect::from_min_size(pos2(y_left, y_top), y_size);
    (dim_x, dim_y)
}

/// Whether `inner` fits within `outer`.
fn within(inner: Rect, outer: Rect) -> bool {
    inner.width() <= outer.width() + 0.5 && inner.height() <= outer.height() + 0.5
}

/// Two rectangles overlapping, not only touching.
fn overlap(a: Rect, b: Rect) -> bool {
    a.intersect(b).is_positive()
}

/// A rectangle's dimensions, `texts` along x and y with whether each is a cutting dimension
/// (in the error's colour), within `r`, kept clear of `label` (the part's letter). Dropped
/// when they do not fit.
pub(super) fn dimensions(
    c: &mut dyn Canvas,
    look: &Look,
    r: Rect,
    texts: [(&str, bool); 2],
    label: Option<Rect>,
    ink: Color32,
    origin: Origin,
) {
    let [(x_text, x_cut), (y_text, y_cut)] = texts;
    let x_font = FontId::proportional(fit(x_text, r.width() - 2.0 * PAD, r.height() - 2.0 * PAD, DIM_MAX * look.dims, DIM_MIN * look.dims));
    let y_font = FontId::proportional(fit(y_text, r.height() - 2.0 * PAD, r.width() - 2.0 * PAD, DIM_MAX * look.dims, DIM_MIN * look.dims));
    let x_color = if x_cut { look.error } else { ink };
    let y_color = if y_cut { look.error } else { ink };
    let gx = c.layout(x_text.to_owned(), x_font, x_color);
    let gy = c.layout(y_text.to_owned(), y_font, y_color);
    // Placed by their ink, not their line's box: as far from both edges of their corner.
    let (ix, iy) = (ink_of(&gx), ink_of(&gy));
    let (bx, by) = dim_spots(r, ix.size(), iy.size(), origin);
    let clear = |b: Rect| label.is_none_or(|l| !overlap(b, l));
    let show_x = within(bx, r) && clear(bx);
    let show_y = within(by, r) && clear(by) && !(show_x && overlap(bx, by));
    if show_x {
        c.galley(bx.min - ix.min.to_vec2(), gx, x_color, 0.0);
    }
    if show_y {
        // Turned a quarter, read upwards: a point (u, v) of the text goes to (v, −u) from where
        // it is drawn, its ink's start at the spot's bottom.
        let at = pos2(by.left() - iy.top(), by.bottom() + iy.left());
        c.galley(at, gy, y_color, -std::f32::consts::FRAC_PI_2);
    }
}

/// A part's letter in the middle of `r`: where it went.
pub(super) fn label(c: &mut dyn Canvas, look: &Look, r: Rect, text: &str) -> Rect {
    let size = fit(text, r.width() - 2.0 * PAD, r.height() / 2.0, LABEL_MAX, LABEL_MIN);
    let galley = c.layout(text.to_owned(), FontId::proportional(size), look.strong);
    let at = Rect::from_center_size(r.center(), galley.size());
    c.galley(at.min, galley, look.strong, 0.0);
    at
}

/// A part's shape as it lies in its rectangle.
#[derive(Clone, Copy)]
pub(super) struct Shape<'a> {
    pub flat: &'a FlatPart,
    /// Turned a quarter.
    pub turned: bool,
    /// The other hand of the part seen: its width the other way.
    pub mirrored: bool,
    /// Its machinings drawn too.
    pub floors: bool,
}

/// How much of its colours the rectangle around a shape keeps.
const AROUND: f32 = 0.35;
/// How much of the outline's colour lies over a machining's floor.
const FLOOR: f32 = 0.22;

/// A part in `r`, the rectangle it is cut in, `scale` points a mm: filled, outlined; its `shape`
/// in the middle, the rectangle faint around it.
pub(super) fn part(c: &mut dyn Canvas, r: Rect, shape: Option<Shape>, scale: f32, line: f32, (fill, outline): (Color32, Color32)) {
    let within = r.shrink(line / 2.0);
    let Some(shape) = shape else {
        c.rect(within, fill, Stroke::new(line, outline));
        return;
    };
    c.rect(within, fill.gamma_multiply(AROUND), Stroke::new(line, outline.gamma_multiply(AROUND)));
    let laid = laid(shape.turned, shape.mirrored).as_mat2() * scale;
    // The screen's Y runs down.
    let place = |a: &FlatArea| a.points.iter().map(|p| laid * *p).map(|p| r.center() + vec2(p.x, -p.y)).collect();
    let mut area = |a: &FlatArea, fill, stroke| c.area(place(a), &a.rings, &a.triangles, fill, stroke);
    area(&shape.flat.outline, fill, Stroke::new(line, outline));
    if shape.floors {
        for floor in &shape.flat.floors {
            area(floor, outline.gamma_multiply(FLOOR), Stroke::new(line * 0.6, outline));
        }
    }
}

/// A lit part's outline, and the line of the ground's colour within it (points).
const LIT: f32 = 2.5;
const LIT_GAP: f32 = 1.0;
/// The least side of a part whose lit outline has that line: a smaller one keeps its fill.
const LIT_GAP_MIN: f32 = 14.0;

/// A part lit, in its rectangle `r`: outlined, its fill kept, as it tells its letter. Inwards, off
/// its neighbours and the cuts; a line of the ground's colour sets it off a fill of its own hue.
pub(super) fn lit(c: &mut dyn Canvas, look: &Look, r: Rect) {
    let side = r.width().min(r.height());
    let width = LIT.min(side / 3.0);
    c.rect(r.shrink(width / 2.0), Color32::TRANSPARENT, Stroke::new(width, look.accent));
    if side >= LIT_GAP_MIN {
        c.rect(r.shrink(width + LIT_GAP / 2.0), Color32::TRANSPARENT, Stroke::new(LIT_GAP, look.ground));
    }
}

/// How a part lies on its sheet, about its middle, its width up: `mirrored`, the other hand of the
/// part seen; then `turned` a quarter. Whatever the diagram's origin: a shape mirrored to it would
/// be the part's other hand.
pub(super) fn laid(turned: bool, mirrored: bool) -> DMat2 {
    let hand = DMat2::from_diagonal(DVec2::new(1.0, if mirrored { -1.0 } else { 1.0 }));
    if turned { DMat2::from_cols(DVec2::Y, DVec2::NEG_X) * hand } else { hand }
}

/// A turned part's mark, in its corner on the origin's side.
pub(super) fn turned(c: &mut dyn Canvas, look: &Look, r: Rect, origin: Origin) {
    if r.width() < 24.0 || r.height() < 16.0 {
        return;
    }
    let x = if origin.right() { r.right() - PAD } else { r.left() + PAD };
    let y = if origin.bottom() { r.bottom() - 1.0 } else { r.top() + 1.0 };
    let align = match (origin.right(), origin.bottom()) {
        (false, false) => Align2::LEFT_TOP,
        (false, true) => Align2::LEFT_BOTTOM,
        (true, false) => Align2::RIGHT_TOP,
        (true, true) => Align2::RIGHT_BOTTOM,
    };
    crate::kit::paper::text(c, pos2(x, y), align, "↻", FontId::proportional(10.0), look.ink);
}

/// What the trims leave of a stock, dashed (OpenCutList's `bin-trimming`): a sheet's frame
/// within its margins, a bar's two ends.
pub(super) fn trim_frame(c: &mut dyn Canvas, look: &Look, frame: &Frame, margin: i64) {
    if margin <= 0 {
        return;
    }
    let stroke = Stroke::new(look.line, look.weak.gamma_multiply(0.7));
    let mut dashed = |points: &[Pos2]| c.dashed(points, stroke, 4.0, 4.0);
    match frame.width {
        Some(width) => {
            let r = frame.rect(margin, margin, frame.length - 2 * margin, width - 2 * margin);
            dashed(&[r.left_top(), r.right_top(), r.right_bottom(), r.left_bottom(), r.left_top()]);
        }
        None => {
            let r = frame.rect(margin, 0, frame.length - 2 * margin, 0);
            dashed(&[r.left_top(), r.left_bottom()]);
            dashed(&[r.right_top(), r.right_bottom()]);
        }
    }
}

/// The room a stock's size takes outside it, its text and the gap to its edge (points).
pub(super) const STOCK_DIMS: f32 = 18.0;
const STOCK_GAP: f32 = 4.0;
const STOCK_FONT: f32 = 11.0;

/// A stock's size outside it, on the origin's sides, as OpenCutList's bins: its `length` along
/// the edge across the screen's x, centred on it; a sheet's `width` turned a quarter, along the
/// edge down it.
pub(super) fn stock_size(c: &mut dyn Canvas, look: &Look, frame: &Frame, length: &str, width: Option<&str>) {
    let r = frame.rect;
    let font = FontId::proportional(STOCK_FONT * look.dims);
    let gl = c.layout(length.to_owned(), font.clone(), look.ink);
    let il = ink_of(&gl);
    // A bar's length over it: its pieces' are under it.
    let below = frame.width.is_some() && frame.origin.bottom();
    let top = if below { r.bottom() + STOCK_GAP } else { r.top() - STOCK_GAP - il.height() };
    c.galley(pos2(r.center().x - il.width() / 2.0, top) - il.min.to_vec2(), gl, look.ink, 0.0);
    if let Some(width) = width {
        let gw = c.layout(width.to_owned(), font, look.ink);
        let iw = ink_of(&gw);
        // Turned a quarter, read upwards (see `dimensions`): its ink `iw.height()` across.
        let left = if frame.origin.right() { r.right() + STOCK_GAP } else { r.left() - STOCK_GAP - iw.height() };
        let spot = Rect::from_min_size(pos2(left, r.center().y - iw.width() / 2.0), vec2(iw.height(), iw.width()));
        let at = pos2(spot.left() - iw.top(), spot.bottom() + iw.left());
        c.galley(at, gw, look.ink, -std::f32::consts::FRAC_PI_2);
    }
}

/// The origin: a small cross on its corner (OpenCutList's `bin-origin`).
pub(super) fn origin_mark(c: &mut dyn Canvas, look: &Look, frame: &Frame) {
    let o = frame.corner();
    let half = 5.0;
    let stroke = Stroke::new(look.line, look.strong);
    c.line(&[o - vec2(half, 0.0), o + vec2(half, 0.0)], stroke);
    c.line(&[o - vec2(0.0, half), o + vec2(0.0, half)], stroke);
}

/// A saw's cut on a diagram, in the solver's lengths: where its kerf starts, how long, how thick;
/// `across_x`, it runs along the width (parts side by side along the length); its stage, 0 a
/// trim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Kerf {
    pub x: i64,
    pub y: i64,
    pub length: i64,
    pub thickness: i64,
    pub across_x: bool,
    pub stage: u32,
}

/// The trims of a stock (a sheet's when it has a `width`, else a bar's): one cut within each
/// margin on the origin's sides, its kerf against the part of the stock the solution uses, the
/// first `across_x` (along the width) or not; the second runs only along what the first left.
/// The far sides' are not cut: what lies there is an offcut, its margin with it.
fn trims(length: i64, width: Option<i64>, margin: i64, spacing: i64, across_x: bool) -> Vec<Kerf> {
    if margin <= 0 {
        return Vec::new();
    }
    let t = spacing.min(margin).max(0);
    let Some(width) = width else {
        return vec![Kerf { x: margin - t, y: 0, length: 0, thickness: t, across_x: true, stage: 0 }];
    };
    let across = |y| Kerf { x: margin - t, y, length: width - y, thickness: t, across_x: true, stage: 0 };
    let along = |x| Kerf { x, y: margin - t, length: length - x, thickness: t, across_x: false, stage: 0 };
    if across_x { vec![across(0), along(margin)] } else { vec![along(0), across(margin)] }
}

/// A sheet's cuts: its trims, in the way of its first cuts (the tree's first, else as `first`
/// asks), then its tree's cuts at the kerf (`skraft-packing`'s `SawCut`, whose position is
/// where its kerf starts).
pub(super) fn sheet_kerfs(saw: &[SawCut], length: i64, width: i64, margin: i64, spacing: i64, first: FirstCuts) -> Vec<Kerf> {
    let across_x = saw.iter().find(|c| c.stage == 1).map_or(first != FirstCuts::AcrossWidth, |c| c.across_x);
    let mut out = trims(length, Some(width), margin, spacing, across_x);
    out.extend(saw.iter().map(|c| {
        // The kerf, or what is left of it before the stock's end.
        let end = if c.across_x { length - c.x } else { width - c.y };
        // A cut reaching the far margin runs on to the stock's edge: no trim was cut there.
        let (start, far) = if c.across_x { (c.y, width) } else { (c.x, length) };
        let cut = if start + c.length == far - margin { far - start } else { c.length };
        Kerf { x: c.x, y: c.y, length: cut, thickness: spacing.min(end).max(0), across_x: c.across_x, stage: c.stage }
    }));
    out
}

/// A bar's cuts: its trims, then one past each piece (`(offset, length)`) that does not reach
/// the bar's margin.
pub(super) fn bar_kerfs(pieces: &[(i64, i64)], length: i64, margin: i64, spacing: i64) -> Vec<Kerf> {
    let mut out = trims(length, None, margin, spacing, true);
    let usable = length - margin;
    for (offset, l) in pieces {
        let end = offset + l;
        if end < usable {
            out.push(Kerf { x: end, y: 0, length: 0, thickness: spacing.min(usable - end), across_x: true, stage: 1 });
        }
    }
    out
}

/// A cut at rest (in the ink) or lit (in `lit`, with its halo): drawn at its kerf, one point
/// at least.
pub(super) fn kerf(c: &mut dyn Canvas, look: &Look, r: Rect, lit: Option<Color32>) {
    let r = match look.kerf {
        // On paper, as thin across as `width`, about its middle.
        Some(width) if r.width() < r.height() => Rect::from_center_size(r.center(), vec2(width, r.height())),
        Some(width) => Rect::from_center_size(r.center(), vec2(r.width(), width)),
        None => at_least(r, 1.0),
    };
    match lit {
        Some(color) => {
            c.rect(r.expand(2.0 * look.line), color.gamma_multiply(0.5), Stroke::NONE);
            c.rect(r, color, Stroke::NONE);
        }
        None => c.rect(r, look.ink, Stroke::NONE),
    }
}

/// The colour a cut lights in: grey a trim, rose a first cut (a guillotine's), the accent the others.
pub(super) fn kerf_color(look: &Look, k: &Kerf, firsts: bool) -> Color32 {
    match k.stage {
        0 => match look.mode {
            Mode::Light => TRIM_LIGHT,
            Mode::Dark => TRIM_DARK,
        },
        1 if firsts => FIRST,
        _ => look.accent,
    }
}

/// `r` at least `side` thick each way, about its centre.
pub(super) fn at_least(r: Rect, side: f32) -> Rect {
    Rect::from_center_size(r.center(), vec2(r.width().max(side), r.height().max(side)))
}

/// A kept offcut: hatched within `r`, its hatches cut at its sides.
pub(super) fn hatch(c: &mut dyn Canvas, r: Rect, ink: Color32, line: f32) {
    // Light, for its sizes to be read over it.
    let stroke = Stroke::new(line, ink.gamma_multiply(0.25));
    let step = 7.0;
    let h = r.height();
    let mut x = r.left() - h;
    while x < r.right() && h > 0.0 {
        // From (x, bottom) up to (x + h, top), within the sides.
        let (t0, t1) = (((r.left() - x) / h).max(0.0), ((r.right() - x) / h).min(1.0));
        if t1 > t0 {
            c.line(&[pos2(x + t0 * h, r.bottom() - t0 * h), pos2(x + t1 * h, r.bottom() - t1 * h)], stroke);
        }
        x += step;
    }
    c.rect(r.shrink(line / 2.0), Color32::TRANSPARENT, Stroke::new(line, ink));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A part's shape is never drawn as its other hand, unless it is the one: three corners
    /// going round one way in its axes do so on its sheet, turned or not.
    #[test]
    fn a_shape_keeps_its_hand() {
        let corners = [(-300.0, -200.0), (300.0, -200.0), (300.0, 200.0)].map(|(x, y)| DVec2::new(x, y));
        let hand = |turned, mirrored| {
            let [a, b, c] = corners.map(|p| laid(turned, mirrored) * p);
            (b - a).perp_dot(c - a)
        };
        assert!(hand(false, false) > 0.0 && hand(true, false) > 0.0);
        assert!(hand(false, true) < 0.0 && hand(true, true) < 0.0);
        assert_eq!(laid(true, false) * DVec2::new(300.0, 0.0), DVec2::new(0.0, 300.0), "turned, its length up");
    }

    fn r() -> Rect {
        Rect::from_min_size(pos2(0.0, 0.0), vec2(200.0, 100.0))
    }

    #[test]
    fn dimensions_go_to_the_origins_edges_far_ends() {
        let (x, y) = (vec2(40.0, 10.0), vec2(30.0, 10.0));
        // From the top left: the length along the top at the right, the width along the left at
        // the bottom (OpenCutList's).
        let (bx, by) = dim_spots(r(), x, y, Origin::TopLeft);
        assert_eq!((bx.right(), bx.top()), (200.0 - PAD, PAD));
        assert_eq!((by.left(), by.bottom()), (PAD, 100.0 - PAD));
        assert_eq!(by.size(), vec2(10.0, 30.0), "turned a quarter");
        // From the bottom right: mirrored both ways.
        let (bx, by) = dim_spots(r(), x, y, Origin::BottomRight);
        assert_eq!((bx.left(), bx.bottom()), (PAD, 100.0 - PAD));
        assert_eq!((by.right(), by.top()), (200.0 - PAD, PAD));
    }

    #[test]
    fn a_dimension_too_long_is_centred() {
        let (bx, _) = dim_spots(r(), vec2(198.0, 10.0), vec2(10.0, 10.0), Origin::TopLeft);
        assert_eq!(bx.center().x, 100.0);
    }

    #[test]
    fn the_frame_mirrors_to_the_origin() {
        let frame = |origin| Frame { rect: r(), scale: 0.1, length: 20000, width: Some(10000), origin };
        // A part of 50 × 20 mm at the solver's corner.
        assert_eq!(frame(Origin::TopLeft).rect(0, 0, 500, 200), Rect::from_min_size(pos2(0.0, 0.0), vec2(5.0, 2.0)));
        assert_eq!(frame(Origin::BottomRight).rect(0, 0, 500, 200), Rect::from_min_size(pos2(195.0, 98.0), vec2(5.0, 2.0)));
        assert_eq!(frame(Origin::BottomLeft).corner(), pos2(0.0, 100.0));
    }

    #[test]
    fn trims_and_cuts_at_their_kerf() {
        // A sheet 1000 × 500, a margin of 10 and a kerf of 3 (tenths): the origin's two trims
        // against their margins, a tree's cut cut short at the sheet's end.
        let saw = [
            SawCut { x: 9998, y: 10, length: 4980, across_x: true, stage: 1 },
            SawCut { x: 400, y: 10, length: 470, across_x: true, stage: 1 },
        ];
        let k = sheet_kerfs(&saw, 10000, 5000, 10, 3, FirstCuts::Any);
        let xs: Vec<_> = k.iter().map(|k| (k.x, k.y, k.length, k.thickness, k.stage)).collect();
        // The cut reaching the far margin runs on to the edge, the other not.
        assert_eq!(xs, [(7, 0, 5000, 3, 0), (10, 7, 9990, 3, 0), (9998, 10, 4990, 2, 1), (400, 10, 470, 3, 1)], "the tree's way first");
        // No cut in the tree: the way asked; the second trim along what the first left.
        let k = sheet_kerfs(&[], 10000, 5000, 10, 3, FirstCuts::AcrossWidth);
        let xs: Vec<_> = k.iter().map(|k| (k.x, k.y, k.length, k.across_x)).collect();
        assert_eq!(xs, [(0, 7, 10000, false), (7, 10, 4990, true)]);
        // A bar: a cut past each piece short of the margin, none past the last one reaching it.
        let k = bar_kerfs(&[(10, 400), (413, 577)], 1000, 10, 3);
        let xs: Vec<_> = k.iter().map(|k| (k.x, k.thickness, k.stage)).collect();
        assert_eq!(xs, [(7, 3, 0), (410, 3, 1)]);
        assert!(trims(1000, None, 0, 3, true).is_empty(), "no margin, no trim");
    }
}
