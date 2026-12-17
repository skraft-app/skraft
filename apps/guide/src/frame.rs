//! An image of the interface (docs/guide.md#interface-images): the window's capture framed on a
//! region, what to click ringed in the accent's colour, the regions numbered, at twice the
//! points whatever the screen's density.

use image::{RgbaImage, imageops};

use ab_glyph::{Font, FontRef, PxScale, ScaleFont};

use crate::UiShot;

/// The pointer drawn over a clip's frame (docs/guide.md#clips): its tip (the window's points),
/// how far its button is down (0 to 1), its release's halo (0 to 1), the keys typed.
#[derive(Clone, Debug, PartialEq)]
pub struct Cursor {
    pub at: [f32; 2],
    pub down: f32,
    pub release: Option<f32>,
    pub keys: Option<String>,
}

/// Points around the region framed.
const MARGIN: f32 = 10.0;
/// The ring: its gap from the widget, its width, its corners' radius (points).
const RING_GAP: f32 = 3.0;
const RING_WIDTH: f32 = 2.5;
const RING_RADIUS: f32 = 7.0;
/// A number's disc: its radius (points). Centred on the region's top left corner, kept inside
/// the window: it hides no word of the region. On a small one (a button, a field: under
/// [`SMALL`] high and four times as wide), above it, centred, the image's frame grown to show it whole: on the corner,
/// it would hide the button.
const BADGE_RADIUS: f32 = 11.0;
const SMALL: f32 = 48.0;
/// The images' density: pixels per point.
pub const DENSITY: f32 = 2.0;

/// A rectangle in points, window coordinates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub min: [f32; 2],
    pub max: [f32; 2],
}

impl Rect {
    fn expand(self, by: f32) -> Rect {
        Rect { min: [self.min[0] - by, self.min[1] - by], max: [self.max[0] + by, self.max[1] + by] }
    }
}

/// The accent the rings and numbers are drawn in: the light theme's, of the default palette.
fn accent() -> [u8; 4] {
    let tokens = skraft_theme::UiTokens::of(skraft_theme::Palette::Warm, skraft_theme::Mode::Light);
    skraft_theme::to_srgba8(tokens.accent)
}

/// The image `ui` asks for, from the window's capture `png` at `ppp` pixels per point, the
/// handles found by `find` (their rects in points).
pub fn frame(png: &[u8], ppp: f32, ui: &UiShot, find: impl Fn(&str) -> Option<Rect>) -> Result<Vec<u8>, String> {
    let (out, _) = framed(png, ppp, ui, find, DENSITY)?;
    let mut bytes = Vec::new();
    out.write_to(&mut std::io::Cursor::new(&mut bytes), image::ImageFormat::Png).map_err(|e| e.to_string())?;
    Ok(bytes)
}

