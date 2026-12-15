//! Neon interface details: text colors (selected tabs, ticked checkboxes,
//! hotbutton and hover text), checkboxes, the menu-bar EQL sign and shop
//! bag, and the difficulty selector. Port of extras.py.

use crate::build::Builder;
use crate::img::canvas::{col, rrect_mask, rrect_ring_mask, Canvas};
use crate::img::font;
use crate::img::ops::{self, Rgb};
use crate::paint::neon as N;
use crate::xml::cap;
use anyhow::Result;
use image::{GrayImage, RgbaImage};
use rand::{Rng, SeedableRng};

pub const CHECK_TEXT: Rgb = (255, 150, 236);
/// Hover text: the light accent design color, so it follows your accent (a main-colored
/// hover vanishes on dark palettes).
pub const HOVER_TEXT: Rgb = (255, 150, 236);

fn color_block(nl: &str, tag: &str, c: Rgb) -> String {
    format!("<{tag}>{nl}\t\t\t<R>{}</R>{nl}\t\t\t<G>{}</G>{nl}\t\t\t<B>{}</B>{nl}\t\t</{tag}>", c.0, c.1, c.2)
}

/// Append `add` to every `<kind item=...>` block that passes `want`.
fn add_to_blocks(b: &mut Builder, kind: &str, want: impl Fn(&str) -> bool, add: impl Fn(&str) -> String) -> usize {
    let mut n = 0;
    for name in b.fs.xml_names() {
        if !name.starts_with("EQUI_") {
            continue;
        }
        let Ok(x) = b.fs.xml(&name) else { continue };
        let nl = x.nl;
        let a = add(nl);
        n += x.replace_all(&format!(r#"(<{kind}\s+item\s*=\s*"[^"]+"\s*>)(.*?)(</{kind}>)"#), |c| {
            let body = cap(c, 2);
            if !want(&body) {
                return None;
            }
            Some(format!("{}{}{nl}\t\t{a}{nl}\t{}", cap(c, 1), body.trim_end(), cap(c, 3)))
        });
    }
    n
}

pub fn text_colors(b: &mut Builder) -> Result<()> {
    // selected tab text: add where missing, then stock yellow -> pink
    let tabs = add_to_blocks(b, "Page", |body| !body.contains("<TabTextActiveColor>"), |nl| color_block(nl, "TabTextActiveColor", CHECK_TEXT));
    for name in b.fs.xml_names() {
        if let Ok(x) = b.fs.xml(&name) {
            x.replace_all(r"(<TabTextActiveColor>\s*<R>)255(</R>\s*<G>)255(</G>\s*<B>)0(</B>)", |c| {
                Some(format!("{}255{}150{}236{}", cap(c, 1), cap(c, 2), cap(c, 3), cap(c, 4)))
            });
        }
    }
    let checks = add_to_blocks(
        b,
        "Button",
        |body| body.contains("<Style_Checkbox>true") && !body.contains("UseCustomPressedColor"),
        |nl| format!("<UseCustomPressedColor>true</UseCustomPressedColor>{nl}\t\t{}", color_block(nl, "PressedColor", CHECK_TEXT)),
    );
    let hover = add_to_blocks(
        b,
        "Button",
        |body| !body.contains("UseCustomMouseoverColor"),
        |nl| format!("<UseCustomMouseoverColor>true</UseCustomMouseoverColor>{nl}\t\t{}", color_block(nl, "MouseoverColor", HOVER_TEXT)),
    );
    b.say(format!("text colors: {tabs} tab pages, {checks} checkboxes, {hover} hover"));
    Ok(())
}

/// Hotbutton text on mouse-over and click in your accent color (the design
/// accent, which the palette pass turns into yours).
pub fn hotbutton_text(b: &mut Builder) -> Result<()> {
    let hot = add_to_blocks(
        b,
        "HotButton",
        |body| !body.contains("UseCustomPressedColor") && !body.contains("UseCustomMouseoverColor"),
        |nl| {
            format!(
                "<UseCustomPressedColor>true</UseCustomPressedColor>{nl}\t\t{}{nl}\t\t<UseCustomMouseoverColor>true</UseCustomMouseoverColor>{nl}\t\t{}",
                color_block(nl, "PressedColor", N::HOT),
                color_block(nl, "MouseoverColor", N::HOT)
            )
        },
    );
    b.say(format!("hotbutton text: accent on hover and click ({hot} hotbuttons)"));
    Ok(())
}

