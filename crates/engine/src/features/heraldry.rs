//! Heraldry trim on the game's windows: metal title bars with a scrollwork
//! panel and a slowly pulsing gem (from the Heraldry skin).

use crate::build::Builder;
use crate::img::ops;
use crate::paint::heraldry::{self as H, Cap, TitleStyle};
use anyhow::Result;
use image::RgbaImage;
use crate::paint::heraldry::St;

const TITLE_FRAMES: u32 = 24;
const TITLE_MS: u32 = 120; // the gem pulses once every ~2.9 s

/// Metal, gem and window material for Heraldry trim. The material is your
/// fantasy background when you have one, otherwise the texture your colors
/// suggest. Painted once per build.
pub fn trim(b: &mut Builder) -> std::sync::Arc<H::Trim> {
    if let Some(t) = &b.trim {
        return t.clone();
    }
    use crate::paint::fantasy as Fz;
    let r = &b.recipe;
    let seed = if r.background.material == "fantasy" { r.background.seed } else { 7 };
    let rgb = Fz::paint(&r.background.texture, &r.texture_colors(), 1024, seed);
    let gem = crate::color::parse_hex(&r.palette.accent).unwrap_or((220, 36, 36));
    let t = std::sync::Arc::new(H::Trim {
        metal: r.metal_tones(&r.trim_metal()),
        gem: [gem.0 as f32, gem.1 as f32, gem.2 as f32],
        tile: Fz::background(&rgb, 1024, 0, 1.0),
    });
    b.trim = Some(t.clone());
    t
}

pub fn metal_titles(b: &mut Builder) -> Result<()> {
    const T: &str = "eqlf_metal_titles.tga";
    let metal_id = match b.recipe.trim_metal() {
        m if m.starts_with('#') => format!("custom {m}"),
        m if m.starts_with("follow") => "your-color".to_string(),
        m => m,
    };
    let tr = trim(b);
    let pan = tr.patch(37, 211, 256, 16, 0.55);
    let st = TitleStyle { metal: tr.metal, gem: tr.gem, panel: &pan };
    let mut tex = RgbaImage::new(512, 256);
    let band = H::title_band(256, Cap::Middle, 1.0, &st);
    ops::blit(&mut tex, &band, 0, 0);
    ops::blit(&mut tex, &band, 256, 0);
    let mut pos: Vec<(u32, Vec<(u32, u32)>)> = vec![];
    // left caps: the stock cap width plus room for the gem past the minimize button
    for (cw, y0) in [(14 + 20u32, 16u32), (13 + 20, 112)] {
        let per_row = 512 / cw;
        let caps: Vec<RgbaImage> = {
            use rayon::prelude::*;
            (0..TITLE_FRAMES)
                .into_par_iter()
                .map(|i| {
                    let g = 0.82 + 0.36 * (0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / TITLE_FRAMES as f32).cos());
                    H::title_band(cw, Cap::Left, g, &st)
                })
                .collect()
        };
        let mut v = vec![];
        for (i, cap) in caps.iter().enumerate() {
            let (x, y) = ((i as u32 % per_row) * cw, y0 + (i as u32 / per_row) * 16);
            ops::blit(&mut tex, cap, x as i64, y as i64);
            v.push((x, y));
        }
        pos.push((cw, v));
    }
    ops::blit(&mut tex, &H::title_band(14, Cap::Right, 1.0, &st), 0, 208);
    ops::blit(&mut tex, &H::title_band(13, Cap::Right, 1.0, &st), 16, 208);
    // exact colors: the metal and gem are already what you picked
    b.in_part("titles", |b| b.register_texture(T, tex, false))?;
    let t = T.to_string();
    b.retarget("A_RoundedFrameTitleMiddle", &[(t.clone(), 0, 0, 256, 16, 1000)]);
    b.retarget("A_WindowTitleMiddle", &[(t.clone(), 0, 0, 256, 16, 1000)]);
    for (name, (cw, p)) in ["A_RoundedFrameTitleLeft", "A_WindowTitleLeft"].iter().zip(&pos) {
        b.retarget(name, &p.iter().map(|(x, y)| (t.clone(), *x, *y, *cw, 16, TITLE_MS)).collect::<Vec<_>>());
    }
    b.retarget("A_RoundedFrameTitleRight", &[(t.clone(), 0, 208, 14, 16, 1000)]);
    b.retarget("A_WindowTitleRight", &[(t.clone(), 16, 208, 13, 16, 1000)]);
    b.say(format!("metal title bars: {metal_id} rims, scrollwork panel, pulsing gem ({TITLE_FRAMES} frames)"));
    Ok(())
}

