//! Heraldry trim: shaded metal title bars with a scrollwork panel and a
//! set gem, ported from the Heraldry skin's art.py (`title_band`, `gem`,
//! `metal_rgb`, `filigree_mask`). Everything is painted from height maps
//! lit from the top left at 4x and box-filtered down.

use crate::img::canvas::Canvas;
use crate::img::ops::{self, Rgb};
use image::RgbaImage;

pub type C3 = [f32; 3];
/// Trim metal tones: dark, mid, light, highlight.
pub type Metal = [C3; 4];

/// The twelve trim metals (id, label, tones).
pub const METALS: [(&str, &str, [Rgb; 4]); 12] = [
    ("gold", "Gold", [(52, 30, 8), (150, 100, 32), (226, 182, 92), (255, 242, 196)]),
    ("silver", "Silver", [(38, 42, 50), (128, 136, 148), (200, 208, 220), (250, 252, 255)]),
    ("steel", "Steel", [(28, 31, 36), (96, 104, 114), (168, 176, 188), (236, 240, 246)]),
    ("bronze", "Bronze", [(44, 24, 10), (128, 78, 38), (200, 140, 78), (250, 216, 170)]),
    ("copper", "Copper", [(48, 18, 8), (150, 70, 38), (216, 126, 80), (255, 204, 172)]),
    ("brass", "Brass", [(48, 38, 12), (140, 114, 48), (212, 186, 100), (252, 242, 192)]),
    ("darkiron", "Dark iron", [(12, 11, 13), (56, 54, 60), (108, 106, 114), (190, 188, 198)]),
    ("bone", "Bone", [(46, 38, 28), (148, 134, 108), (212, 202, 178), (252, 248, 234)]),
    ("rust", "Rust", [(38, 16, 8), (108, 56, 28), (170, 100, 58), (232, 182, 140)]),
    ("verdigris", "Verdigris", [(18, 38, 32), (66, 118, 98), (128, 180, 150), (212, 242, 222)]),
    ("gunmetal", "Gunmetal", [(20, 22, 26), (70, 76, 86), (128, 136, 148), (210, 216, 228)]),
    ("moonsilver", "Moonsilver", [(34, 28, 48), (118, 108, 150), (190, 180, 222), (246, 240, 255)]),
];

/// The metal each Heraldry class used.
pub fn class_metal(class: &str) -> Option<&'static str> {
    let m = [
        ("warrior", "steel"), ("cleric", "gold"), ("paladin", "silver"), ("ranger", "bronze"),
        ("shadowknight", "darkiron"), ("druid", "verdigris"), ("monk", "brass"), ("bard", "gold"),
        ("rogue", "gunmetal"), ("shaman", "bone"), ("necromancer", "bone"), ("wizard", "silver"),
        ("magician", "copper"), ("enchanter", "moonsilver"), ("beastlord", "bone"), ("berserker", "rust"),
    ];
    m.iter().find(|(k, _)| *k == class).map(|(_, v)| *v)
}

pub fn metal(id: &str) -> Metal {
    let t = METALS.iter().find(|m| m.0 == id).unwrap_or(&METALS[0]).2;
    t.map(|c| [c.0 as f32, c.1 as f32, c.2 as f32])
}

/// A metal made from any color: four tones in that hue, lit like the named
/// metals. Saturation is held down so a bright color still reads as tinted
/// metal instead of painted plastic; dark colors give a darker metal.
pub fn metal_from(c: Rgb) -> Metal {
    use crate::color::{hsv, rgb_from_hsv};
    let (h, s, v) = hsv(c.0 as f32 / 255.0, c.1 as f32 / 255.0, c.2 as f32 / 255.0);
    // warm golds and coppers can carry more color than other hues
    let warm = (20.0..=55.0).contains(&h);
    let s = s.min(if warm { 0.8 } else { 0.5 });
    let k = (v / 0.85).clamp(0.5, 1.0);
    let tone = |dh: f32, ds: f32, v: f32| {
        let (r, g, b) = rgb_from_hsv(h + dh, (s * ds).min(1.0), v.min(1.0));
        [r * 255.0, g * 255.0, b * 255.0]
    };
    // shaped on the gold and silver ramps above; the highlight stays bright
    // even on dark metals so the shine still shows
    [tone(-8.0, 1.05, 0.2 * k), tone(-3.0, 1.0, 0.58 * k), tone(2.0, 0.72, 0.87 * k), tone(8.0, 0.28, k.max(0.8))]
}

pub(crate) fn light() -> ([f32; 3], [f32; 3]) {
    let n = |v: [f32; 3]| {
        let m = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        [v[0] / m, v[1] / m, v[2] / m]
    };
    let l = n([-0.55, -0.68, 0.72]);
    (l, n([l[0], l[1], l[2] + 1.0]))
}

/// Lambert + specular from a height map (edges like numpy.gradient).
fn shade(h: &[f32], w: usize, hh: usize, strength: f32) -> (Vec<f32>, Vec<f32>) {
    let (l, hv) = light();
    let mut diff = vec![0f32; w * hh];
    let mut spec = vec![0f32; w * hh];
    let at = |x: usize, y: usize| h[y * w + x];
    for y in 0..hh {
        for x in 0..w {
            let gx = if w < 2 {
                0.0
            } else if x == 0 {
                at(1, y) - at(0, y)
            } else if x == w - 1 {
                at(x, y) - at(x - 1, y)
            } else {
                (at(x + 1, y) - at(x - 1, y)) * 0.5
            } * strength;
            let gy = if hh < 2 {
                0.0
            } else if y == 0 {
                at(x, 1) - at(x, 0)
            } else if y == hh - 1 {
                at(x, y) - at(x, y - 1)
            } else {
                (at(x, y + 1) - at(x, y - 1)) * 0.5
            } * strength;
            let inv = 1.0 / (gx * gx + gy * gy + 1.0).sqrt();
            let (nx, ny, nz) = (-gx * inv, -gy * inv, inv);
            diff[y * w + x] = (nx * l[0] + ny * l[1] + nz * l[2]).max(0.0) / l[2];
            spec[y * w + x] = (nx * hv[0] + ny * hv[1] + nz * hv[2]).clamp(0.0, 1.0);
        }
    }
    (diff, spec)
}

pub(crate) fn mixc(a: C3, b: C3, t: f32) -> C3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// Shaded metal color: diff (1 = flat) through dark..mid..light..highlight.
pub(crate) fn metal_rgb(diff: f32, spec: f32, m: &Metal) -> C3 {
    let [dk, md, lt, hi] = *m;
    let u = (diff / 1.45).clamp(0.0, 1.0);
    let base = if u < 0.42 {
        mixc(dk, md, u / 0.42)
    } else if u < 0.74 {
        mixc(md, lt, (u - 0.42) / 0.32)
    } else {
        mixc(lt, hi, (u - 0.74) / 0.26)
    };
    let s = 0.55 * spec.powi(24);
    [base[0] + hi[0] * s, base[1] + hi[1] * s, base[2] + hi[2] * s]
}

