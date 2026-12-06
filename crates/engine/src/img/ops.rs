//! Pixel operations shared by all painters (ports of the numpy/PIL helpers).

use image::{imageops::FilterType, GrayImage, Rgba, RgbaImage};

pub type Rgb = (u8, u8, u8);

pub fn smoothstep(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn lerp_rgb(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round().clamp(0.0, 255.0) as u8;
    (l(a.0, b.0), l(a.1, b.1), l(a.2, b.2))
}

pub fn rgba(c: Rgb, a: u8) -> [u8; 4] {
    [c.0, c.1, c.2, a]
}

/// Vertical gradient (numpy `vgrad`: linspace over h, truncated to u8).
pub fn vgrad(w: u32, h: u32, top: Rgb, bot: Rgb, alpha: u8) -> RgbaImage {
    let mut out = RgbaImage::new(w, h);
    for y in 0..h {
        let t = if h > 1 { y as f32 / (h - 1) as f32 } else { 0.0 };
        let c = |a: u8, b: u8| (a as f32 * (1.0 - t) + b as f32 * t) as u8;
        let px = Rgba([c(top.0, bot.0), c(top.1, bot.1), c(top.2, bot.2), alpha]);
        for x in 0..w {
            out.put_pixel(x, y, px);
        }
    }
    out
}

pub fn solid(w: u32, h: u32, c: [u8; 4]) -> RgbaImage {
    RgbaImage::from_pixel(w, h, Rgba(c))
}

/// PIL `alpha_composite`: src over dst, in place.
pub fn over(dst: &mut RgbaImage, src: &RgbaImage) {
    over_at(dst, src, 0, 0)
}

pub fn over_at(dst: &mut RgbaImage, src: &RgbaImage, ox: i64, oy: i64) {
    let (dw, dh) = dst.dimensions();
    for (x, y, s) in src.enumerate_pixels() {
        let (tx, ty) = (x as i64 + ox, y as i64 + oy);
        if tx < 0 || ty < 0 || tx >= dw as i64 || ty >= dh as i64 {
            continue;
        }
        let d = dst.get_pixel_mut(tx as u32, ty as u32);
        *d = blend(*d, *s);
    }
}

#[inline]
pub fn blend(d: Rgba<u8>, s: Rgba<u8>) -> Rgba<u8> {
    let sa = s[3] as f32 / 255.0;
    if sa <= 0.0 {
        return d;
    }
    let da = d[3] as f32 / 255.0;
    let oa = sa + da * (1.0 - sa);
    let mut o = [0u8; 4];
    for i in 0..3 {
        let v = (s[i] as f32 * sa + d[i] as f32 * da * (1.0 - sa)) / oa;
        o[i] = v.round().clamp(0.0, 255.0) as u8;
    }
    o[3] = (oa * 255.0).round() as u8;
    Rgba(o)
}

/// Paste `src` into `dst` through a coverage mask (PIL `paste(img, box, mask)`).
pub fn paste_masked(dst: &mut RgbaImage, src: &RgbaImage, mask: &GrayImage) {
    for (x, y, d) in dst.enumerate_pixels_mut() {
        let m = mask.get_pixel(x, y)[0] as f32 / 255.0;
        if m <= 0.0 {
            continue;
        }
        let s = src.get_pixel(x, y);
        for i in 0..4 {
            d[i] = (d[i] as f32 * (1.0 - m) + s[i] as f32 * m).round() as u8;
        }
    }
}

/// Separable gaussian blur of a single channel (sigma in pixels).
pub fn blur_gray(img: &GrayImage, sigma: f32) -> GrayImage {
    let (w, h) = img.dimensions();
    let plane: Vec<f32> = img.pixels().map(|p| p[0] as f32).collect();
    let out = blur_plane(&plane, w as usize, h as usize, sigma, false);
    GrayImage::from_fn(w, h, |x, y| image::Luma([out[(y * w + x) as usize].round().clamp(0.0, 255.0) as u8]))
}

pub fn gauss_kernel(sigma: f32) -> Vec<f32> {
    let r = (sigma * 3.0).ceil().max(1.0) as i32;
    let mut k: Vec<f32> = (-r..=r).map(|i| (-(i * i) as f32 / (2.0 * sigma * sigma)).exp()).collect();
    let s: f32 = k.iter().sum();
    k.iter_mut().for_each(|v| *v /= s);
    k
}

/// Blur a float plane; `wrap` makes it periodic (for seamless tiles).
pub fn blur_plane(p: &[f32], w: usize, h: usize, sigma: f32, wrap: bool) -> Vec<f32> {
    if sigma <= 0.0 {
        return p.to_vec();
    }
    let k = gauss_kernel(sigma);
    let r = (k.len() / 2) as i64;
    let idx = |i: i64, n: usize| -> usize {
        if wrap {
            i.rem_euclid(n as i64) as usize
        } else {
            i.clamp(0, n as i64 - 1) as usize
        }
    };
    let mut tmp = vec![0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut s = 0.0;
            for (j, kv) in k.iter().enumerate() {
                s += kv * p[y * w + idx(x as i64 + j as i64 - r, w)];
            }
            tmp[y * w + x] = s;
        }
    }
    let mut out = vec![0f32; w * h];
    for y in 0..h {
        for x in 0..w {
            let mut s = 0.0;
            for (j, kv) in k.iter().enumerate() {
                s += kv * tmp[idx(y as i64 + j as i64 - r, h) * w + x];
            }
            out[y * w + x] = s;
        }
    }
    out
}

