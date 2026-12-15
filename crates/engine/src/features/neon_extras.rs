//! Neon look-only extras (port of extras.py): rounded frames with an outer
//! glow, drifting nebula title bars, breathing borders, item slots, spell
//! gems, hotbuttons, slider bars and line-art toolbar icons.

use crate::build::Builder;
use crate::color::{hsv, rgb_from_hsv};
use crate::img::canvas::{cola, Canvas};
use crate::img::font;
use crate::img::ops::{self, Rgb};
use crate::paint::neon::{self as N, set_rgb};
use crate::paint::noise::periodic_noise;
use anyhow::Result;
use image::{GrayImage, Rgba, RgbaImage};
use rand::{Rng, SeedableRng};

const OUT: Rgb = (150, 72, 250);
const IN: Rgb = (54, 24, 98);

const SIDES: [&str; 12] =
    ["TopLeft", "TopRight", "BottomLeft", "BottomRight", "LeftTop", "LeftBottom", "RightTop", "RightBottom", "Top", "Bottom", "Left", "Right"];

fn side_of(name: &str) -> Option<&'static str> {
    let core = name.replace("A_RoundedFrame", "").replace("WithTitle", "").replace("Tooltip", "");
    SIDES.iter().find(|s| **s == core).copied()
}

fn depth(side: &str, x: u32, y: u32, w: u32, h: u32) -> u32 {
    let (rx, by) = (w - 1 - x, h - 1 - y);
    match side {
        "Top" => y,
        "Bottom" => by,
        "TopLeft" => x.min(y),
        "TopRight" => rx.min(y),
        "BottomLeft" => x.min(by),
        "BottomRight" => rx.min(by),
        s if s.starts_with("Left") => x,
        _ => rx,
    }
}

pub fn rounded_frames(b: &mut Builder) -> Result<()> {
    rounded_frames_with(b, true)
}

/// Same border lines, no outer glow (the "simple line" border).
pub fn rounded_frames_line(b: &mut Builder) -> Result<()> {
    rounded_frames_with(b, false)
}

fn rounded_frames_with(b: &mut Builder, glow: bool) -> Result<()> {
    let mut names: Vec<String> = b.anims.keys().filter(|n| n.starts_with("A_RoundedFrame")).cloned().collect();
    names.sort();
    let mut n = 0;
    b.in_part("frames", |b| {
        for name in &names {
            if name.contains("Trans") || name.replace("WithTitle", "").contains("Title") {
                continue;
            }
            let Some(side) = side_of(name) else { continue };
            let Some(fr) = b.rect(name) else { continue };
            if fr.w == 0 || fr.h == 0 {
                continue;
            }
            b.tag_rect(&fr.tex, fr.x, fr.y, fr.w, fr.h);
            let Some(t) = b.fs.texture(&fr.tex) else { continue };
            let (tw, th) = t.img.dimensions();
            if fr.x + fr.w > tw || fr.y + fr.h > th {
                continue;
            }
            let mask = |xx: u32, yy: u32| t.orig.get_pixel(fr.x + xx, fr.y + yy)[3] > 0;
            let mut start = u32::MAX;
            for yy in 0..fr.h {
                for xx in 0..fr.w {
                    if mask(xx, yy) {
                        start = start.min(depth(side, xx, yy, fr.w, fr.h));
                    }
                }
            }
            if start == u32::MAX {
                continue;
            }
            let mut reg = ops::crop(&t.img, fr.x, fr.y, fr.w, fr.h);
            for yy in 0..fr.h {
                for xx in 0..fr.w {
                    let dd = depth(side, xx, yy, fr.w, fr.h);
                    if mask(xx, yy) {
                        if dd == start {
                            reg.put_pixel(xx, yy, Rgba([OUT.0, OUT.1, OUT.2, 255]));
                        } else if dd == start + 1 {
                            reg.put_pixel(xx, yy, Rgba([IN.0, IN.1, IN.2, 255]));
                        }
                    } else if glow && dd < start {
                        let a = (160.0 * ((dd + 1) as f32 / (start + 1) as f32).powf(1.6)) as u8;
                        reg.put_pixel(xx, yy, Rgba([N::NEON.0, N::NEON.1, N::NEON.2, a]));
                    }
                }
            }
            if name.ends_with("WithTitleLeftTop") || name.ends_with("WithTitleRightTop") {
                let col = if name.ends_with("LeftTop") { start as i64 + 1 } else { fr.w as i64 - 2 - start as i64 };
                if col >= 0 && (col as u32) < fr.w {
                    reg.put_pixel(col as u32, 0, Rgba([OUT.0, OUT.1, OUT.2, 255]));
                }
            }
            ops::blit(&mut t.img, &reg, fr.x as i64, fr.y as i64);
            t.touch();
            n += 1;
        }
        // the 1px transparent strip above titled windows -> soft glow row
        let glow_names: &[&str] = if glow { &["A_RoundedFrameWithTitleTopLeft", "A_RoundedFrameWithTitleTop", "A_RoundedFrameWithTitleTopRight"] } else { &[] };
        for &name in glow_names {
            if let Some(fr) = b.rect(name) {
                if fr.w == 0 {
                    continue;
                }
                b.tag_rect(&fr.tex, fr.x, fr.y, fr.w, fr.h);
                if let Some(t) = b.fs.texture(&fr.tex) {
                    let glow = RgbaImage::from_pixel(fr.w, fr.h, Rgba([N::NEON.0, N::NEON.1, N::NEON.2, 70]));
                    ops::blit(&mut t.img, &glow, fr.x as i64, fr.y as i64);
                    t.touch();
                }
            }
        }
    });
    b.say(format!("painted {n} rounded frame pieces (with outer glow)"));
    Ok(())
}

