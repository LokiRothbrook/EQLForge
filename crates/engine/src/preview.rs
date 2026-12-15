//! Live preview: draws windows from an in-memory build the way the client
//! assembles them (corner pieces at their own size, middle pieces
//! stretched, background tiled in the client area). Port of the idea in
//! Mythos' tools/render_window.py.

use crate::build::Builder;
use crate::color::parse_hex;
use crate::img::ops::{self, Rgb};
use crate::xml::{cap, mask_comments, rx};
use ab_glyph::{Font, FontRef, PxScale, ScaleFont};
use image::{Rgba, RgbaImage};
use std::collections::HashMap;

static FONT: &[u8] = include_bytes!("../assets/fonts/DejaVuSans.ttf");
static FONT_BOLD: &[u8] = include_bytes!("../assets/fonts/DejaVuSans-Bold.ttf");

pub struct Template {
    pub border: HashMap<String, String>,
    pub title: HashMap<String, String>,
    pub background: Option<String>,
}

/// Crop the current pixels of animation `name` (frame `i`).
pub fn piece(b: &mut Builder, name: &str, i: usize) -> Option<RgbaImage> {
    let f = b.frame(name, i)?;
    if f.w == 0 || f.h == 0 {
        return None;
    }
    let t = b.fs.texture(&f.tex)?;
    let (tw, th) = t.img.dimensions();
    if f.x >= tw || f.y >= th {
        return None;
    }
    Some(ops::crop(&t.img, f.x, f.y, f.w.min(tw - f.x), f.h.min(th - f.y)))
}