const TOOLBAR: [&str; 9] = ["Inventory", "PetInfo", "Options", "Hotbox", "Buff", "Actions", "CastSpell", "Friends", "Help"];
const STATES: [(&str, St); 5] = [("Normal", St::Normal), ("Flyby", St::Flyby), ("Pressed", St::Pressed), ("PressedFlyby", St::PFlyby), ("Disabled", St::Disabled)];

/// Toolbar medallions, menu-bar crest and coin pouch, numeral difficulty
/// medallions and a gem-colored slider bar.
pub fn metal_icons(b: &mut Builder) -> Result<()> {
    use rayon::prelude::*;
    let tr = trim(b);
    // toolbar medallions
    let mut jobs: Vec<(String, u32, u32, &str, St)> = vec![];
    for (sn, st) in STATES {
        for kind in TOOLBAR {
            let nm = format!("A_{kind}Btn{sn}");
            if let Some(q) = b.rect(&nm) {
                if q.w > 0 {
                    jobs.push((nm, q.w, q.h, kind, st));
                }
            }
        }
    }
    let imgs: Vec<(String, RgbaImage)> = jobs
        .par_iter()
        .map(|(nm, w, h, kind, st)| (nm.clone(), H::medallion(*w, *h, *st, &H::toolbar_glyph(kind, *w, *h), &tr)))
        .collect();
    let mut n = 0;
    b.in_part("exact", |b| {
        for (nm, img) in &imgs {
            if b.put_anim(nm, img) {
                n += 1;
            }
        }
    });
    // menu bar: EQ button crest, marketplace pouch
    let mut menu: Vec<(String, u32, u32, St, u8)> = vec![];
    for (sn, st) in STATES {
        if let Some(q) = b.rect(&format!("A_EQBtn{sn}")) {
            menu.push((format!("A_EQBtn{sn}"), q.w, q.h, st, 0));
        }
    }
    for (base, kind) in [("A_SCBtn", 1u8), ("A_SCBtnFlashSale", 2)] {
        for (sn, st) in [("Normal", St::Normal), ("Flyby", St::Flyby), ("Pressed", St::Pressed), ("Disabled", St::Disabled)] {
            if let Some(q) = b.rect(&format!("{base}{sn}")) {
                menu.push((format!("{base}{sn}"), q.w, q.h, st, kind));
            }
        }
    }
    let imgs: Vec<(String, RgbaImage)> = menu
        .par_iter()
        .filter(|m| m.1 > 0 && m.2 > 0)
        .map(|(nm, w, h, st, kind)| {
            let mask = if *kind == 0 { H::shield_glyph(*w, *h) } else { H::pouch_glyph(*w, *h, *kind == 2) };
            (nm.clone(), H::crest(*w, *h, *st, &mask, &tr))
        })
        .collect();
    b.in_part("exact", |b| {
        for (nm, img) in &imgs {
            if b.put_anim(nm, img) {
                n += 1;
            }
        }
    });
    // the other menu bar buttons (actions, inventory, options, AA, achievements,
    // help): the stock glyph's shape in metal, turning to the accent color on
    // hover and press (the stock art is gray, which a dark palette turns
    // almost black)
    let mut menu2: Vec<(String, u32, u32, St, Vec<f32>)> = vec![];
    for base in ["A_EQActionsBtn", "A_EQInventoryBtn", "A_EQOptionsBtn", "A_AABtn", "A_AchievBtn", "A_EQHelpBtn"] {
        let Some(q) = b.rect(&format!("{base}Normal")) else { continue };
        if q.w == 0 || q.h == 0 {
            continue;
        }
        let Some(t) = b.fs.texture(&q.tex) else { continue };
        let mask = glyph_mask(&ops::crop(&t.orig, q.x, q.y, q.w, q.h));
        for (sn, st) in STATES {
            if let Some(r) = b.rect(&format!("{base}{sn}")) {
                if r.w == q.w && r.h == q.h {
                    menu2.push((format!("{base}{sn}"), r.w, r.h, st, mask.clone()));
                }
            }
        }
    }
    let acc = accent_c3(b);
    let imgs: Vec<(String, RgbaImage)> = menu2
        .par_iter()
        .map(|(nm, w, h, st, mask)| {
            let ink = match st {
                St::Normal => H::Ink::Metal,
                St::Disabled => H::Ink::Color(H::metal_dim(&tr.metal), None),
                St::Flyby | St::PFlyby => H::Ink::Color(H::lift(acc, 0.25), Some(acc)),
                St::Pressed => H::Ink::Color(acc, None),
            };
            (nm.clone(), H::glyph_layer(*w, *h, mask, ink, &tr))
        })
        .collect();
    b.in_part("exact", |b| {
        for (nm, img) in &imgs {
            if b.put_anim(nm, img) {
                n += 1;
            }
        }
    });
    // difficulty selector: 6 levels x 3 states in window_pieces11b
    const DIFF: [&str; 6] = ["0", "I", "II", "III", "IV", "V"];
    if b.fs.exists("window_pieces11b.dds") {
        let tiles: Vec<(u32, u32, RgbaImage)> = (0..18usize)
            .into_par_iter()
            .map(|i| {
                let (row, level) = (i / 6, i % 6);
                let st = [St::Normal, St::Flyby, St::Pressed][row];
                (level as u32 * 40, 40 + row as u32 * 40, H::medallion(40, 40, st, &H::numeral_glyph(40, 40, DIFF[level]), &tr))
            })
            .collect();
        b.in_part("exact", |b| b.tag_rect("window_pieces11b.dds", 0, 40, 240, 120));
        if let Some(t) = b.fs.texture("window_pieces11b.dds") {
            for (x, y, img) in tiles {
                ops::blit(&mut t.img, &img, x as i64, y as i64);
            }
            t.touch();
        }
    }
    // slider bar: the stock gradient in the gem color
    if let Some(q) = b.rect("A_SliderBackground") {
        if q.w > 0 {
            if let Some(t) = b.fs.texture(&q.tex) {
                let mut tile = ops::crop(&t.orig, q.x, q.y, q.w, q.h);
                for p in tile.pixels_mut() {
                    let l = (p[0] as f32 * 0.2126 + p[1] as f32 * 0.7152 + p[2] as f32 * 0.0722) / 255.0;
                    for c in 0..3 {
                        p[c] = (tr.gem[c] * (0.25 + 1.1 * l)).clamp(0.0, 255.0) as u8;
                    }
                }
                b.in_part("exact", |b| b.put_anim("A_SliderBackground", &tile));
            }
        }
    }
    b.say(format!("metal icons: {n} toolbar and menu states, numeral difficulty medallions, gem slider"));
    Ok(())
}

