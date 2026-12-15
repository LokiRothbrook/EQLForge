//! Cursors: the Neon set (its own colors, or the player's fill / border / glow) and the
//! Fantasy set (embossed metal with a gem and the class weapon, from Heraldry / Reliquary /
//! Mythos). No image files needed. Static only: the game shows just the first frame of an
//! animated cursor. Port of extras.py `make_cursors`.

use crate::build::Builder;
use crate::color::parse_hex;
use crate::img::canvas::{cola, Canvas};
use crate::img::ops::{self, Rgb};
use crate::paint::neon as N;
use crate::recipe::Recipe;
use anyhow::Result;
use image::RgbaImage;

/// Windows .cur (32-bit BGRA + AND mask), like the Python `write_cur`.
pub fn encode_cur(img: &RgbaImage, hot: (u16, u16)) -> Vec<u8> {
    let (w, h) = img.dimensions();
    let mut bgra = Vec::with_capacity((w * h * 4) as usize);
    let mut mask = Vec::new();
    for y in (0..h).rev() {
        let mut bits: u32 = 0;
        for x in 0..w {
            let p = img.get_pixel(x, y);
            bgra.extend_from_slice(&[p[2], p[1], p[0], p[3]]);
            if p[3] == 0 && x < 32 {
                bits |= 1 << (31 - x);
            }
        }
        mask.extend_from_slice(&bits.to_be_bytes());
    }
    let mut bih = Vec::new();
    bih.extend_from_slice(&40u32.to_le_bytes());
    bih.extend_from_slice(&(w as i32).to_le_bytes());
    bih.extend_from_slice(&((h * 2) as i32).to_le_bytes());
    bih.extend_from_slice(&1u16.to_le_bytes());
    bih.extend_from_slice(&32u16.to_le_bytes());
    bih.extend_from_slice(&0u32.to_le_bytes());
    bih.extend_from_slice(&((bgra.len() + mask.len()) as u32).to_le_bytes());
    bih.extend_from_slice(&[0u8; 16]);
    let img_len = (bih.len() + bgra.len() + mask.len()) as u32;
    let mut out = Vec::new();
    out.extend_from_slice(&[0, 0, 2, 0, 1, 0]);
    out.extend_from_slice(&[w as u8, h as u8, 0, 0]);
    out.extend_from_slice(&hot.0.to_le_bytes());
    out.extend_from_slice(&hot.1.to_le_bytes());
    out.extend_from_slice(&img_len.to_le_bytes());
    out.extend_from_slice(&22u32.to_le_bytes());
    out.extend(bih);
    out.extend(bgra);
    out.extend(mask);
    out
}

const ARROW: [(f32, f32); 7] = [(1.0, 1.0), (1.0, 21.0), (6.0, 16.5), (9.6, 24.5), (12.6, 23.2), (9.2, 15.4), (15.5, 15.4)];

fn arrow(c: &mut Canvas, k: f32, fill: [u8; 4], outline: [u8; 4]) {
    let pts: Vec<(f32, f32)> = ARROW.iter().map(|(x, y)| (x * k, y * k)).collect();
    c.polygon(&pts, Some(fill), None, 1.0);
    let mut closed = pts.clone();
    closed.push(pts[0]);
    c.line(&closed, outline, (1.3 * k).floor(), true);
}

fn sword(c: &mut Canvas, k: f32, ox: f32, oy: f32, col: [u8; 4], dark: [u8; 4]) {
    let p = |x: f32, y: f32| ((ox + x) * k, (oy + y) * k);
    c.line(&[p(0.0, 12.0), p(11.0, 1.0)], dark, (3.4 * k).floor(), false);
    c.line(&[p(0.0, 12.0), p(11.0, 1.0)], col, (1.7 * k).floor(), false);
    c.line(&[p(1.5, 6.5), p(5.5, 10.5)], col, (1.7 * k).floor(), false);
    c.line(&[p(-1.5, 13.5), p(1.2, 10.8)], col, (2.2 * k).floor(), false);
}