pub fn template(b: &mut Builder, name: &str) -> Option<Template> {
    let x = b.fs.xml("EQUI_Templates.xml").ok()?;
    let m = mask_comments(&x.t);
    let r = rx(&format!(r#"<WindowDrawTemplate item="{}">(.*?)</WindowDrawTemplate>"#, regex::escape(name)));
    let body = r.captures(&m)?.get(1)?.as_bytes().to_vec();
    let pairs = |sec: &str| -> HashMap<String, String> {
        let mut out = HashMap::new();
        if let Some(c) = rx(&format!(r"<{sec}>(.*?)</{sec}>")).captures(&body) {
            let inner = c.get(1).unwrap().as_bytes();
            for p in rx(r"<(\w+)>(A_\w+)</\w+>").captures_iter(inner) {
                out.insert(cap(&p, 1), cap(&p, 2));
            }
        }
        out
    };
    let background = rx(r"<Background>([^<]+)</Background>").captures(&body).map(|c| cap(&c, 1));
    Some(Template { border: pairs("Border"), title: pairs("Titlebar"), background })
}

/// Tile a texture into a box.
pub fn tile(dst: &mut RgbaImage, tex: &RgbaImage, x0: i64, y0: i64, x1: i64, y1: i64) {
    let (tw, th) = (tex.width() as i64, tex.height() as i64);
    if tw == 0 || th == 0 {
        return;
    }
    for y in y0.max(0)..y1.min(dst.height() as i64) {
        for x in x0.max(0)..x1.min(dst.width() as i64) {
            let s = tex.get_pixel(((x - x0) % tw) as u32, ((y - y0) % th) as u32);
            let d = dst.get_pixel_mut(x as u32, y as u32);
            *d = ops::blend(*d, *s);
        }
    }
}

pub(crate) fn stretch(dst: &mut RgbaImage, img: &Option<RgbaImage>, x0: i64, y0: i64, x1: i64, y1: i64) {
    if let Some(i) = img {
        if x1 > x0 && y1 > y0 {
            let r = image::imageops::resize(i, (x1 - x0) as u32, (y1 - y0) as u32, image::imageops::FilterType::Nearest);
            ops::over_at(dst, &r, x0, y0);
        }
    }
}

pub(crate) fn at(dst: &mut RgbaImage, img: &Option<RgbaImage>, x: i64, y: i64) {
    if let Some(i) = img {
        ops::over_at(dst, i, x, y);
    }
}

pub(crate) fn dim(i: &Option<RgbaImage>) -> (i64, i64) {
    i.as_ref().map(|i| (i.width() as i64, i.height() as i64)).unwrap_or((0, 0))
}

pub fn text(dst: &mut RgbaImage, s: &str, x: f32, y: f32, px: f32, color: Rgb, bold: bool) {
    let font = FontRef::try_from_slice(if bold { FONT_BOLD } else { FONT }).unwrap();
    let sf = font.as_scaled(PxScale::from(px));
    let mut cx = x;
    for ch in s.chars() {
        let gid = font.glyph_id(ch);
        let g = gid.with_scale_and_position(PxScale::from(px), ab_glyph::point(cx, y + sf.ascent()));
        cx += sf.h_advance(gid);
        if let Some(o) = font.outline_glyph(g) {
            let bb = o.px_bounds();
            o.draw(|gx, gy, c| {
                let (px_, py_) = (bb.min.x as i64 + gx as i64, bb.min.y as i64 + gy as i64);
                if px_ >= 0 && py_ >= 0 && px_ < dst.width() as i64 && py_ < dst.height() as i64 {
                    let d = dst.get_pixel_mut(px_ as u32, py_ as u32);
                    *d = ops::blend(*d, Rgba([color.0, color.1, color.2, (c.min(1.0) * 255.0) as u8]));
                }
            });
        }
    }
}

pub fn text_width(s: &str, px: f32, bold: bool) -> f32 {
    let font = FontRef::try_from_slice(if bold { FONT_BOLD } else { FONT }).unwrap();
    let sf = font.as_scaled(PxScale::from(px));
    s.chars().map(|c| sf.h_advance(font.glyph_id(c))).sum()
}

/// Draw a window from its draw template. Returns the window image and the
/// client-area box (x0, y0, x1, y1).
pub fn window(b: &mut Builder, tpl: &str, w: u32, h: u32, titled: bool, title: &str) -> (RgbaImage, (i64, i64, i64, i64)) {
    window_ex(b, tpl, w, h, titled, title, true)
}

/// A window from its draw template, with or without its border pieces
/// (`Style_Border` in the window's XML).
pub fn window_ex(b: &mut Builder, tpl: &str, w: u32, h: u32, titled: bool, title: &str, border: bool) -> (RgbaImage, (i64, i64, i64, i64)) {
    let mut im = RgbaImage::new(w, h);
    let Some(t) = template(b, tpl) else { return (im, (0, 0, w as i64, h as i64)) };
    // ornate borders: each window gets its own frame pieces at build time
    let ornate = (border && b.recipe.look.frames == "ornate").then(|| {
        let th = if titled { t.title.get("Middle").and_then(|n| piece(b, n, 0)).map(|m| m.height()).unwrap_or(16) } else { 0 };
        crate::features::ornate::preview_pieces(b, w, h, titled, th)
    });
    let (w, h) = (w as i64, h as i64);
    let mut p = |k: &str| match &ornate {
        _ if !border => None,
        Some(o) => o.get(k).cloned(),
        None => t.border.get(k).and_then(|n| piece(b, n, 0)),
    };
    let (tl, top, tr) = (p("TopLeft"), p("Top"), p("TopRight"));
    let (lt, left, lb) = (p("LeftTop"), p("Left"), p("LeftBottom"));
    let (rt, right, rb) = (p("RightTop"), p("Right"), p("RightBottom"));
    let (bl, bottom, br) = (p("BottomLeft"), p("Bottom"), p("BottomRight"));
    let tbar = if titled && !t.title.is_empty() {
        Some((
            t.title.get("Left").and_then(|n| piece(b, n, 0)),
            t.title.get("Middle").and_then(|n| piece(b, n, 0)),
            t.title.get("Right").and_then(|n| piece(b, n, 0)),
        ))
    } else {
        None
    };
    let title_h = tbar.as_ref().map(|(_, m, _)| dim(m).1).unwrap_or(0);
    let client = (dim(&left).0, dim(&top).1 + title_h, w - dim(&right).0, h - dim(&bottom).1);
    if let Some(bg) = &t.background {
        if let Some(tex) = b.fs.texture(bg) {
            let img = tex.img.clone();
            tile(&mut im, &img, client.0, client.1, client.2, client.3);
        }
    }
    at(&mut im, &tl, 0, 0);
    stretch(&mut im, &top, dim(&tl).0, 0, w - dim(&tr).0, dim(&top).1);
    at(&mut im, &tr, w - dim(&tr).0, 0);
    at(&mut im, &lt, 0, dim(&tl).1);
    at(&mut im, &rt, w - dim(&rt).0, dim(&tr).1);
    if let Some((l, m, r)) = &tbar {
        let x0 = dim(&lt).0;
        let y0 = dim(&tl).1;
        at(&mut im, l, x0, y0);
        stretch(&mut im, m, x0 + dim(l).0, y0, w - dim(&rt).0 - dim(r).0, y0 + dim(m).1);
        at(&mut im, r, w - dim(&rt).0 - dim(r).0, y0);
        if !title.is_empty() {
            // the client centers the title text in the whole title bar
            let tw = text_width(title, 12.0, false);
            let tx = (w as f32 - tw) / 2.0;
            let ty = y0 as f32 + (dim(m).1 as f32 - 14.0) / 2.0;
            text(&mut im, title, tx + 1.0, ty + 1.0, 12.0, (0, 0, 0), false);
            text(&mut im, title, tx, ty, 12.0, (244, 236, 214), false);
        }
        if let Some(cb) = piece(b, "A_CloseBtnNormal", 0) {
            let cw = cb.width() as i64;
            let ch = cb.height() as i64;
            ops::over_at(&mut im, &cb, w - dim(&rt).0 - cw - 3, y0 + (dim(m).1 - ch) / 2);
        }
    }
    stretch(&mut im, &left, 0, dim(&tl).1 + dim(&lt).1, dim(&left).0, h - dim(&bl).1 - dim(&lb).1);
    stretch(&mut im, &right, w - dim(&right).0, dim(&tr).1 + dim(&rt).1, w, h - dim(&br).1 - dim(&rb).1);
    at(&mut im, &lb, 0, h - dim(&bl).1 - dim(&lb).1);
    at(&mut im, &rb, w - dim(&rb).0, h - dim(&br).1 - dim(&rb).1);
    at(&mut im, &bl, 0, h - dim(&bl).1);
    stretch(&mut im, &bottom, dim(&bl).0, h - dim(&bottom).1, w - dim(&br).0, h);
    at(&mut im, &br, w - dim(&br).0, h - dim(&br).1);
    (im, client)
}

/// A gauge bar: background + tinted fill at `frac`.
pub fn gauge(b: &mut Builder, w: u32, h: u32, frac: f32, tint: Rgb) -> RgbaImage {
    let mut im = RgbaImage::new(w, h);
    let bg = piece(b, "A_GaugeBackground", 0);
    stretch(&mut im, &bg, 0, 0, w as i64, h as i64);
    if let Some(f) = piece(b, "A_GaugeFill", 0) {
        let fw = ((w as f32 - 2.0) * frac).max(0.0) as u32;
        if fw > 0 {
            let mut r = image::imageops::resize(&f, fw, h.saturating_sub(2).max(1), image::imageops::FilterType::Nearest);
            for p in r.pixels_mut() {
                p[0] = (p[0] as u32 * tint.0 as u32 / 255) as u8;
                p[1] = (p[1] as u32 * tint.1 as u32 / 255) as u8;
                p[2] = (p[2] as u32 * tint.2 as u32 / 255) as u8;
            }
            ops::over_at(&mut im, &r, 1, 1);
        }
    }
    im
}

fn button(b: &mut Builder, anim: &str, w: u32, h: u32, label: &str) -> RgbaImage {
    let mut im = RgbaImage::new(w, h);
    let p = piece(b, anim, 0);
    stretch(&mut im, &p, 0, 0, w as i64, h as i64);
    let tw = text_width(label, 11.0, false);
    text(&mut im, label, (w as f32 - tw) / 2.0, (h as f32 - 13.0) / 2.0, 11.0, (236, 230, 246), false);
    im
}

/// The preview scene shown next to the editor.
pub fn scene(b: &mut Builder) -> RgbaImage {
    let (sw, sh) = (360u32, 606u32);
    // a dim "game world" behind the windows
    let mut im = ops::vgrad(sw, sh, (46, 58, 52), (20, 26, 24), 255);
    let g = b.recipe.gauges.clone();
    let hp = parse_hex(&g.hp).unwrap_or((200, 40, 40));
    let mana = parse_hex(&g.mana).unwrap_or((28, 118, 236));
    let end = parse_hex(&g.endurance).unwrap_or((228, 138, 22));
    let stock_bars = b.recipe.look.gauges != "neon";
    let d = crate::recipe::Gauges::default();
    let hp_t = if stock_bars && g.hp == d.hp { (220, 0, 0) } else { hp };
    let mana = if stock_bars && g.mana == d.mana { (0, 100, 200) } else { mana };
    let end = if stock_bars && g.endurance == d.endurance { (100, 100, 0) } else { end };

    // player window
    let (mut pw, c) = window(b, "WDT_RoundedNoTitle", 328, 92, false, "");
    text(&mut pw, "Xaelin", c.0 as f32 + 6.0, c.1 as f32 + 4.0, 12.0, (240, 236, 250), true);
    for (i, (tint, frac)) in [(hp_t, 0.82), (mana, 0.64), (end, 0.93)].iter().enumerate() {
        let gg = gauge(b, (c.2 - c.0 - 12) as u32, 10, *frac, *tint);
        ops::over_at(&mut pw, &gg, c.0 + 6, c.1 + 22 + i as i64 * 13);
    }
    // casting, experience and AA side by side under them
    let w3 = (c.2 - c.0 - 12 - 8) / 3;
    for (i, (tint, frac)) in crate::features::tints::bar_colors(&b.recipe).into_iter().zip([0.7, 0.45, 0.6]).enumerate() {
        let gg = gauge(b, w3 as u32, 10, frac, tint);
        ops::over_at(&mut pw, &gg, c.0 + 6 + i as i64 * (w3 + 4), c.1 + 61);
    }
    ops::over_at(&mut im, &pw, 16, 16);

    // target window: health, then mana and endurance, then target of target and casting
    let (mut tw_, c) = window(b, "WDT_RoundedNoTitle", 328, 92, false, "");
    text(&mut tw_, "a restless griffin", c.0 as f32 + 6.0, c.1 as f32 + 4.0, 12.0, (240, 236, 250), true);
    let [t_hp, t_mana, t_end, t_tot, t_cast] = crate::features::tints::target_bar_colors(&b.recipe, [hp_t, mana, end]);
    let gg = gauge(b, (c.2 - c.0 - 12) as u32, 10, 0.47, t_hp);
    ops::over_at(&mut tw_, &gg, c.0 + 6, c.1 + 22);
    let w2 = (c.2 - c.0 - 12 - 4) / 2;
    for (i, (tint, frac)) in [(t_mana, 0.8), (t_end, 0.66), (t_tot, 0.9), (t_cast, 0.35)].into_iter().enumerate() {
        let gg = gauge(b, w2 as u32, 10, frac, tint);
        ops::over_at(&mut tw_, &gg, c.0 + 6 + (i as i64 % 2) * (w2 + 4), c.1 + 35 + (i as i64 / 2) * 13);
    }
    ops::over_at(&mut im, &tw_, 16, 118);

    // a titled window with buttons, text and a scrollbar
    let (mut ww, c) = window(b, "WDT_Rounded", 328, 200, true, "Options");
    let labels = ["Show names", "Auto attack", "Loot all"];
    for (i, l) in labels.iter().enumerate() {
        text(&mut ww, l, c.0 as f32 + 12.0, c.1 as f32 + 12.0 + i as f32 * 26.0, 12.0, (230, 226, 240), false);
    }
    for (i, (anim, l)) in [("A_BtnNormal", "Accept"), ("A_BtnFlyby", "Hover"), ("A_BtnPressed", "Pressed")].iter().enumerate() {
        let bt = button(b, anim, 90, 24, l);
        ops::over_at(&mut ww, &bt, c.0 + 10 + i as i64 * 98, c.3 - 34);
    }
    // vertical scrollbar
    let sx = c.2 - 14;
    if let Some(gut) = b.fs.texture("scrollbar_gutter.tga").map(|t| t.img.clone()) {
        let r = image::imageops::resize(&gut, 12, (c.3 - c.1 - 52) as u32, image::imageops::FilterType::Nearest);
        ops::over_at(&mut ww, &r, sx, c.1 + 4);
    }
    let up = piece(b, "A_VSBUpNormal", 0);
    at(&mut ww, &up, sx, c.1 + 4);
    let dn = piece(b, "A_VSBDownNormal", 0);
    at(&mut ww, &dn, sx, c.3 - 48 - dim(&dn).1);
    let (t_, m_, b_) = (piece(b, "A_VSBThumbTop", 0), piece(b, "A_VSBThumbMiddle", 0), piece(b, "A_VSBThumbBottom", 0));
    let ty = c.1 + 4 + dim(&up).1 + 18;
    at(&mut ww, &t_, sx, ty);
    stretch(&mut ww, &m_, sx, ty + dim(&t_).1, sx + dim(&m_).0.max(12), ty + dim(&t_).1 + 30);
    at(&mut ww, &b_, sx, ty + dim(&t_).1 + 30);
    ops::over_at(&mut im, &ww, 16, 220);

    // a small inventory-like window with item slots
    let (mut iw, c) = window(b, "WDT_Rounded", 328, 160, true, "Inventory");
    let slot = piece(b, "A_RecessedBox", 0).or_else(|| piece(b, "A_InvSlotBackground", 0));
    for i in 0..10 {
        let x = c.0 + 10 + (i % 5) * 44;
        let y = c.1 + 10 + (i / 5) * 44;
        stretch(&mut iw, &slot, x, y, x + 40, y + 40);
    }
    ops::over_at(&mut im, &iw, 16, 430);
    im
}

/// PNG bytes of the preview scene for a recipe.
pub fn render_png(b: &mut Builder) -> Vec<u8> {
    let img = scene(b);
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(img).write_to(&mut out, image::ImageFormat::Png).ok();
    out.into_inner()
}

/// The icons the "Icons" choice changes: toolbar (normal and hover), menu
/// bar buttons, difficulty selector and a slider bar.
pub fn icons_scene(b: &mut Builder) -> RgbaImage {
    let (sw, sh) = (560u32, 300u32);
    let mut im = ops::vgrad(sw, sh, (30, 28, 34), (16, 15, 19), 255);
    let label = |im: &mut RgbaImage, s: &str, y: i64| text(im, s, 14.0, y as f32 + 2.0, 11.0, (200, 192, 176), false);
    let kinds = ["Inventory", "PetInfo", "Options", "Hotbox", "Buff", "Actions", "CastSpell", "Friends", "Help"];
    let mut y = 12i64;
    for (title, st) in [("Toolbar", "Normal"), ("Hover", "Flyby"), ("Pressed", "Pressed")] {
        label(&mut im, title, y + 10);
        let mut x = 100i64;
        let mut hmax = 0;
        for k in kinds {
            if let Some(p) = piece(b, &format!("A_{k}Btn{st}"), 0) {
                ops::over_at(&mut im, &p, x, y);
                x += p.width() as i64 + 6;
                hmax = hmax.max(p.height() as i64);
            }
        }
        y += hmax.max(24) + 8;
    }
    label(&mut im, "Menu bar", y + 10);
    let mut x = 100i64;
    let mut hmax = 0;
    for nm in ["A_EQBtnNormal", "A_EQBtnFlyby", "A_EQBtnPressed", "", "A_SCBtnNormal", "A_SCBtnFlyby", "A_SCBtnFlashSaleNormal"] {
        if nm.is_empty() {
            x += 14;
            continue;
        }
        if let Some(p) = piece(b, nm, 0) {
            ops::over_at(&mut im, &p, x, y);
            x += p.width() as i64 + 6;
            hmax = hmax.max(p.height() as i64);
        }
    }
    y += hmax.max(24) + 10;
    label(&mut im, "Difficulty", y + 12);
    if let Some(t) = b.fs.texture("window_pieces11b.dds").map(|t| t.img.clone()) {
        for lvl in 0..6u32 {
            let row = if lvl == 2 { 1 } else { 0 };
            let tile = ops::crop(&t, lvl * 40, 40 + row * 40, 40, 40);
            ops::over_at(&mut im, &tile, 100 + lvl as i64 * 44, y);
        }
    }
    y += 50;
    label(&mut im, "Slider", y);
    if let Some(p) = piece(b, "A_SliderBackground", 0) {
        let bar = image::imageops::resize(&p, 220, p.height().max(1), image::imageops::FilterType::Nearest);
        ops::over_at(&mut im, &bar, 100, y + 2);
    }
    im
}

/// Equipment slots, plain item boxes, hotbuttons and spell gem frames.
pub fn slots_scene(b: &mut Builder) -> RgbaImage {
    let (sw, sh) = (560u32, 300u32);
    let mut im = ops::vgrad(sw, sh, (46, 58, 52), (20, 26, 24), 255);
    let (mut w, c) = window(b, "WDT_Rounded", 528, 268, true, "Item slots & hotbuttons");
    let lab = |w: &mut RgbaImage, s: &str, y: i64| text(w, s, c.0 as f32 + 10.0, y as f32, 11.0, (220, 214, 200), false);
    let mut y = c.1 + 8;
    lab(&mut w, "Equipment", y + 14);
    let mut x = c.0 + 96;
    for nm in ["A_InvHead", "A_InvChest", "A_InvArms", "A_InvPrimary", "A_InvSecondary", "A_InvRange", "A_InvRing", "A_InvFeet"] {
        let p = piece(b, nm, 0);
        stretch(&mut w, &p, x, y, x + 40, y + 40);
        x += 46;
    }
    y += 50;
    lab(&mut w, "Bag slots", y + 14);
    let slot = piece(b, "A_RecessedBox", 0);
    for i in 0..8 {
        let x = c.0 + 96 + i * 46;
        stretch(&mut w, &slot, x, y, x + 40, y + 40);
    }
    y += 50;
    lab(&mut w, "Hotbuttons", y + 6);
    text(&mut w, "empty, hover, off", c.0 as f32 + 10.0, y as f32 + 20.0, 9.0, (160, 156, 146), false);
    let mut x = c.0 + 96;
    for nm in ["A_HotButton1Normal", "A_HotButton2Normal", "A_HotButton3Flyby", "A_HotButton4Normal", "A_HotButton5Disabled"] {
        if let Some(p) = piece(b, nm, 0) {
            ops::over_at(&mut w, &p, x, y);
            x += p.width() as i64 + 6;
        }
    }
    y += 52;
    lab(&mut w, "Spell gems", y + 10);
    let mut x = c.0 + 96;
    for nm in ["A_SpellGemBackground", "A_SpellGemHolder", "A_SpellGemBackground"] {
        if let Some(p) = piece(b, nm, 0) {
            ops::over_at(&mut w, &p, x, y);
            x += p.width() as i64 + 8;
        }
    }
    ops::over_at(&mut im, &w, 16, 16);
    im
}

/// Window art and text: what "Everything else" and "Text colors" change.
pub fn art_scene(b: &mut Builder) -> RgbaImage {
    let (sw, sh) = (560u32, 300u32);
    let mut im = ops::vgrad(sw, sh, (46, 58, 52), (20, 26, 24), 255);
    let (mut w, c) = window(b, "WDT_Rounded", 528, 268, true, "Window art & text");
    let (x0, x1) = (c.0 + 12, c.2 - 12);
    let lab = |w: &mut RgbaImage, s: &str, x: i64, y: i64| text(w, s, x as f32, y as f32, 11.0, (220, 214, 200), false);
    let mut y = c.1 + 10;
    // text colors
    let l = &b.recipe.look;
    let (tab, check, hover) = if l.text == "neon" {
        let r = b.remap.clone();
        (r.remap_rgb((255, 150, 236), true), r.remap_rgb(crate::features::neon_ui::CHECK_TEXT, true), r.remap_rgb(crate::features::neon_ui::HOVER_TEXT, true))
    } else {
        ((255, 255, 0), (255, 255, 255), (255, 255, 255))
    };
    lab(&mut w, "Text:", x0, y);
    text(&mut w, "Selected tab", x0 as f32 + 60.0, y as f32, 12.0, tab, true);
    text(&mut w, "Ticked option", x0 as f32 + 170.0, y as f32, 12.0, check, false);
    text(&mut w, "Hover text", x0 as f32 + 290.0, y as f32, 12.0, hover, false);
    text(&mut w, "Normal text", x0 as f32 + 390.0, y as f32, 12.0, (230, 226, 240), false);
    y += 26;
    // divider
    let (dl, dm, dr) = (piece(b, "A_DividerLeft", 0), piece(b, "A_DividerMiddle", 0), piece(b, "A_DividerRight", 0));
    let dh = dim(&dm).1.max(2);
    at(&mut w, &dl, x0, y);
    stretch(&mut w, &dm, x0 + dim(&dl).0, y, x1 - dim(&dr).0, y + dh);
    at(&mut w, &dr, x1 - dim(&dr).0, y);
    y += dh + 12;
    // slider
    lab(&mut w, "Slider", x0, y + 2);
    let (sl, sb, sr) = (piece(b, "A_SliderEndCapLeft", 0), piece(b, "A_SliderBackground", 0), piece(b, "A_SliderEndCapRight", 0));
    let shh = dim(&sb).1.max(dim(&sl).1).max(4);
    at(&mut w, &sl, x0 + 90, y);
    stretch(&mut w, &sb, x0 + 90 + dim(&sl).0, y, x0 + 330 - dim(&sr).0, y + dim(&sb).1);
    at(&mut w, &sr, x0 + 330 - dim(&sr).0, y);
    let th = piece(b, "A_SliderThumbNormal", 0);
    at(&mut w, &th, x0 + 200, y + shh / 2 - dim(&th).1 / 2);
    y += shh.max(dim(&th).1) + 14;
    // gauge frame
    lab(&mut w, "Bar frame", x0, y + 2);
    let (gl, gb, gr) = (piece(b, "A_GaugeEndCapLeft", 0), piece(b, "A_GaugeBackground", 0), piece(b, "A_GaugeEndCapRight", 0));
    let gh = dim(&gb).1.max(4);
    at(&mut w, &gl, x0 + 90, y);
    stretch(&mut w, &gb, x0 + 90 + dim(&gl).0, y, x0 + 330 - dim(&gr).0, y + gh);
    at(&mut w, &gr, x0 + 330 - dim(&gr).0, y);
    y += gh + 14;
    // checkboxes and buttons
    lab(&mut w, "Checkboxes", x0, y + 2);
    let mut x = x0 + 90;
    for (nm, t) in [("A_CheckBoxNormal", "Off"), ("A_CheckBoxPressed", "On")] {
        if let Some(p) = piece(b, nm, 0) {
            ops::over_at(&mut w, &p, x, y);
            text(&mut w, t, (x + p.width() as i64 + 4) as f32, y as f32, 11.0, if t == "On" { check } else { (230, 226, 240) }, false);
            x += p.width() as i64 + 40;
        }
    }
    y += 26;
    lab(&mut w, "Buttons", x0, y + 6);
    for (i, (anim, l)) in [("A_BtnNormal", "Normal"), ("A_BtnFlyby", "Hover"), ("A_BtnPressed", "Pressed")].iter().enumerate() {
        let bt = button(b, anim, 90, 24, l);
        ops::over_at(&mut w, &bt, x0 + 90 + i as i64 * 98, y);
    }
    ops::over_at(&mut im, &w, 16, 16);
    im
}

/// The spellbook: the book art put back together from its four textures,
/// with sample spells in the rings.
pub fn spellbook_scene(b: &mut Builder) -> RgbaImage {
    if b.recipe.spellbook.style == "og" {
        return og_book_scene(b);
    }
    let (sw, sh) = (429u32, 400u32);
    let mut im = ops::vgrad(sw, sh, (46, 58, 52), (20, 26, 24), 255);
    let (mut w, c) = window(b, "WDT_Rounded", 397 + 10, 348 + 21 + 8, true, "Spellbook");
    let styled = b.recipe.spellbook.style != "stock";
    if styled {
        let mut book = RgbaImage::new(512, 363);
        for (f, cx, cy, ww, hh, tx, ty) in [
            ("default_spellbook01.tga", 0, 0, 256, 256, 0, 0),
            ("default_spellbook02.tga", 256, 0, 256, 256, 0, 0),
            ("default_spellbook03.tga", 0, 256, 256, 107, 0, 1),
            ("default_spellbook04.tga", 256, 256, 255, 107, 1, 1),
        ] {
            if let Some(t) = b.fs.texture(f) {
                let p = ops::crop(&t.img, tx, ty, ww, hh);
                ops::blit(&mut book, &p, cx, cy);
            }
        }
        let vis = ops::crop(&book, 0, 0, 397, 348);
        ops::over_at(&mut w, &vis, c.0, c.1);
    }
    // sample spells where the spell buttons and names sit
    let rects = b.fs.xml("EQUI_SpellBookWnd.xml").map(|x| crate::features::spellbook::layout_of(&x.t)).unwrap_or_default();
    let names = [
        "Minor Healing",
        "Flame Lick",
        "Gate",
        "Root",
        "Spirit of Wolf",
        "Shielding",
        "Lull",
        "Invisibility",
        "Bind Affinity",
        "Levitate",
        "Fear",
        "Snare",
        "Clarity",
        "Sense Heading",
        "Courage",
        "Strengthen",
    ];
    let tints: [Rgb; 6] = [(200, 60, 50), (60, 120, 220), (90, 180, 80), (200, 160, 50), (150, 80, 200), (60, 180, 180)];
    let text_c =
        b.fs.xml("EQUI_SpellBookWnd.xml")
            .ok()
            .and_then(|x| {
                let body = x.body("SBW_SpellName0")?;
                let r = regex::Regex::new(r"<R>(\d+)</R>\s*<G>(\d+)</G>\s*<B>(\d+)</B>").unwrap();
                let c = r.captures(&body)?;
                Some((c[1].parse().ok()?, c[2].parse().ok()?, c[3].parse().ok()?))
            })
            .unwrap_or((240, 240, 240));
    let mut i = 0;
    for (name, &(x, y, ww, hh)) in &rects {
        let Some(n) = name.strip_prefix("SBW_Spell").and_then(|v| v.parse::<usize>().ok()) else { continue };
        // the game's own book shows its empty slots (the slot art from your look)
        if !styled {
            if let Some(slot) = piece(b, "A_RecessedBox", 0) {
                let slot = ops::resize(&slot, ww as u32, hh as u32);
                ops::over_at(&mut w, &slot, c.0 + x, c.1 + y);
            }
        }
        if n % 3 == 2 {
            continue; // leave a few empty, as in a real book
        }
        let col = tints[n % tints.len()];
        let icon = RgbaImage::from_fn(ww as u32, hh as u32, |px, py| {
            let t = (px + py) as f32 / (ww + hh) as f32;
            let f = 1.15 - 0.6 * t;
            image::Rgba([(col.0 as f32 * f).min(255.0) as u8, (col.1 as f32 * f).min(255.0) as u8, (col.2 as f32 * f).min(255.0) as u8, 255])
        });
        ops::over_at(&mut w, &icon, c.0 + x, c.1 + y);
        if let Some(&(nx, ny, _, _)) = rects.get(&format!("SBW_SpellName{n}")) {
            text(&mut w, names[i % names.len()], (c.0 + nx + 2) as f32, (c.1 + ny + 1) as f32, 11.0, text_c, false);
        }
        i += 1;
    }
    if !styled {
        text(&mut w, "Game's own spellbook, in your theme colors", (c.0 + 70) as f32, (c.1 + 320) as f32, 12.0, (220, 214, 200), false);
    }
    ops::over_at(&mut im, &w, 11, 11);
    im
}

/// The OG spellbook: the game's painted book as the whole window, with the
/// look's slots, page arrows, gauges and checkbox under it.
fn og_book_scene(b: &mut Builder) -> RgbaImage {
    use crate::features::spellbook::{OG_H, OG_INK, OG_PIECES, OG_W};
    let pad = 11i64;
    let mut im = ops::vgrad((OG_W + 2 * pad) as u32, (OG_H + 2 * pad) as u32, (46, 58, 52), (20, 26, 24), 255);
    let mut w = RgbaImage::new(OG_W as u32, OG_H as u32);
    for (i, (_, x, y, ww, hh)) in OG_PIECES.iter().enumerate() {
        if let Some(p) = piece(b, &format!("Default_SpellBook{}", i + 1), 0) {
            ops::over_at(&mut w, &ops::resize(&p, *ww as u32, *hh as u32), *x, *y);
        }
    }
    let rects = b.fs.xml("EQUI_SpellBookWnd.xml").map(|x| crate::features::spellbook::layout_of(&x.t)).unwrap_or_default();
    let names = [
        "Minor Healing",
        "Flame Lick",
        "Gate",
        "Root",
        "Spirit of Wolf",
        "Shielding",
        "Lull",
        "Invisibility",
        "Bind Affinity",
        "Levitate",
        "Fear",
        "Snare",
        "Clarity",
        "Sense Heading",
        "Courage",
        "Strengthen",
    ];
    let tints: [Rgb; 6] = [(200, 60, 50), (60, 120, 220), (90, 180, 80), (200, 160, 50), (150, 80, 200), (60, 180, 180)];
    let slot = piece(b, "A_RecessedBox", 0);
    let mut i = 0;
    for (name, &(x, y, ww, hh)) in &rects {
        let Some(n) = name.strip_prefix("SBW_Spell").and_then(|v| v.parse::<usize>().ok()) else { continue };
        if let Some(s) = &slot {
            ops::over_at(&mut w, &ops::resize(s, ww as u32, hh as u32), x, y);
        }
        if n % 3 == 2 {
            continue; // a few empty slots, as in a real book
        }
        let col = tints[n % tints.len()];
        let (iw, ih) = ((ww - 4).max(1) as u32, (hh - 4).max(1) as u32);
        let icon = RgbaImage::from_fn(iw, ih, |px, py| {
            let f = 1.15 - 0.6 * (px + py) as f32 / (iw + ih) as f32;
            image::Rgba([(col.0 as f32 * f).min(255.0) as u8, (col.1 as f32 * f).min(255.0) as u8, (col.2 as f32 * f).min(255.0) as u8, 255])
        });
        ops::over_at(&mut w, &icon, x + 2, y + 2);
        if let Some(&(nx, ny, nw, _)) = rects.get(&format!("SBW_SpellName{n}")) {
            let nm = names[i % names.len()];
            let tw = text_width(nm, 11.0, false);
            text(&mut w, nm, nx as f32 + (nw as f32 - tw) / 2.0, (ny + 1) as f32, 11.0, OG_INK, false);
        }
        i += 1;
    }
    for (k, num) in [("SBW_LeftPageNum", "12"), ("SBW_RightPageNum", "13")] {
        if let Some(&(x, y, ww, _)) = rects.get(k) {
            let tw = text_width(num, 11.0, false);
            text(&mut w, num, x as f32 + (ww as f32 - tw) / 2.0, (y + 1) as f32, 11.0, OG_INK, false);
        }
    }
    // the controls under the book
    for (k, anim) in
        [("SBW_PageDown_Button", "EQLF_OGArrowLeftNormal"), ("SBW_PageUp_Button", "EQLF_OGArrowRightNormal"), ("SBW_ActionsButton", "A_EQActionsBtnNormal")]
    {
        if let (Some(&(x, y, ww, hh)), Some(p)) = (rects.get(k), piece(b, anim, 0)) {
            ops::over_at(&mut w, &ops::resize(&p, ww as u32, hh as u32), x, y);
        }
    }
    let gauge = piece(b, "A_GaugeBackground", 0);
    for (&(gx, gy), label) in crate::features::spellbook::OG_GAUGES.iter().zip(["Memorization", "Scribing"]) {
        if let Some(g) = &gauge {
            ops::over_at(&mut w, &ops::resize(g, 124, 8), gx, gy + 6);
        }
        text(&mut w, label, (gx + 2) as f32, (gy - 2) as f32, 10.0, OG_INK, false);
    }
    if let Some(&(x, y, _, hh)) = rects.get("SBW_ActionsToggle") {
        if let Some(c) = piece(b, "A_CheckBoxNormal_Double", 0) {
            ops::over_at(&mut w, &c, x, y + (hh - c.height() as i64) / 2);
        }
        text(&mut w, "Always Open", (x + 20) as f32, (y + 3) as f32, 11.0, OG_INK, false);
        text(&mut w, "to Actions", (x + 20) as f32, (y + 17) as f32, 11.0, OG_INK, false);
    }
    ops::over_at(&mut im, &w, pad, pad);
    im
}

/// Experimental window looks: one small window per group, each with its own
/// background (groups without a look show the shared background).
pub fn windows_scene(b: &mut Builder) -> RgbaImage {
    use crate::features::window_looks as WL;
    let (cols, cw, ch) = (3i64, 176i64, 112i64);
    let rows = (WL::GROUPS.len() as i64 + cols - 1) / cols;
    let (sw, sh) = ((cols * (cw + 10) + 10) as u32, (rows * (ch + 10) + 10) as u32);
    let mut im = ops::vgrad(sw, sh, (46, 58, 52), (20, 26, 24), 255);
    let looks = b.recipe.windows.clone();
    for (i, (gid, label, _, _)) in WL::GROUPS.iter().enumerate() {
        let (mut w, c) = window(b, "WDT_Rounded", cw as u32, ch as u32, true, label);
        if let Some(look) = looks.get(*gid) {
            let bg = WL::paint(look, 0);
            let mut inner = RgbaImage::new((c.2 - c.0).max(1) as u32, (c.3 - c.1).max(1) as u32);
            let (iw, ih) = (inner.width() as i64, inner.height() as i64);
            tile(&mut inner, &bg, 0, 0, iw, ih);
            ops::blit(&mut w, &inner, c.0, c.1);
        } else {
            text(&mut w, "Shared background", (c.0 + 8) as f32, (c.1 + 8) as f32, 11.0, (200, 196, 186), false);
        }
        let (x, y) = (10 + (i as i64 % cols) * (cw + 10), 10 + (i as i64 / cols) * (ch + 10));
        ops::over_at(&mut im, &w, x, y);
    }
    im
}

/// PNG of a close-up: "icons", "slots", "art", "spellbook" or "windows".
const BACK: (Rgb, Rgb) = ((46, 58, 52), (20, 26, 24));

/// Windows on the dim "game world", stacked down the panel 12 px apart. A
/// missing window becomes a short note instead.
fn backdrop(parts: Vec<Result<RgbaImage, &str>>) -> RgbaImage {
    let imgs: Vec<RgbaImage> = parts
        .into_iter()
        .map(|p| {
            p.unwrap_or_else(|note| {
                let mut im = RgbaImage::new(text_width(note, 12.0, false) as u32 + 4, 18);
                text(&mut im, note, 2.0, 2.0, 12.0, (214, 206, 190), false);
                im
            })
        })
        .collect();
    let w = imgs.iter().map(|i| i.width()).max().unwrap_or(100) + 24;
    let h = imgs.iter().map(|i| i.height() + 12).sum::<u32>() + 12;
    let mut im = ops::vgrad(w, h, BACK.0, BACK.1, 255);
    let mut y = 12i64;
    for i in imgs {
        ops::over_at(&mut im, &i, 12, y);
        y += i.height() as i64 + 12;
    }
    im
}

fn built<'a>(b: &mut Builder, file: &str, screen: &str, pages: &[(&str, &str)], missing: &'a str) -> Result<RgbaImage, &'a str> {
    crate::screens::draw(b, file, screen, pages).ok_or(missing)
}