fn smooth(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Straight-alpha float RGBA (0..255) at k x size -> final image (BOX, premultiplied).
pub(crate) fn down(buf: &[[f32; 4]], bw: usize, bh: usize, k: usize) -> RgbaImage {
    let mut pm = Vec::with_capacity(bw * bh * 4);
    for p in buf {
        let a = (p[3] + 0.5).clamp(0.0, 255.0).floor() / 255.0;
        for c in &p[..3] {
            pm.push((c + 0.5).clamp(0.0, 255.0).floor() / 255.0 * a);
        }
        pm.push(a);
    }
    ops::box_down_premul(&pm, bw, bh, k)
}

/// A shape mask (0..1 at k x the final size) as raised metal with a dark
/// outline around it: the Heraldry cursors.
pub fn metal_shape(mask: &[f32], w: u32, h: u32, k: usize, m: &Metal) -> RgbaImage {
    let (bw, bh) = (w as usize * k, h as usize * k);
    let kf = k as f32;
    let hg = ops::blur_plane(mask, bw, bh, kf * 0.6, false);
    let (diff, spec) = shade(&hg, bw, bh, 3.0);
    // outline: the mask grown by about one final pixel
    let grown = ops::blur_plane(mask, bw, bh, kf * 0.9, false);
    let out: Vec<[f32; 4]> = (0..bw * bh)
        .map(|i| {
            let ol = (grown[i] * 4.0).clamp(0.0, 1.0);
            if mask[i] > 0.5 {
                let c = metal_rgb(diff[i], spec[i], m);
                [c[0], c[1], c[2], 255.0]
            } else {
                [8.0, 6.0, 5.0, ol.max(mask[i]) * 255.0]
            }
        })
        .collect();
    down(&out, bw, bh, k)
}

/// A round cabochon (optionally in a metal bezel), size x size.
pub fn gem(size: u32, color: C3, glow: f32, m: &Metal, bezel: bool) -> RgbaImage {
    let k = 4usize;
    let s = size as usize * k;
    let c = s as f32 / 2.0 - 0.5;
    let rg = if bezel { 0.70 } else { 0.96 };
    let mut r = vec![0f32; s * s];
    for y in 0..s {
        for x in 0..s {
            r[y * s + x] = ((x as f32 - c).powi(2) + (y as f32 - c).powi(2)).sqrt() / (s as f32 / 2.0);
        }
    }
    let mut out = vec![[0f32; 4]; s * s];
    if bezel {
        let prof: Vec<f32> = r.iter().map(|&r| (1.0 - ((r - (rg + 0.98) / 2.0) / ((0.98 - rg) / 2.0)).abs()).clamp(0.0, 1.0).powf(0.6) * 3.0).collect();
        let (diff, spec) = shade(&prof, s, s, 3.0);
        for i in 0..s * s {
            if r[i] <= 0.98 && r[i] > rg - 0.02 {
                let m3 = metal_rgb(diff[i], spec[i], m);
                out[i] = [m3[0], m3[1], m3[2], 255.0];
            }
        }
    }
    let dome: Vec<f32> = r.iter().map(|&r| { let rr = r / rg; (1.0 - rr * rr).clamp(0.0, 1.0).sqrt() * s as f32 * 0.25 }).collect();
    let (diff, spec) = shade(&dome, s, s, 1.0);
    let deep = [color[0] * 0.28, color[1] * 0.28, color[2] * 0.28];
    for y in 0..s {
        for x in 0..s {
            let i = y * s + x;
            if r[i] > rg {
                continue;
            }
            let rr = r[i] / rg;
            let t = (0.25 + 0.75 * diff[i] * 0.8).clamp(0.0, 1.25);
            let mut body = mixc(deep, color, t).map(|v| v * glow);
            let (fx, fy) = (x as f32, y as f32);
            let inner = (-(((fx - c - s as f32 * 0.16) / (s as f32 * 0.22)).powi(2) + ((fy - c - s as f32 * 0.18) / (s as f32 * 0.22)).powi(2))).exp();
            let sp = 255.0 * 0.9 * spec[i].powi(40);
            let edge = smooth(0.80, 1.0, rr);
            for ch in 0..3 {
                body[ch] = (body[ch] + color[ch] * 0.55 * inner * glow + sp) * (1.0 - 0.45 * edge);
            }
            out[i] = [body[0], body[1], body[2], 255.0];
        }
    }
    down(&out, s, s, k)
}

/// Engraved scrollwork (0..1) at full resolution: a wavy stem with curls
/// and leaves, repeating every `period` px (1x px).
fn filigree_mask(bw: usize, bh: usize, period: usize, k: usize) -> Vec<f32> {
    let mut cv = Canvas::new(bw as u32, bh as u32, 1);
    cv.rect([0.0, 0.0, bw as f32 - 1.0, bh as f32 - 1.0], Some([0, 0, 0, 255]), None, 1.0);
    let p = (period * k) as f32;
    let (w, h) = (bw as f32, bh as f32);
    let cy = h / 2.0;
    let amp = h * 0.22;
    let lw = ((k as f32 * 0.9) as u32).max(1) as f32;
    let step = (k / 2).max(1) as f32;
    let mut pts = vec![];
    let mut x = -p;
    while x < w + p {
        pts.push((x, cy + amp * (std::f32::consts::TAU * x / p).sin()));
        x += step;
    }
    cv.line(&pts, [255, 255, 255, 255], lw, false);
    let half = p / 2.0;
    let mut i = -2i32;
    loop {
        let x0 = i as f32 * half;
        if x0 >= w + p {
            break;
        }
        let up = i.rem_euclid(2) == 0;
        let sx = x0 + p / 4.0;
        let sy = cy + if up { -amp } else { amp } * 0.9;
        let spts: Vec<(f32, f32)> = (0..30)
            .map(|j| {
                let t = j as f32 / 29.0;
                let a = t * 2.6 * std::f32::consts::PI;
                let rr = h * 0.30 * (1.0 - t * 0.75);
                (sx + rr * a.cos() * 0.9, sy + if up { -1.0 } else { 1.0 } * rr * a.sin() * 0.6)
            })
            .collect();
        cv.line(&spts, [230, 230, 230, 255], lw, false);
        let lx = x0 + p * 0.5;
        let ly = cy + amp * (std::f32::consts::TAU * lx / p).sin();
        let lr = h * 0.08;
        cv.ellipse([lx - lr, ly - lr, lx + lr, ly + lr], Some([255, 255, 255, 255]), None, 1.0);
        i += 1;
    }
    cv.to_rgba().pixels().map(|q| q[0] as f32 / 255.0).collect()
}

#[derive(Clone, Copy, PartialEq)]
pub enum Cap {
    Middle,
    Left,
    Right,
}

/// What a title bar is painted with.
pub struct TitleStyle<'a> {
    pub metal: Metal,
    pub gem: C3,
    /// A dark piece of the window material, at least w x 16 (straight RGB).
    pub panel: &'a RgbaImage,
}

