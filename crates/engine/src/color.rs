//! Colors: HSV helpers, hex parsing and the palette remap.
//!
//! Every Neon texture is designed in the purple palette. A palette re-maps the
//! violet..magenta hue band (the "design band") to its own main..accent
//! colors when pixels are written, so nothing is repainted per theme. Colors
//! outside the band keep their meaning (HP red, mana blue, con colors, bag
//! colors). Port of `theme.py`, generalized so any picked color works.

use crate::img::ops::Rgb;
use serde::{Deserialize, Serialize};

pub const VIOLET: f32 = 270.0;
pub const MAGENTA: f32 = 310.0;
const BAND_LO: f32 = 246.0;
const BAND_LO_FADE: f32 = 230.0;
const BAND_HI: f32 = 330.0;
const BAND_HI_FADE: f32 = 338.0;

/// Design colors the multipliers are relative to (NEON and HOT).
pub const DESIGN_MAIN: Rgb = (168, 85, 255);
pub const DESIGN_ACCENT: Rgb = (255, 70, 214);

pub fn hsv(r: f32, g: f32, b: f32) -> (f32, f32, f32) {
    let mx = r.max(g).max(b);
    let mn = r.min(g).min(b);
    let d = mx - mn;
    let mut h = 0.0;
    if d > 1e-6 {
        h = if mx == r {
            ((g - b) / d).rem_euclid(6.0)
        } else if mx == g {
            (b - r) / d + 2.0
        } else {
            (r - g) / d + 4.0
        };
    }
    let s = if mx > 1e-6 { d / mx } else { 0.0 };
    (h * 60.0, s, mx)
}

pub fn rgb_from_hsv(h: f32, s: f32, v: f32) -> (f32, f32, f32) {
    let h = h.rem_euclid(360.0) / 60.0;
    let i = h.floor() as i32 % 6;
    let f = h - h.floor();
    let (p, q, t) = (v * (1.0 - s), v * (1.0 - s * f), v * (1.0 - s * (1.0 - f)));
    match i {
        0 => (v, t, p),
        1 => (q, v, p),
        2 => (p, v, t),
        3 => (p, q, v),
        4 => (t, p, v),
        _ => (v, p, q),
    }
}

pub fn smooth(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

pub fn parse_hex(s: &str) -> Option<Rgb> {
    let s = s.trim().trim_start_matches('#');
    if s.len() != 6 {
        return None;
    }
    let v = u32::from_str_radix(s, 16).ok()?;
    Some(((v >> 16) as u8, (v >> 8) as u8, v as u8))
}

pub fn to_hex(c: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2)
}

/// One end of the remap: hue plus saturation / value multipliers relative
/// to the design color.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Anchor {
    pub hue: f32,
    pub sat: f32,
    pub val: f32,
}

impl Anchor {
    pub fn violet() -> Anchor {
        Anchor { hue: VIOLET, sat: 1.0, val: 1.0 }
    }

    pub fn magenta() -> Anchor {
        Anchor { hue: MAGENTA, sat: 1.0, val: 1.0 }
    }

    /// Anchor that turns `design` (whose band hue is `anchor_hue`) into `picked`.
    pub fn from_pick(picked: Rgb, design: Rgb, anchor_hue: f32) -> Anchor {
        let (h, s, v) = hsv(picked.0 as f32 / 255.0, picked.1 as f32 / 255.0, picked.2 as f32 / 255.0);
        let (dh, ds, dv) = hsv(design.0 as f32 / 255.0, design.1 as f32 / 255.0, design.2 as f32 / 255.0);
        // greys have no hue: keep the band hue so nothing jumps around
        let hue = if s < 0.02 { anchor_hue } else { (anchor_hue + (h - dh)).rem_euclid(360.0) };
        Anchor { hue, sat: s / ds.max(1e-6), val: v / dv.max(1e-6) }
    }

    /// The color this anchor gives the design color.
    pub fn apply_to(&self, design: Rgb, anchor_hue: f32) -> Rgb {
        let (dh, ds, dv) = hsv(design.0 as f32 / 255.0, design.1 as f32 / 255.0, design.2 as f32 / 255.0);
        let hue = dh + (self.hue - anchor_hue);
        let (r, g, b) = rgb_from_hsv(hue, (ds * self.sat).clamp(0.0, 1.0), (dv * self.val).clamp(0.0, 1.0));
        let u = |x: f32| (x * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
        (u(r), u(g), u(b))
    }
}

/// A resolved palette remap. `None` anchors = the design palette itself.
#[derive(Clone, Debug, PartialEq)]
pub struct Remap {
    pub main: Anchor,
    pub accent: Anchor,
    /// Greyscale themes with light window backgrounds: (darkest grey, gain).
    pub light_bg: Option<(f32, f32)>,
}

impl Remap {
    pub fn from_colors(main: Rgb, accent: Rgb, light_bg: Option<(f32, f32)>) -> Remap {
        Remap {
            main: Anchor::from_pick(main, DESIGN_MAIN, VIOLET),
            accent: Anchor::from_pick(accent, DESIGN_ACCENT, MAGENTA),
            light_bg,
        }
    }