/// The player window as built: layout, stats, bars and attack indicator.
pub fn player_scene(b: &mut Builder) -> RgbaImage {
    backdrop(vec![built(b, "EQUI_PlayerWindow.xml", "PlayerWindow", &[], "No player window in your game files.")])
}

/// The target window, with the target of target window under it.
pub fn target_scene(b: &mut Builder) -> RgbaImage {
    let mut parts = vec![built(b, "EQUI_TargetWindow.xml", "TargetWindow", &[], "No target window in your game files.")];
    if let Some(t) = crate::screens::draw(b, "EQUI_TargetOfTargetWindow.xml", "TargetOfTargetWindow", &[]) {
        parts.push(Ok(t));
    }
    backdrop(parts)
}

pub fn pet_scene(b: &mut Builder) -> RgbaImage {
    backdrop(vec![built(b, "EQUI_PetInfoWindow.xml", "PetInfoWindow", &[], "No pet window in your game files.")])
}

pub fn compass_scene(b: &mut Builder) -> RgbaImage {
    backdrop(vec![built(b, "EQUI_CompassWindow.xml", "CompassWindow", &[], "No compass in your game files.")])
}

/// A bag window the way the game fills it in: the skin's slot art in two
/// columns (the game places a bag's slots itself, so the XML has none).
fn bag_window(b: &mut Builder, slots: usize) -> RgbaImage {
    let s = 40i64;
    let rows = slots.div_ceil(2) as i64;
    let (w, h) = (2 * s + 2 + 24, rows * (s + 2) + 24 + 30 + 20);
    let (mut im, c) = window(b, "WDT_Rounded", w as u32, h as u32, true, "Backpack");
    let slot = piece(b, "A_RecessedBox", 0);
    for i in 0..slots as i64 {
        let (x, y) = (c.0 + (c.2 - c.0 - 2 * s - 2) / 2 + (i % 2) * (s + 2), c.1 + 6 + (i / 2) * (s + 2));
        stretch(&mut im, &slot, x, y, x + s, y + s);
    }
    let done = button(b, "A_BtnNormal", 50, 22, "Done");
    ops::over_at(&mut im, &done, (c.0 + c.2 - 50) / 2, c.3 - 28);
    im
}