/// Title bar: metal rims top and bottom, a dark inset panel with metal
/// scrollwork inlay. The game draws its minimize button over the left end and
/// its help and close buttons over the right end, so the end pieces are plain:
/// the rims and the panel run straight to the window's edge (no gem, no stud).
pub fn title_band(w: u32, cap: Cap, st: &TitleStyle) -> RgbaImage {
    let (h, k) = (16u32, 4usize);
    let (bw, bh) = (w as usize * k, h as usize * k);
    const PY: [f32; 10] = [0.0, 0.7, 1.6, 2.6, 3.0, 12.2, 12.8, 13.8, 14.8, 16.0];
    const PH: [f32; 10] = [0.15, 0.85, 1.0, 0.55, 0.0, 0.0, 0.55, 1.0, 0.8, 0.15];
    let interp = |y: f32| {
        if y <= PY[0] {
            return PH[0];
        }
        for i in 1..PY.len() {
            if y <= PY[i] {
                let t = (y - PY[i - 1]) / (PY[i] - PY[i - 1]);
                return PH[i - 1] + (PH[i] - PH[i - 1]) * t;
            }
        }
        PH[PH.len() - 1]
    };
    let kf = k as f32;
    let fil = if cap == Cap::Middle { filigree_mask(bw, bh, 64, k) } else { vec![0.0; bw * bh] };
    let mut hgt = vec![0f32; bw * bh];
    let mut filv = vec![0f32; bw * bh];
    for y in 0..bh {
        let ys = (y as f32 + 0.5) / kf;
        for x in 0..bw {
            let i = y * bw + x;
            let mut v = interp(ys) * kf * 1.6;
            if cap == Cap::Middle {
                let f = if ys > 4.0 && ys < 11.4 { fil[i] } else { 0.0 };
                filv[i] = f;
                v += f * kf * 0.35;
            }
            hgt[i] = v;
        }
    }
    let (diff, spec) = shade(&hgt, bw, bh, 1.0);
    let pan_big = image::imageops::resize(st.panel, bw as u32, bh as u32, image::imageops::FilterType::Triangle);
    let mut out = vec![[0f32; 4]; bw * bh];
    for y in 0..bh {
        let ys = (y as f32 + 0.5) / kf;
        let panel = ys > 3.0 && ys < 12.2;
        let shadow_top = (-((ys - 3.0) / 1.2).powi(2)).exp();
        let hair = (-((ys - 11.6) / 0.35).powi(2)).exp() * 0.35;
        for x in 0..bw {
            let i = y * bw + x;
            let rgb = if panel {
                let q = pan_big.get_pixel(x as u32, y as u32);
                let lit = (0.75 + 0.25 * diff[i].clamp(0.0, 1.3)) * (1.0 - 0.5 * shadow_top);
                let mut p = [q[0] as f32 * lit, q[1] as f32 * lit, q[2] as f32 * lit];
                let inlay = metal_rgb(diff[i] * 0.9, spec[i], &st.metal).map(|v| v * 0.62);
                let f = filv[i];
                for c in 0..3 {
                    p[c] = p[c] * (1.0 - f) + inlay[c] * f;
                    p[c] = p[c] * (1.0 - hair) + st.gem[c] * hair;
                }
                p
            } else {
                metal_rgb(diff[i], spec[i], &st.metal)
            };
            out[i] = [rgb[0], rgb[1], rgb[2], 255.0];
        }
    }
    down(&out, bw, bh, k)
}

// ------------------------------------------------------------ widgets

/// Colors for Heraldry trim: the metal, the gem and the window material
/// (a 1024 tile at reading brightness) that faces are cut from.
pub struct Trim {
    pub metal: Metal,
    pub gem: C3,
    pub tile: RgbaImage,
}

