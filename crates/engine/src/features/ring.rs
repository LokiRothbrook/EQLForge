//! Target ring: the Neon plasma ring (alpha-blended so it shows on bright
//! ground, neon con colors, slow inward flow). Port of extras.py `target_ring`.
//! The class rings from Heraldry / Reliquary / Mythos join this library later.

use crate::build::Builder;
use crate::paint::noise::periodic_noise;
use anyhow::Result;
use image::{Rgba, RgbaImage};

const CON_COLORS: [(&str, (u8, u8, u8)); 7] = [
    ("Trivial", (214, 196, 255)),
    ("VeryEasy", (40, 255, 150)),
    ("Easy", (40, 200, 255)),
    ("FairlyEasy", (80, 120, 255)),
    ("FairMatch", (255, 255, 255)),
    ("Difficult", (255, 214, 40)),
    ("Deadly", (255, 34, 84)),
];
const RING_SETTINGS: [(&str, &str); 3] = [("FrameCount", "0"), ("Duration", "0"), ("Alpha", "255")];

/// Where a ring sits on the ground. The game maps the texture's width along
/// the distance from the target, `TextureScale` widths per unit, starting
/// at the target (so the stock ring, 0.1 over distances 1 to 20, shows the
/// texture twice; DEUI's 0.28 over 0 to 4 wraps once so its rim art lands
/// on the outer edge). A band from `inner` to `outer` with
/// `inner / (outer - inner)` a whole number shows our texture exactly once,
/// x = 0 at the inner edge. The texture's height runs once around.
pub const BAND: (f32, f32) = (3.0, 4.5);
/// The halo: a disc out to the band's outer edge.
pub const DISC: (f32, f32) = (0.0, 4.5);

fn band_settings((inner, outer): (f32, f32), speed: f32) -> Vec<(&'static str, String)> {
    let soft = if inner > 0.0 { 0.1 } else { 0.3 };
    vec![
        ("TextureScale", format!("{:.4}", 1.0 / (outer - inner))),
        ("TextureSpeed", format!("{speed}")),
        ("OpaqueStart", format!("{inner}")),
        ("OpaqueEnd", format!("{}", inner + soft)),
        ("FadeStart", format!("{}", outer - 0.1)),
        ("FadeEnd", format!("{outer}")),
    ]
}

fn norm(v: &[f32]) -> Vec<f32> {
    let (mn, mx) = v.iter().fold((f32::MAX, f32::MIN), |(a, b), &x| (a.min(x), b.max(x)));
    v.iter().map(|x| (x - mn) / (mx - mn).max(1e-9)).collect()
}

pub fn plasma_frame(k: u32, n: u32) -> RgbaImage {
    let s = 256usize;
    let (a1, a2) = (periodic_noise(s, 1.9, 101), periodic_noise(s, 1.9, 303));
    let (c1, c2) = (periodic_noise(s, 1.5, 202), periodic_noise(s, 1.5, 404));
    let t = std::f32::consts::TAU * k as f32 / n as f32;
    let a = norm(&a1.iter().zip(a2.iter()).map(|(x, y)| x * t.cos() + y * t.sin()).collect::<Vec<_>>());
    let c = norm(&c1.iter().zip(c2.iter()).map(|(x, y)| x * t.cos() + y * t.sin()).collect::<Vec<_>>());
    RgbaImage::from_fn(s as u32, s as u32, |x, y| {
        let i = y as usize * s + x as usize;
        let ridge = (1.0 - (2.0 * a[i] - 1.0).abs()).powi(7);
        let ridge2 = (1.0 - (2.0 * c[i] - 1.0).abs()).powi(12);
        let v = y as f32 / s as f32;
        let bands = ((std::f32::consts::TAU * (v * 4.0 + k as f32 / n as f32)).cos() * 0.5 + 0.5).clamp(0.0, 1.0).powi(6);
        let ii = (0.18 + 0.95 * ridge + 0.6 * ridge2 + 0.45 * bands).clamp(0.0, 1.0);
        let rgb = ((0.03 + 1.05 * ii.powf(1.35)).clamp(0.0, 1.0) * 255.0) as u8;
        let alpha = ((0.58 + 0.42 * ii).clamp(0.0, 1.0) * 255.0) as u8;
        Rgba([rgb, rgb, rgb, alpha])
    })
}

