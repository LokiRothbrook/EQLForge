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
const RING_SETTINGS: [(&str, &str); 5] = [("FrameCount", "0"), ("Duration", "0"), ("TextureScale", "0.35"), ("TextureSpeed", "0.0012"), ("Alpha", "255")];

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
    if b.recipe.target_ring.style != "plasma" {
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