/// [`frame`]'s image, at `density` pixels per point, and its region in the window's points: a
/// clip's frame (docs/guide.md#clips), the pointer drawn on it then ([`draw_cursor`]).
pub fn framed(png: &[u8], ppp: f32, ui: &UiShot, find: impl Fn(&str) -> Option<Rect>, density: f32) -> Result<(RgbaImage, Rect), String> {
    let mut img = image::load_from_memory(png).map_err(|e| format!("the window's capture: {e}"))?.to_rgba8();
    let window = Rect { min: [0.0, 0.0], max: [img.width() as f32 / ppp, img.height() as f32 / ppp] };
    let handle = |name: &str| find(name).ok_or_else(|| format!("no handle {name:?} drawn (ui.handles lists them)"));
    let region = if ui.around.iter().any(|a| a == "window") {
        window
    } else {
        let mut all = ui.around.iter().map(|a| handle(a));
        let first = all.next().ok_or("around names no handle")??;
        all.try_fold(first, |u, r| {
            let r = r?;
            Ok::<_, String>(Rect {
                min: [u.min[0].min(r.min[0]), u.min[1].min(r.min[1])],
                max: [u.max[0].max(r.max[0]), u.max[1].max(r.max[1])],
            })
        })?
        // The view's free part is a region already: no margin over the cards beside it.
        .expand(if ui.around.iter().any(|a| a == "view") { 0.0 } else { MARGIN })
    };
    // The numbers' discs: where each goes, the frame grown over those above small regions.
    let keep = BADGE_RADIUS + 2.0;
    let mut badges = Vec::new();
    let mut region = region;
    for name in &ui.number {
        let r = handle(name)?;
        let centre = if r.max[1] - r.min[1] < SMALL && r.max[0] - r.min[0] < 4.0 * SMALL {
            // Above it; below when the window's top leaves no room (the title bar's buttons).
            let above = r.min[1] - keep;
            let c = [(r.min[0] + r.max[0]) / 2.0, if above >= keep { above } else { r.max[1] + keep }];
            region.min[1] = region.min[1].min(c[1] - keep - 4.0);
            region.max[1] = region.max[1].max(c[1] + keep + 4.0);
            region.min[0] = region.min[0].min(c[0] - keep - 4.0);
            region.max[0] = region.max[0].max(c[0] + keep + 4.0);
            c
        } else {
            [r.min[0], r.min[1]]
        };
        badges.push([centre[0].clamp(keep, window.max[0] - keep), centre[1].clamp(keep, window.max[1] - keep)]);
    }
    let region = Rect {
        min: [region.min[0].max(0.0), region.min[1].max(0.0)],
        max: [region.max[0].min(window.max[0]), region.max[1].min(window.max[1])],
    };
    let colour = accent();
    for name in &ui.mark {
        let r = handle(name)?.expand(RING_GAP);
        ring(&mut img, r, ppp, colour);
    }
    for (i, centre) in badges.into_iter().enumerate() {
        badge(&mut img, centre, ppp, i + 1, colour);
    }
    let px = |v: f32| (v * ppp).round() as u32;
    let (x, y) = (px(region.min[0]), px(region.min[1]));
    let (w, h) = ((px(region.max[0]) - x).max(1), (px(region.max[1]) - y).max(1));
    let mut out = imageops::crop_imm(&img, x, y, w, h).to_image();
    if (ppp - density).abs() > 1e-3 {
        let k = density / ppp;
        let (w, h) = (((w as f32) * k).round().max(1.0) as u32, ((h as f32) * k).round().max(1.0) as u32);
        out = imageops::resize(&out, w, h, imageops::FilterType::Lanczos3);
    }
    Ok((out, region))
}

/// The pointer's halo, dark and see-through as a screen recording shows a click: its radius as the
/// button goes down, from the first to the full; widened when released, as it fades (points).
const HALO_FROM: f32 = 10.0;
const HALO: f32 = 18.0;
const HALO_OUT: f32 = 28.0;
const HALO_ALPHA: f32 = 0.35;
/// The pointer pressed: its size, and how far it sinks (points).
const PRESSED_SCALE: f32 = 0.82;
const PRESSED_SINK: f32 = 1.5;

/// The keys typed, on a key cap under the pointer: its text's size, its padding, its left edge
/// from the pointer's tip, its top under the arrow, its key's depth (points).
const KEY_SIZE: f32 = 15.0;
const KEY_PAD: [f32; 2] = [8.0, 5.0];
const KEY_LEFT: f32 = -6.0;
const KEY_TOP: f32 = 26.0;
const KEY_DEPTH: f32 = 3.0;

/// The measurements' digits in the app's mono font; the keys' symbols it lacks (⌘ ⌥ ⇧ ⌫ ⇥) in the
/// font the app takes them from (`kit::style::KEY_SYMBOLS`).
const PLEX_MONO: &[u8] = include_bytes!("../../skraft/assets/fonts/ibm-plex-mono/IBMPlexMono-Regular.ttf");
const KEY_SYMBOLS: &[u8] = include_bytes!("../../skraft/assets/fonts/dejavu-sans/DejaVuSans-KeySymbols.ttf");

/// Draws `cursor` on a clip's frame `img`, the window's `region` (points) at `density` pixels
/// per point: its halo, the arrow, the keys typed.
pub fn draw_cursor(img: &mut RgbaImage, region: Rect, density: f32, cursor: &Cursor) -> Result<(), String> {
    let at = [cursor.at[0] - region.min[0], cursor.at[1] - region.min[1]];
    let halo = |img: &mut RgbaImage, radius: f32, alpha: f32| {
        disc(img, at, radius * density, density, [0, 0, 0, (alpha * 255.0).round() as u8]);
    };
    match cursor.release {
        Some(r) => halo(img, HALO + (HALO_OUT - HALO) * r, HALO_ALPHA * (1.0 - r)),
        None if cursor.down > 0.0 => halo(img, HALO_FROM + (HALO - HALO_FROM) * cursor.down, HALO_ALPHA),
        None => {}
    }
    let scale = 1.0 - (1.0 - PRESSED_SCALE) * cursor.down;
    arrow(img, [at[0], at[1] + PRESSED_SINK * cursor.down], density, scale);
    if let Some(keys) = &cursor.keys {
        let bounds = Rect { min: [0.0, 0.0], max: [img.width() as f32 / density, img.height() as f32 / density] };
        key_cap(img, [at[0] + KEY_LEFT, at[1] + KEY_TOP], keys, density, bounds)?;
    }
    Ok(())
}