pub fn target_ring(b: &mut Builder) -> Result<()> {
    let style = b.recipe.target_ring.style.clone();
    if let Some(key) = style.strip_prefix("class:") {
        return class_ring(b, key);
    }
    if style == "halo" {
        return halo_ring(b);
    }
    if style != "plasma" {
        return Ok(());
    }
    if let Some(real) = b.fs.real_name("TargetIndicator.ini") {
        let raw = b.fs.read_raw(&real)?;
        let t = crate::xml::latin1(&raw);
        let nl = if t.contains("\r\n") { "\r\n" } else { "\n" };
        let mut sec = String::new();
        let out: Vec<String> = t
            .split(nl)
            .map(|line| {
                let tr = line.trim();
                if tr.starts_with('[') && tr.ends_with(']') {
                    sec = tr[1..tr.len() - 1].to_string();
                    return line.to_string();
                }
                if line.starts_with('\t') || line.starts_with(' ') || !line.contains('=') {
                    return line.to_string();
                }
                let key = line.split('=').next().unwrap().trim();
                if sec == "TargetIndicator" && key == "Additive" {
                    return "Additive=0".into();
                }
                if let Some((_, c)) = CON_COLORS.iter().find(|(n, _)| *n == sec) {
                    match key {
                        "Red" => return format!("Red={}", c.0),
                        "Green" => return format!("Green={}", c.1),
                        "Blue" => return format!("Blue={}", c.2),
                        _ => {}
                    }
                    if let Some((_, v)) = RING_SETTINGS.iter().find(|(k, _)| *k == key) {
                        return format!("{key}={v}");
                    }
                    if let Some((_, v)) = band_settings(BAND, 0.0004).iter().find(|(k, _)| *k == key) {
                        return format!("{key}={v}");
                    }
                }
                line.to_string()
            })
            .collect();
        b.fs.add_file(&real, crate::xml::to_latin1(&out.join(nl)));
    }
    let name = b.fs.real_name("TargetIndicator.tga").unwrap_or_else(|| "TargetIndicator.tga".into());
    b.fs.add_file(&name, crate::img::io::encode_tga(&plasma_frame(0, 1)));
    b.say("target ring: alpha-blended plasma with neon con colors");
    Ok(())
}

// ---------------------------------------------------------------- class rings
// From Heraldry / Reliquary / Mythos (rings.py). How the game draws
// TargetIndicator.tga: the texture's HEIGHT runs once around the ring, its
// WIDTH runs across the ring's thickness (TextureScale ~4 = whole width).
// Animated frames (TargetIndicator0..N.tga) move the motif around.

use crate::img::canvas::Canvas;
use rayon::prelude::*;

const N: u32 = 256;
const FRAMES: u32 = 24;
pub const FRAME_MS: u32 = 85;
const K: f32 = 2.0;
const CELL: f32 = 96.0;
const WIDTH: f32 = 0.86;

/// (key, label, motif, repeats around the ring)
pub const CLASS_RINGS: [(&str, &str, &str, u32); 16] = [
    ("warrior", "Warrior: shields", "shields", 8),
    ("cleric", "Cleric: holy symbols", "holy", 8),
    ("paladin", "Paladin: crosses", "crosses", 8),
    ("ranger", "Ranger: leaves", "leaves", 7),
    ("shadowknight", "Shadow Knight: chain", "chain", 10),
    ("druid", "Druid: vines", "vines", 6),
    ("monk", "Monk: prayer beads", "beads", 12),
    ("bard", "Bard: notes", "notes", 8),
    ("rogue", "Rogue: daggers", "daggers", 8),
    ("shaman", "Shaman: feathers", "feathers", 8),
    ("necromancer", "Necromancer: bones", "bones", 6),
    ("wizard", "Wizard: runes", "runes", 8),
    ("magician", "Magician: flames", "flames", 9),
    ("enchanter", "Enchanter: crystals", "crystals", 9),
    ("beastlord", "Beastlord: paws", "paws", 8),
    ("berserker", "Berserker: chain", "chain", 10),
];

fn period(kind: &str) -> u32 {
    match kind {
        "chain" | "bones" | "holy" | "runes" => 2,
        "beads" => 3,
        _ => 1,
    }
}

struct M<'a> {
    c: &'a mut Canvas,
}