fn double_arrow(c: &mut Canvas, k: f32, p0: (f32, f32), p1: (f32, f32), fill: [u8; 4], outline: [u8; 4]) {
    let ang = (p1.1 - p0.1).atan2(p1.0 - p0.0);
    let l = 4.2;
    let head = |xt: f32, yt: f32, a: f32| {
        vec![
            (xt * k, yt * k),
            ((xt - l * (a - 0.6).cos()) * k, (yt - l * (a - 0.6).sin()) * k),
            ((xt - l * (a + 0.6).cos()) * k, (yt - l * (a + 0.6).sin()) * k),
        ]
    };
    for (wdt, col) in [(3.6, outline), (1.6, fill)] {
        c.line(&[(p0.0 * k, p0.1 * k), (p1.0 * k, p1.1 * k)], col, (wdt * k).floor(), false);
    }
    for (xt, yt, a) in [(p1.0, p1.1, ang), (p0.0, p0.1, ang + std::f32::consts::PI)] {
        c.polygon(&head(xt, yt, a), Some(fill), Some(outline), 1.0);
    }
}

fn finish(shape: Canvas, glow: Rgb, amount: f32) -> RgbaImage {
    let k = 4.0;
    let mut c = Canvas::new(32, 32, 4);
    if amount > 0.0 {
        c.composite(&ops::glow(&shape.alpha(), glow, 2.2 * k, amount));
    }
    c.composite(&shape.to_rgba());
    let mut img = c.finish();
    for p in img.pixels_mut() {
        if p[3] < 8 {
            p.0 = [0, 0, 0, 0];
        }
    }
    img
}

pub struct CursorColors {
    pub arrow_fill: Rgb,
    pub line: Rgb,
    pub glow: Rgb,
    pub attack_fill: Rgb,
    pub attack_line: Rgb,
    pub attack_glow: Rgb,
    pub dark: Rgb,
    /// Glow strength (0 = no glow).
    pub glow_amount: f32,
}

pub fn neon_colors() -> CursorColors {
    CursorColors {
        arrow_fill: (30, 11, 56),
        line: N::NEON_LT,
        glow: N::NEON,
        attack_fill: (120, 18, 92),
        attack_line: N::HOT_LT,
        attack_glow: N::HOT,
        dark: (14, 5, 28),
        glow_amount: 0.9,
    }
}

/// Every cursor the game uses: (file stem, hotspot, image).
pub fn draw_all(cc: &CursorColors) -> Vec<(&'static str, (u16, u16), RgbaImage)> {
    let k = 4.0;
    let dark = cola(cc.dark, 255);
    let line = cola(cc.line, 255);
    let new = || Canvas::new(32 * 4, 32 * 4, 1);
    let mut out = vec![];
    let mut c = new();
    arrow(&mut c, k, cola(cc.arrow_fill, 255), line);
    out.push(("arrow", (1, 1), finish(c, cc.glow, cc.glow_amount)));
    let mut c = new();
    arrow(&mut c, k, cola(cc.attack_fill, 255), cola(cc.attack_line, 255));
    sword(&mut c, k, 16.0, 16.0, cola(cc.attack_line, 255), dark);
    out.push(("attack", (1, 1), finish(c, cc.attack_glow, cc.glow_amount)));
    let mut c = new();
    let gray = [130, 118, 150, 255];
    arrow(&mut c, k, [40, 34, 52, 255], gray);
    sword(&mut c, k, 16.0, 16.0, gray, dark);
    out.push(("attacktoofar", (1, 1), finish(c, cc.glow, cc.glow_amount)));
    for (name, hot, p0, p1) in [
        ("ew", (10, 4), (1.5, 4.0), (18.5, 4.0)),
        ("ns", (4, 10), (4.0, 1.5), (4.0, 18.5)),
        ("nesw", (7, 7), (1.5, 12.5), (12.5, 1.5)),
        ("nwse", (7, 7), (1.5, 1.5), (12.5, 12.5)),
    ] {
        let mut c = new();
        double_arrow(&mut c, k, p0, p1, line, dark);
        out.push((name, hot, finish(c, cc.glow, cc.glow_amount)));
    }
    let mut c = new();
    double_arrow(&mut c, k, (1.5, 10.0), (18.5, 10.0), line, dark);
    double_arrow(&mut c, k, (10.0, 1.5), (10.0, 18.5), line, dark);
    out.push(("move", (10, 10), finish(c, cc.glow, cc.glow_amount)));
    let mut c = new();
    for (wdt, col) in [(3.2, dark), (1.4, line)] {
        let w = (wdt * k).floor();
        c.line(&[(4.0 * k, 1.0 * k), (4.0 * k, 19.0 * k)], col, w, false);
        c.line(&[(1.0 * k, 1.0 * k), (7.0 * k, 1.0 * k)], col, w, false);
        c.line(&[(1.0 * k, 19.0 * k), (7.0 * k, 19.0 * k)], col, w, false);
    }
    out.push(("ibeam", (4, 10), finish(c, cc.glow, cc.glow_amount)));
    out
}

