//! The sixteen class sigils from the Heraldry skin's art.py (`sig_*`), drawn
//! as coverage masks. Shapes are given in unit coordinates of their box;
//! "cut" strokes (fill 0 in the original) are drawn in black.

use crate::img::canvas::Canvas;
use std::f32::consts::PI;

/// Sigil ids with display names.
pub const SIGILS: [(&str, &str); 16] = [
    ("swords", "Crossed swords"),
    ("sun", "Sun"),
    ("shield", "Shield"),
    ("bow", "Bow"),
    ("helm", "Horned helm"),
    ("leaf", "Leaf"),
    ("fist", "Fist"),
    ("lute", "Lute"),
    ("daggers", "Daggers"),
    ("totem", "Totem"),
    ("skull", "Skull"),
    ("star", "Star"),
    ("elements", "Elements"),
    ("eye", "Eye"),
    ("claws", "Claws"),
    ("axes", "Axes"),
];

/// The sigil each Heraldry class used.
pub fn class_sigil(class: &str) -> Option<&'static str> {
    let m = [
        ("warrior", "swords"),
        ("cleric", "sun"),
        ("paladin", "shield"),
        ("ranger", "bow"),
        ("shadowknight", "helm"),
        ("druid", "leaf"),
        ("monk", "fist"),
        ("bard", "lute"),
        ("rogue", "daggers"),
        ("shaman", "totem"),
        ("necromancer", "skull"),
        ("wizard", "star"),
        ("magician", "elements"),
        ("enchanter", "eye"),
        ("beastlord", "claws"),
        ("berserker", "axes"),
    ];
    m.iter().find(|(k, _)| *k == class).map(|(_, v)| *v)
}

const ON: [u8; 4] = [255, 255, 255, 255];
const CUT: [u8; 4] = [0, 0, 0, 255];

struct D<'a> {
    c: &'a mut Canvas,
    s: f32,
}

impl D<'_> {
    fn p(&self, x: f32, y: f32) -> (f32, f32) {
        (x * self.s, y * self.s)
    }
    fn poly(&mut self, pts: &[(f32, f32)], on: bool) {
        let v: Vec<(f32, f32)> = pts.iter().map(|&(x, y)| self.p(x, y)).collect();
        self.c.polygon(&v, Some(if on { ON } else { CUT }), None, 1.0);
    }
    fn line(&mut self, pts: &[(f32, f32)], on: bool, w: f32) {
        let v: Vec<(f32, f32)> = pts.iter().map(|&(x, y)| self.p(x, y)).collect();
        self.c.line(&v, if on { ON } else { CUT }, (w * self.s).floor().max(1.0), true);
    }
    fn ell(&mut self, cx: f32, cy: f32, rx: f32, ry: f32, on: bool) {
        let s = self.s;
        self.c.ellipse([(cx - rx) * s, (cy - ry) * s, (cx + rx) * s, (cy + ry) * s], Some(if on { ON } else { CUT }), None, 1.0);
    }
    fn ring(&mut self, cx: f32, cy: f32, r: f32, w: f32) {
        let s = self.s;
        self.c.ellipse([(cx - r) * s, (cy - r) * s, (cx + r) * s, (cy + r) * s], None, Some(ON), (w * s).floor().max(1.0));
    }
    #[allow(clippy::too_many_arguments)]
    fn sword(&mut self, ang: f32, length: f32, blade_w: f32, guard: f32) {
        let (ca, sa) = (ang.cos(), ang.sin());
        let r = |x: f32, y: f32| (0.5 + x * ca - y * sa, 0.5 + x * sa + y * ca);
        let l = length / 2.0;
        self.poly(&[r(-blade_w / 2.0, l * 0.35), r(-blade_w / 2.0, -l * 0.85), r(0.0, -l), r(blade_w / 2.0, -l * 0.85), r(blade_w / 2.0, l * 0.35)], true);
        self.poly(&[r(-guard / 2.0, l * 0.35), r(guard / 2.0, l * 0.35), r(guard / 2.0, l * 0.43), r(-guard / 2.0, l * 0.43)], true);
        self.poly(&[r(-0.03, l * 0.43), r(0.03, l * 0.43), r(0.03, l * 0.86), r(-0.03, l * 0.86)], true);
        let (px, py) = r(0.0, l * 0.93);
        self.ell(px, py, 0.05, 0.05, true);
    }
}

