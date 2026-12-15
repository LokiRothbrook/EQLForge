//! Neon style, base pass: chrome recolor + procedurally painted window
//! frame, title bar, inner frames, buttons, scrollbars, gauges, backgrounds.
//! (Port of the Builder steps in NeonNorrath's build.py.)

use crate::build::Builder;
use crate::img::ops::{self, lerp_rgb, vgrad, Rgb};
use crate::paint::neon::{self as N, set_rgb, BtnState, Dir, Glyph};
use anyhow::Result;
use image::{Rgba, RgbaImage};
use regex::Regex;

/// Atlases that are pure UI chrome (safe to recolor). Not the achievement
/// window's art: its category banners and labels (General, Tradeskill,
/// Untapped Potential...) are pictures with lettering, and recoloring them
/// turned the light lettering dark.
const RECOLOR: &[&str] = &[
    "window_pieces*.tga",
    "window_pieces*.dds",
    "window_br_pieces*.tga",
    "window_fg_pieces*.tga",
    "wnd_bg_*.tga",
    "rounded_br_tooltip.tga",
    "border-rounded-tooltip.tga",
    "scrollbar_*.tga",
    "stoneui_*.tga",
    "TargetRole.dds",
    "grouprole.dds",
];
const HUESHIFT: &[&str] = &["default_spellbook*.tga"];

pub fn glob_match(pat: &str, name: &str) -> bool {
    let p = pat.to_ascii_lowercase();
    let n = name.to_ascii_lowercase();
    let parts: Vec<&str> = p.split('*').collect();
    if parts.len() == 1 {
        return p == n;
    }
    let mut pos = 0;
    for (i, part) in parts.iter().enumerate() {
        if i == 0 {
            if !n.starts_with(part) {
                return false;
            }
            pos = part.len();
        } else if i == parts.len() - 1 {
            return n.len() >= pos + part.len() && n.ends_with(part);
        } else if let Some(f) = n[pos..].find(part) {
            pos += f + part.len();
        } else {
            return false;
        }
    }
    true
}

/// Chrome atlases (safe to recolor) with the rectangles to keep untouched.
pub fn chrome_atlases(b: &Builder) -> Vec<(String, Vec<crate::anims::Frame>)> {
    // GaugeFill: the white bar art the game multiplies by each bar's color
    // with the game's own icons, the menu bar's EQL sign and shop bag stay clean too
    let clean_icons = b.recipe.look.icons == "stock";
    let protect = Regex::new(if clean_icons {
        r"(?i)Coin|Crystal|Logo|Portrait|BookBtn|Krono|Station|GaugeFill|^A_EQBtn|^A_SCBtn"
    } else {
        r"(?i)Coin|Crystal|Logo|Portrait|BookBtn|Krono|Station|GaugeFill"
    })
    .unwrap();
    let mut prot: std::collections::HashMap<String, Vec<crate::anims::Frame>> = Default::default();
    if clean_icons {
        // the difficulty selector's level icons
        prot.entry("window_pieces11b.dds".into()).or_default().push(crate::anims::Frame {
            tex: "window_pieces11b.dds".into(),
            x: 0,
            y: 40,
            w: 240,
            h: 120,
            ms: 0,
        });
    }
    for (name, a) in &b.anims {
        if protect.is_match(name) {
            for fr in &a.frames {
                if !fr.tex.is_empty() && fr.w > 0 {
                    prot.entry(fr.tex.to_ascii_lowercase()).or_default().push(fr.clone());
                }
            }
        }
    }
    b.fs.files
        .values()
        .filter(|f| RECOLOR.iter().any(|p| glob_match(p, f)))
        .map(|f| (f.clone(), prot.get(&f.to_ascii_lowercase()).cloned().unwrap_or_default()))
        .collect()
}

