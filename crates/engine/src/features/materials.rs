//! Player-supplied images ("materials"): import, checks and preparation.
//!
//! A player's image is never dropped into a game atlas as-is. It becomes a
//! material that our painters use, after being made square, power-of-two,
//! (optionally) seamless, and toned so text stays readable.

use crate::build::Builder;
use crate::img::ops::{self, smoothstep};
use anyhow::{Context, Result};
use image::{Rgba, RgbaImage};
use serde::Serialize;
use std::path::Path;

pub const TILE: u32 = 1024;

/// What the import guide tells the player about an image.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageReport {
    pub width: u32,
    pub height: u32,
    pub square: bool,
    pub power_of_two: bool,
    /// 0 (dark) .. 1 (bright)
    pub brightness: f32,
    /// 0 (smooth) .. 1 (very busy)
    pub busyness: f32,
    /// 0 (edges match) .. 1 (hard seams when tiled)
    pub seam: f32,
    /// Plain-language advice, most important first.
    pub advice: Vec<String>,
}

pub fn analyze(img: &RgbaImage) -> ImageReport {
    let (w, h) = img.dimensions();
    let lum = |p: &Rgba<u8>| (0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32) / 255.0;
    let small = ops::resize(img, 256.min(w), 256.min(h));
    let (sw, sh) = small.dimensions();
    let mut sum = 0.0;
    let mut grad = 0.0;
    for y in 0..sh {
        for x in 0..sw {
            let l = lum(small.get_pixel(x, y));
            sum += l;
            if x + 1 < sw && y + 1 < sh {
                grad += (l - lum(small.get_pixel(x + 1, y))).abs() + (l - lum(small.get_pixel(x, y + 1))).abs();
            }
        }
    }
    let n = (sw * sh) as f32;
    let brightness = sum / n;
    let busyness = (grad / n * 6.0).min(1.0);
    let mut seam = 0.0;
    for y in 0..sh {
        seam += (lum(small.get_pixel(0, y)) - lum(small.get_pixel(sw - 1, y))).abs();
    }
    for x in 0..sw {
        seam += (lum(small.get_pixel(x, 0)) - lum(small.get_pixel(x, sh - 1))).abs();
    }
    let seam = (seam / (sw + sh) as f32 * 4.0).min(1.0);
    let mut advice = vec![];
    if w.min(h) < 512 {
        advice.push(format!("This image is small ({w}x{h}). It will look blurry; 512x512 or larger works best."));
    }
    if w != h {
        advice.push("It isn't square, so the middle square will be used. You can move the crop.".into());
    }
    if seam > 0.25 {
        advice.push("The edges don't match, so you'd see lines where it repeats. Turn on \"Make seamless\".".into());
    }
    if brightness > 0.45 {
        advice.push("It's bright, so white text may be hard to read. Try the darkness slider.".into());
    }
    if busyness > 0.55 {
        advice.push("It's very detailed, which can make text hard to read. Try a little blur.".into());
    }
    ImageReport { width: w, height: h, square: w == h, power_of_two: w.is_power_of_two() && h.is_power_of_two(), brightness, busyness, seam, advice }
}

pub fn analyze_file(path: &Path) -> Result<ImageReport> {
    let img = crate::img::io::read_texture(path).with_context(|| format!("can't open {}", path.display()))?;
    Ok(analyze(&img))
}

/// Options the import guide exposes.
#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Prep {
    pub seamless: bool,
    /// 0..1 darken
    pub darken: f32,
    /// -1..1
    pub contrast: f32,
    /// blur sigma in tile pixels
    pub blur: f32,
    /// crop center offset, -1..1 of the free space
    pub crop_x: f32,
    pub crop_y: f32,
}

impl Default for Prep {
    fn default() -> Self {
        Prep { seamless: true, darken: 0.0, contrast: 0.0, blur: 0.0, crop_x: 0.0, crop_y: 0.0 }
    }
}

/// Make a square power-of-two tile ready to use as a material.
pub fn prepare(img: &RgbaImage, size: u32, p: &Prep) -> RgbaImage {
    let (w, h) = img.dimensions();
    let s = w.min(h);
    let cx = ((w - s) as f32 * (0.5 + 0.5 * p.crop_x.clamp(-1.0, 1.0))) as u32;
    let cy = ((h - s) as f32 * (0.5 + 0.5 * p.crop_y.clamp(-1.0, 1.0))) as u32;
    let mut t = ops::resize(&ops::crop(img, cx, cy, s, s), size, size);
    if p.seamless {
        t = make_seamless(&t);
    }
    if p.blur > 0.0 {
        t = blur_rgba_wrap(&t, p.blur);
    }
    let c = 1.0 + p.contrast.clamp(-1.0, 1.0);
    let d = 1.0 - p.darken.clamp(0.0, 0.95);
    for px in t.pixels_mut() {
        for i in 0..3 {
            let v = px[i] as f32 / 255.0;
            let v = ((v - 0.5) * c + 0.5).clamp(0.0, 1.0) * d;
            px[i] = (v * 255.0 + 0.5) as u8;
        }
        px[3] = 255;
    }
    t
}

/// Cross-fade with a half-shifted copy so the tile repeats without seams.
pub fn make_seamless(img: &RgbaImage) -> RgbaImage {
    let n = img.width();
    let m = img.height();
    let fx = |x: u32, n: u32| smoothstep(0.0, n as f32 / 4.0, x.min(n - 1 - x) as f32);
    RgbaImage::from_fn(n, m, |x, y| {
        let a = fx(x, n) * fx(y, m);
        let o = img.get_pixel(x, y);
        let s = img.get_pixel((x + n / 2) % n, (y + m / 2) % m);
        let mut p = [0u8; 4];
        for i in 0..4 {
            p[i] = (o[i] as f32 * a + s[i] as f32 * (1.0 - a) + 0.5) as u8;
        }
        Rgba(p)
    })
}

fn blur_rgba_wrap(img: &RgbaImage, sigma: f32) -> RgbaImage {
    let (w, h) = (img.width() as usize, img.height() as usize);
    let mut chans = vec![];
    for c in 0..3 {
        let plane: Vec<f32> = img.pixels().map(|p| p[c] as f32).collect();
        chans.push(ops::blur_plane(&plane, w, h, sigma, true));
    }
    RgbaImage::from_fn(w as u32, h as u32, |x, y| {
        let i = y as usize * w + x as usize;
        Rgba([chans[0][i] as u8, chans[1][i] as u8, chans[2][i] as u8, 255])
    })
}

/// The custom window background, if the recipe asks for one.
pub fn load_custom_background(b: &mut Builder) -> Result<Option<RgbaImage>> {
    let bg = b.recipe.background.clone();
    if bg.material != "custom" {
        return Ok(None);
    }
    let Some(path) = bg.image else { return Ok(None) };
    let img = crate::img::io::read_texture(Path::new(&path)).with_context(|| format!("can't open background image {path}"))?;
    let mut t = prepare(&img, TILE, &Prep::default());
    let k = bg.brightness.clamp(0.3, 2.0);
    for p in t.pixels_mut() {
        for i in 0..3 {
            p[i] = (p[i] as f32 * k).min(255.0) as u8;
        }
    }
    Ok(Some(t))
}

/// Main / mid / dark versions of a background (window, inner, dark panels).
pub fn background_variant(img: &RgbaImage, var: u8) -> RgbaImage {
    let k = [1.0, 0.8, 0.55][var as usize];
    let mut out = img.clone();
    for p in out.pixels_mut() {
        for i in 0..3 {
            p[i] = (p[i] as f32 * k) as u8;
        }
    }
    out
}