/// Pressed button text the same as its hover text, not the game's yellow
/// (checkboxes keep their own pressed color: it shows they're ticked).
pub fn pressed_like_hover(b: &mut Builder) -> Result<()> {
    let neon_text = b.recipe.look.text == "neon";
    let block_rgb = crate::xml::rx(r"<(MouseoverColor|TextColor)>\s*<R>\s*(\d+)\s*</R>\s*<G>\s*(\d+)\s*</G>\s*<B>\s*(\d+)\s*</B>");
    let mut n = 0;
    for name in b.fs.xml_names() {
        if !name.starts_with("EQUI_") {
            continue;
        }
        let Ok(x) = b.fs.xml(&name) else { continue };
        let nl = x.nl;
        n += x.replace_all(r#"(<Button\s+item\s*=\s*"[^"]+"\s*>)(.*?)(</Button>)"#, |c| {
            let body = cap(c, 2);
            if body.contains("<Style_Checkbox>true") || body.contains("UseCustomPressedColor") {
                return None;
            }
            let mut hover = None;
            let mut text = None;
            for m in block_rgb.captures_iter(body.as_bytes()) {
                let rgb = (cap(&m, 2).parse().unwrap_or(255), cap(&m, 3).parse().unwrap_or(255), cap(&m, 4).parse().unwrap_or(255));
                if cap(&m, 1) == "MouseoverColor" {
                    hover = Some(rgb)
                } else {
                    text = Some(rgb)
                }
            }
            let custom_hover = body.contains("<UseCustomMouseoverColor>true");
            let c_ = match (custom_hover, hover) {
                (true, Some(h)) => h,
                _ if neon_text => HOVER_TEXT,
                _ => text.unwrap_or((255, 255, 255)),
            };
            let add = format!("<UseCustomPressedColor>true</UseCustomPressedColor>{nl}\t\t{}", color_block(nl, "PressedColor", c_));
            Some(format!("{}{}{nl}\t\t{add}{nl}\t{}", cap(c, 1), body.trim_end(), cap(c, 3)))
        });
    }
    b.say(format!("pressed button text like hover ({n} buttons)"));
    Ok(())
}

fn checkbox(w: u32, h: u32, checked: bool, disabled: bool) -> RgbaImage {
    let k = 4.0;
    let border = if disabled { (60, 48, 78) } else { N::NEON };
    let tick = if disabled { (110, 60, 120) } else { N::HOT_LT };
    let (ww, hh) = (w * 4, h * 4);
    let mut c = Canvas::new(w, h, 4);
    let side = (w.min(14) * 4) as f32;
    let (x0, y0) = ((ww as f32 - side) / 2.0, (hh as f32 - side) / 2.0);
    let bx = [x0, y0, x0 + side - 1.0, y0 + side - 1.0];
    if !disabled {
        let ring = rrect_ring_mask(ww, hh, bx, 2.0 * k, 2.0 * k);
        c.composite(&ops::glow(&ring, N::NEON, 1.4 * k, if checked { 0.8 } else { 0.5 }));
    }
    c.rrect(bx, 2.0 * k, Some(if disabled { [12, 9, 16, 220] } else { [14, 7, 26, 235] }), Some(col(border)), (1.4f32 * k).floor());
    if checked {
        let pts = [(x0 + side * 0.22, y0 + side * 0.52), (x0 + side * 0.42, y0 + side * 0.72), (x0 + side * 0.80, y0 + side * 0.28)];
        let mut lay = Canvas::new(ww, hh, 1);
        lay.line(&pts, col(tick), (2.2f32 * k).floor(), true);
        if !disabled {
            c.composite(&ops::glow(&lay.alpha(), N::HOT, 1.4 * k, 1.0));
        }
        c.composite(&lay.to_rgba());
    }
    c.finish()
}