impl Trim {
    /// A w x h piece of the material at (x0, y0), wrapping, times `bright`.
    pub fn patch(&self, x0: u32, y0: u32, w: u32, h: u32, bright: f32) -> RgbaImage {
        let (tw, th) = self.tile.dimensions();
        RgbaImage::from_fn(w, h, |x, y| {
            let p = self.tile.get_pixel((x + x0) % tw, (y + y0) % th);
            let u = |v: u8| (v as f32 * bright + 0.5).clamp(0.0, 255.0) as u8;
            image::Rgba([u(p[0]), u(p[1]), u(p[2]), 255])
        })
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum St {
    Normal,
    Flyby,
    Pressed,
    PFlyby,
    Disabled,
}

impl St {
    fn pressed(self) -> bool {
        matches!(self, St::Pressed | St::PFlyby)
    }
    fn hover(self) -> bool {
        matches!(self, St::Flyby | St::PFlyby)
    }
}

fn metal_rgb_s(diff: f32, spec: f32, m: &Metal, shine: i32, amt: f32) -> C3 {
    let mut c = metal_rgb(diff, spec, m);
    // metal_rgb adds 0.55 * spec^24; swap in this shine
    let hi = m[3];
    let d = amt * spec.powi(shine) - 0.55 * spec.powi(24);
    for i in 0..3 {
        c[i] += hi[i] * d;
    }
    c
}

fn scale_metal(m: &Metal, f: f32) -> Metal {
    m.map(|c| c.map(|v| (v * f).round().clamp(0.0, 255.0)))
}

pub fn lift(c: C3, amt: f32) -> C3 {
    c.map(|v| v + (255.0 - v) * amt)
}

fn lum(c: C3) -> f32 {
    c[0] * 0.2126 + c[1] * 0.7152 + c[2] * 0.0722
}

/// Distance from the edge inside a mask, by repeated 3x3 erosion.
fn dist_inside(mask: &[f32], w: usize, h: usize, maxd: usize) -> Vec<f32> {
    let mut cur: Vec<bool> = mask.iter().map(|v| *v > 0.5).collect();
    let mut d = vec![0f32; w * h];
    for _ in 0..maxd {
        for i in 0..w * h {
            if cur[i] {
                d[i] += 1.0;
            }
        }
        let mut next = vec![false; w * h];
        for y in 0..h {
            for x in 0..w {
                let mut all = true;
                'n: for dy in -1i64..=1 {
                    for dx in -1i64..=1 {
                        let xx = (x as i64 + dx).clamp(0, w as i64 - 1) as usize;
                        let yy = (y as i64 + dy).clamp(0, h as i64 - 1) as usize;
                        if !cur[yy * w + xx] {
                            all = false;
                            break 'n;
                        }
                    }
                }
                next[y * w + x] = all;
            }
        }
        cur = next;
    }
    d
}

/// Metal-rimmed plate (buttons, menu crests). `face` is w x h.
#[allow(clippy::too_many_arguments)]
pub fn bezel_plate(w: u32, h: u32, state: St, radius: f32, bezel: f32, face: &RgbaImage, t: &Trim) -> RgbaImage {
    let k = 4usize;
    let (bw, bh) = (w as usize * k, h as usize * k);
    let kf = k as f32;
    let m: Vec<f32> = crate::img::canvas::rrect_mask(bw as u32, bh as u32, [0.0, 0.0, bw as f32 - 1.0, bh as f32 - 1.0], radius * kf)
        .pixels()
        .map(|p| p[0] as f32 / 255.0)
        .collect();
    let dist: Vec<f32> = dist_inside(&m, bw, bh, (bezel * kf + 2.0) as usize).iter().map(|d| d / kf).collect();
    let pressed = state.pressed();
    let mut hgt = vec![0f32; bw * bh];
    let mut rrv = vec![0f32; bw * bh];
    for y in 0..bh {
        let ys = (y as f32 + 0.5) / bh as f32;
        for x in 0..bw {
            let xs = (x as f32 + 0.5) / bw as f32;
            let i = y * bw + x;
            let rr = (dist[i] / bezel).clamp(0.0, 1.0);
            rrv[i] = rr;
            let rim = interp(rr, &[0.0, 0.35, 0.7, 1.0], &[0.2, 1.0, 0.7, 0.0]);
            let pillow = (1.0 - ((xs - 0.5) * 2.0).powi(4)) * (1.0 - ((ys - 0.5) * 2.0).powi(4));
            let face_h = if rr >= 1.0 { (if pressed { -0.25 } else { 0.25 }) * pillow } else { 0.0 };
            hgt[i] = (rim + face_h) * kf * 1.4;
        }
    }
    let (diff, spec) = shade(&hgt, bw, bh, 1.0);
    let metal = if state == St::Disabled { scale_metal(&t.metal, 0.55) } else { t.metal };
    let fbig = image::imageops::resize(face, bw as u32, bh as u32, image::imageops::FilterType::Triangle);
    let glow_w = if w.min(h) > 14 { 1.6 } else { 1.0 };
    let mut out = vec![[0f32; 4]; bw * bh];
    for i in 0..bw * bh {
        let rgb = if rrv[i] >= 1.0 {
            let q = fbig.as_raw();
            let lit = 0.78 + 0.3 * diff[i].clamp(0.0, 1.4);
            let mut fc = [q[i * 4] as f32 * lit, q[i * 4 + 1] as f32 * lit, q[i * 4 + 2] as f32 * lit];
            if state.hover() {
                let eg = (-(dist[i] - bezel).max(0.0) / glow_w).exp();
                fc = [0, 1, 2].map(|c| fc[c] * 1.25 + t.gem[c] * eg * 0.55);
            }
            if pressed {
                fc = [0, 1, 2].map(|c| fc[c] * 0.75 + t.gem[c] * 0.16);
            }
            if state == St::Disabled {
                let g = lum(fc);
                fc = fc.map(|v| g * 0.5 + v * 0.15);
            }
            fc
        } else {
            metal_rgb(diff[i], spec[i], &metal)
        };
        out[i] = [rgb[0], rgb[1], rgb[2], m[i] * 255.0];
    }
    down(&out, bw, bh, k)
}

pub(crate) fn interp(x: f32, xs: &[f32], ys: &[f32]) -> f32 {
    if x <= xs[0] {
        return ys[0];
    }
    for i in 1..xs.len() {
        if x <= xs[i] {
            let t = (x - xs[i - 1]) / (xs[i] - xs[i - 1]);
            return ys[i - 1] + (ys[i] - ys[i - 1]) * t;
        }
    }
    ys[ys.len() - 1]
}

/// How a glyph is drawn: raised metal, or a lit color with optional glow.
pub enum Ink {
    Metal,
    Color(C3, Option<C3>),
}

/// A glyph mask (0..1, at 4x) as inlaid metal or gem, with a drop shadow.
pub fn glyph_layer(w: u32, h: u32, mask: &[f32], ink: Ink, t: &Trim) -> RgbaImage {
    let k = 4usize;
    let (bw, bh) = (w as usize * k, h as usize * k);
    let kf = k as f32;
    let (rgb, glow): (Vec<C3>, Option<C3>) = match ink {
        Ink::Metal => {
            let hg = ops::blur_plane(mask, bw, bh, kf * 0.5, false);
            let (diff, spec) = shade(&hg, bw, bh, 2.5);
            ((0..bw * bh).map(|i| metal_rgb_s(diff[i], spec[i], &t.metal, 20, 0.5)).collect(), None)
        }
        Ink::Color(c, g) => {
            let hl = ops::blur_plane(mask, bw, bh, kf * 0.6, false);
            let (diff, spec) = shade(&hl, bw, bh, 3.0);
            ((0..bw * bh).map(|i| { let s = 180.0 * spec[i].powi(30); c.map(|v| v * (0.7 + 0.35 * diff[i]) + s) }).collect(), g)
        }
    };
    let mut out = vec![[0f32; 4]; bw * bh];
    for y in 0..bh {
        for x in 0..bw {
            let i = y * bw + x;
            let sh = if x >= k && y >= k { mask[(y - k) * bw + x - k] } else { 0.0 };
            let a = mask[i].max(sh * 0.6);
            let c = if mask[i] > 0.0 { rgb[i] } else { [0.0; 3] };
            out[i] = [c[0], c[1], c[2], a * 255.0];
        }
    }
    let top = down(&out, bw, bh, k);
    match glow {
        None => top,
        Some(g) => {
            let gl = ops::blur_plane(mask, bw, bh, kf * 1.4, false);
            let gbuf: Vec<[f32; 4]> = gl.iter().map(|v| [g[0], g[1], g[2], (v * 1.4).clamp(0.0, 1.0) * 200.0]).collect();
            let mut base = down(&gbuf, bw, bh, k);
            ops::over(&mut base, &top);
            base
        }
    }
}

/// Round metal medallion with an inlaid icon (toolbar, difficulty).
pub fn medallion(w: u32, h: u32, state: St, mask: &[f32], t: &Trim) -> RgbaImage {
    let k = 4usize;
    let (bw, bh) = (w as usize * k, h as usize * k);
    let kf = k as f32;
    let (cx, cy) = ((bw as f32 - 1.0) / 2.0, (bh as f32 - 1.0) / 2.0);
    let rad = bw.min(bh) as f32 / 2.0 - kf * 0.6;
    let pressed = state.pressed();
    let mut hgt = vec![0f32; bw * bh];
    let mut rv = vec![0f32; bw * bh];
    for y in 0..bh {
        for x in 0..bw {
            let (dx, dy) = (x as f32 - cx, y as f32 - cy);
            let r = (dx * dx + dy * dy).sqrt() / rad;
            rv[y * bw + x] = r;
            let ring = interp(r, &[0.0, 0.74, 0.80, 0.90, 1.0], &[0.0, 0.0, 1.0, 0.7, 0.1]);
            let beads = if (r - 0.90).abs() < 0.05 && (dy.atan2(dx) * 12.0).cos() > 0.6 { 0.5 } else { 0.0 };
            let face = if r < 0.76 { (1.0 - (r / 0.76).powi(2)).clamp(0.0, 1.0).sqrt() * (if pressed { -0.25 } else { 0.25 }) } else { 0.0 };
            hgt[y * bw + x] = (ring + beads) * kf * 1.6 + face * kf * 4.0;
        }
    }
    let (diff, spec) = shade(&hgt, bw, bh, 1.0);
    let metal = if state == St::Disabled { scale_metal(&t.metal, 0.5) } else { t.metal };
    let face = t.patch(700, 140, bw as u32, bh as u32, 0.55);
    let fr = face.as_raw();
    let mut out = vec![[0f32; 4]; bw * bh];
    for i in 0..bw * bh {
        let r = rv[i];
        let rgb = if r < 0.76 {
            let lit = 0.7 + 0.35 * diff[i].clamp(0.0, 1.4);
            let mut fc = [fr[i * 4] as f32 * lit, fr[i * 4 + 1] as f32 * lit, fr[i * 4 + 2] as f32 * lit];
            if state.hover() {
                let s = 0.25 + 0.35 * smooth(0.3, 0.76, r);
                fc = [0, 1, 2].map(|c| fc[c] * 1.2 + t.gem[c] * s);
            }
            if pressed {
                fc = [0, 1, 2].map(|c| fc[c] * 0.7 + t.gem[c] * 0.22);
            }
            if state == St::Disabled {
                let g = lum(fc) * 0.5;
                fc = [g; 3];
            }
            fc
        } else {
            metal_rgb(diff[i], spec[i], &metal)
        };
        out[i] = [rgb[0], rgb[1], rgb[2], if r <= 1.0 { 255.0 } else { 0.0 }];
    }
    let mut base = down(&out, bw, bh, k);
    let ink = match state {
        St::Disabled => Ink::Color(metal_dim(&t.metal), None),
        St::Flyby | St::PFlyby => Ink::Color(lift(t.gem, 0.45), Some(t.gem)),
        St::Pressed => Ink::Color(lift(t.gem, 0.45), None),
        St::Normal => Ink::Metal,
    };
    ops::over(&mut base, &glyph_layer(w, h, mask, ink, t));
    base
}

pub fn metal_dim(m: &Metal) -> C3 {
    m[1].map(|v| (v * 0.6).round())
}

/// Menu-bar crest: a metal-rimmed plate with an inlaid icon.
pub fn crest(w: u32, h: u32, state: St, mask: &[f32], t: &Trim) -> RgbaImage {
    let face = t.patch(101, 333, w, h, 0.62);
    let mut plate = bezel_plate(w, h, state, (w / 7).max(4) as f32, 3.0, &face, t);
    let ink = match state {
        St::Disabled => Ink::Color(metal_dim(&t.metal), None),
        St::Flyby | St::PFlyby => Ink::Color(lift(t.gem, 0.4), Some(t.gem)),
        St::Pressed => Ink::Color(lift(t.gem, 0.4), None),
        St::Normal => Ink::Metal,
    };
    ops::over(&mut plate, &glyph_layer(w, h, mask, ink, t));
    plate
}

// ------------------------------------------------------------ glyphs

static SERIF: &[u8] = include_bytes!("../../assets/fonts/DejaVuSerif-Bold.ttf");

/// Draw white shapes on black at W x H and return the coverage (0..1).
pub fn mask_of(bw: u32, bh: u32, f: impl FnOnce(&mut Canvas)) -> Vec<f32> {
    let mut c = Canvas::new(bw, bh, 1);
    c.rect([0.0, 0.0, bw as f32 - 1.0, bh as f32 - 1.0], Some([0, 0, 0, 255]), None, 1.0);
    f(&mut c);
    c.to_rgba().pixels().map(|p| p[0] as f32 / 255.0).collect()
}

/// Add serif text (centered on its ink at cx, cy) into a mask.
pub fn text_into(mask: &mut [f32], bw: u32, bh: u32, txt: &str, em: f32, cx: f32, cy: f32) {
    use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
    let px = em * EM_TO_PX;
    let font = FontRef::try_from_slice(SERIF).unwrap();
    let sf = font.as_scaled(PxScale::from(px));
    let mut outlines = vec![];
    let mut x = 0.0;
    for ch in txt.chars() {
        let gid = font.glyph_id(ch);
        let g = gid.with_scale_and_position(PxScale::from(px), ab_glyph::point(x, sf.ascent()));
        x += sf.h_advance(gid);
        if let Some(o) = font.outline_glyph(g) {
            outlines.push(o);
        }
    }
    if outlines.is_empty() {
        return;
    }
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for o in &outlines {
        let b = o.px_bounds();
        x0 = x0.min(b.min.x);
        y0 = y0.min(b.min.y);
        x1 = x1.max(b.max.x);
        y1 = y1.max(b.max.y);
    }
    let (ox, oy) = (cx - (x0 + x1) / 2.0, cy - (y0 + y1) / 2.0);
    for o in &outlines {
        let b = o.px_bounds();
        o.draw(|gx, gy, c| {
            let (px_, py_) = ((b.min.x + ox) as i64 + gx as i64, (b.min.y + oy) as i64 + gy as i64);
            if px_ >= 0 && py_ >= 0 && (px_ as u32) < bw && (py_ as u32) < bh {
                let i = py_ as usize * bw as usize + px_ as usize;
                mask[i] = mask[i].max(c.min(1.0));
            }
        });
    }
}

/// PIL sizes fonts by the em; ab_glyph by ascent - descent (DejaVu: 1.164 em).
const EM_TO_PX: f32 = 1.164;

/// Width of serif text at an em size (PIL-style).
pub fn text_width(txt: &str, em: f32) -> f32 {
    use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
    let px = em * EM_TO_PX;
    let font = FontRef::try_from_slice(SERIF).unwrap();
    let sf = font.as_scaled(PxScale::from(px));
    txt.chars().map(|c| sf.h_advance(font.glyph_id(c))).sum()
}

/// Toolbar icon mask in the medallion face (26-unit design grid), at 4x.
pub fn toolbar_glyph(kind: &str, w: u32, h: u32) -> Vec<f32> {
    let (bw, bh) = (w * 4, h * 4);
    let wf = bw as f32;
    let s = wf * 0.70 / 26.0;
    let o = wf * 0.15;
    let c = wf / 2.0;
    let lw = (2.2f32 * 4.0).floor().max(2.0);
    let p = |x: f32, y: f32| (o + x * s, o + y * s);
    let wh = [255, 255, 255, 255];
    let bk = [0, 0, 0, 255];
    let mut m = mask_of(bw, bh, |d| match kind {
        "Inventory" => {
            let (a, b) = (p(8.0, 9.0), p(18.0, 20.0));
            d.rrect([a.0, a.1, b.0, b.1], 2.0 * s, None, Some(wh), lw);
            d.line(&[p(8.0, 13.0), p(18.0, 13.0)], wh, lw, false);
            let (a, b) = (p(10.0, 5.5), p(16.0, 11.0));
            d.arc([a.0, a.1, b.0, b.1], 180.0, 360.0, wh, lw);
            let (a, b) = (p(12.0, 14.5), p(14.0, 16.5));
            d.rect([a.0, a.1, b.0, b.1], Some(wh), None, 1.0);
        }
        "PetInfo" => {
            let (a, b) = (p(9.5, 13.0), p(16.5, 19.5));
            d.ellipse([a.0, a.1, b.0, b.1], Some(wh), None, 1.0);
            for (x, y) in [(8.0, 10.5), (11.0, 7.5), (15.0, 7.5), (18.0, 10.5)] {
                let (a, b) = (p(x - 1.8, y - 1.8), p(x + 1.8, y + 1.8));
                d.ellipse([a.0, a.1, b.0, b.1], Some(wh), None, 1.0);
            }
        }
        "Options" => {
            let (r1, r2) = (4.4 * s, 7.0 * s);
            let pts: Vec<(f32, f32)> = (0..16)
                .map(|i| {
                    let a = i as f32 * std::f32::consts::PI / 8.0;
                    let r = if i % 2 == 0 { r2 } else { r1 };
                    (c + r * a.cos(), c + r * a.sin())
                })
                .collect();
            d.polygon(&pts, Some(wh), None, 1.0);
            d.ellipse([c - 2.2 * s, c - 2.2 * s, c + 2.2 * s, c + 2.2 * s], Some(bk), None, 1.0);
        }
        "Hotbox" => {
            for (x, y) in [(7.5, 7.5), (14.0, 7.5), (7.5, 14.0), (14.0, 14.0)] {
                let (a, b) = (p(x, y), p(x + 4.5, y + 4.5));
                d.rrect([a.0, a.1, b.0, b.1], s, Some(wh), None, 1.0);
            }
        }
        "Buff" => {
            let pts = [p(13.0, 5.5), p(14.8, 11.2), p(20.5, 13.0), p(14.8, 14.8), p(13.0, 20.5), p(11.2, 14.8), p(5.5, 13.0), p(11.2, 11.2)];
            d.polygon(&pts, Some(wh), None, 1.0);
        }
        "Actions" => {
            d.line(&[p(7.0, 19.0), p(19.0, 7.0)], wh, lw, false);
            d.line(&[p(7.0, 7.0), p(19.0, 19.0)], wh, lw, false);
            d.line(&[p(5.5, 15.5), p(10.5, 20.5)], wh, lw, false);
            d.line(&[p(15.5, 20.5), p(20.5, 15.5)], wh, lw, false);
        }
        "CastSpell" => {
            d.line(&[p(13.0, 9.0), p(13.0, 19.0)], wh, lw, false);
            d.polygon(&[p(13.0, 9.0), p(6.5, 7.5), p(6.5, 17.5), p(13.0, 19.0)], None, Some(wh), lw);
            d.polygon(&[p(13.0, 9.0), p(19.5, 7.5), p(19.5, 17.5), p(13.0, 19.0)], None, Some(wh), lw);
        }
        "Friends" => {
            for (x, sc) in [(10.0, 1.0), (16.0, 0.85)] {
                let (a, b) = (p(x - 2.4 * sc, 7.0), p(x + 2.4 * sc, 7.0 + 4.8 * sc));
                d.ellipse([a.0, a.1, b.0, b.1], Some(wh), None, 1.0);
                // upper half of an ellipse (a pie slice from 180 to 360 degrees)
                let (a, b) = (p(x - 4.2 * sc, 13.0), p(x + 4.2 * sc, 22.0));
                let (ecx, ecy, rx, ry) = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0, (b.0 - a.0) / 2.0, (b.1 - a.1) / 2.0);
                let pts: Vec<(f32, f32)> = (0..=24)
                    .map(|j| {
                        let t = std::f32::consts::PI * (1.0 + j as f32 / 24.0);
                        (ecx + rx * t.cos(), ecy + ry * t.sin())
                    })
                    .collect();
                d.polygon(&pts, Some(wh), None, 1.0);
            }
        }
        _ => {}
    });
    if kind == "Help" {
        text_into(&mut m, bw, bh, "?", (15.0 * s).floor(), c, c);
    }
    m
}