// ------------------------------------------------------------ fantasy

/// The weapon each class's attack cursor carried in Heraldry.
pub const WEAPONS: [(&str, &str); 14] = [
    ("sword", "Sword"),
    ("rapier", "Rapier"),
    ("greatsword", "Greatsword"),
    ("dagger", "Dagger"),
    ("mace", "Mace"),
    ("axe", "Axe"),
    ("staff", "Staff"),
    ("wand", "Wand"),
    ("arrow", "Arrow"),
    ("scimitar", "Scimitar"),
    ("scythe", "Scythe"),
    ("spear", "Spear"),
    ("fist", "Fist"),
    ("claw", "Claws"),
];

pub fn class_weapon(class: &str) -> Option<&'static str> {
    let m = [
        ("warrior", "sword"),
        ("cleric", "mace"),
        ("paladin", "sword"),
        ("ranger", "arrow"),
        ("shadowknight", "greatsword"),
        ("druid", "scimitar"),
        ("monk", "fist"),
        ("bard", "rapier"),
        ("rogue", "dagger"),
        ("shaman", "spear"),
        ("necromancer", "scythe"),
        ("wizard", "staff"),
        ("magician", "staff"),
        ("enchanter", "wand"),
        ("beastlord", "claw"),
        ("berserker", "axe"),
    ];
    m.iter().find(|(c, _)| *c == class).map(|(_, w)| *w)
}