pub fn checkboxes(b: &mut Builder) -> Result<()> {
    let mut n = 0;
    b.in_part("buttons", |b| {
        for (nm, checked, dis) in [
            ("A_CheckBoxNormal", false, false),
            ("A_CheckBoxPressed", true, false),
            ("A_CheckBoxNormalDisabled", false, true),
            ("A_CheckBoxPressedDisabled", true, true),
            ("A_CheckBoxNormal_Double", false, false),
            ("A_CheckBoxPressed_Double", true, false),
            ("A_CheckBoxNormalDisabled_Double", false, true),
            ("A_CheckBoxPressedDisabled_Double", true, true),
            ("A_TransparentCheckBoxNormal", false, false),
            ("A_TransparentCheckBoxPressed", true, false),
        ] {
            if let Some(q) = b.rect(nm) {
                if q.w > 0 && b.put_anim(nm, &checkbox(q.w, q.h, checked, dis)) {
                    n += 1;
                }
            }
        }
    });
    b.say(format!("neon checkboxes: {n} states"));
    Ok(())
}

#[derive(Clone, Copy, PartialEq)]
enum St {
    Normal,
    Flyby,
    Pressed,
    PFlyby,
    Disabled,
}

type Icon<'a> = &'a dyn Fn(&mut Canvas, f32, f32, f32, [u8; 4], [u8; 4], f32);

/// 42px menu-bar button: dark glass, neon border + glow, neon line icon.
fn icon_button(w: u32, h: u32, st: St, icon: Icon) -> RgbaImage {
    let (border, colr, accent, glow_amt, fill): (Rgb, Rgb, Rgb, f32, Rgb) = match st {
        St::Normal => (N::NEON, N::NEON_LT, N::HOT_LT, 0.8, (16, 7, 30)),
        St::Flyby => (N::NEON_LT, N::WHITE, N::HOT_LT, 1.3, (34, 14, 62)),
        St::Pressed => (N::HOT, N::WHITE, N::WHITE, 1.1, (80, 18, 100)),
        St::PFlyby => (N::HOT_LT, N::WHITE, N::WHITE, 1.5, (100, 26, 124)),
        St::Disabled => ((58, 48, 74), (82, 70, 102), (96, 80, 116), 0.0, (12, 9, 16)),
    };
    let k = 4.0;
    let (ww, hh) = (w * 4, h * 4);
    let bx = [k, k, ww as f32 - k - 1.0, hh as f32 - k - 1.0];
    let m = rrect_mask(ww, hh, bx, 6.0 * k);
    let top = ((fill.0 as u32 + 14).min(255) as u8, (fill.1 as u32 + 14).min(255) as u8, (fill.2 as u32 + 14).min(255) as u8);
    let mut im = RgbaImage::new(ww, hh);
    ops::paste_masked(&mut im, &ops::vgrad(ww, hh, top, fill, 255), &m);
    if glow_amt > 0.0 {
        let ring = rrect_ring_mask(ww, hh, bx, 6.0 * k, 2.0 * k);
        let g = ops::glow(&ring, border, 3.0 * k, glow_amt);
        let mut gm = RgbaImage::new(ww, hh);
        ops::paste_masked(&mut gm, &g, &m);
        ops::over(&mut im, &gm);
    }
    let mut c = Canvas::new(w, h, 4);
    c.set_rgba(&im);
    c.rrect(bx, 6.0 * k, None, Some(col(border)), (1.6f32 * k).floor());
    let mut lay = Canvas::new(ww, hh, 1);
    icon(&mut lay, k, ww as f32, hh as f32, col(colr), col(accent), (1.8f32 * k).floor());
    if glow_amt > 0.0 {
        let gc = if matches!(st, St::Pressed | St::PFlyby) { N::HOT } else { N::NEON };
        c.composite(&ops::glow(&lay.alpha(), gc, 2.2 * k, 1.1 * glow_amt));
    }
    c.composite(&lay.to_rgba());
    c.finish()
}

/// Max-filter a coverage mask by `r` pixels (square).
fn dilate(m: &GrayImage, r: i64) -> GrayImage {
    let (w, h) = (m.width() as i64, m.height() as i64);
    let mut tmp = GrayImage::new(m.width(), m.height());
    for y in 0..h {
        for x in 0..w {
            let mut v = 0;
            for dx in -r..=r {
                let xx = (x + dx).clamp(0, w - 1);
                v = v.max(m.get_pixel(xx as u32, y as u32)[0]);
            }
            tmp.put_pixel(x as u32, y as u32, image::Luma([v]));
        }
    }
    let mut out = GrayImage::new(m.width(), m.height());
    for y in 0..h {
        for x in 0..w {
            let mut v = 0;
            for dy in -r..=r {
                let yy = (y + dy).clamp(0, h - 1);
                v = v.max(tmp.get_pixel(x as u32, yy as u32)[0]);
            }
            out.put_pixel(x as u32, y as u32, image::Luma([v]));
        }
    }
    out
}