/// The menu bar's EQ button: a heater shield with a cross cut into it.
pub fn shield_glyph(w: u32, h: u32) -> Vec<f32> {
    let (bw, bh) = (w * 4, h * 4);
    let (wf, hf) = (bw as f32, bh as f32);
    let (x0, y0, x1, y1) = (wf * 0.24, hf * 0.17, wf * 0.76, hf * 0.85);
    let mw = (x0 + x1) / 2.0;
    let mut pts = vec![(x0, y0), (x1, y0), (x1, y0 + (y1 - y0) * 0.42)];
    for j in 0..=12 {
        let t = j as f32 / 12.0;
        // right curve down to the point
        let a = t * std::f32::consts::FRAC_PI_2;
        pts.push((mw + (x1 - mw) * a.cos(), y0 + (y1 - y0) * (0.42 + 0.58 * a.sin())));
    }
    for j in 0..=12 {
        let t = j as f32 / 12.0;
        let a = std::f32::consts::FRAC_PI_2 * (1.0 - t);
        pts.push((mw - (mw - x0) * a.cos(), y0 + (y1 - y0) * (0.42 + 0.58 * a.sin())));
    }
    pts.push((x0, y0 + (y1 - y0) * 0.42));
    let lw = (wf * 0.07).max(2.0);
    mask_of(bw, bh, |d| {
        d.polygon(&pts, Some([255, 255, 255, 255]), None, 1.0);
        d.line(&[(mw, y0 + hf * 0.08), (mw, y1 - hf * 0.12)], [0, 0, 0, 255], lw, false);
        d.line(&[(x0 + wf * 0.07, y0 + (y1 - y0) * 0.36), (x1 - wf * 0.07, y0 + (y1 - y0) * 0.36)], [0, 0, 0, 255], lw, false);
    })
}