pub fn recolor_pass(b: &mut Builder) -> Result<()> {
    let names: Vec<String> = b.fs.files.values().cloned().collect();
    let atlases = chrome_atlases(b);
    let mut n = 0;
    for (f, rects) in atlases {
        let f = &f;
        b.in_part("chrome", |b| b.tag_texture(f));
        let Some(t) = b.fs.texture(f) else { continue };
        N::recolor(&mut t.img);
        for fr in rects {
            let piece = ops::crop(&t.orig, fr.x, fr.y, fr.w.min(t.orig.width().saturating_sub(fr.x)), fr.h.min(t.orig.height().saturating_sub(fr.y)));
            ops::blit(&mut t.img, &piece, fr.x as i64, fr.y as i64);
        }
        t.touch();
        n += 1;
    }
    let mut m = 0;
    // the OG spellbook keeps the game's book art as it is
    let book = b.recipe.spellbook.style != "og";
    for f in names.iter().filter(|f| book && HUESHIFT.iter().any(|p| glob_match(p, f))) {
        if let Some(t) = b.fs.texture(f) {
            N::hue_shift(&mut t.img, 0.76, 0.25, 0.85);
            t.touch();
            m += 1;
        }
    }
    b.say(format!("recolored {n} chrome atlases, hue-shifted {m} art textures"));
    Ok(())
}

pub fn backgrounds(b: &mut Builder) -> Result<()> {
    if b.recipe.background.material == "stock" {
        return Ok(());
    }
    let files = [
        ("wnd_bg_light_rock.tga", 0u8),
        ("wnd_bg_mid_rock.tga", 1),
        ("wnd_bg_dark_rock.tga", 2),
        ("wnd_bg_light_rock_inner.tga", 1),
        ("wnd_fg_dark_rock.tga", 2),
    ];
    let seed = b.recipe.background.seed;
    let bright = b.recipe.background.brightness.clamp(0.3, 2.0);
    let material = b.recipe.background.material.clone();
    let look = N::nebula_style(&b.recipe.background.preset);
    let custom = crate::features::materials::load_custom_background(b)?;
    let fantasy = if material == "fantasy" {
        let colors = b.recipe.texture_colors();
        let tex = b.recipe.background.texture.clone();
        Some(crate::paint::fantasy::paint(&tex, &colors, 1024, seed))
    } else {
        None
    };
    let mut cache: std::collections::HashMap<u8, RgbaImage> = Default::default();
    for (f, var) in files {
        if !b.fs.exists(f) {
            continue;
        }
        let bg = cache
            .entry(var)
            .or_insert_with(|| match (&custom, material.as_str()) {
                (Some(img), _) => crate::features::materials::background_variant(img, var),
                (None, "fantasy") => crate::paint::fantasy::background(fantasy.as_ref().unwrap(), 1024, var, bright),
                (None, "plain") => N::paint_plain(var, bright),
                _ => N::paint_background(1024, var, seed, bright, &look),
            })
            .clone();
        let remap = b.remap.clone();
        let Some(t) = b.fs.texture(f) else { continue };
        let mut bg = bg;
        if fantasy.is_none() && custom.is_none() {
            remap.grey_background(&mut bg);
        }
        let mean_a = (t.orig.pixels().map(|p| p[3] as f64).sum::<f64>() / (t.orig.width() * t.orig.height()).max(1) as f64).round() as u8;
        // the inner boxes (lists, text boxes, drop-downs)
        // sit over the window's own texture, so a second copy of the pattern
        // doubled it; they get the texture's average color as a flat tint instead
        if f.contains("_inner") || f.starts_with("wnd_fg_") {
            let n = (bg.width() * bg.height()).max(1) as f64;
            let mut sum = [0f64; 3];
            for p in bg.pixels() {
                for c in 0..3 {
                    sum[c] += p[c] as f64;
                }
            }
            let avg = Rgba([(sum[0] / n) as u8, (sum[1] / n) as u8, (sum[2] / n) as u8, mean_a]);
            bg = RgbaImage::from_pixel(64, 64, avg);
        }
        for p in bg.pixels_mut() {
            p[3] = mean_a;
        }
        t.img = bg;
        t.touch();
        // your own image and fantasy textures keep their exact colors
        t.no_remap = custom.is_some() || fantasy.is_some();
        // tag after the swap: the painted background is bigger than the game's texture
        b.in_part("background", |b| b.tag_texture(f));
    }
    nested_backgrounds(b)
}