/// Outlined text like a neon tube (PIL stroke with a transparent fill).
fn neon_text(c: &mut Canvas, txt: &str, x: f32, y: f32, size: f32, stroke: i64, colr: [u8; 4]) {
    let mut m = GrayImage::new(c.width(), c.height());
    font::draw(&mut m, txt, x, y, size, true);
    let d = dilate(&m, stroke);
    let ring = GrayImage::from_fn(m.width(), m.height(), |xx, yy| image::Luma([d.get_pixel(xx, yy)[0].saturating_sub(m.get_pixel(xx, yy)[0])]));
    c.composite(&font::colorize(&ring, colr));
}

fn icon_eql(c: &mut Canvas, _k: f32, ww: f32, hh: f32, colr: [u8; 4], accent: [u8; 4], lw: f32) {
    let txt = "EQL";
    let mut size = (hh * 0.36).floor();
    while font::width(txt, size, true) > ww * 0.62 && size > 8.0 {
        size -= 1.0;
    }
    let tw = font::width(txt, size, true);
    neon_text(c, txt, (ww - tw) / 2.0, (hh - size) / 2.0 - hh * 0.04, size, ((lw as i64) / 2 + 1).max(2), colr);
    c.line(&[(ww * 0.30, hh * 0.76), (ww * 0.70, hh * 0.76)], accent, ((lw as i64) / 2).max(2) as f32, false);
}

fn icon_bag(c: &mut Canvas, ww: f32, colr: [u8; 4], accent: [u8; 4], lw: f32, sale: bool) {
    let s = ww / 42.0;
    let p = |x: f32, y: f32| (x * s, y * s);
    let body = [p(11.0, 16.0), p(31.0, 16.0), p(33.0, 34.0), p(9.0, 34.0), p(11.0, 16.0)];
    c.line(&body, colr, lw, true);
    c.line(&[p(11.0, 19.5), p(31.0, 19.5)], colr, ((lw as i64) / 2).max(2) as f32, false);
    c.arc([15.0 * s, 7.5 * s, 27.0 * s, 22.0 * s], 195.0, 345.0, accent, lw);
    c.ellipse([15.4 * s, 15.4 * s, 17.4 * s, 17.4 * s], Some(accent), None, 1.0);
    c.ellipse([24.6 * s, 15.4 * s, 26.6 * s, 17.4 * s], Some(accent), None, 1.0);
    if sale {
        let (cx, cy, r1, r2) = (30.5, 11.0, 6.5, 3.4);
        let pts: Vec<(f32, f32)> = (0..16)
            .map(|i| {
                let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 8.0;
                let r = if i % 2 == 0 { r1 } else { r2 };
                p(cx + r * a.cos(), cy + r * a.sin())
            })
            .collect();
        c.polygon(&pts, Some(col(N::HOT)), Some(col(N::WHITE)), 1.0);
        let mut m = GrayImage::new(c.width(), c.height());
        font::draw(&mut m, "%", (cx - 2.4) * s, (cy - 4.2) * s, 7.0 * s, true);
        c.composite(&font::colorize(&m, col(N::WHITE)));
    }
}

pub fn menu_buttons(b: &mut Builder) -> Result<()> {
    let mut n = 0;
    b.in_part("buttons", |b| {
        for (nm, st) in [
            ("A_EQBtnNormal", St::Normal),
            ("A_EQBtnFlyby", St::Flyby),
            ("A_EQBtnPressed", St::Pressed),
            ("A_EQBtnPressedFlyby", St::PFlyby),
            ("A_EQBtnDisabled", St::Disabled),
        ] {
            if let Some(q) = b.rect(nm) {
                if q.w > 0 && b.put_anim(nm, &icon_button(q.w, q.h, st, &icon_eql)) {
                    n += 1;
                }
            }
        }
        for (base, sale) in [("A_SCBtn", false), ("A_SCBtnFlashSale", true)] {
            for (suf, st) in [("Normal", St::Normal), ("Flyby", St::Flyby), ("Pressed", St::Pressed), ("Disabled", St::Disabled)] {
                let nm = format!("{base}{suf}");
                if let Some(q) = b.rect(&nm) {
                    let icon = move |c: &mut Canvas, _k: f32, ww: f32, _hh: f32, cl: [u8; 4], ac: [u8; 4], lw: f32| icon_bag(c, ww, cl, ac, lw, sale);
                    if q.w > 0 && b.put_anim(&nm, &icon_button(q.w, q.h, st, &icon)) {
                        n += 1;
                    }
                }
            }
        }
    });
    b.say(format!("menu bar: neon EQL sign + shop bag ({n} states)"));
    Ok(())
}