fn lin(n: usize, a: f32, b: f32) -> impl Iterator<Item = f32> {
    (0..n).map(move |i| a + (b - a) * i as f32 / (n - 1) as f32)
}

fn draw(d: &mut D, name: &str) {
    match name {
        "sun" => {
            for i in 0..16 {
                let a = i as f32 * PI / 8.0;
                let (l, w) = if i % 2 == 0 { (0.46, 0.07) } else { (0.36, 0.05) };
                d.poly(
                    &[
                        (0.5 + 0.2 * (a - w * 2.0).cos(), 0.5 + 0.2 * (a - w * 2.0).sin()),
                        (0.5 + l * a.cos(), 0.5 + l * a.sin()),
                        (0.5 + 0.2 * (a + w * 2.0).cos(), 0.5 + 0.2 * (a + w * 2.0).sin()),
                    ],
                    true,
                );
            }
            d.ell(0.5, 0.5, 0.22, 0.22, true);
            d.ell(0.5, 0.5, 0.15, 0.15, false);
            d.poly(&[(0.47, 0.38), (0.53, 0.38), (0.53, 0.62), (0.47, 0.62)], true);
            d.poly(&[(0.40, 0.46), (0.60, 0.46), (0.60, 0.52), (0.40, 0.52)], true);
        }
        "shield" => {
            d.poly(&[(0.18, 0.12), (0.82, 0.12), (0.82, 0.48), (0.72, 0.70), (0.5, 0.90), (0.28, 0.70), (0.18, 0.48)], true);
            d.poly(&[(0.25, 0.18), (0.75, 0.18), (0.75, 0.47), (0.67, 0.65), (0.5, 0.82), (0.33, 0.65), (0.25, 0.47)], false);
            d.poly(&[(0.46, 0.22), (0.54, 0.22), (0.54, 0.76), (0.46, 0.76)], true);
            d.poly(&[(0.30, 0.36), (0.70, 0.36), (0.70, 0.44), (0.30, 0.44)], true);
        }
        "bow" => {
            let arc: Vec<(f32, f32)> = lin(30, 0.0, PI).map(|t| (0.30 + 0.32 * t.sin() * 0.9, 0.5 - 0.42 * t.cos())).collect();
            d.line(&arc, true, 0.06);
            d.line(&[(0.30, 0.08), (0.30, 0.92)], true, 0.018);
            d.line(&[(0.12, 0.5), (0.86, 0.5)], true, 0.03);
            d.poly(&[(0.92, 0.5), (0.80, 0.44), (0.80, 0.56)], true);
            d.poly(&[(0.12, 0.5), (0.05, 0.43), (0.16, 0.43), (0.21, 0.5), (0.16, 0.57), (0.05, 0.57)], true);
        }
        "helm" => {
            d.poly(&[(0.25, 0.30), (0.35, 0.16), (0.65, 0.16), (0.75, 0.30), (0.76, 0.66), (0.62, 0.84), (0.38, 0.84), (0.24, 0.66)], true);
            d.poly(&[(0.31, 0.42), (0.47, 0.42), (0.47, 0.50), (0.31, 0.47)], false);
            d.poly(&[(0.53, 0.42), (0.69, 0.42), (0.69, 0.47), (0.53, 0.50)], false);
            d.poly(&[(0.48, 0.50), (0.52, 0.50), (0.52, 0.80), (0.48, 0.80)], false);
            for s in [-1.0, 1.0] {
                d.line(&[(0.5 + s * 0.24, 0.30), (0.5 + s * 0.36, 0.18), (0.5 + s * 0.40, 0.04)], true, 0.06);
            }
        }
        "leaf" => {
            let mut pts: Vec<(f32, f32)> = lin(40, 0.0, 1.0)
                .map(|t| {
                    let y = 0.10 + 0.78 * t;
                    let w = 0.30 * (PI * t).sin().max(0.0).powf(0.8) * (1.0 + 0.12 * (t * 6.0 * PI).sin());
                    (0.5 - w, y)
                })
                .collect();
            let back: Vec<(f32, f32)> = pts.iter().rev().map(|&(x, y)| (1.0 - x, y)).collect();
            pts.extend(back);
            d.poly(&pts, true);
            d.line(&[(0.5, 0.12), (0.5, 0.95)], false, 0.025);
            for t in [0.3, 0.45, 0.6, 0.72] {
                let y = 0.10 + 0.78 * t;
                d.line(&[(0.5, y + 0.06), (0.32, y - 0.04)], false, 0.018);
                d.line(&[(0.5, y + 0.06), (0.68, y - 0.04)], false, 0.018);
            }
        }
        "fist" => {
            d.ring(0.5, 0.5, 0.44, 0.05);
            d.poly(&[(0.30, 0.40), (0.68, 0.40), (0.72, 0.50), (0.70, 0.70), (0.58, 0.78), (0.36, 0.78), (0.30, 0.66)], true);
            for i in 0..4 {
                let x = 0.33 + i as f32 * 0.09;
                d.ell(x + 0.04, 0.38, 0.05, 0.06, true);
            }
            d.poly(&[(0.26, 0.48), (0.36, 0.46), (0.40, 0.58), (0.30, 0.62)], true);
            for i in 1..4 {
                let x = 0.33 + i as f32 * 0.09;
                d.line(&[(x, 0.36), (x, 0.48)], false, 0.015);
            }
        }
        "lute" => {
            d.ell(0.42, 0.62, 0.24, 0.27, true);
            d.ell(0.42, 0.62, 0.07, 0.07, false);
            d.line(&[(0.52, 0.42), (0.80, 0.10)], true, 0.07);
            d.poly(&[(0.76, 0.06), (0.88, 0.02), (0.92, 0.10), (0.82, 0.16)], true);
            for o in [-0.02, 0.0, 0.02] {
                d.line(&[(0.30 + o, 0.80 + o), (0.80 + o, 0.12 + o)], false, 0.008);
            }
        }
        "daggers" => {
            d.sword(-0.7, 0.78, 0.09, 0.22);
            d.sword(0.7, 0.78, 0.09, 0.22);
        }
        "totem" => {
            d.poly(&[(0.34, 0.10), (0.66, 0.10), (0.66, 0.92), (0.34, 0.92)], true);
            for y in [0.18, 0.46] {
                d.ell(0.43, y + 0.04, 0.04, 0.035, false);
                d.ell(0.57, y + 0.04, 0.04, 0.035, false);
                d.poly(&[(0.42, y + 0.13), (0.58, y + 0.13), (0.58, y + 0.17), (0.42, y + 0.17)], false);
            }
            d.line(&[(0.34, 0.40), (0.66, 0.40)], false, 0.02);
            d.line(&[(0.34, 0.68), (0.66, 0.68)], false, 0.02);
            for s in [-1.0, 1.0] {
                d.poly(&[(0.5 + s * 0.16, 0.34), (0.5 + s * 0.46, 0.22), (0.5 + s * 0.40, 0.34), (0.5 + s * 0.46, 0.40), (0.5 + s * 0.16, 0.44)], true);
            }
            d.poly(&[(0.40, 0.76), (0.60, 0.76), (0.56, 0.88), (0.44, 0.88)], false);
        }
        "skull" => {
            d.ell(0.5, 0.42, 0.30, 0.30, true);
            d.poly(&[(0.32, 0.55), (0.68, 0.55), (0.64, 0.80), (0.36, 0.80)], true);
            d.ell(0.39, 0.46, 0.085, 0.095, false);
            d.ell(0.61, 0.46, 0.085, 0.095, false);
            d.poly(&[(0.5, 0.56), (0.46, 0.64), (0.54, 0.64)], false);
            for i in 0..5 {
                let x = 0.38 + i as f32 * 0.06;
                d.line(&[(x, 0.70), (x, 0.80)], false, 0.018);
            }
            for s in [-1.0, 1.0] {
                d.line(&[(0.5 - s * 0.40, 0.84), (0.5 + s * 0.40, 0.96)], true, 0.045);
            }
        }
        "star" => {
            for i in 0..8 {
                let a = i as f32 * PI / 4.0 - PI / 2.0;
                let l = if i % 2 == 0 { 0.46 } else { 0.30 };
                d.poly(
                    &[
                        (0.5 + 0.10 * (a - 0.6).cos(), 0.5 + 0.10 * (a - 0.6).sin()),
                        (0.5 + l * a.cos(), 0.5 + l * a.sin()),
                        (0.5 + 0.10 * (a + 0.6).cos(), 0.5 + 0.10 * (a + 0.6).sin()),
                    ],
                    true,
                );
            }
            d.ell(0.5, 0.5, 0.12, 0.12, true);
            d.ring(0.5, 0.5, 0.40, 0.02);
        }
        "elements" => {
            d.ring(0.5, 0.5, 0.44, 0.04);
            d.line(&[(0.5, 0.14), (0.82, 0.70), (0.18, 0.70), (0.5, 0.14)], true, 0.035);
            d.line(&[(0.5, 0.86), (0.82, 0.30), (0.18, 0.30), (0.5, 0.86)], true, 0.035);
            d.poly(&[(0.5, 0.28), (0.60, 0.46), (0.58, 0.62), (0.5, 0.70), (0.42, 0.62), (0.40, 0.46)], true);
        }
        "eye" => {
            let lid = |a: f32, b: f32, h: f32| -> Vec<(f32, f32)> {
                let mut v: Vec<(f32, f32)> = lin(30, 0.0, 1.0).map(|t| (a + b * t, 0.5 - h * (PI * t).sin())).collect();
                v.extend(lin(30, 1.0, 0.0).map(|t| (a + b * t, 0.5 + h * (PI * t).sin())));
                v
            };
            d.poly(&lid(0.08, 0.84, 0.26), true);
            d.poly(&lid(0.15, 0.70, 0.19), false);
            d.ell(0.5, 0.5, 0.15, 0.15, true);
            d.ell(0.5, 0.5, 0.06, 0.06, false);
            for i in 0..5 {
                let a = PI + i as f32 * PI / 4.0;
                d.line(&[(0.5 + 0.30 * a.cos(), 0.5 + 0.30 * a.sin() - 0.02), (0.5 + 0.44 * a.cos(), 0.5 + 0.44 * a.sin() - 0.04)], true, 0.03);
            }
        }
        "claws" => {
            for i in 0..3 {
                let x = 0.28 + i as f32 * 0.22;
                let pts: Vec<(f32, f32)> = lin(20, 0.0, 1.0).map(|t| (x - 0.06 + 0.10 * t + 0.08 * (t * 2.2).sin(), 0.10 + 0.80 * t)).collect();
                let wv = |j: usize| 0.05 * (PI * j as f32 / 19.0).sin() + 0.005;
                let mut poly: Vec<(f32, f32)> = pts.iter().enumerate().map(|(j, &(px, py))| (px - wv(j), py)).collect();
                poly.extend(pts.iter().enumerate().rev().map(|(j, &(px, py))| (px + wv(j), py)));
                d.poly(&poly, true);
            }
        }
        "axes" => {
            for s in [-1.0f32, 1.0] {
                let ang = s * 0.6;
                let (ca, sa) = (ang.cos(), ang.sin());
                let r = |x: f32, y: f32| (0.5 + x * ca - y * sa, 0.5 + x * sa + y * ca);
                d.poly(&[r(-0.025, -0.42), r(0.025, -0.42), r(0.025, 0.44), r(-0.025, 0.44)], true);
                d.poly(&[r(0.02, -0.38), r(0.24, -0.46), r(0.30, -0.30), r(0.24, -0.14), r(0.02, -0.22)], true);
                d.poly(&[r(-0.02, -0.38), r(-0.24, -0.46), r(-0.30, -0.30), r(-0.24, -0.14), r(-0.02, -0.22)], true);
            }
        }
        _ => {
            d.sword(-0.6, 0.9, 0.07, 0.28);
            d.sword(0.6, 0.9, 0.07, 0.28);
        }
    }
}

/// Coverage mask (0..1) of a sigil, `px` x `px` (draw at the size you need;
/// pass a supersampled size and box it down for smooth edges).
pub fn sigil_mask(name: &str, px: u32) -> Vec<f32> {
    crate::paint::heraldry::mask_of(px, px, |c| {
        let mut d = D { c, s: px as f32 };
        draw(&mut d, name);
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sigil_draws() {
        let px = 96u32;
        let mut sheet = image::GrayImage::new(px * 8, px * 2);
        for (i, (id, _)) in SIGILS.iter().enumerate() {
            let m = sigil_mask(id, px);
            let cov = m.iter().sum::<f32>() / m.len() as f32;
            assert!(cov > 0.04 && cov < 0.75, "{id} coverage {cov}");
            for (j, v) in m.iter().enumerate() {
                let (x, y) = (j as u32 % px, j as u32 / px);
                sheet.put_pixel((i as u32 % 8) * px + x, (i as u32 / 8) * px + y, image::Luma([(v * 255.0) as u8]));
            }
        }
        if let Ok(p) = std::env::var("EQLF_SIGIL_SHEET") {
            sheet.save(p).unwrap();
        }
    }
}