fn title_band(w: u32, h: u32, top_line: bool, seed: u64) -> RgbaImage {
    let n1 = periodic_noise(256, 1.7, seed);
    let n2 = periodic_noise(256, 2.2, seed + 7);
    let mut img = vec![[0f32; 3]; (w * h) as usize];
    for y in 0..h {
        let t = if h > 1 { y as f32 / (h - 1) as f32 } else { 0.0 };
        for x in 0..w {
            let i = (y * w + x) as usize;
            let e1 = ops::smoothstep(0.42, 0.85, n1[(y * 256 + x) as usize]);
            let e2 = ops::smoothstep(0.55, 0.9, n2[(y * 256 + x) as usize]);
            let base = [50.0 * (1.0 - t) + 15.0 * t, 22.0 * (1.0 - t) + 7.0 * t, 92.0 * (1.0 - t) + 29.0 * t];
            img[i] = [base[0] + 30.0 * e1 + 30.0 * e2, base[1] + 8.0 * e1, base[2] + 46.0 * e1 + 22.0 * e2];
        }
    }
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    for _ in 0..(w as f32 * 0.08) as usize {
        let sx = rng.gen_range(0..w);
        let sy = rng.gen_range(3..h - 3);
        let add: f32 = rng.gen_range(30.0..90.0);
        for c in &mut img[(sy * w + sx) as usize] {
            *c += add;
        }
    }
    let mut y = 1;
    while y + 2 < h {
        for x in 0..w {
            for c in &mut img[(y * w + x) as usize] {
                *c *= 0.9;
            }
        }
        y += 2;
    }
    for x in 0..w {
        if top_line {
            img[x as usize] = [OUT.0 as f32, OUT.1 as f32, OUT.2 as f32];
            let r1 = &mut img[(w + x) as usize];
            *r1 = [r1[0] * 0.5 + N::NEON.0 as f32 * 0.25, r1[1] * 0.5 + N::NEON.1 as f32 * 0.25, r1[2] * 0.5 + N::NEON.2 as f32 * 0.25];
        }
        img[((h - 2) * w + x) as usize] = [96.0, 44.0, 176.0];
        img[((h - 1) * w + x) as usize] = [N::NEON.0 as f32, N::NEON.1 as f32, N::NEON.2 as f32];
    }
    RgbaImage::from_fn(w, h, |x, y| {
        let p = img[(y * w + x) as usize];
        Rgba([p[0].clamp(0.0, 255.0) as u8, p[1].clamp(0.0, 255.0) as u8, p[2].clamp(0.0, 255.0) as u8, 255])
    })
}

fn right_cap(band: &RgbaImage, cw: u32) -> RgbaImage {
    let mut cap = ops::crop(band, 0, 0, cw, band.height());
    let h = cap.height();
    for i in 0..3 {
        set_rgb(&mut cap, cw - 4 - i, 5 + i, (110, 52, 196));
        set_rgb(&mut cap, cw - 4 - i, h - 6 - i, (110, 52, 196));
    }
    cap
}