impl M<'_> {
    fn g(v: u8) -> [u8; 4] {
        [v, v, v, 255]
    }
    fn ell(&mut self, x: f32, y: f32, rx: f32, ry: f32, v: u8) {
        self.c.ellipse([(x - rx) * K, (y - ry) * K, (x + rx) * K, (y + ry) * K], Some(Self::g(v)), None, 1.0);
    }
    fn ring(&mut self, x: f32, y: f32, rx: f32, ry: f32, v: u8, w: f32) {
        self.c.ellipse([(x - rx) * K, (y - ry) * K, (x + rx) * K, (y + ry) * K], None, Some(Self::g(v)), (w * K).floor().max(1.0));
    }
    fn line(&mut self, pts: &[(f32, f32)], w: f32, v: u8) {
        let p: Vec<(f32, f32)> = pts.iter().map(|(x, y)| (x * K, y * K)).collect();
        self.c.line(&p, Self::g(v), (w * K).floor().max(1.0), true);
    }
    fn poly(&mut self, pts: &[(f32, f32)], v: u8) {
        let p: Vec<(f32, f32)> = pts.iter().map(|(x, y)| (x * K, y * K)).collect();
        self.c.polygon(&p, Some(Self::g(v)), None, 1.0);
    }
}

fn draw_motif(m: &mut M, kind: &str, y: f32, p: f32, i: u32, c: f32) {
    let s = p / 32.0;
    use std::f32::consts::PI;
    match kind {
        "bones" => {
            if i.is_multiple_of(2) {
                m.ell(c, y - 2.0 * s, 11.0 * s, 10.0 * s, 255);
                m.poly(&[(c - 7.0 * s, y + 4.0 * s), (c + 7.0 * s, y + 4.0 * s), (c + 6.0 * s, y + 12.0 * s), (c - 6.0 * s, y + 12.0 * s)], 255);
                m.ell(c - 4.5 * s, y - s, 3.2 * s, 3.6 * s, 0);
                m.ell(c + 4.5 * s, y - s, 3.2 * s, 3.6 * s, 0);
                m.poly(&[(c, y + 3.0 * s), (c - 1.6 * s, y + 6.0 * s), (c + 1.6 * s, y + 6.0 * s)], 0);
            } else {
                for sx in [-1.0f32, 1.0] {
                    m.line(&[(c - 14.0 * s, y - sx * 9.0 * s), (c + 14.0 * s, y + sx * 9.0 * s)], 4.0 * s, 255);
                    for (ex, ey) in [(c - 14.0 * s, y - sx * 9.0 * s), (c + 14.0 * s, y + sx * 9.0 * s)] {
                        m.ell(ex, ey - 2.2 * s, 3.0 * s, 3.0 * s, 255);
                        m.ell(ex, ey + 2.2 * s, 3.0 * s, 3.0 * s, 255);
                    }
                }
            }
        }
        "vines" => {
            let pts: Vec<(f32, f32)> = (0..30)
                .map(|j| {
                    let yy = y - p / 2.0 + p * j as f32 / 29.0;
                    (c + 16.0 * s * (2.0 * PI * (yy - y) / p).sin(), yy)
                })
                .collect();
            m.line(&pts, 3.2 * s, 255);
            for (side, off) in [(1.0f32, -0.25f32), (-1.0, 0.25)] {
                let ly = y + off * p;
                let lx = c + 16.0 * s * (2.0 * PI * off).sin() + side * 10.0 * s;
                m.poly(&[(lx - side * 9.0 * s, ly), (lx, ly - 7.0 * s), (lx + side * 9.0 * s, ly), (lx, ly + 7.0 * s)], 255);
            }
            m.ell(c, y, 3.5 * s, 3.5 * s, 255);
        }
        "leaves" => {
            m.poly(&[(c - 22.0 * s, y), (c - 4.0 * s, y - 9.0 * s), (c + 22.0 * s, y), (c - 4.0 * s, y + 9.0 * s)], 255);
            m.line(&[(c - 22.0 * s, y), (c + 22.0 * s, y)], 1.4 * s, 0);
            for t in [-0.5f32, 0.0, 0.5] {
                m.line(&[(c + t * 16.0 * s, y), (c + t * 16.0 * s - 5.0 * s, y - 5.0 * s)], s, 0);
            }
        }
        "runes" => {
            let mut rng = rand_pcg::Pcg64::seed_from_u64(100 + (i % 2) as u64);
            use rand::{Rng, SeedableRng};
            for _ in 0..4 {
                let a = (c + rng.gen_range(-12.0..12.0) * s, y + rng.gen_range(-10.0..10.0) * s);
                let b = (c + rng.gen_range(-12.0..12.0) * s, y + rng.gen_range(-10.0..10.0) * s);
                m.line(&[a, b], 3.0 * s, 255);
            }
            m.ring(c, y, 15.0 * s, 13.0 * s, 200, 2.0 * s);
        }
        "chain" => {
            if i.is_multiple_of(2) {
                m.ell(c, y, 10.0 * s, 15.0 * s, 255);
                m.ell(c, y, 5.5 * s, 10.0 * s, 0);
            } else {
                m.ell(c, y, 4.5 * s, 15.0 * s, 255);
            }
        }
        "flames" => {
            m.poly(
                &[
                    (c - 26.0 * s, y - 9.0 * s),
                    (c - 6.0 * s, y - 7.0 * s),
                    (c + 8.0 * s, y - 12.0 * s),
                    (c + 4.0 * s, y - 3.0 * s),
                    (c + 26.0 * s, y),
                    (c + 4.0 * s, y + 3.0 * s),
                    (c + 8.0 * s, y + 12.0 * s),
                    (c - 6.0 * s, y + 7.0 * s),
                    (c - 26.0 * s, y + 9.0 * s),
                ],
                255,
            );
            m.poly(&[(c - 14.0 * s, y - 4.0 * s), (c + 8.0 * s, y), (c - 14.0 * s, y + 4.0 * s)], 120);
        }
        "crystals" => {
            m.poly(&[(c - 24.0 * s, y), (c, y - 9.0 * s), (c + 24.0 * s, y), (c, y + 9.0 * s)], 255);
            m.line(&[(c - 24.0 * s, y), (c + 24.0 * s, y)], 1.2 * s, 120);
            m.line(&[(c, y - 9.0 * s), (c, y + 9.0 * s)], 1.2 * s, 160);
        }
        "holy" | "crosses" => {
            let w = 4.0 * s;
            if kind == "crosses" || i.is_multiple_of(2) {
                m.poly(&[(c - w, y - 13.0 * s), (c + w, y - 13.0 * s), (c + w, y + 13.0 * s), (c - w, y + 13.0 * s)], 255);
                m.poly(&[(c - 13.0 * s, y - w), (c + 13.0 * s, y - w), (c + 13.0 * s, y + w), (c - 13.0 * s, y + w)], 255);
                if kind == "holy" {
                    m.ring(c, y, 9.0 * s, 9.0 * s, 255, 2.0 * s);
                }
            } else {
                for a in 0..8 {
                    let ang = a as f32 * PI / 4.0;
                    m.line(&[(c + 5.0 * s * ang.cos(), y + 5.0 * s * ang.sin()), (c + 13.0 * s * ang.cos(), y + 13.0 * s * ang.sin())], 2.2 * s, 255);
                }
            }
        }
        "shields" => {
            m.poly(
                &[(c - 12.0 * s, y - 13.0 * s), (c + 12.0 * s, y - 13.0 * s), (c + 12.0 * s, y + 2.0 * s), (c, y + 14.0 * s), (c - 12.0 * s, y + 2.0 * s)],
                255,
            );
            m.poly(&[(c - 2.0 * s, y - 10.0 * s), (c + 2.0 * s, y - 10.0 * s), (c + 2.0 * s, y + 9.0 * s), (c - 2.0 * s, y + 9.0 * s)], 0);
            m.poly(&[(c - 9.0 * s, y - 4.0 * s), (c + 9.0 * s, y - 4.0 * s), (c + 9.0 * s, y), (c - 9.0 * s, y)], 0);
        }
        "beads" => {
            let r = if !i.is_multiple_of(3) { 7.0 * s } else { 10.0 * s };
            m.ell(c, y, r, r, 255);
            m.line(&[(c, y - p / 2.0), (c, y + p / 2.0)], 1.6 * s, 150);
        }
        "notes" => {
            m.ell(c - 6.0 * s, y + 6.0 * s, 6.0 * s, 4.5 * s, 255);
            m.line(&[(c - 0.5 * s, y + 6.0 * s), (c - 0.5 * s, y - 14.0 * s)], 2.2 * s, 255);
            m.line(&[(c - 0.5 * s, y - 14.0 * s), (c + 8.0 * s, y - 8.0 * s)], 2.6 * s, 255);
        }
        "daggers" => {
            m.poly(&[(c - 22.0 * s, y), (c + 6.0 * s, y - 4.0 * s), (c + 6.0 * s, y + 4.0 * s)], 255);
            m.poly(&[(c + 6.0 * s, y - 9.0 * s), (c + 10.0 * s, y - 9.0 * s), (c + 10.0 * s, y + 9.0 * s), (c + 6.0 * s, y + 9.0 * s)], 255);
            m.line(&[(c + 10.0 * s, y), (c + 20.0 * s, y)], 4.0 * s, 255);
        }
        "feathers" => {
            m.line(&[(c - 20.0 * s, y + 4.0 * s), (c + 20.0 * s, y - 4.0 * s)], 1.6 * s, 255);
            for j in 0..10 {
                let t = -0.8 + 1.7 * j as f32 / 9.0;
                let (x0, y0) = (c + t * 20.0 * s, y - t * 4.0 * s);
                let w = 9.0 * s * (PI * (t + 0.9) / 1.8).sin();
                m.line(&[(x0, y0), (x0 + 4.0 * s, y0 - w)], 1.6 * s, 255);
                m.line(&[(x0, y0), (x0 + 4.0 * s, y0 + w)], 1.6 * s, 255);
            }
        }
        "paws" => {
            m.ell(c + 3.0 * s, y, 8.0 * s, 7.0 * s, 255);
            for (dx, dy) in [(-7.0f32, -9.0f32), (-10.0, -2.0), (-10.0, 5.0), (-7.0, 11.0)] {
                m.ell(c + dx * s, y + dy * s * 0.9, 3.0 * s, 3.0 * s, 255);
            }
        }
        _ => {}
    }
}

