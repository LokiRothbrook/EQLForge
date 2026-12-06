//! Text rendering with the bundled DejaVu fonts (PIL-like placement: the
//! given y is the top of the ascender box).

use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
use image::GrayImage;

pub static REGULAR: &[u8] = include_bytes!("../../assets/fonts/DejaVuSans.ttf");
pub static BOLD: &[u8] = include_bytes!("../../assets/fonts/DejaVuSans-Bold.ttf");

fn font(bold: bool) -> FontRef<'static> {
    FontRef::try_from_slice(if bold { BOLD } else { REGULAR }).unwrap()
}

pub fn width(s: &str, px: f32, bold: bool) -> f32 {
    let f = font(bold);
    let sf = f.as_scaled(PxScale::from(px));
    s.chars().map(|c| sf.h_advance(f.glyph_id(c))).sum()
}

/// Draw text coverage into `mask` (max-combined).
pub fn draw(mask: &mut GrayImage, s: &str, x: f32, y: f32, px: f32, bold: bool) {
    let f = font(bold);
    let sf = f.as_scaled(PxScale::from(px));
    let mut cx = x;
    for ch in s.chars() {
        let gid = f.glyph_id(ch);
        let g = gid.with_scale_and_position(PxScale::from(px), ab_glyph::point(cx, y + sf.ascent()));
        cx += sf.h_advance(gid);
        if let Some(o) = f.outline_glyph(g) {
            let bb = o.px_bounds();
            o.draw(|gx, gy, c| {
                let (px_, py_) = (bb.min.x as i64 + gx as i64, bb.min.y as i64 + gy as i64);
                if px_ >= 0 && py_ >= 0 && px_ < mask.width() as i64 && py_ < mask.height() as i64 {
                    let p = mask.get_pixel_mut(px_ as u32, py_ as u32);
                    p[0] = p[0].max((c.min(1.0) * 255.0) as u8);
                }
            });
        }
    }
}

/// A flat-colored RGBA layer from a coverage mask.
pub fn colorize(mask: &GrayImage, c: [u8; 4]) -> image::RgbaImage {
    image::RgbaImage::from_fn(mask.width(), mask.height(), |x, y| {
        let a = mask.get_pixel(x, y)[0] as u32 * c[3] as u32 / 255;
        image::Rgba([c[0], c[1], c[2], a as u8])
    })
}