const TITLE_FRAMES: u32 = 128;
const TITLE_STEP: u32 = 2;
const TITLE_MS: u32 = 110;

/// Left caps that always continue the scrolling middle seamlessly.
fn cap_frames(band: &RgbaImage, cw: u32, n: u32, step: u32) -> Vec<RgbaImage> {
    (0..n)
        .map(|i| {
            let off = ((i * step) as i64 - cw as i64).rem_euclid(256) as u32;
            let h = band.height();
            RgbaImage::from_fn(cw, h, |x, y| *band.get_pixel((off + x) % 256, y))
        })
        .collect()
}

/// Title bars whose nebula + stars slowly drift sideways. Frame 0 is a
/// complete static title bar.
pub fn titles(b: &mut Builder) -> Result<()> {
    const T: &str = "eqlf_titles.tga";
    let mut tex = RgbaImage::new(512, 256);
    let rounded = title_band(256, 16, true, 11);
    let plain = title_band(256, 16, false, 23);
    for k in 0..2 {
        ops::blit(&mut tex, &rounded, k * 256, 0);
        ops::blit(&mut tex, &plain, k * 256, 16);
    }
    let mut caps: Vec<(u32, Vec<(u32, u32)>)> = vec![];
    for (band, cw, y0) in [(&rounded, 14u32, 32u32), (&plain, 13, 96)] {
        let per_row = 512 / cw;
        let mut pos = vec![];
        for (i, cap) in cap_frames(band, cw, TITLE_FRAMES, TITLE_STEP).iter().enumerate() {
            let (x, y) = ((i as u32 % per_row) * cw, y0 + (i as u32 / per_row) * 16);
            ops::blit(&mut tex, cap, x as i64, y as i64);
            pos.push((x, y));
        }
        caps.push((cw, pos));
    }
    ops::blit(&mut tex, &right_cap(&rounded, 14), 0, 160);
    ops::blit(&mut tex, &right_cap(&plain, 13), 16, 160);
    b.remap.grey_background(&mut tex);
    b.in_part("titles", |b| b.register_texture(T, tex, true))?;
    let t = T.to_string();
    let mid = |y: u32| (0..TITLE_FRAMES).map(|i| (t.clone(), i * TITLE_STEP, y, 256, 16, TITLE_MS)).collect::<Vec<_>>();
    b.retarget("A_RoundedFrameTitleMiddle", &mid(0));
    b.retarget("A_WindowTitleMiddle", &mid(16));
    let (cw, pos) = &caps[0];
    b.retarget("A_RoundedFrameTitleLeft", &pos.iter().map(|(x, y)| (t.clone(), *x, *y, *cw, 16, TITLE_MS)).collect::<Vec<_>>());
    let (cw, pos) = &caps[1];
    b.retarget("A_WindowTitleLeft", &pos.iter().map(|(x, y)| (t.clone(), *x, *y, *cw, 16, TITLE_MS)).collect::<Vec<_>>());
    b.retarget("A_RoundedFrameTitleRight", &[(t.clone(), 0, 160, 14, 16, 1000)]);
    b.retarget("A_WindowTitleRight", &[(t.clone(), 16, 160, 13, 16, 1000)]);
    b.say(format!("drifting nebula title bars ({TITLE_FRAMES} frames)"));
    Ok(())
}

