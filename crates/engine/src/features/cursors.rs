//! Cursors: the Neon set, or one built from the player's fill / border /
//! glow colors (no image files needed). Static only: the game shows just
//! the first frame of an animated cursor. Port of extras.py `make_cursors`.

use crate::build::Builder;
use crate::color::parse_hex;
use crate::img::canvas::{cola, Canvas};
use crate::img::ops::{self, Rgb};
use crate::paint::neon as N;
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
    CursorColors { arrow_fill: (30, 11, 56), line: N::NEON_LT, glow: N::NEON, attack_fill: (120, 18, 92), attack_line: N::HOT_LT, attack_glow: N::HOT, dark: (14, 5, 28), glow_amount: 0.9 }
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
        let w = (wdt * k as f32).floor();
        c.line(&[(4.0 * k, 1.0 * k), (4.0 * k, 19.0 * k)], col, w, false);
        c.line(&[(1.0 * k, 1.0 * k), (7.0 * k, 1.0 * k)], col, w, false);
        c.line(&[(1.0 * k, 19.0 * k), (7.0 * k, 19.0 * k)], col, w, false);
    }
    out.push(("ibeam", (4, 10), finish(c, cc.glow, cc.glow_amount)));
    out
}

/// Colors for a custom set: fill / border / glow, attack cursors in a warmer
/// mix of the same colors so they still read as "attack".
pub fn custom_colors(fill: Rgb, border: Rgb, glow: Rgb) -> CursorColors {
    let warm = |c: Rgb| ops::lerp_rgb(c, (220, 40, 60), 0.45);
    CursorColors { arrow_fill: fill, line: border, glow, attack_fill: warm(fill), attack_line: ops::lerp_rgb(border, (255, 170, 170), 0.35), attack_glow: warm(glow), dark: (10, 8, 14), glow_amount: 0.9 }
}

pub fn make_cursors(b: &mut Builder) -> Result<()> {
    let set = b.recipe.cursors.set.clone();
    let (colors, themed) = match set.as_str() {
        "neon" => (neon_colors(), true),
        "custom" => {
            let c = &b.recipe.cursors;
            let f = c.fill.as_deref().and_then(parse_hex).unwrap_or((30, 11, 56));
            let bo = c.border.as_deref().and_then(parse_hex).unwrap_or(N::NEON_LT);
            let g = c.glow.as_deref().and_then(parse_hex).unwrap_or(N::NEON);
            let mut cc = custom_colors(f, bo, g);
            if !c.glow_on {
                cc.glow_amount = 0.0;
            }
            (cc, false)
        }
        _ => return Ok(()),
    };
    let remap = b.remap.clone();
    let all = draw_all(&colors);
    let n = all.len();
    for (name, hot, mut img) in all {
        if themed {
            remap.remap_image(&mut img, |_, _| true);
        }
        let real = b.fs.real_name(&format!("{name}.cur")).unwrap_or_else(|| format!("{name}.cur"));
        b.fs.add_file(&real, encode_cur(&img, hot));
    }
    b.say(format!("wrote {n} cursors ({set})"));
    Ok(())
}

/// PNG sheet of the cursors for the app's preview.
pub fn preview_sheet(cc: &CursorColors) -> RgbaImage {
    let all = draw_all(cc);
    let mut sheet = RgbaImage::new(all.len() as u32 * 40, 40);
    for (i, (_, _, img)) in all.iter().enumerate() {
        ops::over_at(&mut sheet, img, i as i64 * 40 + 4, 4);
    }
    sheet
}