const DIFF_TEXT: [&str; 6] = ["0", "I", "II", "III", "IV", "V"];

fn icon_difficulty(level: usize) -> impl Fn(&mut Canvas, f32, f32, f32, [u8; 4], [u8; 4], f32) {
    move |c: &mut Canvas, k: f32, ww: f32, hh: f32, colr: [u8; 4], accent: [u8; 4], lw: f32| {
        let mut rng = rand_pcg::Pcg64::seed_from_u64(700 + level as u64);
        let (cx, cy, rr) = (ww / 2.0, hh / 2.0, ww * 0.36);
        let tau = std::f32::consts::TAU;
        for arc in 0..3 {
            let a0 = arc as f32 * tau / 3.0 + rng.gen_range(-0.25..0.25);
            let span: f32 = rng.gen_range(1.5..1.8);
            let n = (span / 0.24) as usize;
            let pts: Vec<(f32, f32)> = (0..=n)
                .map(|i| {
                    let ang = a0 + span * i as f32 / n as f32 + rng.gen_range(-0.05..0.05);
                    let mut kink = if i % 2 == 1 { 1.0 } else { -1.0 } * rng.gen_range(0.035..0.075) * ww;
                    if i == 0 || i == n {
                        kink *= 0.3;
                    }
                    let r = rr + kink;
                    (cx + r * ang.cos(), cy + r * ang.sin())
                })
                .collect();
            c.line(&pts, colr, ((lw * 0.85) as i64).max(2) as f32, false);
            for _ in 0..2 {
                let j = rng.gen_range(1..n);
                let (bx, by) = pts[j];
                let out = if rng.gen_bool(0.5) { 1.0 } else { -1.0 };
                let ang = (by - cy).atan2(bx - cx);
                let l = ww * rng.gen_range(0.08..0.12);
                let p1 = (bx + out * l * 0.45 * (ang - 0.5).cos(), by + out * l * 0.45 * (ang - 0.5).sin());
                let p2 = (bx + out * l * 0.7 * (ang + 0.45).cos(), by + out * l * 0.7 * (ang + 0.45).sin());
                let p3 = (bx + out * l * (ang - 0.2).cos(), by + out * l * (ang - 0.2).sin());
                c.line(&[(bx, by), p1, p2, p3], colr, ((lw * 0.55) as i64).max(1) as f32, false);
                c.ellipse([p3.0 - k, p3.1 - k, p3.0 + k, p3.1 + k], Some(accent), None, 1.0);
            }
        }
        let txt = DIFF_TEXT[level];
        let mut size = (hh * 0.40).floor();
        while font::width(txt, size, true) > ww * 0.44 && size > 8.0 {
            size -= 1.0;
        }
        let tw = font::width(txt, size, true);
        neon_text(c, txt, (ww - tw) / 2.0, (hh - size) / 2.0 - hh * 0.05, size, ((lw as i64) / 2 + 1).max(2), colr);
    }
}

/// Difficulty selector: 6 levels x 3 states in window_pieces11b.dds.
pub fn difficulty(b: &mut Builder) -> Result<()> {
    let tiles: Vec<(u32, u32, RgbaImage)> = [St::Normal, St::Flyby, St::Pressed]
        .iter()
        .enumerate()
        .flat_map(|(row, st)| (0..6).map(move |lv| (lv as u32 * 40, 40 + row as u32 * 40, icon_button(40, 40, *st, &icon_difficulty(lv)))))
        .collect();
    b.in_part("buttons", |b| {
        b.tag_rect("window_pieces11b.dds", 0, 40, 240, 120);
    });
    let Some(t) = b.fs.texture("window_pieces11b.dds") else { return Ok(()) };
    for (x, y, img) in tiles {
        ops::blit(&mut t.img, &img, x as i64, y as i64);
    }
    t.touch();
    b.say("difficulty selector: neon lightning rings");
    Ok(())
}