/// `text` on a dark key cap, its top left corner at `at` (points), kept inside `bounds`.
fn key_cap(img: &mut RgbaImage, at: [f32; 2], text: &str, ppp: f32, bounds: Rect) -> Result<(), String> {
    let font = |bytes| FontRef::try_from_slice(bytes).map_err(|e| format!("a clip's font: {e}"));
    let fonts = [font(PLEX_MONO)?, font(KEY_SYMBOLS)?];
    let scale = PxScale::from(KEY_SIZE * ppp);
    let scaled = fonts[0].as_scaled(scale);
    // Each character in the first font that has it.
    let ids: Vec<(&FontRef, ab_glyph::GlyphId)> = text
        .chars()
        .map(|c| fonts.iter().map(|f| (f, f.glyph_id(c))).find(|(_, id)| id.0 != 0).unwrap_or((&fonts[0], fonts[0].glyph_id(c))))
        .collect();
    let width = ids.iter().map(|(f, id)| f.as_scaled(scale).h_advance(*id)).sum::<f32>() / ppp;
    let (ascent, descent) = (scaled.ascent() / ppp, scaled.descent() / ppp);
    let size = [width + 2.0 * KEY_PAD[0], ascent - descent + 2.0 * KEY_PAD[1]];
    let min = [
        at[0].min(bounds.max[0] - size[0] - 3.0).max(bounds.min[0] + 3.0),
        at[1].min(bounds.max[1] - size[1] - KEY_DEPTH - 3.0).max(bounds.min[1] + 3.0),
    ];
    let tokens = skraft_theme::UiTokens::of(skraft_theme::Palette::Warm, skraft_theme::Mode::Light);
    let cap = skraft_theme::to_srgba8(tokens.text);
    let side = [cap[0] / 2, cap[1] / 2, cap[2] / 2, 255];
    let rect = |dy: f32| Rect { min: [min[0] * ppp, (min[1] + dy) * ppp], max: [(min[0] + size[0]) * ppp, (min[1] + size[1] + dy) * ppp] };
    let radius = 3.0 * ppp;
    // Its side under it, its face, a light edge around the face.
    for (r, colour, edge) in [(rect(KEY_DEPTH), side, false), (rect(0.0), cap, false), (rect(0.0), [255, 255, 255, 150], true)] {
        for y in r.min[1].floor() as i64 - 2..=r.max[1].ceil() as i64 + 2 {
            for x in r.min[0].floor() as i64 - 2..=r.max[0].ceil() as i64 + 2 {
                let d = rounded_distance([x as f32 + 0.5, y as f32 + 0.5], r, radius);
                let a = if edge { 0.75 * ppp + 0.5 - d.abs() } else { 0.5 - d };
                blend(img, x, y, colour, a);
            }
        }
    }
    // White, bold: drawn twice, a little apart.
    let left = (min[0] + KEY_PAD[0]) * ppp;
    let base = (min[1] + KEY_PAD[1] + ascent) * ppp;
    for shift in [0.0, 0.6 * ppp] {
        let mut pen = left + shift;
        for (font, id) in &ids {
            let glyph = id.with_scale_and_position(scale, ab_glyph::point(pen, base));
            if let Some(outline) = font.outline_glyph(glyph) {
                let b = outline.px_bounds();
                outline
                    .draw(|gx, gy, c| blend(img, b.min.x as i64 + i64::from(gx), b.min.y as i64 + i64::from(gy), [255, 255, 255, 255], c));
            }
            pen += font.as_scaled(scale).h_advance(*id);
        }
    }
    Ok(())
}

/// A disc of `radius` pixels at `centre` (points), antialiased.
fn disc(img: &mut RgbaImage, centre: [f32; 2], radius: f32, ppp: f32, colour: [u8; 4]) {
    let (cx, cy) = (centre[0] * ppp, centre[1] * ppp);
    for y in (cy - radius - 1.0).floor() as i64..=(cy + radius + 1.0).ceil() as i64 {
        for x in (cx - radius - 1.0).floor() as i64..=(cx + radius + 1.0).ceil() as i64 {
            let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
            blend(img, x, y, colour, radius + 0.5 - d);
        }
    }
}