const SLOT_LABELS: [(&str, &str); 20] = [
    ("A_InvEar", "EAR"), ("A_InvNeck", "NECK"), ("A_InvHead", "HEAD"), ("A_InvFace", "FACE"),
    ("A_InvChest", "CHEST"), ("A_InvSecondary", "OFF"), ("A_InvAboutBody", "BACK"),
    ("A_InvArms", "ARMS"), ("A_InvShoulders", "SHLD"), ("A_InvWrist", "WRIST"),
    ("A_InvWaist", "WAIST"), ("A_InvRange", "RANGE"), ("A_InvHands", "HANDS"),
    ("A_InvRing", "RING"), ("A_InvLegs", "LEGS"), ("A_InvFeet", "FEET"),
    ("A_InvPrimary", "MAIN"), ("A_InvAmmo", "AMMO"), ("A_InvCharm", "CHARM"),
    ("A_InvPowerSource", "POWER"),
];

/// Metal item slots with engraved labels, gem-studded spell gem frames and
/// metal hotbutton frames. The gem follows the slots' own color if set.
pub fn metal_slots(b: &mut Builder) -> Result<()> {
    use crate::paint::heraldry::Frame;
    use rayon::prelude::*;
    let base = trim(b);
    let gem = b.recipe.parts.get("slots").and_then(|o| o.accent.as_deref()).and_then(crate::color::parse_hex);
    let tr = match gem {
        Some(g) => std::sync::Arc::new(H::Trim { metal: base.metal, gem: [g.0 as f32, g.1 as f32, g.2 as f32], tile: base.tile.clone() }),
        None => base,
    };
    enum Job { Slot(Option<&'static str>), Sq(Frame, bool) }
    let mut jobs: Vec<(String, u32, u32, Job)> = vec![];
    let mut add = |b: &Builder, nm: String, j: Job| {
        if let Some(q) = b.rect(&nm) {
            if q.w > 0 && q.h > 0 {
                jobs.push((nm, q.w, q.h, j));
            }
        }
    };
    for (nm, lab) in SLOT_LABELS {
        add(b, nm.into(), Job::Slot(Some(lab)));
    }
    for nm in ["A_RecessedBox", "A_RecessedBox_merge"] {
        add(b, nm.into(), Job::Slot(None));
    }
    add(b, "A_SpellGemBackground".into(), Job::Sq(Frame::Empty, true));
    add(b, "A_SpellGemHolder".into(), Job::Sq(Frame::Empty, false));
    // the game draws EMPTY hotbuttons with the Pressed art: both open frames
    for i in 1..=12 {
        for (s, f) in [("Normal", Frame::Empty), ("Pressed", Frame::Empty), ("Flyby", Frame::Flyby), ("PressedFlyby", Frame::Flyby), ("Disabled", Frame::Disabled)] {
            add(b, format!("A_HotButton{i}{s}"), Job::Sq(f, false));
        }
    }
    let imgs: Vec<(String, RgbaImage)> = jobs
        .par_iter()
        .map(|(nm, w, h, j)| {
            let img = match j {
                Job::Slot(l) => H::slot(*w, *h, *l, &tr),
                Job::Sq(f, o) => H::frame_square(*w, *h, *f, *o, &tr),
            };
            (nm.clone(), img)
        })
        .collect();
    let mut n = 0;
    b.in_part("exact", |b| {
        for (nm, img) in &imgs {
            if b.put_anim(nm, img) {
                n += 1;
            }
        }
    });
    b.say(format!("metal slots: {n} pieces (labeled equipment slots, gem spell frames, hotbuttons)"));
    Ok(())
}

/// A stock icon's glyph as coverage (0..1) at the painters' 4x scale: the
/// pixels clearly lighter than its box.
fn glyph_mask(tile: &RgbaImage) -> Vec<f32> {
    let lum: Vec<f32> = tile.pixels().map(|p| if p[3] < 40 { 0.0 } else { p[0] as f32 * 0.2126 + p[1] as f32 * 0.7152 + p[2] as f32 * 0.0722 }).collect();
    let mut sorted = lum.clone();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let lo = sorted[sorted.len() * 6 / 10] + 12.0;
    let hi = sorted[sorted.len() - 1].max(lo + 1.0);
    let (w, h) = tile.dimensions();
    let small = image::GrayImage::from_fn(w, h, |x, y| {
        let l = lum[(y * w + x) as usize];
        image::Luma([(((l - lo) / (hi - lo) * 1.6).clamp(0.0, 1.0) * 255.0) as u8])
    });
    let big = image::imageops::resize(&small, w * 4, h * 4, image::imageops::FilterType::Triangle);
    big.pixels().map(|p| p[0] as f32 / 255.0).collect()
}

/// The palette's accent as a glyph color, lifted toward white when it is too
/// dark to read on a dark bar.
fn accent_c3(b: &Builder) -> H::C3 {
    let (r, g, bl) = crate::color::parse_hex(&b.recipe.palette.accent).unwrap_or(crate::color::DESIGN_ACCENT);
    let c = [r as f32, g as f32, bl as f32];
    let lum = (0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]) / 255.0;
    if lum < 0.3 { H::lift(c, (0.3 - lum) / 0.3 * 0.5) } else { c }
}