    pub fn identity() -> Remap {
        Remap { main: Anchor { hue: VIOLET, sat: 1.0, val: 1.0 }, accent: Anchor { hue: MAGENTA, sat: 1.0, val: 1.0 }, light_bg: None }
    }

    pub fn is_identity(&self) -> bool {
        let close = |a: &Anchor, h: f32| (a.hue - h).abs() < 0.5 && (a.sat - 1.0).abs() < 0.01 && (a.val - 1.0).abs() < 0.01;
        close(&self.main, VIOLET) && close(&self.accent, MAGENTA) && self.light_bg.is_none()
    }

    pub fn greyscale(&self) -> bool {
        self.main.sat.max(self.accent.sat) <= 0.1
    }

    /// Remap one color (0..1 floats). `text` keeps themed text visibly colored.
    pub fn remap(&self, r: f32, g: f32, b: f32, text: bool) -> (f32, f32, f32) {
        let (hm, sm, vm) = (self.main.hue, self.main.sat, self.main.val);
        let (mut ha, sa, va) = (self.accent.hue, self.accent.sat, self.accent.val);
        if ha < hm - 180.0 {
            ha += 360.0;
        } else if ha > hm + 180.0 {
            ha -= 360.0;
        }
        let (h, s, v) = hsv(r, g, b);
        let mut w = smooth(BAND_LO_FADE, BAND_LO, h) * (1.0 - smooth(BAND_HI, BAND_HI_FADE, h));
        w *= smooth(0.02, 0.10, s);
        if w <= 0.0 {
            return (r, g, b);
        }
        let t = ((h - VIOLET) / (MAGENTA - VIOLET)).clamp(0.0, 1.0);
        let mut nh = hm + (ha - hm) * t;
        if h < VIOLET {
            nh += (h - VIOLET) * 0.5;
        }
        if h > MAGENTA {
            nh += (h - MAGENTA) * 0.5;
        }
        let smul = sm + (sa - sm) * t;
        let vmul = vm + (va - vm) * t;
        let mut ns = (s * smul).clamp(0.0, 1.0);
        if text && sm.max(sa) > 0.1 && s > 0.3 {
            ns = ns.max(0.38);
        }
        let nv = (v * vmul).clamp(0.0, 1.0);
        let (nr, ng, nb) = rgb_from_hsv(nh, ns, nv);
        (r * (1.0 - w) + nr * w, g * (1.0 - w) + ng * w, b * (1.0 - w) + nb * w)
    }

    pub fn remap_rgb(&self, c: Rgb, text: bool) -> Rgb {
        if self.is_identity() {
            return c;
        }
        let (r, g, b) = self.remap(c.0 as f32 / 255.0, c.1 as f32 / 255.0, c.2 as f32 / 255.0, text);
        let u = |x: f32| (x * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
        (u(r), u(g), u(b))
    }

    /// Remap an RGBA image in place; `mask(x, y)` picks the pixels to touch.
    pub fn remap_image<F: Fn(u32, u32) -> bool>(&self, img: &mut image::RgbaImage, mask: F) {
        if self.is_identity() {
            return;
        }
        for (x, y, p) in img.enumerate_pixels_mut() {
            if !mask(x, y) {
                continue;
            }
            let c = self.remap_rgb((p[0], p[1], p[2]), false);
            p[0] = c.0;
            p[1] = c.1;
            p[2] = c.2;
        }
    }

    /// Greyscale palettes: nebula-style backgrounds also carry blues outside
    /// the band, so the whole image turns grey at the palette's brightness.
    pub fn grey_background(&self, img: &mut image::RgbaImage) {
        if !self.greyscale() {
            return;
        }
        for p in img.pixels_mut() {
            let (r, g, b) = (p[0] as f32, p[1] as f32, p[2] as f32);
            let mut v = r.max(g).max(b) * 0.55 + (r + g + b) / 3.0 * 0.45;
            v = match self.light_bg {
                Some((lo, gain)) => (lo + v * gain).clamp(0.0, 255.0),
                None => (v * self.main.val).clamp(0.0, 255.0),
            };
            let u = (v + 0.5) as u8;
            p[0] = u;
            p[1] = u;
            p[2] = u;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_keeps_design() {
        let r = Remap::from_colors(DESIGN_MAIN, DESIGN_ACCENT, None);
        assert!(r.is_identity());
        assert_eq!(r.remap_rgb((150, 72, 250), false), (150, 72, 250));
    }

    #[test]
    fn pick_roundtrip() {
        let a = Anchor { hue: 186.0, sat: 1.0, val: 1.0 };
        let c = a.apply_to(DESIGN_MAIN, VIOLET);
        let b = Anchor::from_pick(c, DESIGN_MAIN, VIOLET);
        assert!((b.hue - 186.0).abs() < 1.0 && (b.sat - 1.0).abs() < 0.02 && (b.val - 1.0).abs() < 0.02);
    }

    #[test]
    fn outside_band_untouched() {
        let r = Remap { main: Anchor { hue: 186.0, sat: 1.0, val: 1.0 }, accent: Anchor { hue: 214.0, sat: 1.0, val: 1.0 }, light_bg: None };
        assert_eq!(r.remap_rgb((200, 40, 40), false), (200, 40, 40));
    }
}
