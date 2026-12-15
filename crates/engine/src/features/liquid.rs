//! Liquid gauge bars: a sloshing surface, swirling currents, soft caustics
//! and rising bubbles in every bar the game tints. Five out-of-step copies
//! (own bubbles, own speed) so neighboring bars never ripple together.
//! Port of extras.py `paint_liquid_frames` / `gauge_liquid` / `desync_gauge_fills`.

use crate::build::Builder;
use anyhow::Result;
use image::{Rgba, RgbaImage};
use rand::{Rng, SeedableRng};
use rayon::prelude::*;
use std::f32::consts::{PI, TAU};

const W: u32 = 256;
const H: u32 = 32;
const FRAMES: u32 = 96;
const CYCLES: f32 = 2.0;
const COPY_MS: [u32; 5] = [100, 104, 108, 112, 116];
const WAVE: f32 = 1.4;
const LINE: f32 = 0.85;
const ABOVE: f32 = 0.70;
const BUBBLE_RISE: (f32, f32) = (6.0, 8.0);
const BUBBLE_SIZE: f32 = 1.05;
const BUBBLE_BRIGHT: f32 = 1.55;
const BUBBLE_RIM: f32 = 0.45;
const BUBBLE_EDGE: f32 = 0.16;

struct Bubble {
    u0: f32,
    ph: f32,
    ry: f32,
    sway: f32,
    br: f32,
    dur: f32,
}

fn bubbles(variant: usize) -> Vec<Bubble> {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(if variant == 0 { 11 } else { 11 + 97 * variant as u64 });
    // u64, not usize: the 32-bit browser build must draw the same bubbles
    let nb = rng.gen_range(5..=8u64) as usize;
    let loop_s = FRAMES as f32 * COPY_MS[variant] as f32 / 1000.0;
    let mut spots: Vec<f32> = vec![];
    for _ in 0..400 {
        if spots.len() == nb {
            break;
        }
        let c: f32 = rng.gen_range(0.0..1.0);
        if spots.iter().all(|q| (c - q).abs().min(1.0 - (c - q).abs()) > 0.55 / nb as f32) {
            spots.push(c);
        }
    }
    spots
        .into_iter()
        .map(|u0| Bubble {
            u0,
            ph: rng.gen_range(0.0..1.0),
            ry: rng.gen_range(3.4..5.2),
            sway: rng.gen_range(0.006..0.016),
            br: rng.gen_range(0.40..0.55),
            dur: rng.gen_range(BUBBLE_RISE.0..BUBBLE_RISE.1) / loop_s,
        })
        .collect()
}