/// A weapon in a 16x16 cursor box at (15, 15), pointing up-left (art.py
/// `weapon_draw`), on a canvas at k x.
fn weapon(c: &mut Canvas, k: f32, name: &str, fill: [u8; 4], dark: [u8; 4], gem: [u8; 4]) {
    let p = |x: f32, y: f32| ((15.0 + x) * k, (15.0 + y) * k);
    let w = |v: f32| (v * k).max(1.0);
    let ell = |c: &mut Canvas, x0: f32, y0: f32, x1: f32, y1: f32, f: [u8; 4]| {
        let (a, b) = (p(x0, y0), p(x1, y1));
        c.ellipse([a.0, a.1, b.0, b.1], Some(f), Some(dark), k);
    };
    let stick = |c: &mut Canvas, a: (f32, f32), b: (f32, f32), outer: f32, inner: f32| {
        c.line(&[p(a.0, a.1), p(b.0, b.1)], dark, w(outer), false);
        c.line(&[p(a.0, a.1), p(b.0, b.1)], fill, w(inner), false);
    };
    let curve = |c: &mut Canvas, pts: Vec<(f32, f32)>, outer: f32, inner: f32| {
        let q: Vec<(f32, f32)> = pts.iter().map(|&(x, y)| p(x, y)).collect();
        c.line(&q, dark, w(outer), true);
        c.line(&q, fill, w(inner), true);
    };
    let ts = |n: usize| (0..n).map(move |i| i as f32 / (n - 1) as f32);
    match name {
        "rapier" | "greatsword" | "sword" => {
            let thick = match name {
                "rapier" => 1.1,
                "greatsword" => 2.6,
                _ => 1.8,
            };
            stick(c, (1.0, 15.0), (14.0, 2.0), thick + 1.8, thick);
            stick(c, (2.0, 9.5), (6.5, 14.0), 3.4, 1.6);
            ell(c, -0.5, 14.5, 2.5, 17.5, gem);
        }
        "dagger" => {
            c.line(&[p(3.0, 13.0), p(11.0, 5.0)], dark, w(4.2), false);
            c.polygon(&[p(4.0, 10.0), p(12.0, 4.0), p(6.0, 12.0)], Some(fill), Some(dark), k);
            c.line(&[p(1.0, 15.0), p(4.0, 12.0)], fill, w(2.4), false);
        }
        "mace" => {
            stick(c, (1.0, 15.0), (9.0, 7.0), 3.6, 1.8);
            ell(c, 7.0, 1.0, 15.0, 9.0, fill);
            for a in 0..6 {
                let ang = a as f32 * std::f32::consts::PI / 3.0;
                c.line(&[p(11.0 + 3.0 * ang.cos(), 5.0 + 3.0 * ang.sin()), p(11.0 + 5.4 * ang.cos(), 5.0 + 5.4 * ang.sin())], fill, w(1.6), false);
            }
        }
        "axe" => {
            stick(c, (1.0, 15.0), (12.0, 4.0), 3.6, 1.8);
            c.polygon(&[p(8.0, 3.0), p(13.0, 0.0), p(16.0, 5.0), p(13.0, 10.0), p(9.0, 7.0)], Some(fill), Some(dark), k);
        }
        "staff" => {
            stick(c, (1.0, 16.0), (12.0, 5.0), 3.6, 1.8);
            ell(c, 10.0, 0.0, 16.0, 6.0, gem);
        }
        "wand" => {
            stick(c, (3.0, 14.0), (11.0, 6.0), 3.2, 1.4);
            let star: Vec<(f32, f32)> = (0..10)
                .map(|i| {
                    let a = i as f32 * std::f32::consts::PI / 5.0 - std::f32::consts::FRAC_PI_2;
                    let r = if i % 2 == 0 { 3.8 } else { 1.6 };
                    p(12.5 + r * a.cos(), 3.5 + r * a.sin())
                })
                .collect();
            c.polygon(&star, Some(gem), Some(dark), k);
        }
        "arrow" => {
            stick(c, (1.0, 15.0), (13.0, 3.0), 3.0, 1.2);
            c.polygon(&[p(15.0, 1.0), p(10.0, 3.0), p(13.0, 6.0)], Some(fill), Some(dark), k);
            c.polygon(&[p(0.0, 13.0), p(3.0, 13.0), p(3.0, 16.0), p(1.5, 16.0)], Some(gem), None, 1.0);
        }
        "scimitar" => {
            let pi = std::f32::consts::PI;
            curve(c, ts(16).map(|t| (2.0 + 11.0 * t + 2.5 * (pi * t).sin(), 14.0 - 12.0 * t + 2.5 * (pi * t).sin())).collect(), 3.8, 2.0);
            c.line(&[p(0.0, 16.0), p(2.5, 13.5)], fill, w(2.4), false);
        }
        "scythe" => {
            let pi = std::f32::consts::PI;
            stick(c, (1.0, 16.0), (11.0, 2.0), 3.4, 1.6);
            curve(c, ts(14).map(|t| (11.0 - 9.0 * t, 2.0 + 4.0 * (pi * t * 0.8).sin() - 1.5 * t)).collect(), 3.6, 1.8);
        }
        "spear" => {
            stick(c, (0.0, 16.0), (12.0, 4.0), 3.2, 1.4);
            c.polygon(&[p(16.0, 0.0), p(10.0, 3.0), p(13.0, 6.0)], Some(fill), Some(dark), k);
            c.line(&[p(10.0, 7.0), p(12.0, 9.0)], gem, w(1.6), false);
        }
        "fist" => {
            let (a, b) = (p(4.0, 5.0), p(14.0, 13.0));
            c.rrect([a.0, a.1, b.0, b.1], 2.0 * k, Some(fill), Some(dark), k);
            for i in 0..3 {
                let x = 6.5 + i as f32 * 2.5;
                c.line(&[p(x, 5.0), p(x, 9.0)], dark, k, false);
            }
            let (a, b) = (p(2.0, 8.0), p(6.0, 12.0));
            c.rrect([a.0, a.1, b.0, b.1], k, Some(fill), Some(dark), k);
        }
        _ => {
            // claws
            let pi = std::f32::consts::PI;
            for i in 0..3 {
                let o = i as f32 * 3.0;
                curve(c, ts(10).map(|t| (4.0 + o + 7.0 * t, 14.0 - 12.0 * t + 2.0 * (pi * t).sin())).collect(), 3.0, 1.4);
            }
        }
    }
}