/// PIL `glow()`: blurred coverage as the alpha of a flat color layer.
/// Only the area around the shape is blurred (shapes are usually small).
pub fn glow(alpha: &GrayImage, color: Rgb, radius: f32, strength: f32) -> RgbaImage {
    let (w, h) = alpha.dimensions();
    let mut out = RgbaImage::from_pixel(w, h, Rgba([color.0, color.1, color.2, 0]));
    let (mut x0, mut y0, mut x1, mut y1) = (w, h, 0u32, 0u32);
    for (x, y, p) in alpha.enumerate_pixels() {
        if p[0] > 0 {
            x0 = x0.min(x);
            y0 = y0.min(y);
            x1 = x1.max(x);
            y1 = y1.max(y);
        }
    }
    if x1 < x0 {
        return out;
    }
    let pad = (radius * 3.0).ceil() as u32 + 1;
    let (bx0, by0) = (x0.saturating_sub(pad), y0.saturating_sub(pad));
    let (bx1, by1) = ((x1 + pad).min(w - 1), (y1 + pad).min(h - 1));
    let (bw, bh) = ((bx1 - bx0 + 1) as usize, (by1 - by0 + 1) as usize);
    let mut plane = vec![0f32; bw * bh];
    for y in 0..bh {
        for x in 0..bw {
            plane[y * bw + x] = alpha.get_pixel(bx0 + x as u32, by0 + y as u32)[0] as f32;
        }
    }
    let b = blur_plane(&plane, bw, bh, radius, false);
    for y in 0..bh {
        for x in 0..bw {
            let a = (b[y * bw + x].round() * strength).min(255.0).max(0.0) as u8;
            out.get_pixel_mut(bx0 + x as u32, by0 + y as u32)[3] = a;
        }
    }
    out
}

pub fn premultiply(img: &RgbaImage) -> RgbaImage {
    RgbaImage::from_fn(img.width(), img.height(), |x, y| {
        let p = img.get_pixel(x, y);
        let a = p[3] as u32;
        Rgba([
            ((p[0] as u32 * a + 127) / 255) as u8,
            ((p[1] as u32 * a + 127) / 255) as u8,
            ((p[2] as u32 * a + 127) / 255) as u8,
            p[3],
        ])
    })
}

pub fn unpremultiply(img: &RgbaImage) -> RgbaImage {
    RgbaImage::from_fn(img.width(), img.height(), |x, y| {
        let p = img.get_pixel(x, y);
        let a = p[3] as u32;
        if a == 0 {
            return Rgba([0, 0, 0, 0]);
        }
        let u = |c: u8| ((c as u32 * 255 + a / 2) / a).min(255) as u8;
        Rgba([u(p[0]), u(p[1]), u(p[2]), p[3]])
    })
}

/// Box-filter downsample by integer factor k, in premultiplied space
/// (PIL `convert("RGBa").resize(..., BOX).convert("RGBA")`).
pub fn box_down_premul(pm: &[f32], w: usize, h: usize, k: usize) -> RgbaImage {
    let (ow, oh) = (w / k, h / k);
    let n = (k * k) as f32;
    RgbaImage::from_fn(ow as u32, oh as u32, |x, y| {
        let mut acc = [0f32; 4];
        for yy in 0..k {
            for xx in 0..k {
                let i = ((y as usize * k + yy) * w + x as usize * k + xx) * 4;
                for c in 0..4 {
                    acc[c] += pm[i + c];
                }
            }
        }
        let a = acc[3] / n;
        if a <= 0.0 {
            return Rgba([0, 0, 0, 0]);
        }
        let u = |v: f32| ((v / n) / a * 255.0).round().clamp(0.0, 255.0) as u8;
        Rgba([u(acc[0]), u(acc[1]), u(acc[2]), (a * 255.0).round() as u8])
    })
}

/// High quality resize (premultiplied, Lanczos3) like PIL `LANCZOS`.
pub fn resize(img: &RgbaImage, w: u32, h: u32) -> RgbaImage {
    if img.dimensions() == (w, h) {
        return img.clone();
    }
    let pm = premultiply(img);
    let r = image::imageops::resize(&pm, w, h, FilterType::Lanczos3);
    unpremultiply(&r)
}

pub fn crop(img: &RgbaImage, x: u32, y: u32, w: u32, h: u32) -> RgbaImage {
    image::imageops::crop_imm(img, x, y, w, h).to_image()
}

pub fn flip_h(img: &RgbaImage) -> RgbaImage {
    image::imageops::flip_horizontal(img)
}

pub fn flip_v(img: &RgbaImage) -> RgbaImage {
    image::imageops::flip_vertical(img)
}

pub fn rot90(img: &RgbaImage) -> RgbaImage {
    image::imageops::rotate90(img)
}

/// Copy `src` into `dst` at (x, y), clipped (no blending).
pub fn blit(dst: &mut RgbaImage, src: &RgbaImage, x: i64, y: i64) {
    let (dw, dh) = dst.dimensions();
    for (sx, sy, p) in src.enumerate_pixels() {
        let (tx, ty) = (sx as i64 + x, sy as i64 + y);
        if tx >= 0 && ty >= 0 && tx < dw as i64 && ty < dh as i64 {
            dst.put_pixel(tx as u32, ty as u32, *p);
        }
    }
}
