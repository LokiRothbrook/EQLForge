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

fn stretch(dst: &mut RgbaImage, img: &Option<RgbaImage>, x0: i64, y0: i64, x1: i64, y1: i64) {
    if let Some(i) = img {
        if x1 > x0 && y1 > y0 {
            let r = image::imageops::resize(i, (x1 - x0) as u32, (y1 - y0) as u32, image::imageops::FilterType::Nearest);
            ops::over_at(dst, &r, x0, y0);
        }
    }
}

fn at(dst: &mut RgbaImage, img: &Option<RgbaImage>, x: i64, y: i64) {
    if let Some(i) = img {
        ops::over_at(dst, i, x, y);
    }
}

fn dim(i: &Option<RgbaImage>) -> (i64, i64) {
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
    let mut im = RgbaImage::new(w, h);
    let (w, h) = (w as i64, h as i64);
    let Some(t) = template(b, tpl) else { return (im, (0, 0, w, h)) };
    let mut p = |k: &str| t.border.get(k).and_then(|n| piece(b, n, 0));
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
    let (sw, sh) = (720u32, 430u32);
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
    let (mut pw, c) = window(b, "WDT_RoundedNoTitle", 240, 92, false, "");
    text(&mut pw, "Xaelin", c.0 as f32 + 6.0, c.1 as f32 + 4.0, 12.0, (240, 236, 250), true);
    for (i, (tint, frac)) in [(hp_t, 0.82), (mana, 0.64), (end, 0.93)].iter().enumerate() {
        let gg = gauge(b, (c.2 - c.0 - 12) as u32, 10, *frac, *tint);
        ops::over_at(&mut pw, &gg, c.0 + 6, c.1 + 24 + i as i64 * 16);
    }
    ops::over_at(&mut im, &pw, 16, 16);

    // target window
    let (mut tw_, c) = window(b, "WDT_RoundedNoTitle", 240, 56, false, "");
    text(&mut tw_, "a restless griffin", c.0 as f32 + 6.0, c.1 as f32 + 4.0, 12.0, (240, 236, 250), true);
    let gg = gauge(b, (c.2 - c.0 - 12) as u32, 10, 0.47, hp_t);
    ops::over_at(&mut tw_, &gg, c.0 + 6, c.1 + 24);
    ops::over_at(&mut im, &tw_, 268, 16);

    // a titled window with buttons, text and a scrollbar
    let (mut ww, c) = window(b, "WDT_Rounded", 330, 250, true, "Options");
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
    ops::over_at(&mut im, &ww, 16, 160);

    // a small inventory-like window with item slots
    let (mut iw, c) = window(b, "WDT_Rounded", 330, 160, true, "Inventory");
    let slot = piece(b, "A_RecessedBox", 0).or_else(|| piece(b, "A_InvSlotBackground", 0));
    for i in 0..10 {
        let x = c.0 + 10 + (i % 5) * 44;
        let y = c.1 + 10 + (i / 5) * 44;
        stretch(&mut iw, &slot, x, y, x + 40, y + 40);
    }
    ops::over_at(&mut im, &iw, 370, 160);
    im
}

/// PNG bytes of the preview scene for a recipe.
pub fn render_png(b: &mut Builder) -> Vec<u8> {
    let img = scene(b);
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(img).write_to(&mut out, image::ImageFormat::Png).ok();
    out.into_inner()
}