fn frame(variant: usize, i: u32, bub: &[Bubble]) -> RgbaImage {
    let off = (variant as f32 * FRAMES as f32 / COPY_MS.len() as f32).round() as u32;
    let t_b = i as f32 / FRAMES as f32;
    let t = ((i + off) % FRAMES) as f32 / FRAMES as f32 * CYCLES;
    let (wf, hf) = (W as f32, H as f32);
    RgbaImage::from_fn(W, H, |x, y| {
        let u = x as f32 / wf;
        let v = (y as f32 + 0.5) / hf;
        let surf = 0.21 + WAVE * (0.045 * (TAU * (2.0 * u - t)).sin() + 0.025 * (TAU * (3.0 * u + t) + 1.7).sin());
        let depth = ((v - surf) / (1.0 - surf)).clamp(0.0, 1.0);
        let dv = v - surf;
        let mut above = (0.5 - dv / 0.09).clamp(0.0, 1.0);
        above = above * above * (3.0 - 2.0 * above);
        let mut lum = 0.97 - 0.45 * depth.powf(1.25);
        let wu = u + 0.06 * (TAU * (u - t) + 2.6 * v).sin() + 0.03 * (TAU * (2.0 * u + t) + 4.0 * v).sin();
        let flow = 0.6 * (TAU * (2.0 * wu - t) + 3.0 * v).sin() + 0.4 * (TAU * (3.0 * wu - 2.0 * t) - 2.2 * v + 1.1).sin();
        lum *= 1.0 + 0.15 * flow * (0.35 + 0.65 * depth);
        let c = (TAU * (4.0 * wu - 2.0 * t) + 5.0 * v).sin() * (TAU * (3.0 * wu + t) - 3.0 * v + 0.6).sin();
        lum += (1.0 - lum) * 0.30 * c.max(0.0).powi(3) * (0.3 + 0.7 * depth);
        let (px, py) = (x as f32, y as f32 + 0.5);
        for bb in bub {
            let ry = bb.ry * BUBBLE_SIZE;
            let br = bb.br * BUBBLE_BRIGHT;
            let rel = (t_b - bb.ph).rem_euclid(1.0);
            if rel >= bb.dur {
                continue;
            }
            let prog = rel / bb.dur;
            let fade = (PI * prog).sin().powf(1.5);
            let bu = (bb.u0 + bb.sway * (TAU * (2.0 * t_b + bb.ph)).sin()).rem_euclid(1.0);
            let by = (0.90 - prog * 0.58) * hf;
            let rx = ry * 0.6;
            let dx = (px - bu * wf + wf / 2.0).rem_euclid(wf) - wf / 2.0;
            let d = ((dx / rx).powi(2) + ((py - by) / ry).powi(2)).sqrt();
            let disc = (-(d / 0.9).powi(2)).exp();
            let ring = (-((d - 0.8) / 0.35).powi(2)).exp();
            let hi = (-(((dx + 0.3 * rx) / (0.45 * rx)).powi(2) + ((py - by + 0.3 * ry) / (0.45 * ry)).powi(2))).exp();
            lum *= 1.0 - BUBBLE_EDGE * fade * (-((d - 1.25) / 0.25).powi(2)).exp();
            lum += (1.0 - lum) * br.min(0.95) * fade * (0.55 * disc + BUBBLE_RIM * ring + 0.45 * hi);
        }
        lum = lum * (1.0 - above) + (ABOVE + 0.08 * (v / surf.max(1e-3))) * above;
        lum += (1.0 - lum) * (LINE * (-(dv / 0.055).powi(2)).exp() + 0.22 * (-((dv - 0.10) / 0.08).powi(2)).exp());
        lum += 0.08 * (-((v - 0.97) / 0.045).powi(2)).exp();
        let l = (lum * 255.0).clamp(0.0, 255.0) as u8;
        Rgba([l, l, l, 255])
    })
}

pub fn gauge_liquid(b: &mut Builder) -> Result<()> {
    if b.rect("A_GaugeFill").is_none() {
        return Ok(());
    }
    let rows = 1024 / (H + 2);
    let textures: Vec<(usize, RgbaImage)> = (0..COPY_MS.len())
        .into_par_iter()
        .map(|k| {
            let bub = bubbles(k);
            let mut tex = RgbaImage::new(1024, 1024);
            for i in 0..FRAMES {
                let f = frame(k, i, &bub);
                crate::img::ops::blit(&mut tex, &f, ((i / rows) * W) as i64, ((i % rows) * (H + 2)) as i64);
            }
            (k, tex)
        })
        .collect();
    for (k, tex) in textures {
        let name = if k == 0 { "eqlf_liquid.tga".to_string() } else { format!("eqlf_liquid{k}.tga") };
        let frames: Vec<_> = (0..FRAMES).map(|i| (name.clone(), (i / rows) * W, (i % rows) * (H + 2), W, H, COPY_MS[k])).collect();
        b.register_texture(&name, tex, false)?;
        if k == 0 {
            b.retarget("A_GaugeFill", &frames);
        } else {
            b.add_anim(&format!("A_EFLiquid{k}"), &frames)?;
        }
    }
    let n = desync(b);
    b.say(format!("liquid gauge bars ({FRAMES} frames, {} copies, {n} bars moved to other copies)", COPY_MS.len()));
    Ok(())
}

