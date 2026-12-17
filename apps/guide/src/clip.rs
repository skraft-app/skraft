//! A clip of the guide (docs/guide.md#clips): frames of the view taken along a gesture, written as
//! one animated PNG (APNG) — one palette of 256 colours for all its frames, each frame only the
//! rectangle that changed since the one before, a frame equal to the one before merged into it.

use std::collections::HashMap;

use image::RgbaImage;

/// The longest a clip may weigh: the guide stays light in the repository.
pub const BUDGET: usize = 400 * 1024;

/// A frame and how long it stays, in seconds.
pub struct Frame {
    pub image: RgbaImage,
    pub hold: f32,
}

/// The APNG of `frames` (all of one size), looping. The first frame is what a reader that does
/// not animate shows: the gesture's start.
pub fn encode(frames: &[Frame]) -> Result<Vec<u8>, String> {
    let first = frames.first().ok_or("a clip without frames")?;
    let (w, h) = first.image.dimensions();
    if frames.iter().any(|f| f.image.dimensions() != (w, h)) {
        return Err("a clip's frames differ in size".into());
    }
    let palette = palette(frames)?;
    let indexed: Vec<Vec<u8>> = {
        let mut nearest = Nearest::new(&palette);
        frames.iter().map(|f| f.image.pixels().map(|p| nearest.index(p.0)).collect()).collect()
    };
    // A frame equal to the one before: one frame held longer.
    let mut kept: Vec<(usize, f32)> = Vec::new();
    for (i, f) in frames.iter().enumerate() {
        match kept.last_mut() {
            Some((k, hold)) if indexed[*k] == indexed[i] => *hold += f.hold,
            _ => kept.push((i, f.hold)),
        }
    }

    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, w, h);
    encoder.set_color(png::ColorType::Indexed);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_palette(palette.iter().flat_map(|c| [c[0], c[1], c[2]]).collect::<Vec<u8>>());
    encoder.set_compression(png::Compression::High);
    let png_err = |e: png::EncodingError| format!("the clip's APNG: {e}");
    encoder.set_animated(kept.len() as u32, 0).map_err(png_err)?;
    let mut writer = encoder.write_header().map_err(png_err)?;
    let mut before: Option<&[u8]> = None;
    for &(i, hold) in &kept {
        let now = &indexed[i];
        // The rectangle that changed; the whole image for the first frame.
        let (x0, y0, x1, y1) = match before {
            None => (0, 0, w, h),
            Some(b) => changed(b, now, w, h).unwrap_or((0, 0, 1, 1)),
        };
        let data: Vec<u8> = (y0..y1).flat_map(|y| now[(y * w + x0) as usize..(y * w + x1) as usize].iter().copied()).collect();
        writer.set_frame_position(0, 0).map_err(png_err)?;
        writer.set_frame_dimension(x1 - x0, y1 - y0).map_err(png_err)?;
        writer.set_frame_position(x0, y0).map_err(png_err)?;
        writer.set_dispose_op(png::DisposeOp::None).map_err(png_err)?;
        writer.set_blend_op(png::BlendOp::Source).map_err(png_err)?;
        // In hundredths of a second.
        writer.set_frame_delay((hold * 100.0).round().clamp(1.0, 65535.0) as u16, 100).map_err(png_err)?;
        writer.write_image_data(&data).map_err(png_err)?;
        before = Some(now);
    }
    writer.finish().map_err(png_err)?;
    Ok(out)
}

/// The 256 colours of all the frames, by pngquant's quantizer.
fn palette(frames: &[Frame]) -> Result<Vec<[u8; 4]>, String> {
    let q = |e: imagequant::Error| format!("the clip's palette: {e}");
    let mut attr = imagequant::new();
    attr.set_speed(3).map_err(q)?;
    let mut histogram = imagequant::Histogram::new(&attr);
    for f in frames {
        let pixels: Vec<imagequant::RGBA> = f.image.pixels().map(|p| imagequant::RGBA::new(p[0], p[1], p[2], p[3])).collect();
        let mut image = attr.new_image(pixels, f.image.width() as usize, f.image.height() as usize, 0.0).map_err(q)?;
        histogram.add_image(&attr, &mut image).map_err(q)?;
    }
    let mut result = histogram.quantize(&attr).map_err(q)?;
    // The palette as quantized, every frame mapped on it by the nearest colour, no dithering: a
    // remap would refine it frame by frame, and dithering's noise would change from one frame to
    // the next, the whole frame then changed.
    Ok(result.palette().iter().map(|c| [c.r, c.g, c.b, c.a]).collect())
}