/// The inventory (on its Bags tab when the bag views are on), a bag window
/// with the game's own inventory, and the bank.
pub fn bags_scene(b: &mut Builder) -> RgbaImage {
    let tabs = b.recipe.bags.mode != "classic" && crate::screens::has(b, "EQUI_InventoryWindow.xml", "EF_InvBagsPage");
    let pages: &[(&str, &str)] = if tabs { &[("IW_Subwindows", "EF_InvBagsPage")] } else { &[] };
    let inv = built(b, "EQUI_InventoryWindow.xml", "InventoryWindow", pages, "No inventory window in your game files.");
    let mut parts = vec![];
    if tabs {
        parts.push(inv);
    } else {
        // the inventory and an open bag side by side
        let n = b.recipe.bags.inventory.first().copied().filter(|n| *n > 0).unwrap_or(10).min(12) as usize;
        let bag = bag_window(b, n);
        match inv {
            Ok(i) => {
                let mut row = RgbaImage::new(i.width() + 12 + bag.width(), i.height().max(bag.height()));
                ops::over_at(&mut row, &i, 0, 0);
                ops::over_at(&mut row, &bag, i.width() as i64 + 12, 0);
                parts.push(Ok(row));
            }
            Err(e) => {
                parts.push(Err(e));
                parts.push(Ok(bag));
            }
        }
    }
    parts.push(built(b, "EQUI_BankWnd.xml", "BankWnd", &[], "No bank window in your game files."));
    backdrop(parts)
}

