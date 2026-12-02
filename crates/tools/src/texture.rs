//! An image given to a material as its texture (docs/render/look.md#textures): its real size,
//! its colour. The material box and the control protocol (`materials.edit`) both go through
//! here.

use skraft_model::{Asset, Document, Id, Operation, Texture};

/// The width a new texture covers (mm), its height as the image's.
const NEW_WIDTH: f64 = 600.0;

/// The texture of `image` given to `material` of `document`: `size` when given, else its size
/// kept when it had one, else 600 mm wide, its height as the image's; its rotation kept. The
/// material's colour becomes the image's mean.
pub fn texture_op(document: &Document, material: Id, image: Asset, size: Option<[f64; 2]>) -> Operation {
    let current = document.material(material).ok().and_then(|m| m.texture().cloned());
    let size = size.or_else(|| current.as_ref().map(|t| t.size)).unwrap_or_else(|| {
        let (w, h) = image_size(&image.bytes).unwrap_or((1, 1));
        [NEW_WIDTH, NEW_WIDTH * h as f64 / w.max(1) as f64]
    });
    let rotation = current.map_or(0.0, |t| t.rotation);
    let texture = Texture { image: image.id(), size, rotation };
    // Its colour the image's mean: a material has a colour or a texture
    // (docs/render/look.md#textures).
    let color = mean_color(&image.bytes);
    Operation::SetTexture { material, texture: Some(texture), image: Some(image), color }
}

/// An image's size in pixels, read from its header.
pub fn image_size(bytes: &[u8]) -> Option<(u32, u32)> {
    image::ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format().ok()?.into_dimensions().ok()
}

/// The mean colour of an image (sRGB), averaged in linear light on a small copy of it.
pub fn mean_color(bytes: &[u8]) -> Option<[u8; 3]> {
    let small = image::load_from_memory(bytes).ok()?.thumbnail(64, 64).to_rgb8();
    let linear = |c: u8| {
        let c = c as f64 / 255.0;
        if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
    };
    let table: Vec<f64> = (0..=255u8).map(linear).collect();
    let mut sum = [0.0; 3];
    for p in small.pixels() {
        for k in 0..3 {
            sum[k] += table[p.0[k] as usize];
        }
    }
    let n = (small.width() * small.height()).max(1) as f64;
    let srgb = |l: f64| {
        let c = if l <= 0.0031308 { l * 12.92 } else { 1.055 * l.powf(1.0 / 2.4) - 0.055 };
        (c.clamp(0.0, 1.0) * 255.0).round() as u8
    };
    Some(sum.map(|s| srgb(s / n)))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A PNG of `w` × `h`, its left half black, its right half white.
    pub(crate) fn png(w: u32, h: u32) -> Vec<u8> {
        let img = image::RgbImage::from_fn(w, h, |x, _| if x < w / 2 { image::Rgb([0, 0, 0]) } else { image::Rgb([255, 255, 255]) });
        let mut png = Vec::new();
        image::DynamicImage::ImageRgb8(img).write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        png
    }

    #[test]
    fn an_image_mean_colour_is_averaged_in_linear_light() {
        // Half black, half white: a mid grey of light, 188, not 128.
        assert_eq!(mean_color(&png(64, 64)), Some([188, 188, 188]));
        assert_eq!(mean_color(b"not an image"), None);
    }

    #[test]
    fn a_new_texture_is_600_wide_its_height_the_images() {
        let mut doc = Document::new();
        let add = Operation::AddMaterial { name: "Chêne".into(), color: [1, 2, 3], kind: None, spec: None };
        let skraft_model::Prepared::Done(a) = doc.prepare(&add).unwrap() else { panic!() };
        let material = a.outcome.material.unwrap();
        doc = a.document;
        let image = Asset::new(png(64, 32)).unwrap();
        let Operation::SetTexture { texture: Some(t), color, .. } = texture_op(&doc, material, image.clone(), None) else { panic!() };
        assert_eq!((t.size, color), ([600.0, 300.0], Some([188, 188, 188])));
        let Operation::SetTexture { texture: Some(t), .. } = texture_op(&doc, material, image, Some([1000.0, 200.0])) else { panic!() };
        assert_eq!(t.size, [1000.0, 200.0]);
    }
}