/// The marketplace button: a coin pouch (with a coin for flash sales).
pub fn pouch_glyph(w: u32, h: u32, sale: bool) -> Vec<f32> {
    let (bw, bh) = (w * 4, h * 4);
    let s = bw as f32 / 42.0;
    let p = |x: f32, y: f32| (x * s, y * s);
    let wh = [255, 255, 255, 255];
    let bk = [0, 0, 0, 255];
    mask_of(bw, bh, |d| {
        d.polygon(&[p(14.0, 14.0), p(28.0, 14.0), p(33.0, 26.0), p(30.0, 33.0), p(12.0, 33.0), p(9.0, 26.0)], Some(wh), None, 1.0);
        d.polygon(&[p(16.0, 9.0), p(26.0, 9.0), p(28.0, 14.0), p(14.0, 14.0)], Some(wh), None, 1.0);
        d.line(&[p(13.0, 15.5), p(29.0, 15.5)], bk, (1.2f32 * 4.0).floor().max(1.0), false);
        let e = |a: (f32, f32), b: (f32, f32)| [a.0, a.1, b.0, b.1];
        d.ellipse(e(p(18.0, 20.0), p(24.0, 26.0)), Some(bk), None, 1.0);
        d.ellipse(e(p(19.3, 21.3), p(22.7, 24.7)), Some(wh), None, 1.0);
        if sale {
            d.ellipse(e(p(26.0, 5.0), p(36.0, 15.0)), Some(wh), None, 1.0);
            d.ellipse(e(p(28.0, 7.0), p(34.0, 13.0)), Some(bk), None, 1.0);
        }
    })
}

/// Difficulty medallion numeral mask.
pub fn numeral_glyph(w: u32, h: u32, txt: &str) -> Vec<f32> {
    let (bw, bh) = (w * 4, h * 4);
    let mut size = (bh as f32 * 0.36).floor();
    while text_width(txt, size) > bw as f32 * 0.46 && size > 8.0 {
        size -= 1.0;
    }
    let mut m = vec![0f32; (bw * bh) as usize];
    text_into(&mut m, bw, bh, txt, size, bw as f32 / 2.0, bh as f32 / 2.0);
    m
}

// ------------------------------------------------------------ slots

/// Small caps lettering cut into metal (slot labels), w x h.
pub fn engraved_text(w: u32, h: u32, txt: &str, size: f32, color: C3) -> RgbaImage {
    let k = 4usize;
    let (bw, bh) = (w as usize * k, h as usize * k);
    let mut m = vec![0f32; bw * bh];
    text_into(&mut m, bw as u32, bh as u32, txt, size * k as f32, bw as f32 / 2.0, bh as f32 / 2.0 - 0.5 * k as f32);
    let mut out = vec![[0f32; 4]; bw * bh];
    for y in 0..bh {
        for x in 0..bw {
            let mut sh = 0f32;
            for dy in -1i64..=1 {
                for dx in -1i64..=1 {
                    let (xx, yy) = (x as i64 + dx, y as i64 + dy);
                    if xx >= 0 && yy >= 0 && (xx as usize) < bw && (yy as usize) < bh {
                        sh = sh.max(m[yy as usize * bw + xx as usize]);
                    }
                }
            }
            let v = m[y * bw + x];
            out[y * bw + x] = [color[0] * v, color[1] * v, color[2] * v, (v * 235.0).max(sh * 150.0)];
        }
    }
    down(&out, bw, bh, k)
}