/// Preview only: one still liquid frame in the bars, so the main preview
/// shows liquid without painting the whole animation.
pub fn gauge_liquid_still(b: &mut Builder) -> Result<()> {
    if b.rect("A_GaugeFill").is_none() {
        return Ok(());
    }
    let bub = bubbles(0);
    let mut tex = RgbaImage::new(W, H);
    crate::img::ops::blit(&mut tex, &frame(0, FRAMES / 3, &bub), 0, 0);
    b.register_texture("eqlf_liquid.tga", tex, false)?;
    b.retarget("A_GaugeFill", &[("eqlf_liquid.tga".to_string(), 0, 0, W, H, COPY_MS[0])]);
    Ok(())
}

/// Give the bars in each window different liquid copies (document order).
fn desync(b: &mut Builder) -> usize {
    let mut total = 0;
    for name in b.fs.xml_names() {
        if !name.starts_with("EQUI_") {
            continue;
        }
        let Ok(x) = b.fs.xml(&name) else { continue };
        if !x.contains("<Fill>A_GaugeFill</Fill>") {
            continue;
        }
        let mut i = 0usize;
        x.replace_all(r#"(<Gauge\s+item\s*=\s*"[^"]+"\s*>)(.*?)(</Gauge>)"#, |c| {
            let body = crate::xml::cap(c, 2);
            if !body.contains("<Fill>A_GaugeFill</Fill>") {
                return None;
            }
            let k = i % COPY_MS.len();
            i += 1;
            if k == 0 {
                return None;
            }
            total += 1;
            Some(format!(
                "{}{}{}",
                crate::xml::cap(c, 1),
                body.replacen("<Fill>A_GaugeFill</Fill>", &format!("<Fill>A_EFLiquid{k}</Fill>"), 1),
                crate::xml::cap(c, 3)
            ))
        });
    }
    total
}

/// Preview frames: three bars (health, mana, endurance at 82/64/93%) tinted
/// like the game does, every second frame of the loop.
pub fn preview_frames(r: &crate::recipe::Recipe) -> Vec<RgbaImage> {
    use crate::color::parse_hex;
    let g = &r.gauges;
    let cols = [parse_hex(&g.hp).unwrap_or((200, 40, 40)), parse_hex(&g.mana).unwrap_or((28, 118, 236)), parse_hex(&g.endurance).unwrap_or((228, 138, 22))];
    let fills = [0.82f32, 0.64, 0.93];
    let bubs: Vec<Vec<Bubble>> = (0..3).map(bubbles).collect();
    let (bw, bh, gap) = (300u32, 14u32, 8u32);
    (0..FRAMES)
        .into_par_iter()
        .step_by(2)
        .map(|i| {
            let mut out = RgbaImage::from_pixel(bw + 16, 3 * bh + 2 * gap + 16, Rgba([16, 15, 19, 255]));
            for (k, col) in cols.iter().enumerate() {
                let f = frame(k, i, &bubs[k]);
                let f = image::imageops::resize(&f, bw, bh, image::imageops::FilterType::Triangle);
                let y0 = 8 + k as u32 * (bh + gap);
                let wfill = (bw as f32 * fills[k]) as u32;
                for y in 0..bh {
                    for x in 0..bw {
                        let p = if x < wfill {
                            let l = f.get_pixel(x, y)[0] as f32 / 255.0;
                            Rgba([(col.0 as f32 * l) as u8, (col.1 as f32 * l) as u8, (col.2 as f32 * l) as u8, 255])
                        } else {
                            Rgba([34, 32, 38, 255])
                        };
                        out.put_pixel(8 + x, y0 + y, p);
                    }
                }
            }
            out
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn liquid_preview_frames_move() {
        let f = super::preview_frames(&crate::recipe::Recipe::default());
        assert_eq!(f.len(), 48);
        assert_ne!(f[0], f[10], "frames should differ");
        if let Ok(dir) = std::env::var("EQLF_TEST_OUT") {
            f[0].save(format!("{dir}/liquid0.png")).unwrap();
        }
    }
}