/// The Fantasy cursors: raised metal arrows (the trim metal), a gem in the
/// arrow and the weapon on the attack cursor.
pub fn fantasy_set(m: &crate::paint::heraldry::Metal, gem: Rgb, weapon_name: &str) -> Vec<(&'static str, (u16, u16), RgbaImage)> {
    use crate::paint::heraldry as H;
    let k = 4usize;
    let kf = k as f32;
    let dark = [10, 8, 6, 255];
    let light = H::lift(m[2], 0.15);
    let light = [light[0].clamp(0.0, 255.0) as u8, light[1].clamp(0.0, 255.0) as u8, light[2].clamp(0.0, 255.0) as u8, 255];
    let gemc = cola(gem, 255);
    let shape = |f: &dyn Fn(&mut Canvas)| -> RgbaImage {
        let mask = H::mask_of(32 * k as u32, 32 * k as u32, |c| f(c));
        H::metal_shape(&mask, 32, 32, k, m)
    };
    let extra = |base: &mut RgbaImage, f: &dyn Fn(&mut Canvas)| {
        let mut c = Canvas::new(32 * k as u32, 32 * k as u32, 1);
        f(&mut c);
        let mut small = Canvas::new(32, 32, k as u32);
        small.composite(&c.to_rgba());
        ops::over(base, &small.finish());
    };
    let white = [255, 255, 255, 255];
    let arrow_mask = |c: &mut Canvas| {
        let pts: Vec<(f32, f32)> = ARROW.iter().map(|(x, y)| (x * kf, y * kf)).collect();
        c.polygon(&pts, Some(white), None, 1.0);
    };
    let dbl = |p0: (f32, f32), p1: (f32, f32)| {
        move |c: &mut Canvas| {
            let ang = (p1.1 - p0.1).atan2(p1.0 - p0.0);
            c.line(&[(p0.0 * kf, p0.1 * kf), (p1.0 * kf, p1.1 * kf)], white, 2.4 * kf, false);
            let l = 4.6;
            for (xt, yt, a) in [(p1.0, p1.1, ang), (p0.0, p0.1, ang + std::f32::consts::PI)] {
                c.polygon(
                    &[
                        (xt * kf, yt * kf),
                        ((xt - l * (a - 0.6).cos()) * kf, (yt - l * (a - 0.6).sin()) * kf),
                        ((xt - l * (a + 0.6).cos()) * kf, (yt - l * (a + 0.6).sin()) * kf),
                    ],
                    Some(white),
                    None,
                    1.0,
                );
            }
        }
    };
    let mut out = vec![];
    let mut a = shape(&arrow_mask);
    extra(&mut a, &|c: &mut Canvas| {
        // the arrow head's visual middle: its deepest point is (5.55, 11.95), nudged
        // right because the lit left bevel reads as edge, and onto whole pixels
        let (gx, gy) = (6.8, 11.6);
        let r = 1.8;
        c.ellipse([(gx - r) * kf, (gy - r) * kf, (gx + r) * kf, (gy + r) * kf], Some(gemc), Some(dark), kf);
    });
    out.push(("arrow", (1, 1), a));
    let mut a = shape(&arrow_mask);
    extra(&mut a, &|c: &mut Canvas| weapon(c, kf, weapon_name, light, dark, gemc));
    out.push(("attack", (1, 1), a));
    let mut a = shape(&arrow_mask);
    extra(&mut a, &|c: &mut Canvas| weapon(c, kf, weapon_name, [120, 112, 104, 255], dark, [90, 84, 80, 255]));
    // grayed: out of range
    for p in a.pixels_mut() {
        let g = (0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32) * 0.7;
        p.0 = [g as u8, g as u8, g as u8, p[3]];
    }
    out.push(("attacktoofar", (1, 1), a));
    for (name, hot, p0, p1) in [
        ("ew", (10, 4), (1.5, 4.0), (18.5, 4.0)),
        ("ns", (4, 10), (4.0, 1.5), (4.0, 18.5)),
        ("nesw", (7, 7), (1.5, 12.5), (12.5, 1.5)),
        ("nwse", (7, 7), (1.5, 1.5), (12.5, 12.5)),
    ] {
        out.push((name, hot, shape(&dbl(p0, p1))));
    }
    let (h, v) = (dbl((1.5, 10.0), (18.5, 10.0)), dbl((10.0, 1.5), (10.0, 18.5)));
    out.push((
        "move",
        (10, 10),
        shape(&|c: &mut Canvas| {
            h(c);
            v(c);
        }),
    ));
    out.push((
        "ibeam",
        (4, 10),
        shape(&|c: &mut Canvas| {
            for pts in [[(4.0, 1.0), (4.0, 19.0)], [(1.0, 1.0), (7.0, 1.0)], [(1.0, 19.0), (7.0, 19.0)]] {
                c.line(&[(pts[0].0 * kf, pts[0].1 * kf), (pts[1].0 * kf, pts[1].1 * kf)], white, 1.8 * kf, false);
            }
        }),
    ));
    for (_, _, img) in out.iter_mut() {
        for p in img.pixels_mut() {
            if p[3] < 10 {
                p.0 = [0, 0, 0, 0];
            }
        }
    }
    out
}

