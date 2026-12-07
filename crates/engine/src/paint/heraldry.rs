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

fn light() -> ([f32; 3], [f32; 3]) {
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

fn mixc(a: C3, b: C3, t: f32) -> C3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

/// Shaded metal color: diff (1 = flat) through dark..mid..light..highlight.
fn metal_rgb(diff: f32, spec: f32, m: &Metal) -> C3 {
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
fn down(buf: &[[f32; 4]], bw: usize, bh: usize, k: usize) -> RgbaImage {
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
/// scrollwork inlay. Left cap carries the gem (glow = pulse), right cap a stud.
pub fn title_band(w: u32, cap: Cap, glow: f32, st: &TitleStyle) -> RgbaImage {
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
            let xs = (x as f32 + 0.5) / kf;
            let i = y * bw + x;
            let mut v = interp(ys) * kf * 1.6;
            if cap == Cap::Middle {
                let f = if ys > 4.0 && ys < 11.4 { fil[i] } else { 0.0 };
                filv[i] = f;
                v += f * kf * 0.35;
            } else {
                let ex = if cap == Cap::Left { xs } else { w as f32 - xs };
                let endr = (ex / 3.0).clamp(0.0, 1.0);
                v = v * (0.35 + 0.65 * endr.powf(0.6)) + (1.0 - endr) * kf * 0.6 * (-((ys - 8.0) / 6.0).powi(2)).exp();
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
    let mut res = down(&out, bw, bh, k);
    match cap {
        Cap::Left => ops::over_at(&mut res, &gem(10, st.gem, glow, &st.metal, true), 1, 3),
        Cap::Right => ops::over_at(&mut res, &gem(6, st.metal[2], 0.9, &st.metal, false), w as i64 - 9, 5),
        Cap::Middle => {}
    }
    res
}