/// Textured backgrounds drawn once: pages and panels inside a textured window
/// drew the window texture again over it (their own copy of the pattern, out
/// of step with the window's). Inside windows that show their texture, they
/// now use a copy of their template with no background, so the window's one
/// texture shows through. The see-through windows (player, target, pet...)
/// keep their panels' backgrounds: those panels are all you see there.
fn nested_backgrounds(b: &mut Builder) -> Result<()> {
    use crate::xml::{cap, rx};
    use std::collections::{HashMap, HashSet};
    const WINDOW_TEX: [&str; 3] = ["wnd_bg_light_rock.tga", "wnd_bg_mid_rock.tga", "wnd_bg_dark_rock.tga"];
    let xt = b.fs.xml("EQUI_Templates.xml")?;
    let masked = crate::xml::latin1(&xt.masked());
    let text = xt.text();
    let mut bg_of: HashMap<String, String> = HashMap::new();
    let mut body_of: HashMap<String, String> = HashMap::new();
    for c in rx(r#"(?s)<WindowDrawTemplate\s+item\s*=\s*"([^"]+)"\s*>.*?</WindowDrawTemplate>"#).captures_iter(masked.as_bytes()) {
        let m = c.get(0).unwrap();
        let name = cap(&c, 1);
        let full = text[m.start()..m.end()].to_string();
        if let Some(bg) = rx(r"<Background>\s*([^<\s]+)\s*</Background>").captures(full.as_bytes()).map(|c| cap(&c, 1)) {
            bg_of.insert(name.clone(), bg);
        }
        body_of.insert(name, full);
    }
    let textured = |t: &str| bg_of.get(t).is_some_and(|bg| WINDOW_TEX.iter().any(|w| w.eq_ignore_ascii_case(bg)));
    let open = rx(r#"<(\w+)\s+item\s*=\s*"([^"]+)"\s*>"#);
    let tpl_re = rx(r"<DrawTemplate>\s*([^<\s]+)\s*</DrawTemplate>");
    // children: pieces, and a tab box's pages
    let piece_re = rx(r"<(?:Pieces|Pages)>\s*(?:\w+:)?([^<\s]+)\s*</(?:Pieces|Pages)>");
    let mut used: HashSet<String> = HashSet::new();
    let mut n = 0;
    let mut files = b.fs.xml_names();
    files.sort();
    for f in files {
        if !f.to_ascii_lowercase().starts_with("equi_") || f.eq_ignore_ascii_case("EQUI_Templates.xml") {
            continue;
        }
        let x = b.fs.xml(&f)?;
        let m = crate::xml::latin1(&x.masked());
        // every element: template, pieces, top level or not
        let mut tpl: HashMap<String, String> = HashMap::new();
        let mut kids: HashMap<String, Vec<String>> = HashMap::new();
        let mut tops: Vec<String> = vec![];
        for c in open.captures_iter(m.as_bytes()) {
            let (kind, item) = (cap(&c, 1), cap(&c, 2));
            // the game's elements don't nest, so the body runs to the next closing tag of its kind
            let st = c.get(0).unwrap().end();
            let Some(len) = m[st..].find(&format!("</{kind}>")) else { continue };
            let body = m[st..st + len].to_string();
            if let Some(t) = tpl_re.captures(body.as_bytes()).map(|c| cap(&c, 1)) {
                tpl.insert(item.clone(), t);
            }
            kids.insert(item.clone(), piece_re.captures_iter(body.as_bytes()).map(|c| cap(&c, 1)).collect());
            if kind == "Screen" && body.contains("<RelativePosition>false") {
                tops.push(item);
            }
        }
        // the pieces inside windows that draw their texture (not the see-through ones)
        let mut inside: HashSet<String> = HashSet::new();
        for t in &tops {
            let Some(tt) = tpl.get(t) else { continue };
            if !textured(tt) || tt.contains("Transparent") {
                continue;
            }
            let mut stack: Vec<String> = kids.get(t).cloned().unwrap_or_default();
            while let Some(k) = stack.pop() {
                if inside.insert(k.clone()) {
                    stack.extend(kids.get(&k).cloned().unwrap_or_default());
                }
            }
        }
        for k in inside {
            let Some(t) = tpl.get(&k) else { continue };
            if !textured(t) {
                continue;
            }
            let nt = format!("{t}_EFNoBg");
            x.set(&k, "DrawTemplate", &nt);
            used.insert(t.clone());
            n += 1;
        }
    }
    // the copies, without their background
    let xt = b.fs.xml("EQUI_Templates.xml")?;
    let nl = xt.nl;
    let mut out = String::new();
    let mut names: Vec<&String> = used.iter().collect();
    names.sort();
    for t in names {
        let Some(full) = body_of.get(t) else { continue };
        let copy = full.replacen(&format!("\"{t}\""), &format!("\"{t}_EFNoBg\""), 1);
        let copy = rx(r"[ \t]*<Background>[^<]*</Background>[ \t]*\r?\n?").replace(copy.as_bytes(), &b""[..]);
        out += &format!("\t{}{nl}", crate::xml::latin1(&copy).trim());
    }
    let pos = xt.t.windows(6).rposition(|w| w == b"</XML>").unwrap_or(xt.t.len());
    xt.splice(pos, pos, out.as_bytes());
    b.say(format!("textured backgrounds drawn once: {n} pages and panels show their window's texture, inner boxes a flat tint"));
    Ok(())
}

const OUT: Rgb = (150, 72, 250);
const IN: Rgb = (54, 24, 98);
const ACC: Rgb = N::HOT;
const ACC_IN: Rgb = (120, 30, 110);

fn hline(w: u32, outer_top: bool, accent: u32) -> RgbaImage {
    let mut a = RgbaImage::from_pixel(w, 2, Rgba([0, 0, 0, 255]));
    let (o, i) = if outer_top { (0, 1) } else { (1, 0) };
    for x in 0..w {
        let acc = x < accent;
        set_rgb(&mut a, x, o, if acc { ACC } else { OUT });
        set_rgb(&mut a, x, i, if acc { ACC_IN } else { IN });
    }
    a
}

fn vline(h: u32, w: u32, outer_left: bool, accent: u32, from_bottom: bool) -> RgbaImage {
    let mut a = RgbaImage::new(w, h);
    let cols: Vec<u32> = if w == 3 { vec![1, 2] } else { (0..w).collect() };
    if cols.len() < 2 {
        return RgbaImage::from_pixel(w, h, Rgba([OUT.0, OUT.1, OUT.2, 255]));
    }
    let (o, i) = if outer_left { (cols[0], cols[1]) } else { (cols[1], cols[0]) };
    for y in 0..h {
        for &c in &cols {
            a.get_pixel_mut(c, y)[3] = 255;
        }
        let acc = if from_bottom { y >= h.saturating_sub(accent) } else { y < accent };
        set_rgb(&mut a, o, y, if acc { ACC } else { OUT });
        set_rgb(&mut a, i, y, if acc { ACC_IN } else { IN });
    }
    a
}

fn title(w: u32, h: u32, cap: Option<&str>) -> RgbaImage {
    let mut a = vgrad(w, h, (40, 17, 72), (14, 6, 27), 255);
    for x in 0..w {
        set_rgb(&mut a, x, 0, (58, 28, 100));
        set_rgb(&mut a, x, h - 2, (96, 44, 176));
        set_rgb(&mut a, x, h - 1, N::NEON);
    }
    let mut y = 1;
    while y + 2 < h {
        for x in 0..w {
            let p = a.get_pixel_mut(x, y);
            for c in 0..3 {
                p[c] = (p[c] as f32 * 0.9) as u8;
            }
        }
        y += 2;
    }
    match cap {
        Some("left") => {
            for yy in 4..h.saturating_sub(4) {
                set_rgb(&mut a, 2, yy, ACC);
                set_rgb(&mut a, 3, yy, (150, 40, 130));
            }
            for x in 0..w {
                let t = if w > 1 { x as f32 / (w - 1) as f32 } else { 0.0 };
                set_rgb(&mut a, x, h - 1, lerp_rgb(ACC, N::NEON, t));
            }
        }
        Some("right") => {
            for i in 0..4u32 {
                if w >= 5 + i && h >= 6 + i {
                    set_rgb(&mut a, w - 4 - i, 4 + i, (90, 40, 160));
                    set_rgb(&mut a, w - 4 - i, h - 4 - i - 1, (90, 40, 160));
                }
            }
        }
        _ => {}
    }
    a
}

pub fn frame(b: &mut Builder) -> Result<()> {
    frame_with(b, true)
}

/// Border lines without the accent corners (the "simple line" border).
pub fn frame_line(b: &mut Builder) -> Result<()> {
    frame_with(b, false)
}

fn frame_with(b: &mut Builder, accents: bool) -> Result<()> {
    let (acc_h, acc_v) = if accents { (13, 12) } else { (0, 0) };
    b.in_part("frames", |b| {
        let r = |b: &Builder, n: &str| b.rect(n);
        if let Some(q) = r(b, "A_BorderFrameTopLeft") {
            b.put_anim("A_BorderFrameTopLeft", &hline(q.w, true, acc_h));
        }
        if let Some(q) = r(b, "A_BorderFrameTop") {
            b.put_anim("A_BorderFrameTop", &hline(q.w, true, 0));
        }
        if let Some(q) = r(b, "A_BorderFrameTopRight") {
            let mut tr = hline(q.w, true, 0);
            for x in q.w.saturating_sub(acc_h)..q.w {
                set_rgb(&mut tr, x, 0, ACC);
                set_rgb(&mut tr, x, 1, ACC_IN);
            }
            b.put_anim("A_BorderFrameTopRight", &tr);
        }
        for n in ["A_BorderFrameBottom", "A_BorderFrameBottomLeft", "A_BorderFrameBottomRight"] {
            if let Some(q) = r(b, n) {
                b.put_anim(n, &hline(q.w, false, 0));
            }
        }
        if let Some(q) = r(b, "A_BorderFrameLeftTop") {
            b.put_anim("A_BorderFrameLeftTop", &vline(q.h, q.w, true, acc_v, false));
        }
        if let Some(q) = r(b, "A_BorderFrameRightTop") {
            b.put_anim("A_BorderFrameRightTop", &vline(q.h, q.w, false, acc_v, false));
        }
        for (n, left) in [("A_BorderFrameLeft", true), ("A_BorderFrameLeftBottom", true), ("A_BorderFrameRight", false), ("A_BorderFrameRightBottom", false)] {
            if let Some(q) = r(b, n) {
                b.put_anim(n, &vline(q.h, q.w, left, 0, false));
            }
        }
    });
    Ok(())
}

/// Neon title bar pieces (plain windows; the drifting band covers rounded ones).
pub fn title_pieces(b: &mut Builder) -> Result<()> {
    b.in_part("titles", |b| {
        for (n, cap) in [("A_WindowTitleLeft", Some("left")), ("A_WindowTitleMiddle", None), ("A_WindowTitleRight", Some("right"))] {
            if let Some(q) = b.rect(n) {
                b.put_anim(n, &title(q.w, q.h, cap));
            }
        }
    });
    Ok(())
}

pub fn inner_frames(b: &mut Builder) -> Result<()> {
    b.in_part("frames", |b| {
        for (suffix, o, i) in [("", (92, 44, 164), (34, 15, 60)), ("Black", (70, 32, 124), (8, 4, 14))] {
            for part in ["TopLeft", "Top", "TopRight", "Left", "Right", "BottomLeft", "Bottom", "BottomRight"] {
                let nm = format!("A_InnerFrame{part}{suffix}");
                let Some(q) = b.rect(&nm) else { continue };
                if q.w == 0 {
                    continue;
                }
                let mut a = RgbaImage::from_pixel(q.w, q.h, Rgba([i.0, i.1, i.2, 255]));
                for x in 0..q.w {
                    if part.contains("Top") {
                        set_rgb(&mut a, x, 0, o);
                    }
                    if part.contains("Bottom") {
                        set_rgb(&mut a, x, q.h - 1, o);
                    }
                }
                for y in 0..q.h {
                    if part.contains("Left") {
                        set_rgb(&mut a, 0, y, o);
                    }
                    if part.contains("Right") {
                        set_rgb(&mut a, q.w - 1, y, o);
                    }
                }
                b.put_anim(&nm, &a);
            }
        }
    });
    Ok(())
}

const STATES: [(&str, BtnState); 5] = [
    ("Normal", BtnState::Normal),
    ("Flyby", BtnState::Flyby),
    ("Pressed", BtnState::Pressed),
    ("PressedFlyby", BtnState::PressedFlyby),
    ("Disabled", BtnState::Disabled),
];

pub fn buttons(b: &mut Builder) -> Result<()> {
    b.in_part("buttons", |b| {
        for fam in ["A_Btn", "A_BigBtn", "A_SquareBtn", "A_SmallBtn"] {
            for (st, s) in STATES {
                let n = format!("{fam}{st}");
                if let Some(q) = b.rect(&n) {
                    if q.w > 0 {
                        b.put_anim(&n, &N::paint_button(q.w, q.h, s));
                    }
                }
            }
        }
        for (nm, g) in [("Close", Glyph::Close), ("Minimize", Glyph::Minimize), ("Maximize", Glyph::Maximize)] {
            for (st, s) in [
                ("Normal", BtnState::Normal),
                ("Flyby", BtnState::Flyby),
                ("Pressed", BtnState::Pressed),
                ("PressedFlyby", BtnState::Pressed),
                ("Disabled", BtnState::Disabled),
            ] {
                let n = format!("A_{nm}Btn{st}");
                if let Some(q) = b.rect(&n) {
                    if q.w > 0 {
                        b.put_anim(&n, &N::paint_glyph_btn(q.w, q.h, g, s));
                    }
                }
            }
        }
    });
    Ok(())
}

pub fn scrollbars(b: &mut Builder) -> Result<()> {
    b.in_part("scrollbars", |b| {
        for (base, d) in [("A_VSBUp", Dir::Up), ("A_VSBDown", Dir::Down), ("A_HSBLeft", Dir::Left), ("A_HSBRight", Dir::Right)] {
            for (st, s) in [
                ("Normal", BtnState::Normal),
                ("Flyby", BtnState::Flyby),
                ("Pressed", BtnState::Pressed),
                ("PressedFlyby", BtnState::Pressed),
                ("Disabled", BtnState::Disabled),
            ] {
                let n = format!("{base}{st}");
                if let Some(q) = b.rect(&n) {
                    if q.w > 0 {
                        b.put_anim(&n, &N::paint_chevron_btn(q.w, q.h, d, s));
                    }
                }
            }
        }
        if let (Some(t), Some(m), Some(bt)) = (b.rect("A_VSBThumbTop"), b.rect("A_VSBThumbMiddle"), b.rect("A_VSBThumbBottom")) {
            let full = N::paint_thumb(t.h + bt.h + 8, t.w, true);
            let fh = full.height();
            b.put_anim("A_VSBThumbTop", &ops::crop(&full, 0, 0, full.width(), t.h));
            b.put_anim("A_VSBThumbMiddle", &ops::crop(&full, 0, t.h + 2, full.width(), m.h.min(fh - t.h - 2)));
            b.put_anim("A_VSBThumbBottom", &ops::crop(&full, 0, fh - bt.h, full.width(), bt.h));
        }
        if let (Some(l), Some(m), Some(rr)) = (b.rect("A_HSBThumbLeft"), b.rect("A_HSBThumbMiddle"), b.rect("A_HSBThumbRight")) {
            let full = N::paint_thumb(l.w + rr.w + 8, l.h, false);
            let fw = full.width();
            b.put_anim("A_HSBThumbLeft", &ops::crop(&full, 0, 0, l.w, full.height()));
            b.put_anim("A_HSBThumbMiddle", &ops::crop(&full, l.w + 2, 0, m.w.min(fw - l.w - 2), full.height()));
            b.put_anim("A_HSBThumbRight", &ops::crop(&full, fw - rr.w, 0, rr.w, full.height()));
        }
        for (f, vertical) in [("scrollbar_gutter.tga", true), ("scrollbar_Hgutter.tga", false)] {
            b.tag_texture(f);
            let Some(t) = b.fs.texture(f) else { continue };
            let (w, h) = t.img.dimensions();
            let mut a = RgbaImage::from_pixel(w, h, Rgba([40, 18, 72, 90]));
            for y in 0..h {
                for x in 0..w {
                    let on = if vertical { x + 1 >= w / 2 && x < w / 2 + 1 } else { y + 1 >= h / 2 && y < h / 2 + 1 };
                    if on {
                        a.put_pixel(x, y, Rgba([150, 80, 250, 200]));
                    }
                }
            }
            t.img = a;
            t.touch();
        }
    });
    Ok(())
}

pub fn gauges(b: &mut Builder) -> Result<()> {
    b.in_part("gauges", |b| {
        if let Some(q) = b.rect("A_GaugeFill") {
            b.put_anim("A_GaugeFill", &N::paint_gauge_fill(q.w, q.h));
        }
        if let Some(q) = b.rect("A_GaugeFill_transparent") {
            let mut f = N::paint_gauge_fill(q.w, q.h);
            if let Some(t) = b.fs.texture(&q.tex) {
                for (x, y, p) in f.enumerate_pixels_mut() {
                    if q.x + x < t.orig.width() && q.y + y < t.orig.height() {
                        p[3] = t.orig.get_pixel(q.x + x, q.y + y)[3];
                    }
                }
            }
            b.put_anim("A_GaugeFill_transparent", &f);
        }
        for (n, dark) in [("A_GaugeBackground", false), ("A_GaugeBackgroundDark", true)] {
            if let Some(q) = b.rect(n) {
                b.put_anim(n, &N::paint_gauge_bg(q.w, q.h, dark));
            }
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::glob_match;

    #[test]
    fn globs() {
        assert!(glob_match("window_pieces*.tga", "Window_Pieces01.tga"));
        assert!(glob_match("TargetRole.dds", "targetrole.dds"));
        assert!(!glob_match("wnd_bg_*.tga", "wnd_fg_dark_rock.tga"));
        assert!(glob_match("a*b*c", "axxbyyc"));
    }
}

/// Title bar buttons (close, minimize, help, tile) and the scroll arrows (also the hotbar page
/// arrows) follow the accent color instead of the main color: small controls drawn in a dark main
/// color disappear on dark title bars. Only pixels still in the general palette move; art in exact
/// colors (metal) or in a part the player colored keeps its colors.
pub fn accent_controls(b: &mut Builder) -> Result<()> {
    let Some(ctl) = b.part_ids.iter().position(|p| p == "controls") else { return Ok(()) };
    let prefixes =
        ["A_CloseBtn", "A_MinimizeBtn", "A_TileBtn", "A_QMarkBtn", "A_MaximizeBtn", "A_ChatClose", "A_VSBUp", "A_VSBDown", "A_HSBLeft", "A_HSBRight"];
    let rects: Vec<crate::anims::Frame> =
        b.anims.iter().filter(|(k, _)| prefixes.iter().any(|p| k.starts_with(p))).flat_map(|(_, a)| a.frames.clone()).collect();
    let mut n = 0;
    for r in rects {
        let Some(t) = b.fs.texture(&r.tex) else { continue };
        let (tw, th) = t.img.dimensions();
        let parts = t.parts.get_or_insert_with(|| vec![0; (tw * th) as usize]);
        for y in r.y..(r.y + r.h).min(th) {
            for x in r.x..(r.x + r.w).min(tw) {
                let i = (y * tw + x) as usize;
                if parts[i] == 0 {
                    parts[i] = ctl as u8;
                    n += 1;
                }
            }
        }
    }
    if n > 0 {
        b.changed();
    }
    // Title button glyphs in one flat color: the stock art mixes grays, so after
    // the remap an anti-aliased X came out lighter than a solid "?".
    for base in ["A_CloseBtn", "A_MinimizeBtn", "A_QMarkBtn", "A_MaximizeBtn", "A_TileBtn"] {
        let frames: Vec<crate::anims::Frame> =
            ["Normal", "Disabled"].iter().filter_map(|st| b.anims.get(&format!("{base}{st}"))).flat_map(|a| a.frames.clone()).collect();
        for r in frames {
            let Some(t) = b.fs.texture(&r.tex) else { continue };
            if !t.dirty {
                continue;
            }
            let (tw, th) = t.img.dimensions();
            for y in r.y..(r.y + r.h).min(th) {
                for x in r.x..(r.x + r.w).min(tw) {
                    let p = t.img.get_pixel_mut(x, y);
                    if p[3] > 0 {
                        let c = crate::color::DESIGN_ACCENT;
                        *p = Rgba([c.0, c.1, c.2, p[3]]);
                    }
                }
            }
            t.touch();
        }
    }
    b.say(format!("window buttons and scroll arrows: {n} pixels follow the accent color"));
    let seams = title_seams(b);
    if seams > 0 {
        b.say(format!("title bars: padded {seams} edge pixels so no seam shows"));
    }
    Ok(())
}

/// The game samples a texel past each title piece's edge when it stretches
/// the middle piece, so the gutter beside it (black in the stock art, solid
/// or clear) draws a 1px black seam near the close button. Copy each
/// piece's edge column into the two gutter columns beside it, where no
/// other art lives. Only for repainted title art: the stock pieces are
/// black, so the seam can't show there.
fn title_seams(b: &mut Builder) -> usize {
    let title = regex::Regex::new(r"^A_\w*Title(Left|Middle|Right)(Trans)?$").unwrap();
    let all: Vec<crate::anims::Frame> = b.anims.values().flat_map(|a| a.frames.clone()).collect();
    // in a fixed order (the animations are in a hash map), so every build pads the same way
    let mut pieces: Vec<crate::anims::Frame> = b.anims.iter().filter(|(k, _)| title.is_match(k)).flat_map(|(_, a)| a.frames.clone()).collect();
    pieces.sort_by_key(|a| (a.tex.to_ascii_lowercase(), a.y, a.x, a.w, a.h));
    pieces.dedup_by(|a, b| a.tex.eq_ignore_ascii_case(&b.tex) && (a.x, a.y, a.w, a.h) == (b.x, b.y, b.w, b.h));
    let mut n = 0;
    // columns padded so far, per texture and row span: a gap 2 px wide between two pieces gets
    // one column from each side (the 1 px pass runs first for every piece)
    let mut padded: std::collections::HashSet<(String, u32, u32, u32)> = std::collections::HashSet::new();
    for d in 1..=2i64 {
        for r in &pieces {
            let taken = |x: u32, y: u32| all.iter().any(|o| o.tex.eq_ignore_ascii_case(&r.tex) && x >= o.x && x < o.x + o.w && y >= o.y && y < o.y + o.h);
            let Some(t) = b.fs.texture(&r.tex) else { continue };
            if !t.dirty || r.w == 0 {
                continue;
            }
            let (tw, th) = t.img.dimensions();
            for (edge, step) in [(r.x as i64, -1i64), ((r.x + r.w - 1) as i64, 1)] {
                // the 2 px column only when the 1 px one next to it was free
                let near = edge + step;
                if d == 2 && (near < 0 || near >= tw as i64 || (r.y..(r.y + r.h).min(th)).any(|y| taken(near as u32, y))) {
                    continue;
                }
                let x = edge + step * d;
                if x < 0 || x >= tw as i64 {
                    continue;
                }
                let x = x as u32;
                let key = (r.tex.to_ascii_lowercase(), x, r.y, r.h);
                if padded.contains(&key) || (r.y..(r.y + r.h).min(th)).any(|y| taken(x, y)) {
                    continue;
                }
                padded.insert(key);
                for y in r.y..(r.y + r.h).min(th) {
                    let px = *t.img.get_pixel(edge as u32, y);
                    t.img.put_pixel(x, y, px);
                    if let Some(parts) = t.parts.as_mut() {
                        parts[(y * tw + x) as usize] = parts[(y * tw + edge as u32) as usize];
                    }
                    n += 1;
                }
            }
        }
    }
    n
}

#[cfg(test)]
mod recolor_tests {
    use super::*;

    #[test]
    fn achievement_art_is_never_recolored() {
        for f in [
            "Achievement_subcat_base.tga",
            "Achievement_subcat_selected02.tga",
            "Achievement_Titlebar.tga",
            "Achievement_TitleBorders.tga",
            "Achievement_hunter_collect_base.tga",
        ] {
            assert!(!RECOLOR.iter().any(|p| glob_match(p, f)), "{f}");
        }
        assert!(RECOLOR.iter().any(|p| glob_match(p, "window_pieces01.tga")));
    }
}