/// Title bars on windows of a few widths, so the ends and the join with the
/// border show.
pub fn titles_scene(b: &mut Builder) -> RgbaImage {
    let mut parts = vec![];
    for (w, h, t) in [(340u32, 96u32, "Inventory"), (240, 80, "Options"), (150, 64, "Group")] {
        let (mut win, c) = window(b, "WDT_Rounded", w, h, true, t);
        text(&mut win, "Window text", c.0 as f32 + 10.0, c.1 as f32 + 10.0, 12.0, (226, 220, 206), false);
        parts.push(Ok(win));
    }
    backdrop(parts)
}

/// Where the designed layouts put the main windows on a 1920 x 1080 screen.
pub fn layout_scene(b: &mut Builder) -> RgbaImage {
    let (sw, sh, k) = (1920i64, 1080i64, 0.3f32);
    let (w, h) = ((sw as f32 * k) as u32, (sh as f32 * k) as u32);
    let mut im = ops::vgrad(w + 24, h + 48, BACK.0, BACK.1, 255);
    if !b.recipe.hud_layouts {
        text(&mut im, "Designed layouts are off: the game keeps", 12.0, 12.0, 12.0, (226, 220, 206), false);
        text(&mut im, "your own window positions.", 12.0, 30.0, 12.0, (226, 220, 206), false);
        return ops::crop(&im, 0, 0, w + 24, 60);
    }
    text(&mut im, "1080p layout (used with /loadskin Name 0). Faint: opens when used.", 12.0, 8.0, 12.0, (226, 220, 206), false);
    let (ox, oy) = (12i64, 30i64);
    let mut screen = ops::solid(w, h, [12, 16, 15, 255]);
    let names: &[(&str, &str)] = &[
        ("MainChat", "Chat"),
        ("CastSpellWnd", "Spells"),
        ("HotButtonWnd", "Hotbar"),
        ("HotButtonWnd2", "Hotbar 2"),
        ("PlayerWindow", "Player"),
        ("TargetWindow", "Target"),
        ("TargetOfTargetWindow", "ToT"),
        ("CastingWindow", "Casting"),
        ("GroupWindow", "Group"),
        ("ExtendedTargetWnd", "XTarget"),
        ("PetInfoWindow", "Pet"),
        ("CompassWindow", "Compass"),
        ("InventoryWindow", "Inventory"),
    ];
    let main = crate::color::parse_hex(&b.recipe.palette.main).unwrap_or((120, 110, 90));
    let boxes = crate::features::layouts::preview_boxes(b, sw, sh);
    // windows that only open when used (inventory, pet...) drawn first and faint
    let order = names.iter().filter_map(|(sec, label)| boxes.iter().find(|bx| bx.0 == *sec).map(|bx| (bx, *label)));
    const ALWAYS: [&str; 3] = ["PlayerWindow", "TargetWindow", "MainChat"];
    let (mut open, shut): (Vec<_>, Vec<_>) = order.partition(|(bx, _)| bx.5 || ALWAYS.contains(&bx.0.as_str()));
    let mut all = shut;
    all.append(&mut open);
    for ((sec, x, y, bw, bh, shown), label) in all {
        let shown = *shown || ALWAYS.contains(&sec.as_str());
        let (x0, y0) = ((*x as f32 * k) as i64, (*y as f32 * k) as i64);
        let (x1, y1) = (((x + bw) as f32 * k) as i64, ((y + bh) as f32 * k) as i64);
        for yy in y0.max(0)..y1.min(h as i64) {
            for xx in x0.max(0)..x1.min(w as i64) {
                let edge = yy == y0 || yy == y1 - 1 || xx == x0 || xx == x1 - 1;
                let c = match (edge, shown) {
                    (true, true) => [main.0, main.1, main.2, 255],
                    (false, true) => [main.0 / 5 + 20, main.1 / 5 + 20, main.2 / 5 + 20, 255],
                    (true, false) => [main.0 / 3 + 30, main.1 / 3 + 30, main.2 / 3 + 30, 255],
                    (false, false) => [24, 28, 27, 255],
                };
                screen.put_pixel(xx as u32, yy as u32, image::Rgba(c));
            }
        }
        let tw = text_width(label, 10.0, false) as i64;
        if tw < x1 - x0 - 2 {
            let tc = if shown { (232, 228, 218) } else { (150, 150, 146) };
            text(&mut screen, label, ((x0 + x1 - tw) / 2) as f32, ((y0 + y1) / 2 - 6) as f32, 10.0, tc, false);
        }
    }
    ops::over_at(&mut im, &screen, ox, oy);
    im
}

pub fn closeup_png(b: &mut Builder, kind: &str) -> Vec<u8> {
    let img = match kind {
        "overview" => scene(b),
        "player" => player_scene(b),
        "target" => target_scene(b),
        "pet" => pet_scene(b),
        "bags" => bags_scene(b),
        "compass" => compass_scene(b),
        "titles" => titles_scene(b),
        "layout" => layout_scene(b),
        "spellbook" => spellbook_scene(b),
        "windows" => windows_scene(b),
        "slots" => slots_scene(b),
        "spellbar" => crate::features::spellbar::scene(b),
        "buffs" => crate::features::buff_layouts::scene(b),
        "group" => crate::features::group::scene(b),
        "art" => art_scene(b),
        _ => icons_scene(b),
    };
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(img).write_to(&mut out, image::ImageFormat::Png).ok();
    out.into_inner()
}