pub fn class_frame_count(key: &str) -> u32 {
    CLASS_RINGS.iter().find(|r| r.0 == key).map(|r| FRAMES * period(r.2)).unwrap_or(FRAMES)
}

/// RGBA frames (N x N) for a class ring; the motif moves one period per loop.
pub fn class_ring_frames(key: &str, n: Option<u32>) -> Vec<RgbaImage> {
    let Some(&(_, _, kind, reps)) = CLASS_RINGS.iter().find(|r| r.0 == key) else { return vec![] };
    let k = period(kind);
    let n = n.unwrap_or(FRAMES * k);
    let w = (N as f32 * WIDTH) as u32;
    (0..n)
        .into_par_iter()
        .map(|f| {
            let off = f as f32 / n as f32 * CELL * k as f32;
            let mut c = Canvas::new((CELL * K) as u32, (CELL * reps as f32 * K) as u32, 1);
            c.rect([0.0, 0.0, c.width() as f32 - 1.0, c.height() as f32 - 1.0], Some([0, 0, 0, 255]), None, 1.0);
            {
                let mut m = M { c: &mut c };
                for j in -(k as i32)..=reps as i32 {
                    let i = j.rem_euclid(reps as i32) as u32;
                    draw_motif(&mut m, kind, j as f32 * CELL + CELL / 2.0 + off, CELL, i, CELL / 2.0);
                }
            }
            let strip = c.to_rgba();
            let small = image::imageops::resize(&strip, w, N, image::imageops::FilterType::Lanczos3);
            let x0 = (N - w) / 2;
            let mut mask = image::GrayImage::new(N, N);
            for (x, y, p) in small.enumerate_pixels() {
                mask.put_pixel(x0 + x, y, image::Luma([p[0]]));
            }
            let rim = crate::img::ops::blur_gray(&mask, 2.0);
            RgbaImage::from_fn(N, N, |x, y| {
                let mv = mask.get_pixel(x, y)[0] as f32 / 255.0;
                let xf = x as f32;
                let band = (-((xf - N as f32 / 2.0) / 34.0).powi(2)).exp() * 0.22 + (-((xf - N as f32 / 2.0) / 7.0).powi(2)).exp() * 0.22;
                let lum = (mv + band * 0.6).clamp(0.0, 1.0);
                let alpha = (mv.max(band) + rim.get_pixel(x, y)[0] as f32 / 255.0 * 0.5).clamp(0.0, 1.0);
                let l = ((0.08 + 0.92 * lum).clamp(0.0, 1.0) * 255.0) as u8;
                Rgba([l, l, l, (alpha * 255.0) as u8])
            })
        })
        .collect()
}

