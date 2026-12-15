//! Galaxy spellbook: nebula pages with constellations, arcane rings behind
//! the spell icons, name plates, neon page frames, and neon page arrows.
//! Port of extras.py `galaxy_spellbook` / `neon_page_arrows`.

use crate::build::Builder;
use crate::img::canvas::{col, cola, rrect_ring_mask, Canvas};
use crate::img::ops::{self, smoothstep, Rgb};
use crate::paint::heraldry as H;
use crate::paint::neon as N;
use crate::paint::noise::periodic_noise;
use crate::xml::{cap, mask_comments, rx};
use anyhow::Result;
use image::{GrayImage, Rgba, RgbaImage};
use rand::{Rng, SeedableRng};
use regex::Regex;
use std::collections::BTreeMap;

const SB_W: f32 = 397.0;
const SB_H: u32 = 363;
const SB_VIS_H: f32 = 348.0;
const SB_TEXT: Rgb = (228, 214, 255);
const SB_ICON: i64 = 36;
const SB_NAME_DROP: i64 = 2;
const SB_PAGENUM: Rgb = (255, 150, 236);

/// Button and text rectangles of the spellbook window.
pub fn layout_of(t: &[u8]) -> BTreeMap<String, (i64, i64, i64, i64)> {
    layout(t)
}