/// Declare the painted background tiles' real sizes.
pub fn bg_texture_info(b: &mut Builder) -> Result<()> {
    if b.recipe.background.material == "stock" {
        return Ok(());
    }
    let mut sizes = vec![];
    for f in ["wnd_bg_light_rock.tga", "wnd_bg_dark_rock.tga", "wnd_bg_light_rock_inner.tga", "wnd_fg_dark_rock.tga", "wnd_bg_mid_rock.tga"] {
        if let Some(t) = b.fs.tex.get(f).and_then(|t| t.as_ref()) {
            if t.dirty {
                sizes.push((f, t.img.width(), t.img.height()));
            }
        }
    }
    let x = b.fs.xml("EQUI_Animations.xml")?;
    for (f, w, h) in sizes {
        let pat = format!(r#"(<TextureInfo item="{}">\s*<Size>\s*<CX>)\d+(</CX>\s*<CY>)\d+(</CY>)"#, regex::escape(f));
        x.replace_all(&pat, |c| Some(format!("{}{w}{}{h}{}", crate::xml::cap(c, 1), crate::xml::cap(c, 2), crate::xml::cap(c, 3))));
    }
    Ok(())
}

/// Breathing neon: frame pieces cycle through brightness levels.
pub fn pulse_borders(b: &mut Builder) -> Result<()> {
    let Some(src) = b.fs.texture("window_br_pieces.tga").map(|t| t.img.clone()) else { return Ok(()) };
    let (sw, sh) = src.dimensions();
    let mut tex = RgbaImage::new(sw * 4, sh * 2);
    for j in 0..8u32 {
        let f = 0.80 + 0.30 * j as f32 / 7.0;
        let mut v = src.clone();
        for p in v.pixels_mut() {
            for c in 0..3 {
                p[c] = (p[c] as f32 * f).min(255.0) as u8;
            }
            if p[3] < 255 {
                p[3] = (p[3] as f32 * f).min(255.0) as u8;
            }
        }
        ops::blit(&mut tex, &v, ((j % 4) * sw) as i64, ((j / 4) * sh) as i64);
    }
    b.in_part("frames", |b| b.register_texture("eqlf_pulse.tga", tex, true))?;
    let seq = [5u32, 6, 7, 6, 5, 4, 3, 2, 1, 0, 1, 2, 3, 4];
    let mut names: Vec<String> = b.anims.keys().filter(|n| n.starts_with("A_RoundedFrame") || n.starts_with("A_BorderFrame")).cloned().collect();
    names.sort();
    let mut n = 0;
    for name in names {
        if name.contains("Trans") || name.contains("Tooltip") || name.replace("WithTitle", "").contains("Title") {
            continue;
        }
        let Some(fr) = b.rect(&name) else { continue };
        if !fr.tex.eq_ignore_ascii_case("window_br_pieces.tga") || fr.w == 0 {
            continue;
        }
        let frames: Vec<_> = seq.iter().map(|j| ("eqlf_pulse.tga".to_string(), fr.x + (j % 4) * sw, fr.y + (j / 4) * sh, fr.w, fr.h, 260)).collect();
        b.retarget(&name, &frames);
        n += 1;
    }
    b.say(format!("breathing borders ({n} pieces)"));
    Ok(())
}

// ----------------------------------------------------------------- slots

#[derive(Default, Clone)]
pub(crate) struct Sq {
    pub fill: Option<[u8; 4]>,
    pub border: Option<[u8; 4]>,
    pub bw: f32,
    pub brackets: Option<[u8; 4]>,
    pub blen: f32,
    pub glow_c: Option<Rgb>,
    pub glow_s: f32,
    pub x_mark: Option<[u8; 4]>,
    pub label: Option<&'static str>,
    pub label_c: [u8; 4],
}

pub(crate) fn frame_square(w: u32, h: u32, s: &Sq) -> RgbaImage {
    let k = 4.0;
    let (ww, hh) = (w * 4, h * 4);
    let mut c = Canvas::new(w, h, 4);
    let bx = [k, k, ww as f32 - k - 1.0, hh as f32 - k - 1.0];
    if let Some(f) = s.fill {
        c.rect(bx, Some(f), None, 1.0);
    }
    if let (Some(g), true) = (s.glow_c, s.glow_s > 0.0) {
        let mut ring = Canvas::new(ww, hh, 1);
        ring.rect(bx, None, Some([255, 255, 255, 255]), 2.0 * k);
        c.composite(&ops::glow(&ring.alpha(), g, 3.0 * k, s.glow_s));
    }
    if let Some(bc) = s.border {
        c.rect(bx, None, Some(bc), (s.bw.max(1.0) * k).floor().max(1.0));
    }
    if let Some(br) = s.brackets {
        let l = s.blen * k;
        let lw = (1.5f32 * k).floor();
        let [x0, y0, x1, y1] = bx;
        for (cx, cy, sx, sy) in [(x0, y0, 1.0, 1.0), (x1, y0, -1.0, 1.0), (x0, y1, 1.0, -1.0), (x1, y1, -1.0, -1.0)] {
            c.line(&[(cx, cy), (cx + sx * l, cy)], br, lw, false);
            c.line(&[(cx, cy), (cx, cy + sy * l)], br, lw, false);
        }
    }
    if let Some(xm) = s.x_mark {
        let p = 11.0 * k;
        let (wf, hf) = (ww as f32, hh as f32);
        c.line(&[(p, p), (wf - p, hf - p)], xm, (1.5f32 * k).floor(), false);
        c.line(&[(p, hf - p), (wf - p, p)], xm, (1.5f32 * k).floor(), false);
    }
    if let Some(label) = s.label {
        let size = if label.len() <= 4 { 8.0 * k } else { 7.0 * k };
        let tw = font::width(label, size, true);
        let (tx, ty) = ((ww as f32 - tw) / 2.0, (hh as f32 - size) / 2.0 - k);
        let mut m = GrayImage::new(ww, hh);
        font::draw(&mut m, label, tx, ty, size, true);
        c.composite(&ops::glow(&m, N::NEON, 2.0 * k, 0.8));
        c.composite(&font::colorize(&m, s.label_c));
    }
    c.finish()
}

const SLOT_LABELS: [(&str, &str); 22] = [
    ("A_InvEar", "EAR"),
    ("A_InvNeck", "NECK"),
    ("A_InvHead", "HEAD"),
    ("A_InvFace", "FACE"),
    ("A_InvChest", "CHEST"),
    ("A_InvSecondary", "OFF"),
    ("A_InvAboutBody", "BACK"),
    ("A_InvArms", "ARMS"),
    ("A_InvShoulders", "SHLD"),
    ("A_InvWrist", "WRIST"),
    ("A_InvWaist", "WAIST"),
    ("A_InvRange", "RANGE"),
    ("A_InvHands", "HANDS"),
    ("A_InvRing", "RING"),
    ("A_InvLegs", "LEGS"),
    ("A_InvFeet", "FEET"),
    ("A_InvPrimary", "MAIN"),
    ("A_InvAmmo", "AMMO"),
    ("A_InvCharm", "CHARM"),
    ("A_InvPowerSource", "POWER"),
    ("", ""),
    ("", ""),
];

pub fn slots(b: &mut Builder) -> Result<()> {
    let slot_fill = [9, 4, 16, 170];
    b.in_part("slots", |b| {
        for (nm, lab) in SLOT_LABELS.iter().filter(|(n, _)| !n.is_empty()) {
            if let Some(q) = b.rect(nm) {
                if q.w > 0 {
                    let s = Sq {
                        fill: Some(slot_fill),
                        border: Some([58, 28, 104, 255]),
                        bw: 1.0,
                        brackets: Some([150, 82, 250, 255]),
                        blen: 5.0,
                        label: Some(lab),
                        label_c: [176, 132, 255, 235],
                        ..Default::default()
                    };
                    b.put_anim(nm, &frame_square(q.w, q.h, &s));
                }
            }
        }
        for nm in ["A_RecessedBox", "A_RecessedBox_merge"] {
            if let Some(q) = b.rect(nm) {
                if q.w > 0 {
                    let s = Sq {
                        fill: Some(slot_fill),
                        border: Some([64, 30, 112, 255]),
                        bw: 1.0,
                        brackets: Some([150, 82, 250, 255]),
                        blen: 5.0,
                        ..Default::default()
                    };
                    b.put_anim(nm, &frame_square(q.w, q.h, &s));
                }
            }
        }
        if let Some(q) = b.rect("A_SpellGemBackground") {
            let s = Sq {
                border: Some([110, 56, 200, 255]),
                bw: 1.0,
                brackets: Some([206, 150, 255, 255]),
                blen: 6.0,
                glow_c: Some(N::NEON),
                glow_s: 0.5,
                ..Default::default()
            };
            b.put_anim("A_SpellGemBackground", &frame_square(q.w, q.h, &s));
        }
        if let Some(q) = b.rect("A_SpellGemHolder") {
            let s = Sq { border: Some([70, 34, 124, 255]), bw: 1.0, brackets: Some([130, 70, 230, 255]), blen: 5.0, ..Default::default() };
            b.put_anim("A_SpellGemHolder", &frame_square(q.w, q.h, &s));
        }
        // the game draws EMPTY hotbuttons with the Pressed art
        let gem = Sq { border: Some([70, 34, 124, 255]), bw: 1.0, brackets: Some([130, 70, 230, 255]), blen: 5.0, ..Default::default() };
        let hover = Sq {
            fill: Some([30, 13, 56, 215]),
            border: Some([160, 90, 255, 255]),
            bw: 1.0,
            brackets: Some(cola(N::NEON_LT, 255)),
            blen: 5.0,
            glow_c: Some(N::NEON),
            glow_s: 0.7,
            ..Default::default()
        };
        let disabled =
            Sq { fill: Some([9, 5, 13, 225]), border: Some([40, 32, 52, 255]), bw: 1.0, x_mark: Some([170, 30, 70, 230]), blen: 5.0, ..Default::default() };
        for i in 1..=12 {
            for (st, s) in [("Normal", &gem), ("Pressed", &gem), ("Flyby", &hover), ("PressedFlyby", &hover), ("Disabled", &disabled)] {
                let nm = format!("A_HotButton{i}{st}");
                if let Some(q) = b.rect(&nm) {
                    if q.w > 0 {
                        b.put_anim(&nm, &frame_square(q.w, q.h, s));
                    }
                }
            }
        }
    });
    b.say("neon slots, spell gems, hotbuttons");
    Ok(())
}

/// Slider value bar: the stock green moved to the design violet.
const ACCENT_HUE: f32 = 313.0;

pub fn slider_fill(b: &mut Builder) -> Result<()> {
    let Some(q) = b.rect("A_SliderBackground") else { return Ok(()) };
    if q.w == 0 {
        return Ok(());
    }
    let Some(t) = b.fs.texture(&q.tex) else { return Ok(()) };
    let mut tile = ops::crop(&t.img, q.x, q.y, q.w, q.h);
    for p in tile.pixels_mut() {
        let (_, s, v) = hsv(p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0);
        // the design accent's hue, so the fill turns your accent (visible on dark main colors)
        let (r, g, bb) = rgb_from_hsv(ACCENT_HUE, s, v);
        p[0] = (r * 255.0 + 0.5) as u8;
        p[1] = (g * 255.0 + 0.5) as u8;
        p[2] = (bb * 255.0 + 0.5) as u8;
    }
    b.in_part("chrome", |b| b.put_anim("A_SliderBackground", &tile));
    Ok(())
}

fn glyph(c: &mut Canvas, kind: &str, ww: f32, col: [u8; 4], lw: f32) {
    let cc = ww / 2.0;
    let s = ww / 26.0;
    let p = |x: f32, y: f32| (x * s, y * s);
    match kind {
        "Inventory" => {
            c.rrect([8.0 * s, 9.0 * s, 18.0 * s, 20.0 * s], 2.0 * s, None, Some(col), lw);
            c.line(&[p(8.0, 13.0), p(18.0, 13.0)], col, lw, false);
            c.arc([10.0 * s, 5.5 * s, 16.0 * s, 11.0 * s], 180.0, 360.0, col, lw);
            c.rect([12.0 * s, 14.5 * s, 14.0 * s, 16.0 * s], Some(col), None, 1.0);
        }
        "PetInfo" => {
            c.ellipse([9.5 * s, 13.0 * s, 16.5 * s, 19.0 * s], Some(col), None, 1.0);
            for (x, y) in [(8.0, 10.5), (11.0, 8.0), (15.0, 8.0), (18.0, 10.5)] {
                c.ellipse([(x - 1.6) * s, (y - 1.6) * s, (x + 1.6) * s, (y + 1.6) * s], Some(col), None, 1.0);
            }
        }
        "Options" => {
            let (r1, r2) = (4.2 * s, 6.4 * s);
            let pts: Vec<(f32, f32)> = (0..16)
                .map(|i| {
                    let a = i as f32 * std::f32::consts::PI / 8.0;
                    let r = if i % 2 == 0 { r2 } else { r1 };
                    (cc + r * a.cos(), cc + r * a.sin())
                })
                .collect();
            c.polygon(&pts, None, Some(col), lw);
            c.ellipse([cc - 2.0 * s, cc - 2.0 * s, cc + 2.0 * s, cc + 2.0 * s], None, Some(col), lw);
        }
        "Hotbox" => {
            for (x, y) in [(8.0, 8.0), (14.0, 8.0), (8.0, 14.0), (14.0, 14.0)] {
                c.rrect([x * s, y * s, (x + 4.5) * s, (y + 4.5) * s], s, None, Some(col), lw);
            }
        }
        "Buff" => {
            let pts = [p(13.0, 6.0), p(14.6, 11.4), p(20.0, 13.0), p(14.6, 14.6), p(13.0, 20.0), p(11.4, 14.6), p(6.0, 13.0), p(11.4, 11.4)];
            c.polygon(&pts, Some(col), None, 1.0);
        }
        "Actions" => {
            let pts = [p(14.5, 5.5), p(8.5, 14.0), p(12.5, 14.0), p(11.0, 20.5), p(17.5, 11.5), p(13.5, 11.5)];
            c.polygon(&pts, Some(col), None, 1.0);
        }
        "CastSpell" => {
            c.line(&[p(13.0, 9.0), p(13.0, 19.0)], col, lw, false);
            c.polygon(&[p(13.0, 9.0), p(7.0, 7.5), p(7.0, 17.5), p(13.0, 19.0)], None, Some(col), lw);
            c.polygon(&[p(13.0, 9.0), p(19.0, 7.5), p(19.0, 17.5), p(13.0, 19.0)], None, Some(col), lw);
        }
        "Friends" => {
            for (x, sc) in [(10.0f32, 1.0f32), (16.0, 0.85)] {
                c.ellipse([(x - 2.2 * sc) * s, 7.5 * s, (x + 2.2 * sc) * s, (7.5 + 4.4 * sc) * s], None, Some(col), lw);
                c.arc([(x - 4.0 * sc) * s, 13.0 * s, (x + 4.0 * sc) * s, 21.0 * s], 180.0, 360.0, col, lw);
            }
        }
        "Help" => {
            let size = 14.0 * s;
            let tw = font::width("?", size, true);
            let mut m = GrayImage::new(c.width(), c.height());
            font::draw(&mut m, "?", cc - tw / 2.0, cc - 9.0 * s, size, true);
            c.composite(&font::colorize(&m, col));
        }
        _ => {}
    }
}

pub fn toolbar(b: &mut Builder) -> Result<()> {
    let kinds = ["Inventory", "PetInfo", "Options", "Hotbox", "Buff", "Actions", "CastSpell", "Friends", "Help"];
    let styles: [(&str, Rgb, Rgb, Rgb, f32); 5] = [
        ("Normal", (20, 9, 38), (110, 56, 200), N::NEON_LT, 0.0),
        ("Flyby", (40, 18, 72), N::NEON_LT, N::WHITE, 0.8),
        ("Pressed", (118, 30, 168), N::HOT, N::WHITE, 0.6),
        ("PressedFlyby", (146, 40, 196), N::HOT_LT, N::WHITE, 0.9),
        ("Disabled", (16, 12, 22), (50, 40, 64), (74, 62, 94), 0.0),
    ];
    let mut n = 0;
    b.in_part("buttons", |b| {
        for (state, fill, border, gcol, gl) in styles {
            for kind in kinds {
                let nm = format!("A_{kind}Btn{state}");
                let Some(q) = b.rect(&nm) else { continue };
                if q.w == 0 {
                    continue;
                }
                let k = 4.0;
                let (ww, hh) = (q.w * 4, q.h * 4);
                let mut c = Canvas::new(q.w, q.h, 4);
                let bx = [k, k, ww as f32 - k - 1.0, hh as f32 - k - 1.0];
                if gl > 0.0 {
                    let mut m = Canvas::new(ww, hh, 1);
                    m.ellipse(bx, None, Some([255, 255, 255, 255]), 2.0 * k);
                    c.composite(&ops::glow(&m.alpha(), border, 2.0 * k, gl));
                }
                c.ellipse(bx, Some(cola(fill, 255)), Some(cola(border, 255)), (1.4f32 * k).floor());
                let mut lay = Canvas::new(ww, hh, 1);
                glyph(&mut lay, kind, ww as f32, cola(gcol, 255), (1.5f32 * k).floor());
                let layer = lay.to_rgba();
                if state != "Disabled" {
                    c.composite(&ops::glow(&lay.alpha(), N::NEON, 1.5 * k, 0.7));
                }
                c.composite(&layer);
                if b.put_anim(&nm, &c.finish()) {
                    n += 1;
                }
            }
        }
    });
    b.say(format!("painted {n} toolbar icon states"));
    Ok(())
}