const EQ_CON: [(&str, (u8, u8, u8)); 7] = [
    ("Trivial", (160, 160, 160)),
    ("VeryEasy", (40, 220, 60)),
    ("Easy", (90, 180, 255)),
    ("FairlyEasy", (60, 110, 255)),
    ("FairMatch", (255, 255, 255)),
    ("Difficult", (255, 220, 40)),
    ("Deadly", (240, 40, 40)),
];

/// Class ring into the skin: TargetIndicator.tga, TargetIndicator0..N.tga, ini.
pub fn class_ring(b: &mut Builder, key: &str) -> Result<()> {
    let frames = class_ring_frames(key, None);
    if frames.is_empty() {
        anyhow::bail!("unknown ring {key}");
    }
    let enc = crate::img::io::encode_tga;
    let base = b.fs.real_name("TargetIndicator.tga").unwrap_or_else(|| "TargetIndicator.tga".into());
    b.fs.add_file(&base, enc(&frames[0]));
    for (i, f) in frames.iter().chain(std::iter::once(&frames[0])).enumerate() {
        b.fs.add_file(&format!("TargetIndicator{i}.tga"), enc(f));
    }
    let count = frames.len();
    if let Some(real) = b.fs.real_name("TargetIndicator.ini") {
        let t = crate::xml::latin1(&b.fs.read_raw(&real)?);
        let nl = if t.contains("\r\n") { "\r\n" } else { "\n" };
        let mut settings = vec![("Duration", FRAME_MS.to_string()), ("TwistFactor", "0".into()), ("TwistSpeed", "0".into()), ("Alpha", "255".into())];
        settings.extend(band_settings(BAND, 0.0));
        let mut sec = String::new();
        let out: Vec<String> = t
            .split(nl)
            .map(|line| {
                let tr = line.trim();
                if tr.starts_with('[') && tr.ends_with(']') {
                    sec = tr[1..tr.len() - 1].to_string();
                    return line.to_string();
                }
                if line.starts_with('\t') || line.starts_with(' ') || !line.contains('=') {
                    return line.to_string();
                }
                let key = line.split('=').next().unwrap().trim();
                if sec == "TargetIndicator" {
                    return if key == "Additive" { "Additive=0".into() } else { line.to_string() };
                }
                if sec.is_empty() {
                    return line.to_string();
                }
                if key == "FrameCount" {
                    return format!("FrameCount={count}");
                }
                if let Some((_, v)) = settings.iter().find(|(k, _)| *k == key) {
                    return format!("{key}={v}");
                }
                if let Some((_, c)) = EQ_CON.iter().find(|(n, _)| *n == sec) {
                    match key {
                        "Red" => return format!("Red={}", c.0),
                        "Green" => return format!("Green={}", c.1),
                        "Blue" => return format!("Blue={}", c.2),
                        _ => {}
                    }
                }
                line.to_string()
            })
            .collect();
        b.fs.add_file(&real, crate::xml::to_latin1(&out.join(nl)));
    }
    b.say(format!("target ring: {key} ({count} frames)"));
    Ok(())
}