fn layout(t: &[u8]) -> BTreeMap<String, (i64, i64, i64, i64)> {
    let m = mask_comments(t);
    let mut out = BTreeMap::new();
    let open = rx(r#"<(StaticText|Button)\s+item\s*=\s*"(SBW_[^"]+)"\s*>"#);
    let loc = Regex::new(r"<X>(-?\d+)</X>\s*<Y>(-?\d+)</Y>").unwrap();
    let sz = Regex::new(r"<CX>(\d+)</CX>\s*<CY>(\d+)</CY>").unwrap();
    let mut pos = 0;
    while let Some(c) = open.captures_at(&m, pos) {
        let g = c.get(0).unwrap();
        let close = format!("</{}>", cap(&c, 1));
        let Some(rel) = crate::xml::find(&m[g.end()..], close.as_bytes()) else { break };
        let body = crate::xml::latin1(&m[g.end()..g.end() + rel]);
        if let (Some(l), Some(s)) = (loc.captures(&body), sz.captures(&body)) {
            out.insert(cap(&c, 2), (l[1].parse().unwrap_or(0), l[2].parse().unwrap_or(0), s[1].parse().unwrap_or(0), s[2].parse().unwrap_or(0)));
        }
        pos = g.end() + rel + close.len();
    }
    out
}

fn glow_layer(c: &mut Canvas, mask: &GrayImage, color: Rgb, r: f32, s: f32) {
    c.composite(&ops::glow(mask, color, r, s));
}

fn canvas_art(rects: &BTreeMap<String, (i64, i64, i64, i64)>) -> RgbaImage {
    let k = 2.0;
    let (w, h) = (512u32, SB_H);
    let (ww, hh) = (w * 2, h * 2);
    let mut rng = rand_pcg::Pcg64::seed_from_u64(404);
    let mut c = Canvas::new(w, h, 2);
    let cover = [0.0, 0.0, (SB_W - 1.0) * k, (SB_VIS_H - 1.0) * k];
    c.rrect(cover, 10.0 * k, Some([10, 5, 20, 255]), None, 1.0);
    let spine = 203.0;
    let pages = [(6.0, 6.0, spine - 3.0, 308.0), (spine + 3.0, 6.0, SB_W - 7.0, 308.0)];
    let neb = periodic_noise(512, 1.8, 77);
    let neb2 = periodic_noise(512, 2.2, 78);
    let mut layer = RgbaImage::new(w, h);
    for &(x0, y0, x1, y1) in &pages {
        for y in y0 as u32..=y1 as u32 {
            for x in x0 as u32..=x1 as u32 {
                let t = (y as f32 - y0) / (y1 - y0).max(1.0);
                let i = (y * 512 + x) as usize;
                let e1 = smoothstep(0.45, 0.85, neb[i]);
                let e2 = smoothstep(0.55, 0.9, neb2[i]);
                let base = [16.0 + 6.0 * t + 34.0 * e1 + 40.0 * e2, 9.0 + 2.0 * t + 12.0 * e1 + 6.0 * e2, 32.0 + 4.0 * t + 60.0 * e1 + 34.0 * e2];
                let dx = (x as f32 - x0).min(x1 - x as f32) / 40.0;
                let dy = (y as f32 - y0).min(y1 - y as f32) / 40.0;
                let vig = dx.min(dy).clamp(0.0, 1.0);
                let f = 0.65 + 0.35 * vig;
                layer.put_pixel(x, y, Rgba([(base[0] * f).min(255.0) as u8, (base[1] * f).min(255.0) as u8, (base[2] * f).min(255.0) as u8, 255]));
            }
        }
    }
    c.composite(&ops::resize(&layer, ww, hh));
    // constellations + stars
    for &(x0, y0, x1, y1) in &pages {
        let pts: Vec<(f32, f32)> = (0..9).map(|_| (rng.gen_range(x0 + 12.0..x1 - 12.0), rng.gen_range(y0 + 12.0..y1 - 12.0))).collect();
        for p in pts.windows(2) {
            if rng.gen::<f32>() < 0.7 {
                c.line(&[(p[0].0 * k, p[0].1 * k), (p[1].0 * k, p[1].1 * k)], [150, 110, 230, 40], k, false);
            }
        }
        for (x, y) in &pts {
            c.ellipse([(x - 1.6) * k, (y - 1.6) * k, (x + 1.6) * k, (y + 1.6) * k], Some([220, 200, 255, 150]), None, 1.0);
        }
        for _ in 0..70 {
            let (x, y) = (rng.gen_range(x0 + 3.0..x1 - 3.0), rng.gen_range(y0 + 3.0..y1 - 3.0));
            let r = [0.5, 0.5, 0.8, 1.1][rng.gen_range(0..4)];
            let a = rng.gen_range(60.0..200.0) as u8;
            let cc = [(226, 210, 255), (255, 180, 240), (180, 210, 255)][rng.gen_range(0..3)];
            c.ellipse([(x - r) * k, (y - r) * k, (x + r) * k, (y + r) * k], Some(cola(cc, a)), None, 1.0);
        }
    }
    let spell = Regex::new(r"^SBW_Spell\d+$").unwrap();
    let sname = Regex::new(r"^SBW_SpellName\d+$").unwrap();
    for (name, &(x, y, w_, h_)) in rects {
        let (x, y, w_, h_) = (x as f32, y as f32, w_ as f32, h_ as f32);
        if spell.is_match(name) {
            let (cx, cy, r) = (x + w_ / 2.0, y + h_ / 2.0, w_.max(h_) * 0.62);
            let mut ring = Canvas::new(ww, hh, 1);
            ring.ellipse([(cx - r) * k, (cy - r) * k, (cx + r) * k, (cy + r) * k], None, Some([255; 4]), (1.5 * k).floor());
            glow_layer(&mut c, &ring.alpha(), N::NEON, 3.0 * k, 0.6);
            c.ellipse([(cx - r) * k, (cy - r) * k, (cx + r) * k, (cy + r) * k], None, Some([150, 90, 240, 150]), k);
            for i in 0..8 {
                let ang = i as f32 * std::f32::consts::FRAC_PI_4;
                let (a1, b1) = (cx + (r + 2.0) * ang.cos(), cy + (r + 2.0) * ang.sin());
                let (a2, b2) = (cx + (r + 5.0) * ang.cos(), cy + (r + 5.0) * ang.sin());
                c.line(&[(a1 * k, b1 * k), (a2 * k, b2 * k)], [200, 150, 255, 120], k, false);
            }
        } else if sname.is_match(name) {
            c.rrect([x * k, (y + 1.0) * k, (x + w_) * k, (y + h_ - 1.0) * k], 4.0 * k, Some([6, 3, 12, 150]), Some([110, 60, 190, 90]), k);
        } else if name == "SBW_LeftPageNum" || name == "SBW_RightPageNum" {
            c.rrect([(x - 2.0) * k, y * k, (x + w_ + 2.0) * k, (y + h_) * k], 5.0 * k, Some([30, 10, 46, 230]), Some(cola(N::HOT, 220)), k);
        }
    }
    for &(x0, y0, x1, y1) in &pages {
        let mut fr = Canvas::new(ww, hh, 1);
        fr.rect([x0 * k, y0 * k, x1 * k, y1 * k], None, Some([255; 4]), k);
        glow_layer(&mut c, &fr.alpha(), N::NEON, 3.0 * k, 0.9);
        c.rect([x0 * k, y0 * k, x1 * k, y1 * k], None, Some([168, 100, 255, 255]), k);
        for (cx, cy, sx, sy) in [(x0, y0, 1.0, 1.0), (x1, y0, -1.0, 1.0), (x0, y1, 1.0, -1.0), (x1, y1, -1.0, -1.0)] {
            let l = 16.0;
            c.line(&[(cx * k, (cy + sy * 3.0) * k), ((cx + sx * l) * k, (cy + sy * 3.0) * k)], cola(N::HOT, 230), k, false);
            c.line(&[((cx + sx * 3.0) * k, cy * k), ((cx + sx * 3.0) * k, (cy + sy * l) * k)], cola(N::HOT, 230), k, false);
            let dd = 5.0;
            let poly = [
                ((cx + sx * 9.0) * k, (cy + sy * (9.0 - dd)) * k),
                ((cx + sx * (9.0 + dd)) * k, (cy + sy * 9.0) * k),
                ((cx + sx * 9.0) * k, (cy + sy * (9.0 + dd)) * k),
                ((cx + sx * (9.0 - dd)) * k, (cy + sy * 9.0) * k),
            ];
            c.polygon(&poly, None, Some([220, 170, 255, 220]), 1.0);
        }
    }
    let mut sp = Canvas::new(ww, hh, 1);
    sp.line(&[(spine * k, 4.0 * k), (spine * k, 310.0 * k)], [255; 4], 2.0 * k, false);
    glow_layer(&mut c, &sp.alpha(), N::HOT, 4.0 * k, 1.0);
    c.line(&[(spine * k, 4.0 * k), (spine * k, 310.0 * k)], [255, 170, 240, 255], k, false);
    c.rrect([4.0 * k, 313.0 * k, (SB_W - 5.0) * k, (SB_VIS_H - 4.0) * k], 6.0 * k, Some([16, 7, 30, 255]), Some([110, 56, 200, 255]), k);
    c.line(&[(14.0 * k, 314.0 * k), ((SB_W - 15.0) * k, 314.0 * k)], [168, 85, 255, 160], k, false);
    let edge = rrect_ring_mask(ww, hh, cover, 10.0 * k, 2.0 * k);
    glow_layer(&mut c, &edge, N::NEON, 3.0 * k, 0.8);
    c.rrect(cover, 10.0 * k, None, Some([150, 72, 250, 255]), k);
    c.finish()
}

pub fn galaxy(b: &mut Builder) -> Result<()> {
    if b.recipe.spellbook.style != "galaxy" {
        return Ok(());
    }
    let rects = book_rects(b)?;
    let mut art = canvas_art(&rects);
    b.remap.grey_background(&mut art);
    let n = apply_book(b, &rects, &art, SB_TEXT, SB_PAGENUM, true)?;
    b.say(format!("galaxy spellbook ({n} labels)"));
    Ok(())
}

/// Grimoire spellbook from the Heraldry, Reliquary and Mythos skins: the
/// fantasy material as the cover, dark vellum pages with the class sigil
/// watermarked, metal rings behind the spells. Exact colors (not remapped).
pub fn grimoire(b: &mut Builder) -> Result<()> {
    let rects = book_rects(b)?;
    let tr = crate::features::heraldry::trim(b);
    let sigil = b.recipe.spellbook_sigil();
    let art = grimoire_art(&rects, &tr, &sigil);
    let n = apply_book(b, &rects, &art, GRIMOIRE_TEXT, H::lift(tr.gem, 0.45).map(|v| v as u8).into(), false)?;
    b.say(format!("grimoire spellbook: {sigil} sigil ({n} labels)"));
    Ok(())
}

pub fn book_rects(b: &mut Builder) -> Result<BTreeMap<String, (i64, i64, i64, i64)>> {
    let x = b.fs.xml("EQUI_SpellBookWnd.xml")?;
    Ok(layout(&x.t))
}

/// Put a 512 x SB_H book canvas into the spellbook textures, resize the
/// spell buttons to sit in the rings and recolor the page text.
fn apply_book(b: &mut Builder, rects: &BTreeMap<String, (i64, i64, i64, i64)>, art: &RgbaImage, text: Rgb, pagenum: Rgb, themed: bool) -> Result<usize> {
    let spell = Regex::new(r"^SBW_Spell\d+$").unwrap();
    let sname = Regex::new(r"^SBW_SpellName\d+$").unwrap();
    {
        let x = b.fs.xml("EQUI_SpellBookWnd.xml")?;
        for (name, &(lx, ly, w, _h)) in rects {
            if spell.is_match(name) && w > SB_ICON {
                let off = (w - SB_ICON) / 2;
                x.set_loc(name, lx + off, ly + off);
                x.set_size(name, SB_ICON, SB_ICON);
                set_compound(x, name, "DecalOffset", "X", "Y", 2, 2);
                set_compound(x, name, "DecalSize", "CX", "CY", SB_ICON - 4, SB_ICON - 4);
            } else if sname.is_match(name) {
                x.set_loc(name, lx, ly + SB_NAME_DROP);
            }
        }
    }
    let pieces = [
        ("default_spellbook01.tga", 0, 0, 256, 256, 0, 0),
        ("default_spellbook02.tga", 256, 0, 256, 256, 0, 0),
        ("default_spellbook03.tga", 0, 256, 256, 107, 0, 1),
        ("default_spellbook04.tga", 256, 256, 255, 107, 1, 1),
    ];
    for (f, cx, cy, w, h, tx, ty) in pieces {
        b.in_part(if themed { "chrome" } else { "exact" }, |b| b.tag_texture(f));
        let Some(t) = b.fs.texture(f) else { continue };
        let (tw, th) = t.img.dimensions();
        let mut a = RgbaImage::new(tw, th);
        let piece = ops::crop(art, cx, cy, w, h);
        ops::blit(&mut a, &piece, tx, ty);
        t.img = a;
        t.touch();
    }
    // the modern skin ships the book art switched off (TextureInfo 0x0)
    let mut sizes = vec![];
    for f in ["default_spellbook01.tga", "default_spellbook02.tga", "default_spellbook03.tga", "default_spellbook04.tga", "default_spellbook05.tga"] {
        if let Some(t) = b.fs.texture(f) {
            sizes.push((f, t.img.width(), t.img.height()));
        }
    }
    {
        let x = b.fs.xml("EQUI_SpellBookWnd.xml")?;
        for (f, w, h) in sizes {
            let pat = format!(r#"(<TextureInfo item="{}">\s*<Size>\s*<CX>)\d+(</CX>\s*<CY>)\d+(</CY>)"#, regex::escape(f));
            x.replace_all(&pat, |c| Some(format!("{}{w}{}{h}{}", cap(c, 1), cap(c, 2), cap(c, 3))));
        }
    }
    // readable text on the dark pages, every layout variant
    let mut n = 0;
    let files: Vec<String> = b.fs.xml_names().into_iter().filter(|f| Regex::new(r"(?i)^EQUI_SpellBookWnd\d*\.xml$").unwrap().is_match(f)).collect();
    let item_re = rx(r#"<StaticText\s+item\s*=\s*"(SBW_(?:SpellName\d+|LeftPageNum|RightPageNum))""#);
    let tc_re = Regex::new(r"(?s)<TextColor>.*?</TextColor>").unwrap();
    for f in files {
        let x = b.fs.xml(&f)?;
        let m = mask_comments(&x.t);
        let items: Vec<String> = item_re.captures_iter(&m).map(|c| cap(&c, 1)).collect();
        let nl = x.nl;
        for item in items {
            let c = if item.contains("PageNum") { pagenum } else { text };
            let tc = format!("<TextColor>{nl}\t\t\t<R>{}</R>{nl}\t\t\t<G>{}</G>{nl}\t\t\t<B>{}</B>{nl}\t\t</TextColor>", c.0, c.1, c.2);
            let Some(body) = x.body(&item) else { continue };
            let nb =
                if body.contains("<TextColor>") { tc_re.replace(&body, tc.as_str()).to_string() } else { format!("{}{nl}\t\t{tc}{nl}\t", body.trim_end()) };
            x.put_body(&item, &nb);
            n += 1;
        }
    }
    Ok(n)
}

// ------------------------------------------------------------ grimoire

const GRIMOIRE_TEXT: Rgb = (238, 228, 206);

fn c4(c: H::C3, a: u8) -> [u8; 4] {
    [c[0].round().clamp(0.0, 255.0) as u8, c[1].round().clamp(0.0, 255.0) as u8, c[2].round().clamp(0.0, 255.0) as u8, a]
}

/// The grimoire canvas (512 x SB_H). Port of Heraldry `paint_grimoire`.
pub fn grimoire_art(rects: &BTreeMap<String, (i64, i64, i64, i64)>, tr: &H::Trim, sigil: &str) -> RgbaImage {
    let k = 2.0f32;
    let (w, h) = (512u32, SB_H);
    let (ww, hh) = (w * 2, h * 2);
    let m = &tr.metal;
    let mut c = Canvas::new(w, h, 2);
    // cover: the material, darkened, in the book's rounded outline
    let mut cover = tr.patch(300, 600, w, h, 0.55);
    let cm = crate::img::canvas::rrect_mask(w, h, [0.0, 0.0, SB_W - 1.0, SB_VIS_H - 1.0], 9.0);
    for (p, q) in cover.pixels_mut().zip(cm.pixels()) {
        p[3] = q[0];
    }
    c.composite(&ops::resize(&cover, ww, hh));
    // vellum: warm dark parchment tinted by the material
    let full = tr.patch(300, 600, 128, 128, 1.0);
    let n = full.pixels().len() as f32;
    let mat: [f32; 3] = [0, 1, 2].map(|i| full.pixels().map(|p| p[i] as f32).sum::<f32>() / n);
    let base: [f32; 3] = [0, 1, 2].map(|i| [44.0, 36.0, 28.0][i] * 0.7 + mat[i] * 0.3);
    let spine = 203.0;
    let pages = [(6.0, 6.0, spine - 3.0, 308.0), (spine + 3.0, 6.0, SB_W - 7.0, 308.0)];
    let stain = periodic_noise(512, 2.0, 77);
    let fib = periodic_noise(512, 3.0, 78);
    let mut vel = RgbaImage::new(w, h);
    for (pi, &(x0, y0, x1, y1)) in pages.iter().enumerate() {
        for y in y0 as u32..=y1 as u32 {
            for x in x0 as u32..=x1 as u32 {
                let (xf, yf) = (x as f32, y as f32);
                let i = (y * 512 + x) as usize;
                let vig = ((xf - x0).min(x1 - xf) / 30.0).min((yf - y0).min(y1 - yf) / 30.0).clamp(0.0, 1.0);
                let gut = (if pi == 1 { (xf - x0) / 26.0 } else { (x1 - xf) / 26.0 }).clamp(0.0, 1.0);
                let f = (0.85 + 0.3 * stain[i]) * (0.94 + 0.08 * fib[i]) * (0.55 + 0.45 * vig) * (0.6 + 0.4 * gut);
                vel.put_pixel(x, y, Rgba([(base[0] * f).min(255.0) as u8, (base[1] * f).min(255.0) as u8, (base[2] * f).min(255.0) as u8, 255]));
            }
        }
    }
    c.composite(&ops::resize(&vel, ww, hh));
    // the class sigil watermarked on each page
    for &(x0, y0, x1, y1) in &pages {
        let s = ((x1 - x0).min(y1 - y0) * 0.62) as u32;
        let sk = s * 2;
        let mask = crate::paint::sigils::sigil_mask(sigil, sk);
        let tint = H::lift(m[1], 0.1);
        let lay = RgbaImage::from_fn(sk, sk, |x, y| Rgba(c4(tint, (mask[(y * sk + x) as usize] * 34.0) as u8)));
        let mut full = RgbaImage::new(ww, hh);
        ops::blit(&mut full, &lay, ((x0 + x1 - s as f32) / 2.0 * k) as i64, ((y0 + y1 - s as f32) / 2.0 * k) as i64);
        c.composite(&full);
    }
    let ink = c4(m[1], 150);
    let inkf = c4(m[2], 90);
    let spell = Regex::new(r"^SBW_Spell\d+$").unwrap();
    let sname = Regex::new(r"^SBW_SpellName\d+$").unwrap();
    for (name, &(x, y, w_, h_)) in rects {
        let (x, y, w_, h_) = (x as f32, y as f32, w_ as f32, h_ as f32);
        if spell.is_match(name) {
            let (cx, cy, r) = (x + w_ / 2.0, y + h_ / 2.0, w_.max(h_) * 0.62);
            c.ellipse([(cx - r) * k, (cy - r) * k, (cx + r) * k, (cy + r) * k], None, Some(ink), (1.6 * k).floor());
            c.ellipse([(cx - r + 2.5) * k, (cy - r + 2.5) * k, (cx + r - 2.5) * k, (cy + r - 2.5) * k], None, Some(inkf), k);
            for i in 0..12 {
                let ang = i as f32 * std::f32::consts::PI / 6.0;
                let (l1, l2) = if i % 3 == 0 { (r + 1.5, r + 4.5) } else { (r + 1.5, r + 3.0) };
                c.line(&[((cx + l1 * ang.cos()) * k, (cy + l1 * ang.sin()) * k), ((cx + l2 * ang.cos()) * k, (cy + l2 * ang.sin()) * k)], ink, k, false);
            }
        } else if sname.is_match(name) {
            c.rrect([x * k, (y + 1.0) * k, (x + w_) * k, (y + h_ - 1.0) * k], 3.0 * k, Some([10, 8, 6, 120]), Some(c4(m[1], 70)), k);
        } else if name == "SBW_LeftPageNum" || name == "SBW_RightPageNum" {
            c.rrect([(x - 2.0) * k, y * k, (x + w_ + 2.0) * k, (y + h_) * k], 5.0 * k, Some([14, 10, 8, 220]), Some(c4(m[2], 220)), k);
        }
    }
    // ink borders, corner flourishes and gems on the pages
    for &(x0, y0, x1, y1) in &pages {
        c.rect([(x0 + 4.0) * k, (y0 + 4.0) * k, (x1 - 4.0) * k, (y1 - 4.0) * k], None, Some(ink), k);
        c.rect([(x0 + 6.0) * k, (y0 + 6.0) * k, (x1 - 6.0) * k, (y1 - 6.0) * k], None, Some(inkf), k);
        for (cx, cy, sx, sy) in
            [(x0 + 4.0, y0 + 4.0, 1.0, 1.0), (x1 - 4.0, y0 + 4.0, -1.0, 1.0), (x0 + 4.0, y1 - 4.0, 1.0, -1.0), (x1 - 4.0, y1 - 4.0, -1.0, -1.0)]
        {
            let pts: Vec<(f32, f32)> = (0..20)
                .map(|i| {
                    let t = i as f32 / 19.0;
                    let a = t * 1.6 * std::f32::consts::PI;
                    let rr = 7.0 * (1.0 - 0.6 * t);
                    ((cx + sx * (8.0 + rr * a.cos())) * k, (cy + sy * (8.0 + rr * a.sin())) * k)
                })
                .collect();
            c.line(&pts, ink, k, false);
            let dd = 3.0;
            let poly = [
                ((cx + sx * 4.0) * k, (cy + sy * (4.0 - dd)) * k),
                ((cx + sx * (4.0 + dd)) * k, (cy + sy * 4.0) * k),
                ((cx + sx * 4.0) * k, (cy + sy * (4.0 + dd)) * k),
                ((cx + sx * (4.0 - dd)) * k, (cy + sy * 4.0) * k),
            ];
            c.polygon(&poly, Some(c4(tr.gem, 200)), None, 1.0);
        }
    }
    // spine: a shadowed fold with a metal binding
    c.line(&[(spine * k, 4.0 * k), (spine * k, 310.0 * k)], [0, 0, 0, 200], 4.0 * k, false);
    c.line(&[(spine * k, 4.0 * k), (spine * k, 310.0 * k)], c4(m[1], 255), k, false);
    for y in (30..300).step_by(60) {
        let y = y as f32;
        c.ellipse([(spine - 3.0) * k, (y - 3.0) * k, (spine + 3.0) * k, (y + 3.0) * k], Some(c4(m[2], 255)), Some(c4(m[0], 255)), 1.0);
    }
    // footer bar and the book's metal edge
    c.rrect([4.0 * k, 313.0 * k, (SB_W - 5.0) * k, (SB_VIS_H - 4.0) * k], 5.0 * k, Some([12, 9, 7, 235]), Some(c4(m[1], 255)), k);
    c.rrect([0.0, 0.0, (SB_W - 1.0) * k, (SB_VIS_H - 1.0) * k], 9.0 * k, None, Some(c4(m[2], 255)), 2.0 * k);
    let mut out = c.finish();
    // metal corner guards
    let g = 22u32;
    let face = tr.patch(0, 0, g, g, 0.6);
    let guard = H::bezel_plate(g, g, H::St::Normal, 4.0, g as f32 / 2.0, &face, tr);
    let (bw, bh) = (SB_W as u32, SB_VIS_H as u32);
    for (gx, gy, fx, fy) in [(0, 0, false, false), (bw - g, 0, true, false), (0, bh - g, false, true), (bw - g, bh - g, true, true)] {
        let mut gm = guard.clone();
        for (x, y, p) in gm.enumerate_pixels_mut() {
            let xx = if fx { g - 1 - x } else { x } as f32;
            let yy = if fy { g - 1 - y } else { y } as f32;
            if xx + yy >= g as f32 * 0.75 {
                p[3] = 0;
            }
        }
        ops::over_at(&mut out, &gm, gx as i64, gy as i64);
    }
    out
}

fn set_compound(x: &mut crate::xml::XFile, item: &str, tag: &str, a: &str, bb: &str, va: i64, vb: i64) {
    let nl = x.nl;
    let new = format!("<{tag}>{nl}\t\t\t<{a}>{va}</{a}>{nl}\t\t\t<{bb}>{vb}</{bb}>{nl}\t\t</{tag}>");
    let Some(body) = x.body(item) else { return };
    let r = Regex::new(&format!(r"(?s)<{tag}>.*?</{tag}>")).unwrap();
    let nb = if r.is_match(&body) { r.replacen(&body, 1, new.as_str()).to_string() } else { format!("{}{nl}\t\t{new}{nl}\t", body.trim_end()) };
    x.put_body(item, &nb);
}

fn page_arrow(w: u32, h: u32, left: bool, st: &str) -> RgbaImage {
    let (fill, border, colr, gl): (Rgb, Rgb, Rgb, f32) = match st {
        "flyby" => ((46, 20, 84), N::NEON_LT, N::WHITE, 1.3),
        "pressed" => ((110, 28, 160), N::HOT, N::WHITE, 1.1),
        "disabled" => ((14, 10, 20), (60, 48, 78), (72, 60, 92), 0.0),
        _ => ((22, 10, 40), N::NEON, N::NEON_LT, 0.9),
    };
    let k = 4.0;
    let (ww, hh) = (w * 4, h * 4);
    let mut c = Canvas::new(w, h, 4);
    let bx = [k, k, ww as f32 - k - 1.0, hh as f32 - k - 1.0];
    if gl > 0.0 {
        let ring = rrect_ring_mask(ww, hh, bx, 3.0 * k, 2.0 * k);
        c.composite(&ops::glow(&ring, border, 1.6 * k, gl));
    }
    c.rrect(bx, 3.0 * k, Some(col(fill)), Some(col(border)), (1.6f32 * k).floor());
    let (cx, cy, sz) = (ww as f32 / 2.0, hh as f32 / 2.0, ww as f32 * 0.26);
    let pts = if left {
        [(cx + sz * 0.55, cy - sz * 1.3), (cx - sz * 0.65, cy), (cx + sz * 0.55, cy + sz * 1.3)]
    } else {
        [(cx - sz * 0.55, cy - sz * 1.3), (cx + sz * 0.65, cy), (cx - sz * 0.55, cy + sz * 1.3)]
    };
    let mut lay = Canvas::new(ww, hh, 1);
    lay.line(&pts, col(colr), (2.2f32 * k).floor(), true);
    if st != "disabled" {
        c.composite(&ops::glow(&lay.alpha(), border, 1.2 * k, 0.8));
    }
    c.composite(&lay.to_rgba());
    c.finish()
}

pub fn page_arrows(b: &mut Builder) -> Result<()> {
    let mut n = 0;
    b.in_part("buttons", |b| {
        for (side, left) in [("Left", true), ("Right", false)] {
            for (st, key) in [("Normal", "normal"), ("Flyby", "flyby"), ("Pressed", "pressed"), ("PressedFlyby", "flyby"), ("Disabled", "disabled")] {
                let nm = format!("SBW_{side}SplBkBtn{st}");
                if let Some(q) = b.rect(&nm) {
                    if q.w > 0 && b.put_anim(&nm, &page_arrow(q.w, q.h, left, key)) {
                        n += 1;
                    }
                }
            }
        }
    });
    b.say(format!("spellbook page arrows: {n} states"));
    Ok(())
}

// ------------------------------------------------------------ OG book

/// The modern skin ships the book art switched off (TextureInfo 0x0): give
/// the book textures their real sizes.
fn book_texture_sizes(b: &mut Builder) -> Result<()> {
    let mut sizes = vec![];
    for f in ["default_spellbook01.tga", "default_spellbook02.tga", "default_spellbook03.tga", "default_spellbook04.tga", "default_spellbook05.tga"] {
        if let Some(t) = b.fs.texture(f) {
            sizes.push((f, t.img.width(), t.img.height()));
        }
    }
    let x = b.fs.xml("EQUI_SpellBookWnd.xml")?;
    for (f, w, h) in sizes {
        let pat = format!(r#"(<TextureInfo item="{}">\s*<Size>\s*<CX>)\d+(</CX>\s*<CY>)\d+(</CY>)"#, regex::escape(f));
        x.replace_all(&pat, |c| Some(format!("{}{w}{}{h}{}", cap(c, 1), cap(c, 2), cap(c, 3))));
    }
    Ok(())
}

/// The book's size in the window: the game's classic layout stretches the
/// 512 x 363 art by about 1.19.
pub const OG_W: i64 = 610;
pub const OG_H: i64 = 400;
/// Book pieces (StaticAnimation, x, y, w, h).
pub const OG_PIECES: [(&str, i64, i64, i64, i64); 4] =
    [("SBW_SpellBook1", 0, 0, 305, 305), ("SBW_SpellBook2", 305, 0, 305, 305), ("SBW_SpellBook3", 0, 305, 305, 128), ("SBW_SpellBook4", 305, 305, 305, 128)];
/// Spell slot spots on the pages (the game's classic layout), names under them.
const OG_SPELLS: [(i64, i64); 16] = [
    (102, 53),
    (222, 43),
    (102, 130),
    (222, 120),
    (102, 207),
    (222, 197),
    (102, 284),
    (222, 274),
    (344, 43),
    (464, 53),
    (344, 120),
    (464, 130),
    (344, 197),
    (464, 207),
    (344, 274),
    (464, 284),
];
/// Page arrows (18 x 32) over the jewels on the left and right covers.
pub const OG_ARROWS: [(i64, i64); 2] = [(6, 176), (584, 176)];
/// Memorize and scribe bars (124 x 14), stacked at the top of the left page.
pub const OG_GAUGES: [(i64, i64); 2] = [(104, 8), (104, 24)];
/// Actions button (21 x 21) and "Always Open to Actions" (112 x 34) at the top of the right page.
pub const OG_ACTIONS: (i64, i64) = (356, 12);
pub const OG_TOGGLE: (i64, i64) = (382, 5);
/// Dark ink for writing on the parchment.
pub const OG_INK: Rgb = (44, 30, 16);
/// The X painted on the book's top right corner (closes it).
pub const OG_CLOSE: (i64, i64, i64, i64) = (532, 3, 18, 18);

fn set_text_color(x: &mut crate::xml::XFile, item: &str, c: Rgb) {
    let nl = x.nl;
    let tc = format!("<TextColor>{nl}\t\t\t<R>{}</R>{nl}\t\t\t<G>{}</G>{nl}\t\t\t<B>{}</B>{nl}\t\t</TextColor>", c.0, c.1, c.2);
    let Some(body) = x.body(item) else { return };
    let r = Regex::new(r"(?s)<TextColor>.*?</TextColor>").unwrap();
    let nb = if r.is_match(&body) { r.replacen(&body, 1, tc.as_str()).to_string() } else { format!("{}{nl}\t\t{tc}{nl}\t", body.trim_end()) };
    x.put_body(item, &nb);
}

/// OG spellbook: the game's own painted book (the classic one, which the
/// modern skin ships switched off), drawn as the whole window: no border,
/// title bar or window background. Spell slots, page arrows, gauges and
/// buttons keep the rest of the look; the book art stays the game's.
pub fn og(b: &mut Builder) -> Result<()> {
    book_texture_sizes(b)?;
    // a background-less copy of the window template
    {
        let t = b.fs.xml("EQUI_Templates.xml")?;
        let text = t.text();
        let (s, e) = item_block(&text, "WDT_Rounded").ok_or_else(|| anyhow::anyhow!("WDT_Rounded not found"))?;
        let bg = Regex::new(r"(?s)\s*<Background>.*?</Background>").unwrap();
        let copy = bg.replace(&text[s..e], "").replacen("\"WDT_Rounded\"", "\"WDT_EFBook\"", 1);
        if !t.contains("item=\"WDT_EFBook\"") {
            let nl = t.nl;
            insert_before_end(b, "EQUI_Templates.xml", &format!("\t{copy}{nl}"))?;
        }
    }
    // a see-through button face for the X painted on the book
    if !b.anims.contains_key("EQLF_BookClear") {
        b.register_texture("eqlf_clear.tga", RgbaImage::new(4, 4), false)?;
        b.add_anim("EQLF_BookClear", &[("eqlf_clear.tga".into(), 0, 0, 4, 4, 1000)])?;
    }
    // gilded page arrows that look like part of the book
    og_arrows(b)?;
    let x = b.fs.xml("EQUI_SpellBookWnd.xml")?;
    let nl = x.nl;
    for (n, px, py, w, h) in OG_PIECES {
        x.set_loc(n, px, py);
        x.set_size(n, w, h);
    }
    for (i, &(sx, sy)) in OG_SPELLS.iter().enumerate() {
        x.set_loc(&format!("SBW_Spell{i}"), sx, sy);
        let nm = format!("SBW_SpellName{i}");
        x.set_loc(&nm, sx - 40, sy + 46);
        x.set_size(&nm, 124, 16);
        set_text_color(x, &nm, OG_INK);
    }
    for (n, px) in [("SBW_LeftPageNum", 165), ("SBW_RightPageNum", 406)] {
        x.set_loc(n, px, 347);
        x.set_size(n, 40, 16);
        set_text_color(x, n, OG_INK);
    }
    // page arrows over the jewels in the middle of the covers' edges
    for (n, (ax, ay)) in [("SBW_PageDown_Button", OG_ARROWS[0]), ("SBW_PageUp_Button", OG_ARROWS[1])] {
        x.set_loc(n, ax, ay);
        x.set_size(n, 18, 32);
    }
    // memorize and scribe bars at the top of the left page
    for (n, (gx, gy)) in [("SBW_Memorize_Gauge", OG_GAUGES[0]), ("SBW_Scribe_Gauge", OG_GAUGES[1])] {
        x.set_loc(n, gx, gy);
        set_text_color(x, n, OG_INK);
    }
    // actions button and checkbox at the top of the right page
    x.set_loc("SBW_ActionsButton", OG_ACTIONS.0, OG_ACTIONS.1);
    x.set_loc("SBW_ActionsToggle", OG_TOGGLE.0, OG_TOGGLE.1);
    set_text_color(x, "SBW_ActionsToggle", OG_INK);
    // the X painted on the book closes it
    let (cx, cy, cw, ch) = OG_CLOSE;
    x.set_loc("SBW_DoneButton", cx, cy);
    x.set_size("SBW_DoneButton", cw, ch);
    if let Some(body) = x.body("SBW_DoneButton") {
        let face = format!("<ButtonDrawTemplate>{nl}\t\t\t<Normal>EQLF_BookClear</Normal>{nl}\t\t\t<Pressed>EQLF_BookClear</Pressed>{nl}\t\t\t<Flyby>EQLF_BookClear</Flyby>{nl}\t\t\t<Disabled>EQLF_BookClear</Disabled>{nl}\t\t\t<PressedFlyby>EQLF_BookClear</PressedFlyby>{nl}\t\t</ButtonDrawTemplate>");
        let tpl = Regex::new(r"(?s)<Template>.*?</Template>").unwrap();
        let txt = Regex::new(r"(?s)<Text>.*?</Text>").unwrap();
        let nb = txt.replace(&tpl.replace(&body, face.as_str()), "<Text></Text>").to_string();
        let nb = if nb.contains("<TooltipReference>") { nb } else { format!("{}{nl}\t\t<TooltipReference>Close</TooltipReference>{nl}\t", nb.trim_end()) };
        x.put_body("SBW_DoneButton", &nb);
    }
    // the window is the book
    x.set_size("SpellBookWnd", OG_W, OG_H);
    x.set("SpellBookWnd", "DrawTemplate", "WDT_EFBook");
    for (k, v) in [
        ("Style_Titlebar", "false"),
        ("Style_Qmarkbox", "false"),
        ("Style_Closebox", "false"),
        ("Style_Minimizebox", "false"),
        ("Style_Border", "false"),
        ("Style_Transparent", "false"),
    ] {
        x.set("SpellBookWnd", k, v);
    }
    x.set("SpellBookWnd", "MenuName", "OG Spellbook");
    b.say("OG spellbook: the game's painted book, slots and buttons in your look");
    Ok(())
}

/// The whole `<Kind item="name"> ... </Kind>` block (comments skipped).
fn item_block(t: &str, item: &str) -> Option<(usize, usize)> {
    let masked = crate::xml::latin1(&mask_comments(&crate::xml::to_latin1(t)));
    let open = Regex::new(&format!(r#"<(\w+)\s+item\s*=\s*"{}"\s*>"#, regex::escape(item))).ok()?;
    let c = open.captures(&masked)?;
    let s = c.get(0)?.start();
    let close = format!("</{}>", &c[1]);
    let e = masked[s..].find(&close)? + s + close.len();
    Some((s, e))
}

fn insert_before_end(b: &mut Builder, file: &str, snippet: &str) -> Result<()> {
    let x = b.fs.xml(file)?;
    let pos = x.t.windows(6).rposition(|w| w == b"</XML>").unwrap_or(x.t.len());
    x.splice(pos, pos, &crate::xml::to_latin1(snippet));
    Ok(())
}

/// A page arrow for the OG book (18 x 32, pointing left): a gold arrowhead
/// filled with the book's own corner filigree, a beveled rim and a lavender
/// gem like the jewels on the covers, so it looks like part of the book.
fn og_arrow(filigree: Option<&RgbaImage>, state: &str) -> RgbaImage {
    const W: u32 = 18;
    const H: u32 = 32;
    const K: u32 = 8;
    let (ww, hh) = (W * K, H * K);
    let k = K as f32;
    let p = |pts: &[(f32, f32)]| pts.iter().map(|&(x, y)| (x * k, y * k)).collect::<Vec<_>>();
    let outer = p(&[(0.6, 16.0), (17.2, 0.8), (14.2, 16.0), (17.2, 31.2)]);
    let inner = p(&[(3.2, 16.0), (15.0, 4.6), (12.6, 16.0), (15.0, 27.4)]);
    let mask = |pts: &[(f32, f32)]| {
        let mut c = Canvas::new(ww, hh, 1);
        c.polygon(pts, Some([255; 4]), None, 1.0);
        c.alpha()
    };
    let (mo, mi) = (mask(&outer), mask(&inner));
    let shade = |c: [u8; 4], f: f32| [(c[0] as f32 * f).min(255.0) as u8, (c[1] as f32 * f).min(255.0) as u8, (c[2] as f32 * f).min(255.0) as u8, c[3]];
    let gray = |c: [u8; 4]| {
        let l = (c[0] as f32 * 0.3 + c[1] as f32 * 0.59 + c[2] as f32 * 0.11) as u8;
        [l, l, (l as f32 * 1.05).min(255.0) as u8, c[3]]
    };
    let (bright, dim) = match state {
        "flyby" => (1.22, false),
        "pressed" => (0.8, false),
        "disabled" => (0.62, true),
        _ => (1.0, false),
    };
    let look = |c: [u8; 4]| {
        let c = shade(c, bright);
        if dim {
            gray(c)
        } else {
            c
        }
    };
    // a dark outline a pixel wider than the arrowhead
    let mut c = Canvas::new(ww, hh, 1);
    c.polygon(&outer, Some([36, 20, 10, 230]), Some([36, 20, 10, 230]), 2.0 * k);
    let mut img = c.to_rgba();
    // the beveled gold rim and the filigree inside it
    let fil = filigree.map(|f| ops::resize(f, ww, hh));
    let mut top = RgbaImage::new(ww, hh);
    for (x, y, px) in top.enumerate_pixels_mut() {
        let (o, i) = (mo.get_pixel(x, y)[0] as f32, mi.get_pixel(x, y)[0] as f32);
        if o == 0.0 {
            continue;
        }
        let t = y as f32 / hh as f32;
        let rim = [(232.0 + (98.0 - 232.0) * t) as u8, (214.0 + (72.0 - 214.0) * t) as u8, (160.0 + (40.0 - 160.0) * t) as u8, 255];
        let body = match &fil {
            Some(f) => {
                let q = f.get_pixel(x, y);
                [(q[0] as f32 * 0.65 + 196.0 * 0.35) as u8, (q[1] as f32 * 0.65 + 170.0 * 0.35) as u8, (q[2] as f32 * 0.65 + 112.0 * 0.35) as u8, 255]
            }
            None => [176, 150, 98, 255],
        };
        let wi = i / 255.0;
        let mix = |a: u8, b: u8| (a as f32 * (1.0 - wi) + b as f32 * wi) as u8;
        let c = look([mix(rim[0], body[0]), mix(rim[1], body[1]), mix(rim[2], body[2]), 255]);
        *px = Rgba([c[0], c[1], c[2], o as u8]);
    }
    ops::over(&mut img, &top);
    // the gem
    let mut c = Canvas::new(ww, hh, 1);
    c.set_rgba(&img);
    let (cx, cy, r) = (9.2 * k, 16.0 * k, 2.9 * k);
    let gem: [u8; 4] = match state {
        "flyby" => [205, 185, 245, 255],
        "pressed" => [120, 100, 160, 255],
        "disabled" => [110, 108, 116, 255],
        _ => [150, 130, 190, 255],
    };
    let e = 0.8 * k;
    c.ellipse([cx - r - e, cy - r - e, cx + r + e, cy + r + e], Some([60, 36, 18, 255]), None, 1.0);
    c.ellipse([cx - r, cy - r, cx + r, cy + r], Some(gem), None, 1.0);
    c.ellipse([cx - r * 0.55, cy - r * 0.65, cx - r * 0.05, cy - r * 0.15], Some([255, 255, 255, if dim { 60 } else { 170 }]), None, 1.0);
    let full = c.to_rgba();
    let mut out = Canvas::new(W, H, K);
    out.set_rgba(&full);
    out.finish()
}

/// Page arrow states: (state, image). PressedFlyby shares the pressed image.
const OG_ARROW_STATES: [(&str, &str); 5] =
    [("Normal", "normal"), ("Flyby", "flyby"), ("Pressed", "pressed"), ("PressedFlyby", "pressed"), ("Disabled", "disabled")];

/// Paint the OG arrows into their own texture and point the page buttons at them.
fn og_arrows(b: &mut Builder) -> Result<()> {
    let filigree = b.fs.texture("default_spellbook01.tga").map(|t| ops::crop(&t.orig, 3, 4, 20, 58));
    let imgs = ["normal", "flyby", "pressed", "disabled"];
    // one state per 32 px column on a power-of-two page (the game stretches
    // other sizes, which squeezed two arrows into each button)
    let mut atlas = RgbaImage::new(128, 64);
    for (i, st) in imgs.iter().enumerate() {
        let a = og_arrow(filigree.as_ref(), st);
        ops::blit(&mut atlas, &a, i as i64 * 32, 0);
        ops::blit(&mut atlas, &ops::flip_h(&a), i as i64 * 32, 32);
    }
    let tex = "eqlf_og_arrows.tga";
    if !b.anims.contains_key("EQLF_OGArrowLeftNormal") {
        b.register_texture(tex, atlas, false)?;
        for (side, row) in [("Left", 0u32), ("Right", 32)] {
            for (st, img) in OG_ARROW_STATES {
                let col = imgs.iter().position(|v| *v == img).unwrap() as u32;
                b.add_anim(&format!("EQLF_OGArrow{side}{st}"), &[(tex.into(), col * 32, row, 18, 32, 1000)])?;
            }
        }
    }
    let x = b.fs.xml("EQUI_SpellBookWnd.xml")?;
    for (btn, side) in [("SBW_PageDown_Button", "Left"), ("SBW_PageUp_Button", "Right")] {
        let Some(body) = x.body(btn) else { continue };
        let r = Regex::new(&format!(r"SBW_{side}SplBkBtn(Normal|Flyby|PressedFlyby|Pressed|Disabled)\b")).unwrap();
        let nb = r.replace_all(&body, |c: &regex::Captures| format!("EQLF_OGArrow{side}{}", &c[1])).to_string();
        x.put_body(btn, &nb);
    }
    Ok(())
}
