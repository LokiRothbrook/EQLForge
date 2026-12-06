//! NeonNorrath painters (port of build.py). Everything is painted in the
//! purple design palette; the recipe's palette is applied when written.

use crate::color::{hsv, rgb_from_hsv};
use crate::img::canvas::{col, cola, rrect_mask, rrect_ring_mask, Canvas};
use crate::img::ops::{self, smoothstep, vgrad, Rgb};
use crate::paint::noise::{periodic_noise, splat, glint};
use image::{GrayImage, Rgba, RgbaImage};
use rand::{Rng, SeedableRng};
use rand_distr::{Distribution, Normal};

pub const VOID3: Rgb = (36, 17, 62);
pub const DEEP: Rgb = (62, 28, 110);
pub const NEON: Rgb = (168, 85, 255);
pub const NEON_LT: Rgb = (206, 150, 255);
pub const HOT: Rgb = (255, 70, 214);
pub const HOT_LT: Rgb = (255, 150, 236);
pub const WHITE: Rgb = (246, 236, 255);

const GMAP: [(f32, Rgb); 8] = [
    (0.00, (3, 1, 7)),
    (0.07, (10, 5, 19)),
    (0.16, (24, 11, 44)),
    (0.30, (52, 24, 98)),
    (0.48, (112, 56, 204)),
    (0.66, (170, 100, 255)),
    (0.84, (218, 176, 255)),
    (1.00, (250, 244, 255)),
];

fn gradient_map(l: f32) -> (f32, f32, f32) {
    let l = l.clamp(0.0, 1.0);
    for w in GMAP.windows(2) {
        let (x0, c0) = w[0];
        let (x1, c1) = w[1];
        if l <= x1 {
            let t = if x1 > x0 { (l - x0) / (x1 - x0) } else { 0.0 };
            let f = |a: u8, b: u8| a as f32 + (b as f32 - a as f32) * t;
            return (f(c0.0, c1.0), f(c0.1, c1.1), f(c0.2, c1.2));
        }
    }
    let c = GMAP[7].1;
    (c.0 as f32, c.1 as f32, c.2 as f32)
}