/// How a ring looks on the ground (for the app's preview), tinted `tint`.
pub fn ring_preview(tex: &RgbaImage, size: u32, tint: (u8, u8, u8)) -> RgbaImage {
    ring_preview_in(tex, size, tint, BAND)
}

/// The ring as the game lays it out (see `BAND`): x from the inner edge out.
pub fn ring_preview_in(tex: &RgbaImage, size: u32, tint: (u8, u8, u8), (inner, outer): (f32, f32)) -> RgbaImage {
    let (cx, cy) = (size as f32 / 2.0, size as f32 / 2.0);
    let r_out = size as f32 * 0.46;
    let r_in = r_out * inner / outer;
    let (tw, th) = tex.dimensions();
    RgbaImage::from_fn(size, size, |x, y| {
        let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
        let r = (dx * dx + dy * dy).sqrt();
        if r < r_in || r > r_out || r < 0.5 {
            return Rgba([0, 0, 0, 0]);
        }
        let ang = dy.atan2(dx).rem_euclid(std::f32::consts::TAU);
        let ty = ((ang / std::f32::consts::TAU) * th as f32) as u32 % th;
        let tx = (((r - r_in) / (r_out - r_in)) * (tw - 1) as f32) as u32;
        let p = tex.get_pixel(tx.min(tw - 1), ty);
        Rgba([(p[0] as u32 * tint.0 as u32 / 255) as u8, (p[1] as u32 * tint.1 as u32 / 255) as u8, (p[2] as u32 * tint.2 as u32 / 255) as u8, p[3]])
    })
}