/// The pointer's arrow, its tip at the origin (points): the system's look, white edged in black.
const ARROW: [[f32; 2]; 7] = [[0.0, 0.0], [0.0, 16.0], [4.0, 12.5], [6.8, 18.5], [9.2, 17.5], [6.5, 11.5], [11.5, 11.5]];
/// Its black edge (points).
const ARROW_EDGE: f32 = 1.1;

/// The pointer's arrow with its tip at `at` (points), `scale` its size, antialiased by 4 × 4
/// samples a pixel.
fn arrow(img: &mut RgbaImage, at: [f32; 2], ppp: f32, scale: f32) {
    let poly: Vec<[f32; 2]> = ARROW.iter().map(|p| [(at[0] + p[0] * scale) * ppp, (at[1] + p[1] * scale) * ppp]).collect();
    let inside = |q: [f32; 2]| {
        let mut odd = false;
        for i in 0..poly.len() {
            let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
            if (a[1] > q[1]) != (b[1] > q[1]) && q[0] < a[0] + (q[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
                odd = !odd;
            }
        }
        odd
    };
    let edge = |q: [f32; 2]| {
        (0..poly.len())
            .map(|i| {
                let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
                let (ab, aq) = ([b[0] - a[0], b[1] - a[1]], [q[0] - a[0], q[1] - a[1]]);
                let t = ((aq[0] * ab[0] + aq[1] * ab[1]) / (ab[0] * ab[0] + ab[1] * ab[1])).clamp(0.0, 1.0);
                ((aq[0] - ab[0] * t).powi(2) + (aq[1] - ab[1] * t).powi(2)).sqrt()
            })
            .fold(f32::MAX, f32::min)
    };
    let (x0, y0) = (poly.iter().map(|p| p[0]).fold(f32::MAX, f32::min), poly.iter().map(|p| p[1]).fold(f32::MAX, f32::min));
    let (x1, y1) = (poly.iter().map(|p| p[0]).fold(f32::MIN, f32::max), poly.iter().map(|p| p[1]).fold(f32::MIN, f32::max));
    let width = ARROW_EDGE * ppp;
    for y in (y0 - width).floor() as i64..=(y1 + width).ceil() as i64 {
        for x in (x0 - width).floor() as i64..=(x1 + width).ceil() as i64 {
            let (mut white, mut black) = (0.0, 0.0);
            for sy in 0..4 {
                for sx in 0..4 {
                    let q = [x as f32 + (sx as f32 + 0.5) / 4.0, y as f32 + (sy as f32 + 0.5) / 4.0];
                    if edge(q) <= width / 2.0 {
                        black += 1.0 / 16.0;
                    } else if inside(q) {
                        white += 1.0 / 16.0;
                    }
                }
            }
            blend(img, x, y, [255, 255, 255, 255], white);
            blend(img, x, y, [0, 0, 0, 255], black / (1.0 - white).max(black));
        }
    }
}

/// Blends `colour` at coverage `a` (0..1) into the pixel at (x, y).
fn blend(img: &mut RgbaImage, x: i64, y: i64, colour: [u8; 4], a: f32) {
    if a <= 0.0 || x < 0 || y < 0 || x >= img.width() as i64 || y >= img.height() as i64 {
        return;
    }
    let p = img.get_pixel_mut(x as u32, y as u32);
    let a = a.min(1.0) * f32::from(colour[3]) / 255.0;
    for c in 0..3 {
        p[c] = (f32::from(colour[c]) * a + f32::from(p[c]) * (1.0 - a)).round() as u8;
    }
    p[3] = p[3].max((a * 255.0) as u8);
}

/// The signed distance from `p` to the rounded rectangle `r` of corner radius `radius` (pixels).
fn rounded_distance(p: [f32; 2], r: Rect, radius: f32) -> f32 {
    let c = [(r.min[0] + r.max[0]) / 2.0, (r.min[1] + r.max[1]) / 2.0];
    let half = [(r.max[0] - r.min[0]) / 2.0 - radius, (r.max[1] - r.min[1]) / 2.0 - radius];
    let q = [(p[0] - c[0]).abs() - half[0], (p[1] - c[1]).abs() - half[1]];
    let outside = (q[0].max(0.0).powi(2) + q[1].max(0.0).powi(2)).sqrt();
    outside + q[0].max(q[1]).min(0.0) - radius
}

/// A ring around `r` (points), antialiased.
fn ring(img: &mut RgbaImage, r: Rect, ppp: f32, colour: [u8; 4]) {
    let r = Rect { min: [r.min[0] * ppp, r.min[1] * ppp], max: [r.max[0] * ppp, r.max[1] * ppp] };
    let (half, radius) = (RING_WIDTH * ppp / 2.0, RING_RADIUS * ppp);
    let pad = half + 2.0;
    for y in (r.min[1] - pad).floor() as i64..=(r.max[1] + pad).ceil() as i64 {
        for x in (r.min[0] - pad).floor() as i64..=(r.max[0] + pad).ceil() as i64 {
            let d = rounded_distance([x as f32 + 0.5, y as f32 + 0.5], r, radius);
            blend(img, x, y, colour, half + 0.5 - d.abs());
        }
    }
}

/// The digits' shapes, 5 × 7, a row per byte (its 5 low bits, the left one first).
const DIGITS: [[u8; 7]; 10] = [
    [0x0E, 0x11, 0x13, 0x15, 0x19, 0x11, 0x0E],
    [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
    [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
    [0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E],
    [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
    [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
    [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
    [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
    [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
    [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
];

/// A disc at `centre` (points) with `n` written in white.
fn badge(img: &mut RgbaImage, centre: [f32; 2], ppp: f32, n: usize, colour: [u8; 4]) {
    let (cx, cy, radius) = (centre[0] * ppp, centre[1] * ppp, BADGE_RADIUS * ppp);
    for y in (cy - radius - 1.0).floor() as i64..=(cy + radius + 1.0).ceil() as i64 {
        for x in (cx - radius - 1.0).floor() as i64..=(cx + radius + 1.0).ceil() as i64 {
            let d = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
            blend(img, x, y, colour, radius + 0.5 - d);
        }
    }
    let digits: Vec<usize> = n.to_string().bytes().map(|b| usize::from(b - b'0')).collect();
    // Cells of a digit: 7 rows filling 55 % of the disc's height.
    let cell = (radius * 1.1 / 7.0).max(1.0);
    let width = digits.len() as f32 * 6.0 * cell - cell;
    let (left, top) = (cx - width / 2.0, cy - 3.5 * cell);
    for (k, d) in digits.iter().enumerate() {
        for (row, bits) in DIGITS[*d].iter().enumerate() {
            for col in 0..5 {
                if bits & (0x10 >> col) == 0 {
                    continue;
                }
                let x0 = left + (k as f32 * 6.0 + col as f32) * cell;
                let y0 = top + row as f32 * cell;
                for y in y0.round() as i64..(y0 + cell).round() as i64 {
                    for x in x0.round() as i64..(x0 + cell).round() as i64 {
                        blend(img, x, y, [255, 255, 255, 255], 1.0);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn white(w: u32, h: u32) -> Vec<u8> {
        let img = RgbaImage::from_pixel(w, h, image::Rgba([255, 255, 255, 255]));
        let mut bytes = Vec::new();
        img.write_to(&mut std::io::Cursor::new(&mut bytes), image::ImageFormat::Png).unwrap();
        bytes
    }

    #[test]
    fn a_region_is_framed_at_twice_its_points() {
        let button = Rect { min: [100.0, 50.0], max: [134.0, 84.0] };
        let ui = UiShot { around: vec!["ribbon:tool.cuboid".into()], mark: vec!["ribbon:tool.cuboid".into()], number: vec![] };
        // A screen of density 1: scaled to 2.
        let png = frame(&white(400, 300), 1.0, &ui, |n| (n == "ribbon:tool.cuboid").then_some(button)).unwrap();
        let out = image::load_from_memory(&png).unwrap().to_rgba8();
        assert_eq!((out.width(), out.height()), (108, 108));
        // The ring drawn, in the accent's colour, around the button's top edge.
        let p = out.get_pixel(54, 2 * (10 - 3) as u32);
        assert_ne!(p.0, [255, 255, 255, 255]);
        // A handle missing: said.
        let missing = UiShot { around: vec!["ribbon".into()], mark: vec![], number: vec![] };
        assert!(frame(&white(10, 10), 2.0, &missing, |_| None).unwrap_err().contains("ribbon"));
    }
}
