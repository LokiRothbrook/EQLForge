//! Experimental: windows with backgrounds of their own. Each group (chat,
//! hotbars, player windows...) gets copies of the draw templates its windows
//! use, pointing at a background painted from the group's own look, and its
//! windows are switched to those copies. Everything else keeps the shared
//! background. NEW: not yet tested in game.

use crate::build::Builder;
use crate::color::{parse_hex, Remap};
use crate::paint::neon as N;
use crate::recipe::WindowLook;
use crate::xml::{cap, mask_comments, rx};
use anyhow::Result;
use image::RgbaImage;
use regex::Regex;
use std::collections::{BTreeMap, BTreeSet};

static BACKGROUND_RX: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| Regex::new(r"<Background>([^<]+)</Background>").unwrap());

/// Window groups: id, label, what's in it, the XML files (regex).
pub const GROUPS: [(&str, &str, &str, &[&str]); 5] = [
    ("chat", "Chat windows", "Every chat window and its tabs", &[r"EQUI_ChatWindow\d*\.xml"]),
    ("hotbars", "Hotbars", "All hotbutton bars", &[r"EQUI_HotButtonWnd\d*\.xml"]),
    (
        "player",
        "Player, target and group",
        "Player, target, target of target, group, pet and extended target windows",
        &[
            r"EQUI_PlayerWindow\d*\.xml",
            r"EQUI_TargetWindow\d*\.xml",
            r"EQUI_TargetOfTargetWindow\d*\.xml",
            r"EQUI_GroupWindow\d*\.xml",
            r"EQUI_PetInfoWindow\d*\.xml",
            r"EQUI_ExtendedTargetWnd\d*\.xml",
        ],
    ),
    (
        "inventory",
        "Inventory and bank",
        "Inventory, bank and shared bank windows",
        &[r"EQUI_InventoryWindow\d*\.xml", r"EQUI_BankWnd\d*\.xml", r"EQUI_BigBankWnd\d*\.xml"],
    ),
    (
        "spells",
        "Spells and buffs",
        "Spell gem bar, buff and song windows",
        &[r"EQUI_CastSpellWnd\d*\.xml", r"EQUI_BuffWindow\d*\.xml", r"EQUI_ShortDurationBuffWindow\d*\.xml"],
    ),
];

/// The shared backgrounds and the shade each stands for (0 light .. 2 dark).
const BACKGROUNDS: [(&str, u8); 5] =
    [("wnd_bg_light_rock.tga", 0), ("wnd_bg_mid_rock.tga", 1), ("wnd_bg_dark_rock.tga", 2), ("wnd_bg_light_rock_inner.tga", 1), ("wnd_fg_dark_rock.tga", 2)];

const SIZE: usize = 512;

/// Paint one shade of a group's background, in its exact colors.
pub fn paint(look: &WindowLook, var: u8) -> RgbaImage {
    let main = parse_hex(&look.main).unwrap_or((34, 197, 94));
    let accent = parse_hex(&look.accent).unwrap_or(main);
    let bright = look.brightness.clamp(0.3, 2.0);
    match look.material.as_str() {
        "fantasy" => {
            use crate::paint::fantasy as Fz;
            let tex = Fz::texture(&look.texture).unwrap_or(&Fz::TEXTURES[0]);
            let colors = Fz::colors_from_palette(tex, main, accent);
            let rgb = Fz::paint(tex.id, &colors, SIZE, look.seed);
            Fz::background(&rgb, SIZE, var, bright)
        }
        "plain" => {
            let mut img = N::paint_plain(var, bright);
            Remap::from_colors(main, accent, None).remap_image(&mut img, |_, _| true);
            img
        }
        _ => {
            let mut img = N::paint_background(SIZE, var, look.seed, bright, &N::nebula_style(&look.preset));
            colorize(&mut img, main, accent);
            img
        }
    }
}

/// Recolor a whole nebula into two colors: blue and violet clouds take the
/// main color, pink ones the accent; stars stay white.
fn colorize(img: &mut RgbaImage, main: crate::img::ops::Rgb, accent: crate::img::ops::Rgb) {
    let unit = |c: crate::img::ops::Rgb| {
        let m = c.0.max(c.1).max(c.2).max(1) as f32;
        [c.0 as f32 / m, c.1 as f32 / m, c.2 as f32 / m]
    };
    let (um, ua) = (unit(main), unit(accent));
    // how bright the picks are, so dark picks give darker windows
    let lm = (main.0.max(main.1).max(main.2) as f32 / 255.0).max(0.35);
    let la = (accent.0.max(accent.1).max(accent.2) as f32 / 255.0).max(0.35);
    for p in img.pixels_mut() {
        let (r, g, b) = (p[0] as f32, p[1] as f32, p[2] as f32);
        let mx = r.max(g).max(b);
        let mn = r.min(g).min(b);
        let v = mx * 0.55 + (r + g + b) / 3.0 * 0.45;
        let sat = if mx > 0.0 { (mx - mn) / mx } else { 0.0 };
        // hue in degrees
        let h = if mx == mn {
            0.0
        } else if mx == r {
            60.0 * (((g - b) / (mx - mn)).rem_euclid(6.0))
        } else if mx == g {
            60.0 * ((b - r) / (mx - mn) + 2.0)
        } else {
            60.0 * ((r - g) / (mx - mn) + 4.0)
        };
        let t = ((h - 255.0) / 55.0).clamp(0.0, 1.0);
        let col = [0, 1, 2].map(|i| um[i] * (1.0 - t) + ua[i] * t);
        let lv = lm * (1.0 - t) + la * t;
        let tinted = col.map(|c| (c * v * 1.25 * lv).min(255.0));
        let k = (sat * 1.6).clamp(0.0, 1.0);
        for i in 0..3 {
            p[i] = (v * (1.0 - k) + tinted[i] * k).round().clamp(0.0, 255.0) as u8;
        }
    }
}