/// The nearest colour of a palette, remembered by colour: a view has few.
struct Nearest<'a> {
    palette: &'a [[u8; 4]],
    known: HashMap<[u8; 4], u8>,
}

impl<'a> Nearest<'a> {
    fn new(palette: &'a [[u8; 4]]) -> Self {
        Nearest { palette, known: HashMap::new() }
    }

    fn index(&mut self, c: [u8; 4]) -> u8 {
        let palette = self.palette;
        *self.known.entry(c).or_insert_with(|| {
            let d = |p: &[u8; 4]| (0..4).map(|k| (i32::from(p[k]) - i32::from(c[k])).pow(2)).sum::<i32>();
            palette.iter().enumerate().min_by_key(|(_, p)| d(p)).map_or(0, |(i, _)| i as u8)
        })
    }
}

/// The smallest rectangle (x0, y0, x1, y1), ends excluded, holding every pixel that differs.
fn changed(a: &[u8], b: &[u8], w: u32, h: u32) -> Option<(u32, u32, u32, u32)> {
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0, 0);
    for y in 0..h {
        let row = (y * w) as usize..((y + 1) * w) as usize;
        let (ra, rb) = (&a[row.clone()], &b[row]);
        if ra == rb {
            continue;
        }
        let first = ra.iter().zip(rb).position(|(p, q)| p != q).unwrap_or(0) as u32;
        let last = ra.iter().zip(rb).rposition(|(p, q)| p != q).unwrap_or(0) as u32;
        (x0, x1, y0, y1) = (x0.min(first), x1.max(last + 1), y0.min(y), y + 1);
    }
    (x1 > x0).then_some((x0, y0, x1, y1))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::Rgba;

    fn square_at(x: u32) -> RgbaImage {
        let mut img = RgbaImage::from_pixel(64, 32, Rgba([240, 236, 228, 255]));
        for y in 8..16 {
            for dx in 0..8 {
                img.put_pixel(x + dx, y, Rgba([200, 40, 40, 255]));
            }
        }
        img
    }

    #[test]
    fn a_clip_is_an_animated_png_of_its_changes() {
        let frames = vec![
            Frame { image: square_at(4), hold: 0.5 },
            Frame { image: square_at(4), hold: 0.5 },
            Frame { image: square_at(20), hold: 0.1 },
            Frame { image: square_at(36), hold: 1.5 },
        ];
        let apng = encode(&frames).unwrap();
        let decoder = png::Decoder::new(std::io::Cursor::new(&apng));
        let mut reader = decoder.read_info().unwrap();
        let info = reader.info();
        assert_eq!((info.width, info.height), (64, 32));
        // The two equal frames are one, held 1 s.
        let control = info.animation_control.unwrap();
        assert_eq!(control.num_frames, 3);
        assert_eq!(control.num_plays, 0);
        let mut buf = vec![0; reader.output_buffer_size().unwrap()];
        reader.next_frame(&mut buf).unwrap();
        let fc = reader.info().frame_control.unwrap();
        assert_eq!((fc.width, fc.height, fc.delay_num, fc.delay_den), (64, 32, 100, 100));
        // The second frame: only where the square left and came, the rows it covers.
        reader.next_frame(&mut buf).unwrap();
        let fc = reader.info().frame_control.unwrap();
        assert_eq!((fc.x_offset, fc.y_offset, fc.width, fc.height), (4, 8, 24, 8));
    }

    #[test]
    fn the_rectangle_that_changed() {
        let a = vec![0u8; 12];
        let mut b = a.clone();
        assert_eq!(changed(&a, &b, 4, 3), None);
        b[5] = 1;
        b[11] = 1;
        assert_eq!(changed(&a, &b, 4, 3), Some((1, 1, 4, 3)));
    }
}