// ---------------------------------------------------------------- halo ring

/// The halo (after DEUI's rings): a soft disc in the con color with a
/// beaded metal rim. Gray so the con color tints it; alpha blended.
pub fn halo_frame() -> RgbaImage {
    let s = 256u32;
    let beads = 28.0;
    RgbaImage::from_fn(s, s, |x, y| {
        let u = (x as f32 + 0.5) / s as f32; // 0 center .. 1 rim
        let v = (y as f32 + 0.5) / s as f32; // once around
                                             // inside: a faint glow, brighter toward the rim
        let glow = 0.10 + 0.55 * u.powf(3.0);
        let mut lum = 0.55 + 0.35 * u;
        let mut a = glow;
        // a thin bright line inside the rim
        let line = (-((u - 0.80) / 0.008).powi(2)).exp();
        lum = lum.max(0.95 * line + lum * (1.0 - line));
        a = a.max(0.9 * line);
        // the rim: a raised band with beads around it
        if u > 0.86 {
            let t = (u - 0.86) / 0.14;
            let ridge = (std::f32::consts::PI * t).sin();
            let ph = (v * beads).fract() - 0.5;
            let bead = (1.0 - ((ph / 0.22).powi(2) + ((t - 0.5) / 0.42).powi(2))).max(0.0).sqrt();
            let band = 0.55 + 0.35 * ridge;
            lum = band.max(0.6 + 0.4 * bead);
            a = (0.75 + 0.25 * ridge.max(bead)).min(1.0) * (1.0 - ((t - 0.5).abs() * 2.0).powi(8));
        }
        let l = (lum.clamp(0.0, 1.0) * 255.0) as u8;
        Rgba([l, l, l, (a.clamp(0.0, 1.0) * 255.0) as u8])
    })
}

/// Halo ring into the skin: one texture, disc settings, con colors.
pub fn halo_ring(b: &mut Builder) -> Result<()> {
    let name = b.fs.real_name("TargetIndicator.tga").unwrap_or_else(|| "TargetIndicator.tga".into());
    b.fs.add_file(&name, crate::img::io::encode_tga(&halo_frame()));
    if let Some(real) = b.fs.real_name("TargetIndicator.ini") {
        let t = crate::xml::latin1(&b.fs.read_raw(&real)?);
        let nl = if t.contains("\r\n") { "\r\n" } else { "\n" };
        let mut settings =
            vec![("FrameCount", "0".to_string()), ("Duration", "0".into()), ("TwistFactor", "1.0".into()), ("TwistSpeed", "0".into()), ("Alpha", "255".into())];
        settings.extend(band_settings(DISC, 0.0));
        let mut sec = String::new();
        let out: Vec<String> = t
            .split(nl)
            .map(|line| {
                let tr = line.trim();
                if tr.starts_with('[') && tr.ends_with(']') {
                    sec = tr[1..tr.len() - 1].to_string();
                    return line.to_string();
                }
                if line.starts_with('\t') || line.starts_with(' ') || !line.contains('=') {
                    return line.to_string();
                }
                let key = line.split('=').next().unwrap().trim();
                if sec == "TargetIndicator" {
                    return if key == "Additive" { "Additive=0".into() } else { line.to_string() };
                }
                let Some((_, c)) = EQ_CON.iter().find(|(n, _)| *n == sec) else { return line.to_string() };
                match key {
                    "Red" => return format!("Red={}", c.0),
                    "Green" => return format!("Green={}", c.1),
                    "Blue" => return format!("Blue={}", c.2),
                    _ => {}
                }
                if let Some((_, v)) = settings.iter().find(|(k, _)| *k == key) {
                    return format!("{key}={v}");
                }
                line.to_string()
            })
            .collect();
        b.fs.add_file(&real, crate::xml::to_latin1(&out.join(nl)));
    }
    b.say("target ring: halo (con-colored disc with a beaded rim)");
    Ok(())
}