fn templates(t: &[u8]) -> BTreeMap<String, (String, String)> {
    // template name -> (background file, full definition)
    let m = mask_comments(t);
    let mut out = BTreeMap::new();
    for c in rx(r#"(?s)<WindowDrawTemplate item="([^"]+)">.*?</WindowDrawTemplate>"#).captures_iter(&m) {
        let g = c.get(0).unwrap();
        let def = crate::xml::latin1(&t[g.start()..g.end()]);
        if let Some(bg) = BACKGROUND_RX.captures(&def) {
            out.insert(cap(&c, 1), (bg[1].trim().to_string(), def));
        }
    }
    out
}

pub fn window_looks(b: &mut Builder) -> Result<()> {
    let looks = b.recipe.windows.clone();
    if looks.is_empty() {
        return Ok(());
    }
    let tpls = templates(&b.fs.xml("EQUI_Templates.xml")?.t);
    let names = b.fs.xml_names();
    let tpl_re = rx(r"<DrawTemplate>\s*([^<\s]+)\s*</DrawTemplate>");
    let mut new_defs = String::new();
    let mut summary = vec![];
    for (gid, label, _, pats) in GROUPS {
        let Some(look) = looks.get(gid) else { continue };
        let files: Vec<String> = names.iter().filter(|n| pats.iter().any(|p| Regex::new(&format!("(?i)^{p}$")).unwrap().is_match(n))).cloned().collect();
        // which templates these windows use that draw a shared background
        let mut used = BTreeSet::new();
        for f in &files {
            let x = b.fs.xml(f)?;
            for c in tpl_re.captures_iter(&mask_comments(&x.t)) {
                let t = cap(&c, 1);
                if tpls.get(&t).map(|(bg, _)| BACKGROUNDS.iter().any(|(n, _)| n.eq_ignore_ascii_case(bg))).unwrap_or(false) {
                    used.insert(t);
                }
            }
        }
        if used.is_empty() {
            continue;
        }
        // one painted background per shade the group needs
        let mut painted: BTreeMap<u8, String> = BTreeMap::new();
        for t in &used {
            let bg = &tpls[t].0;
            let (orig, var) = *BACKGROUNDS.iter().find(|(n, _)| n.eq_ignore_ascii_case(bg)).unwrap();
            if painted.contains_key(&var) {
                continue;
            }
            let name = format!("eqlf_bg_{gid}_{var}.tga");
            let mut img = paint(look, var);
            let alpha =
                b.fs.texture(orig)
                    .map(|t| (t.orig.pixels().map(|p| p[3] as f64).sum::<f64>() / (t.orig.width() * t.orig.height()).max(1) as f64).round() as u8)
                    .unwrap_or(255);
            for p in img.pixels_mut() {
                p[3] = alpha;
            }
            b.register_texture(&name, img, false)?;
            painted.insert(var, name);
        }
        for t in &used {
            let (bg, def) = &tpls[t];
            let var = BACKGROUNDS.iter().find(|(n, _)| n.eq_ignore_ascii_case(bg)).unwrap().1;
            let copy = def.replacen(&format!("item=\"{t}\""), &format!("item=\"{t}_EF{gid}\""), 1).replacen(
                &format!("<Background>{bg}</Background>"),
                &format!("<Background>{}</Background>", painted[&var]),
                1,
            );
            new_defs += &format!("\t{copy}\r\n");
        }
        let mut n = 0;
        for f in &files {
            let x = b.fs.xml(f)?;
            n += x.replace_all(r"<DrawTemplate>\s*([^<\s]+)\s*</DrawTemplate>", |c| {
                let t = cap(c, 1);
                used.contains(&t).then(|| format!("<DrawTemplate>{t}_EF{gid}</DrawTemplate>"))
            });
        }
        summary.push(format!("{label}: {} ({n} windows and panels)", look.material));
    }
    if !new_defs.is_empty() {
        let x = b.fs.xml("EQUI_Templates.xml")?;
        let nl = x.nl;
        let defs = new_defs.replace("\r\n", nl);
        x.insert_before_item("WDT_Def", &defs);
    }
    b.say(format!("own window backgrounds: {}", if summary.is_empty() { "none".into() } else { summary.join("; ") }));
    Ok(())
}