/// A Neon color choice: None/"" = the set's own, "main"/"accent" = the UI's colors, or "#rrggbb".
fn pick(choice: Option<&str>, r: &Recipe) -> Option<Rgb> {
    match choice.unwrap_or("") {
        "" => None,
        "main" => parse_hex(&r.palette.main),
        "accent" => parse_hex(&r.palette.accent),
        h => parse_hex(h),
    }
}

/// A cursor file: (file name, hotspot, image).
pub type CursorImage = (&'static str, (u16, u16), RgbaImage);

/// The cursors a recipe asks for (None for the game's own).
pub fn recipe_cursors(r: &Recipe) -> Option<Vec<CursorImage>> {
    let c = &r.cursors;
    match c.set.as_str() {
        "fantasy" => {
            let metal = r.metal_tones(if c.metal.is_empty() { r.trim_metal() } else { c.metal.clone() }.as_str());
            let gem = match c.gem.as_str() {
                "" => parse_hex(&r.palette.accent),
                "main" => parse_hex(&r.palette.main),
                h => parse_hex(h).or(parse_hex(&r.palette.accent)),
            }
            .unwrap_or((220, 36, 36));
            Some(fantasy_set(&metal, gem, &r.cursor_weapon()))
        }
        "neon" | "custom" => {
            let (fill, border, glow) = (pick(c.fill.as_deref(), r), pick(c.border.as_deref(), r), pick(c.glow.as_deref(), r));
            if fill.is_none() && border.is_none() && glow.is_none() {
                // NeonNorrath's own cursors, moved to the UI's colors
                let mut cc = neon_colors();
                if !c.glow_on {
                    cc.glow_amount = 0.0;
                }
                let remap = r.palette.remap();
                let mut all = draw_all(&cc);
                for (_, _, img) in all.iter_mut() {
                    remap.remap_image(img, |_, _| true);
                }
                return Some(all);
            }
            let main = parse_hex(&r.palette.main).unwrap_or(N::NEON);
            let accent = parse_hex(&r.palette.accent).unwrap_or(N::HOT);
            let white = (255, 255, 255);
            let black = (0, 0, 0);
            let cc = CursorColors {
                arrow_fill: fill.unwrap_or(ops::lerp_rgb(main, black, 0.78)),
                line: border.unwrap_or(ops::lerp_rgb(main, white, 0.35)),
                glow: glow.unwrap_or(main),
                // attack cursors stay in the accent color so they read as "attack"
                attack_fill: ops::lerp_rgb(accent, black, 0.55),
                attack_line: ops::lerp_rgb(accent, white, 0.35),
                attack_glow: accent,
                dark: ops::lerp_rgb(fill.unwrap_or(main), black, 0.85),
                glow_amount: if c.glow_on { 0.9 } else { 0.0 },
            };
            Some(draw_all(&cc))
        }
        _ => None,
    }
}

pub fn make_cursors(b: &mut Builder) -> Result<()> {
    let Some(all) = recipe_cursors(&b.recipe) else { return Ok(()) };
    let n = all.len();
    for (name, hot, img) in all {
        let real = b.fs.real_name(&format!("{name}.cur")).unwrap_or_else(|| format!("{name}.cur"));
        b.fs.add_file(&real, encode_cur(&img, hot));
    }
    b.say(format!("wrote {n} cursors ({})", b.recipe.cursors.set));
    Ok(())
}

/// PNG sheet of any drawn cursor set.
pub fn sheet_of(all: &[(&'static str, (u16, u16), RgbaImage)]) -> RgbaImage {
    let mut sheet = RgbaImage::new(all.len() as u32 * 40, 40);
    for (i, (_, _, img)) in all.iter().enumerate() {
        ops::over_at(&mut sheet, img, i as i64 * 40 + 4, 4);
    }
    sheet
}