/// Chrome recolor: greys -> violet gradient map, gold/amber -> magenta-violet,
/// functional reds/greens/blues kept.
pub fn recolor(img: &mut RgbaImage) {
    for p in img.pixels_mut() {
        let (r, g, b) = (p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0);
        let (hd, s, v) = hsv(r, g, b);
        let lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
        let l = 0.55 * lum + 0.45 * v;
        let n = gradient_map(l);
        let neutral = (n.0 / 255.0, n.1 / 255.0, n.2 / 255.0);
        let wn = 1.0 - smoothstep(0.10, 0.30, s);
        let mut wg = smoothstep(30.0, 40.0, hd) * (1.0 - smoothstep(54.0, 62.0, hd)) * smoothstep(0.10, 0.26, s);
        wg *= 1.0 - wn;
        let gh = ((285.0 + (hd - 45.0) * 0.35) / 360.0).rem_euclid(1.0) * 360.0;
        let gs = (s * 0.9 + 0.22).clamp(0.0, 1.0);
        let gv = (v * 1.05).clamp(0.0, 1.0);
        let gold = rgb_from_hsv(gh, gs, gv);
        let keep = 1.0 - wn - wg;
        let o = |c: f32, nn: f32, gg: f32| ((c * keep + nn * wn + gg * wg) * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
        p[0] = o(r, neutral.0, gold.0);
        p[1] = o(g, neutral.1, gold.1);
        p[2] = o(b, neutral.2, gold.2);
    }
}

/// Rotate all hues into a narrow violet band, keeping value (spellbook art).
pub fn hue_shift(img: &mut RgbaImage, target: f32, spread: f32, sat_mul: f32) {
    for p in img.pixels_mut() {
        let (h, s, v) = hsv(p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0);
        let nh = ((target + (h / 360.0 - 0.09) * spread).rem_euclid(1.0)) * 360.0;
        let (r, g, b) = rgb_from_hsv(nh, (s * sat_mul).clamp(0.0, 1.0), v);
        p[0] = (r * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
        p[1] = (g * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
        p[2] = (b * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BtnState {
    Normal,
    Flyby,
    Pressed,
    PressedFlyby,
    Disabled,
}

/// Paste `layer` through `mask` onto a transparent image (PIL paste semantics).
fn masked_layer(layer: &RgbaImage, mask: &GrayImage) -> RgbaImage {
    let mut out = RgbaImage::new(layer.width(), layer.height());
    ops::paste_masked(&mut out, layer, mask);
    out
}

/// Neon glass button.
pub fn paint_button(w: u32, h: u32, state: BtnState) -> RgbaImage {
    use BtnState::*;
    let (top, bot, border, hilite, glow_amt) = match state {
        Normal => (VOID3, (18, 8, 33), (112, 58, 206), (84, 48, 150), 0.0),
        Flyby => ((58, 27, 102), (30, 13, 56), (206, 120, 255), (130, 80, 220), 0.55),
        Pressed => ((118, 30, 168), (58, 12, 98), HOT, (255, 120, 230), 0.45),
        PressedFlyby => ((146, 40, 196), (72, 16, 118), HOT_LT, (255, 170, 240), 0.7),
        Disabled => ((24, 19, 31), (15, 12, 20), (52, 42, 66), (38, 32, 48), 0.0),
    };
    let k = 4u32;
    let (ww, hh) = (w * k, h * k);
    let r = ((h / 6).min(3) * k) as f32;
    let bw = if w.min(h) >= 16 { (1.5 * k as f32).round().max(1.0) } else { k as f32 };
    let full = [0.0, 0.0, (ww - 1) as f32, (hh - 1) as f32];
    let mask = rrect_mask(ww, hh, full, r);
    let mut base = masked_layer(&vgrad(ww, hh, top, bot, 255), &mask);
    if glow_amt > 0.0 {
        let ring = rrect_ring_mask(ww, hh, full, r, bw * 2.0);
        let g = ops::glow(&ring, border, 3.0 * k as f32, glow_amt * 1.6);
        ops::over(&mut base, &masked_layer(&g, &mask));
    }
    // glossy top sheen
    let mut sh = RgbaImage::new(ww, hh);
    let half = hh / 2;
    let peak = if state != Disabled { 34.0 } else { 8.0 };
    for y in 0..half {
        let t = if half > 1 { 1.0 - y as f32 / (half - 1) as f32 } else { 1.0 };
        let a = (t * peak) as u8;
        for x in 0..ww {
            sh.put_pixel(x, y, Rgba([255, 255, 255, a]));
        }
    }
    ops::over(&mut base, &masked_layer(&sh, &mask));
    let mut c = Canvas::new(w, h, k);
    c.set_rgba(&base);
    c.rrect(full, r, None, Some(col(border)), bw);
    let y = bw + (k / 2) as f32;
    c.line(&[(r, y), (ww as f32 - r, y)], cola(hilite, 150), ((k / 2) as f32).max(1.0), false);
    c.finish()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Glyph {
    Close,
    Minimize,
    Maximize,
}

/// Small title-bar buttons (close / minimize / maximize).
pub fn paint_glyph_btn(w: u32, h: u32, glyph: Glyph, state: BtnState) -> RgbaImage {
    use BtnState::*;
    let colr = match state {
        Normal => NEON_LT,
        Flyby => HOT_LT,
        Pressed | PressedFlyby => WHITE,
        Disabled => (70, 58, 90),
    };
    let bg: Option<[u8; 4]> = match state {
        Flyby => Some([255, 70, 214, 60]),
        Pressed | PressedFlyby => Some([255, 70, 214, 170]),
        _ => None,
    };
    let k = 4.0;
    let mut c = Canvas::new(w, h, 4);
    let (ww, hh) = ((w * 4) as f32, (h * 4) as f32);
    if let Some(b) = bg {
        c.rrect([0.0, 0.0, ww - 1.0, hh - 1.0], 2.0 * k, Some(b), None, 1.0);
    }
    let p = 3.2 * k;
    let lw = (1.4f32 * k).round();
    match glyph {
        Glyph::Close => {
            c.line(&[(p, p), (ww - p, hh - p)], col(colr), lw, false);
            c.line(&[(p, hh - p), (ww - p, p)], col(colr), lw, false);
        }
        Glyph::Minimize => c.line(&[(p, hh - p - k), (ww - p, hh - p - k)], col(colr), lw, false),
        Glyph::Maximize => c.rect([p, p, ww - p, hh - p], None, Some(col(colr)), lw),
    }
    c.finish()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

/// Scrollbar arrow buttons.
pub fn paint_chevron_btn(w: u32, h: u32, dir: Dir, state: BtnState) -> RgbaImage {
    use BtnState::*;
    let fill = match state {
        Normal => (24, 11, 44),
        Flyby => (46, 20, 84),
        Pressed | PressedFlyby => (104, 30, 156),
        Disabled => (16, 12, 22),
    };
    let border = match state {
        Normal => (82, 40, 148),
        Flyby => (190, 110, 255),
        Pressed | PressedFlyby => HOT,
        Disabled => (40, 32, 52),
    };
    let colr = match state {
        Normal => NEON,
        Flyby => NEON_LT,
        Pressed | PressedFlyby => WHITE,
        Disabled => (64, 52, 82),
    };
    let k = 4.0;
    let mut c = Canvas::new(w, h, 4);
    let (ww, hh) = ((w * 4) as f32, (h * 4) as f32);
    c.rrect([k, k, ww - k - 1.0, hh - k - 1.0], 2.0 * k, Some(col(fill)), Some(col(border)), k);
    let (cx, cy) = (ww / 2.0, hh / 2.0);
    let s = ww.min(hh) * 0.22;
    let pts = match dir {
        Dir::Up => vec![(cx - s, cy + s * 0.5), (cx, cy - s * 0.6), (cx + s, cy + s * 0.5)],
        Dir::Down => vec![(cx - s, cy - s * 0.5), (cx, cy + s * 0.6), (cx + s, cy - s * 0.5)],
        Dir::Left => vec![(cx + s * 0.5, cy - s), (cx - s * 0.6, cy), (cx + s * 0.5, cy + s)],
        Dir::Right => vec![(cx - s * 0.5, cy - s), (cx + s * 0.6, cy), (cx - s * 0.5, cy + s)],
    };
    c.line(&pts, col(colr), (1.5f32 * k).round(), true);
    c.finish()
}

/// A full neon pill scrollbar thumb; the caller slices it.
pub fn paint_thumb(length: u32, thick: u32, vertical: bool) -> RgbaImage {
    let (w, h) = if vertical { (thick, length) } else { (length, thick) };
    let k = 4.0;
    let (ww, hh) = ((w * 4) as f32, (h * 4) as f32);
    let bx = if vertical { [3.0 * k, k, ww - 3.0 * k - 1.0, hh - k - 1.0] } else { [k, 3.0 * k, ww - k - 1.0, hh - 3.0 * k - 1.0] };
    let rr = ((bx[2] - bx[0]).min(bx[3] - bx[1]) / 2.0).floor();
    let mut c = Canvas::new(w, h, 4);
    let m = rrect_mask(w * 4, h * 4, bx, rr);
    c.composite(&ops::glow(&m, NEON, 1.5 * k, 1.0));
    c.rrect(bx, rr, Some(col(NEON)), None, 1.0);
    let core = if vertical {
        [ww / 2.0 - k * 0.6, bx[1] + rr * 0.6, ww / 2.0 + k * 0.6, bx[3] - rr * 0.6]
    } else {
        [bx[0] + rr * 0.6, hh / 2.0 - k * 0.6, bx[2] - rr * 0.6, hh / 2.0 + k * 0.6]
    };
    c.rrect(core, k, Some(col(NEON_LT)), None, 1.0);
    c.finish()
}

static BG_CACHE: once_cell::sync::Lazy<std::sync::Mutex<Vec<((usize, u8, u64, u32), RgbaImage)>>> =
    once_cell::sync::Lazy::new(|| std::sync::Mutex::new(Vec::new()));

/// Seamless nebula-galaxy tile. `variant`: 0 main, 1 mid, 2 dark. Cached.
pub fn paint_background(n: usize, variant: u8, seed: u64, brightness: f32) -> RgbaImage {
    let key = (n, variant, seed, brightness.to_bits());
    if let Some((_, img)) = BG_CACHE.lock().unwrap().iter().find(|(k, _)| *k == key) {
        return img.clone();
    }
    let img = paint_background_uncached(n, variant, seed, brightness);
    let mut c = BG_CACHE.lock().unwrap();
    c.push((key, img.clone()));
    if c.len() > 9 {
        c.remove(0);
    }
    img
}

fn paint_background_uncached(n: usize, variant: u8, seed: u64, brightness: f32) -> RgbaImage {
    let amt = [1.0, 0.8, 0.55][variant as usize];
    let star_amt = [1.0, 0.7, 0.4][variant as usize];
    let s = seed;
    let mask: Vec<f32> = periodic_noise(n, 2.2, s ^ 5).iter().map(|&v| smoothstep(0.30, 0.78, v)).collect();
    let c1 = periodic_noise(n, 1.9, s ^ 11);
    let c2 = periodic_noise(n, 2.1, s ^ 22);
    let c3 = periodic_noise(n, 2.3, s ^ 33);
    let lanes: Vec<f32> = periodic_noise(n, 1.5, s ^ 44).iter().map(|&v| 1.0 - (2.0 * v - 1.0).abs()).collect();
    let fine = periodic_noise(n, 1.0, s ^ 55);
    let wisp: Vec<f32> = periodic_noise(n, 1.6, s ^ 66).iter().map(|&v| smoothstep(0.58, 0.9, v)).collect();
    let mut img = vec![[5.0f32, 3.0, 11.0]; n * n];
    for i in 0..n * n {
        let m = mask[i];
        let v1 = smoothstep(0.40, 0.85, c1[i]);
        let v2 = smoothstep(0.55, 0.92, c2[i]);
        let v3 = smoothstep(0.55, 0.90, c3[i]);
        let mut cl = [
            v1 * 46.0 + v2 * 62.0 + v3 * 10.0,
            v1 * 16.0 + v2 * 8.0 + v3 * 18.0,
            v1 * 86.0 + v2 * 52.0 + v3 * 58.0,
        ];
        let f = (0.35 + 0.65 * m) * (0.85 + 0.3 * fine[i]) * (1.0 - 0.55 * lanes[i].powi(6));
        let core = smoothstep(0.42, 0.62, c1[i] * c2[i]) * m;
        let wf = wisp[i] * (0.3 + 0.7 * m);
        for (ch, (cv, wv)) in [(40.0, 34.0), (22.0, 12.0), (58.0, 48.0)].iter().enumerate() {
            cl[ch] = cl[ch] * f + core * cv + wf * wv;
            img[i][ch] += cl[ch] * amt * brightness;
        }
    }
    // starfield (wrap-around splats so the tile stays seamless)
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let mut stars = vec![[0f32; 3]; n * n];
    let palette: [Rgb; 4] = [(220, 210, 255), (255, 200, 240), (190, 215, 255), (235, 225, 255)];
    let kk = (n as f32 / 512.0).powi(2);
    let nf = n as f32;
    for _ in 0..(150.0 * star_amt * kk) as usize {
        let (x, y, sg, c, pk) = (rng.gen_range(0.0..nf), rng.gen_range(0.0..nf), rng.gen_range(0.45..0.7), palette[rng.gen_range(0..4)], rng.gen_range(0.18..0.45));
        splat(&mut stars, n, x, y, sg, c, pk);
    }
    for _ in 0..(22.0 * star_amt * kk) as usize {
        let (x, y, sg, c, pk) = (rng.gen_range(0.0..nf), rng.gen_range(0.0..nf), rng.gen_range(0.8..1.2), palette[rng.gen_range(0..4)], rng.gen_range(0.35..0.6));
        splat(&mut stars, n, x, y, sg, c, pk);
    }
    for _ in 0..((4.0 * star_amt * kk) as usize).max(1) {
        let (x, y) = (rng.gen_range(0.0..nf), rng.gen_range(0.0..nf));
        let c = palette[rng.gen_range(0..4)];
        splat(&mut stars, n, x, y, 1.1, c, 0.85);
        splat(&mut stars, n, x, y, 3.5, c, 0.10);
        let len = rng.gen_range(5..9);
        glint(&mut stars, n, x, y, len, c, 0.55);
    }
    let normal = Normal::new(0.0f32, 1.0).unwrap();
    let mut out = RgbaImage::new(n as u32, n as u32);
    for (i, p) in out.pixels_mut().enumerate() {
        let jitter = normal.sample(&mut rng);
        let px = |ch: usize| (img[i][ch] + stars[i][ch] + jitter).clamp(0.0, 255.0) as u8;
        *p = Rgba([px(0), px(1), px(2), 255]);
    }
    out
}

/// White/grey glossy fill — the game multiplies it by the gauge tint.
pub fn paint_gauge_fill(w: u32, h: u32) -> RgbaImage {
    let hf = h as f32;
    let xs = [0.0, 1.0, 2.0, hf * 0.5, hf - 2.0, hf - 1.0];
    let ys = [255.0, 255.0, 236.0, 222.0, 168.0, 128.0];
    let mut out = RgbaImage::new(w, h);
    for y in 0..h {
        let v = interp(y as f32, &xs, &ys) as u8;
        for x in 0..w {
            out.put_pixel(x, y, Rgba([v, v, v, 255]));
        }
    }
    let mut x = 9;
    while x < w {
        for y in 1..h.saturating_sub(1) {
            let p = out.get_pixel_mut(x, y);
            for c in 0..3 {
                p[c] = (p[c] as f32 * 0.82) as u8;
            }
        }
        x += 10;
    }
    out
}

pub fn paint_gauge_bg(w: u32, h: u32, dark: bool) -> RgbaImage {
    let (top, bot) = if dark { ((6, 3, 11), (14, 7, 26)) } else { ((12, 6, 22), (24, 11, 42)) };
    let mut out = vgrad(w, h, top, bot, 255);
    let edge = if dark { (46, 22, 82) } else { (78, 38, 138) };
    for x in 0..w {
        set_rgb(&mut out, x, 0, edge);
        set_rgb(&mut out, x, h - 1, edge);
    }
    for y in 0..h {
        set_rgb(&mut out, 0, y, edge);
        set_rgb(&mut out, w - 1, y, edge);
    }
    let mut x = 9;
    while x < w.saturating_sub(1) {
        for y in 1..h.saturating_sub(1) {
            let p = out.get_pixel_mut(x, y);
            for c in 0..3 {
                p[c] = (p[c] as u32 + 8).min(255) as u8;
            }
        }
        x += 10;
    }
    out
}

pub fn set_rgb(img: &mut RgbaImage, x: u32, y: u32, c: Rgb) {
    let p = img.get_pixel_mut(x, y);
    p[0] = c.0;
    p[1] = c.1;
    p[2] = c.2;
}

/// numpy.interp
pub fn interp(x: f32, xs: &[f32], ys: &[f32]) -> f32 {
    if x <= xs[0] {
        return ys[0];
    }
    for i in 1..xs.len() {
        if x <= xs[i] {
            let t = if xs[i] > xs[i - 1] { (x - xs[i - 1]) / (xs[i] - xs[i - 1]) } else { 1.0 };
            return ys[i - 1] + (ys[i] - ys[i - 1]) * t;
        }
    }
    *ys.last().unwrap()
}