/// Item slot: a recessed well with a metal frame and corner studs.
pub fn slot(w: u32, h: u32, label: Option<&str>, t: &Trim) -> RgbaImage {
    let k = 4usize;
    let (bw, bh) = (w as usize * k, h as usize * k);
    let kf = k as f32;
    let face = t.patch(500, 77, w, h, 0.32);
    let fbig = image::imageops::resize(&face, bw as u32, bh as u32, image::imageops::FilterType::Triangle);
    let fr = fbig.as_raw();
    let studs = w.min(h) >= 24;
    let stud_c = [(3.2, 3.2), (w as f32 - 3.2, 3.2), (3.2, h as f32 - 3.2), (w as f32 - 3.2, h as f32 - 3.2)];
    let mut hgt = vec![0f32; bw * bh];
    let mut well = vec![false; bw * bh];
    for y in 0..bh {
        for x in 0..bw {
            let (xs, ys) = (x as f32, y as f32);
            let edge = xs.min(bw as f32 - 1.0 - xs).min(ys.min(bh as f32 - 1.0 - ys)) / kf;
            let mut hv = interp(edge, &[0.0, 0.4, 1.0, 1.6, 2.2], &[0.3, 1.0, 0.6, 0.1, 0.0]) * kf * 1.3;
            let mut wl = edge > 1.6;
            if studs {
                for (cx, cy) in stud_c {
                    let rr = ((xs - cx * kf).powi(2) + (ys - cy * kf).powi(2)).sqrt() / (1.6 * kf);
                    hv += (1.0 - rr * rr).clamp(0.0, 1.0).sqrt() * kf * 1.4;
                    wl = wl && rr > 1.1;
                }
            }
            hgt[y * bw + x] = hv;
            well[y * bw + x] = wl;
        }
    }
    let (diff, spec) = shade(&hgt, bw, bh, 1.0);
    let mut out = vec![[0f32; 4]; bw * bh];
    for y in 0..bh {
        for x in 0..bw {
            let i = y * bw + x;
            out[i] = if well[i] {
                let sh = (1.0 - (x.min(y) as f32) / (kf * 6.0)).clamp(0.0, 1.0);
                let f = 1.0 - 0.55 * sh;
                [fr[i * 4] as f32 * f, fr[i * 4 + 1] as f32 * f, fr[i * 4 + 2] as f32 * f, 200.0]
            } else {
                let c = metal_rgb(diff[i], spec[i], &t.metal);
                [c[0], c[1], c[2], 255.0]
            };
        }
    }
    let mut res = down(&out, bw, bh, k);
    if let Some(l) = label {
        let size = if l.len() <= 4 { 7.0 } else { 6.0 };
        ops::over(&mut res, &engraved_text(w, h, l, size, lift(t.metal[2], 0.10)));
    }
    res
}

#[derive(Clone, Copy, PartialEq)]
pub enum Frame {
    Empty,
    Flyby,
    Disabled,
}

/// Distance (in 1x px) from a frame piece's outer edge. `side`: TopLeft,
/// Top, LeftTop, Left... (the piece's place on the window).
fn frame_depth(side: &str, xs: f32, ys: f32, w: f32, h: f32) -> f32 {
    match side {
        "Top" => ys,
        "Bottom" => h - ys,
        "TopLeft" => xs.min(ys),
        "TopRight" => (w - xs).min(ys),
        "BottomLeft" => xs.min(h - ys),
        "BottomRight" => (w - xs).min(h - ys),
        s if s.starts_with("Left") => xs,
        _ => w - xs,
    }
}

/// Metal trim for one window frame piece (the Heraldry rim): a rolled outer
/// edge, a cut groove and a small inner bead, in the trim metal. `solid(x, y)`
/// says which pixels the game's own piece covers, so the frame keeps the
/// game's size and rounded corners; outside it a soft shadow. `rivet`: a
/// domed rivet in a corner piece.
pub fn frame_piece(w: u32, h: u32, side: &str, solid: &dyn Fn(u32, u32) -> bool, rivet: bool, t: &Trim) -> RgbaImage {
    const RIM_R: [f32; 8] = [0.00, 0.10, 0.28, 0.46, 0.58, 0.70, 0.84, 1.00];
    const RIM_H: [f32; 8] = [0.05, 0.75, 1.00, 0.80, 0.30, 0.40, 0.62, 0.12];
    let k = 4usize;
    let (bw, bh) = (w as usize * k, h as usize * k);
    let kf = k as f32;
    let mut d = vec![0f32; bw * bh];
    let mut mask = vec![false; bw * bh];
    let (mut lo, mut hi) = (f32::MAX, f32::MIN);
    for y in 0..bh {
        for x in 0..bw {
            let (xs, ys) = ((x as f32 + 0.5) / kf, (y as f32 + 0.5) / kf);
            let dd = frame_depth(side, xs, ys, w as f32, h as f32);
            let m = solid(x as u32 / k as u32, y as u32 / k as u32);
            d[y * bw + x] = dd;
            mask[y * bw + x] = m;
            if m {
                lo = lo.min(dd);
                hi = hi.max(dd);
            }
        }
    }
    let (start, thick) = if lo <= hi { (lo.floor(), (hi.ceil() - lo.floor()).max(1.0)) } else { (0.0, w.min(h) as f32) };
    let mut hgt = vec![0f32; bw * bh];
    for i in 0..bw * bh {
        let r = ((d[i] - start) / thick).clamp(0.0, 1.0);
        hgt[i] = interp(r, &RIM_R, &RIM_H) * thick * kf * 0.55;
    }
    if rivet {
        let (mut cx, mut cy) = (bw as f32 / 2.0, bh as f32 / 2.0);
        let inset = (start + thick * 0.35) * kf;
        if side.contains("Left") {
            cx = inset;
        }
        if side.contains("Right") {
            cx = bw as f32 - inset;
        }
        if side.contains("Top") {
            cy = inset;
        }
        if side.contains("Bottom") {
            cy = bh as f32 - inset;
        }
        let rad = thick * kf * 0.42;
        for y in 0..bh {
            for x in 0..bw {
                let rr = ((x as f32 - cx).hypot(y as f32 - cy)) / rad;
                hgt[y * bw + x] += (1.0 - rr * rr).max(0.0).sqrt() * thick * kf * 0.5;
            }
        }
    }
    let (diff, spec) = shade(&hgt, bw, bh, 1.0);
    let shadow = 110.0;
    let mut out = vec![[0f32; 4]; bw * bh];
    for i in 0..bw * bh {
        if mask[i] {
            let c = metal_rgb(diff[i], spec[i], &t.metal);
            out[i] = [c[0], c[1], c[2], 255.0];
        } else if d[i] < start {
            // soft shadow outside the rim so windows sit off the world
            let a = shadow * ((d[i] + 0.5 / kf) / start.max(0.5)).powf(1.5);
            out[i] = [0.0, 0.0, 0.0, a.clamp(0.0, shadow)];
        }
    }
    down(&out, bw, bh, k)
}

/// A round socket for a hotbutton: a domed metal ring around a dark recessed
/// well (the icon sits in the well, `icon` px across). Corners are see-through.
pub fn round_socket(w: u32, h: u32, state: Frame, icon: u32, t: &Trim) -> RgbaImage {
    let k = 4usize;
    let (bw, bh) = (w as usize * k, h as usize * k);
    let kf = k as f32;
    let (cx, cy) = (bw as f32 / 2.0, bh as f32 / 2.0);
    let r_out = w.min(h) as f32 / 2.0 - 0.4;
    // the ring starts where the icon's corners end
    let r_in = (icon as f32 * std::f32::consts::FRAC_1_SQRT_2 + 0.6).min(r_out - 2.5);
    let ring = r_out - r_in;
    let mut hgt = vec![0f32; bw * bh];
    let mut dist = vec![0f32; bw * bh];
    for y in 0..bh {
        for x in 0..bw {
            let d = (((x as f32 + 0.5) - cx).hypot((y as f32 + 0.5) - cy)) / kf;
            dist[y * bw + x] = d;
            let u = ((d - r_in) / ring).clamp(0.0, 1.0);
            hgt[y * bw + x] = if d < r_in { -0.3 * kf } else { interp(u, &[0.0, 0.2, 0.55, 0.85, 1.0], &[0.1, 0.9, 1.0, 0.55, 0.1]) * kf * 1.6 };
        }
    }
    let (diff, spec) = shade(&hgt, bw, bh, 1.0);
    let metal = if state == Frame::Disabled { scale_metal(&t.metal, 0.5) } else { t.metal };
    let mut out = vec![[0f32; 4]; bw * bh];
    for i in 0..bw * bh {
        let d = dist[i];
        let cover = (r_out - d + 0.5).clamp(0.0, 1.0);
        if cover <= 0.0 {
            continue;
        }
        let c = if d >= r_in {
            let mut c = metal_rgb(diff[i], spec[i], &metal);
            if state == Frame::Flyby {
                let g = (-(d - r_in).max(0.0) / 1.6).exp() * 0.55;
                c = mixc(c, t.gem, g);
            }
            c
        } else {
            // the well: dark, a little lighter toward the bottom right
            let shade = 0.08 + 0.06 * (d / r_in);
            let mut c = [t.metal[0][0] * shade + 6.0, t.metal[0][1] * shade + 5.0, t.metal[0][2] * shade + 6.0];
            if state == Frame::Flyby {
                let g = (-(r_in - d) / 3.0).exp() * 0.6;
                c = mixc(c, t.gem, g);
            }
            c
        };
        out[i] = [c[0], c[1], c[2], 255.0 * cover];
    }
    down(&out, bw, bh, k)
}

/// A metal end cap for a gauge (`right`: the cap on the gauge's right end):
/// a domed bracket, rounded on the outside, flat where the bar meets it.
pub fn gauge_cap(w: u32, h: u32, right: bool, t: &Trim) -> RgbaImage {
    let k = 4usize;
    let (bw, bh) = (w as usize * k, h as usize * k);
    let kf = k as f32;
    let r = h as f32 / 2.0;
    let mut hgt = vec![0f32; bw * bh];
    let mut cov = vec![0f32; bw * bh];
    for y in 0..bh {
        for x in 0..bw {
            let xs = (x as f32 + 0.5) / kf;
            let ys = (y as f32 + 0.5) / kf;
            // distance from the flat (inner) side
            let from_in = if right { xs } else { w as f32 - xs };
            // rounded outer end: a half circle of radius r centered r in from the flat side, clipped to w
            let cxr = (w as f32 - r).max(0.0);
            let dx = (from_in - cxr).max(0.0);
            let dy = ys - r;
            let d = dx.hypot(dy);
            let c = (r - d + 0.5).clamp(0.0, 1.0);
            cov[y * bw + x] = c;
            let rim = 1.0 - (d / r).clamp(0.0, 1.0);
            hgt[y * bw + x] = (rim.sqrt() * 1.4 + 0.25 * (1.0 - (dy.abs() / r).clamp(0.0, 1.0))) * kf;
        }
    }
    let (diff, spec) = shade(&hgt, bw, bh, 1.0);
    let mut out = vec![[0f32; 4]; bw * bh];
    for i in 0..bw * bh {
        if cov[i] > 0.0 {
            let c = metal_rgb(diff[i], spec[i], &t.metal);
            out[i] = [c[0], c[1], c[2], 255.0 * cov[i]];
        }
    }
    let mut res = down(&out, bw, bh, k);
    // a small gem in the middle of the cap
    let s = (h as f32 * 0.5) as u32;
    if s >= 4 && w >= s + 1 {
        let g = gem(s, t.gem, 0.9, &t.metal, false);
        let x = if right { (w - s) as i64 / 2 + 1 } else { (w - s) as i64 / 2 - 1 };
        ops::over_at(&mut res, &g, x.max(0), ((h - s) / 2) as i64);
    }
    res
}

/// Hotbutton / spell gem frame: a metal bezel with an open center.
/// `ornate`: gem studs at the corners.
pub fn frame_square(w: u32, h: u32, state: Frame, ornate: bool, t: &Trim) -> RgbaImage {
    let k = 4usize;
    let (bw, bh) = (w as usize * k, h as usize * k);
    let kf = k as f32;
    let bwid = if ornate { 2.6 } else { 2.0 };
    let mut hgt = vec![0f32; bw * bh];
    let mut edge = vec![0f32; bw * bh];
    for y in 0..bh {
        for x in 0..bw {
            let (xs, ys) = (x as f32, y as f32);
            let e = xs.min(bw as f32 - 1.0 - xs).min(ys.min(bh as f32 - 1.0 - ys)) / kf;
            edge[y * bw + x] = e;
            let r = (e / bwid).clamp(0.0, 1.2);
            hgt[y * bw + x] = interp(r, &[0.0, 0.25, 0.6, 1.0, 1.01], &[0.2, 1.0, 0.65, 0.15, 0.0]) * kf * 1.4;
        }
    }
    let (diff, spec) = shade(&hgt, bw, bh, 1.0);
    let metal = if state == Frame::Disabled { scale_metal(&t.metal, 0.5) } else { t.metal };
    let mut out = vec![[0f32; 4]; bw * bh];
    for i in 0..bw * bh {
        out[i] = if edge[i] <= bwid {
            let c = metal_rgb(diff[i], spec[i], &metal);
            [c[0], c[1], c[2], 255.0]
        } else {
            match state {
                Frame::Flyby => {
                    let gl = (-(edge[i] - bwid).max(0.0) / 3.5).exp();
                    [t.gem[0], t.gem[1], t.gem[2], gl * 150.0 + 25.0]
                }
                Frame::Disabled => [10.0, 10.0, 10.0, 200.0],
                Frame::Empty => [0.0; 4],
            }
        };
    }
    let mut res = down(&out, bw, bh, k);
    if ornate && state != Frame::Disabled {
        let s = ((w.min(h) as f32 * 0.2) as u32).max(5);
        let g = gem(s, t.gem, if state == Frame::Flyby { 1.1 } else { 0.85 }, &t.metal, false);
        for (x, y) in [(0, 0), (w - s, 0), (0, h - s), (w - s, h - s)] {
            ops::over_at(&mut res, &g, x as i64, y as i64);
        }
    }
    if state == Frame::Disabled {
        let (bwu, bhu) = (bw as f32, bh as f32);
        let p = bwu * 0.3;
        let m = mask_of(bw as u32, bh as u32, |d| {
            d.line(&[(p, p), (bwu - p, bhu - p)], [255, 255, 255, 255], 6.0, false);
            d.line(&[(p, bhu - p), (bwu - p, p)], [255, 255, 255, 255], 6.0, false);
        });
        ops::over(&mut res, &glyph_layer(w, h, &m, Ink::Color([150.0, 30.0, 30.0], None), t));
    }
    res
}
