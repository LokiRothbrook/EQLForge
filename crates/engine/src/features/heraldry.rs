//! Heraldry trim on the game's windows: metal title bars with a scrollwork
//! panel (from the Heraldry skin).

use crate::build::Builder;
use crate::img::ops;
use crate::paint::heraldry::St;
use crate::paint::heraldry::{self as H, Cap, TitleStyle};
use anyhow::Result;
use image::RgbaImage;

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

const FRAME_SIDES: [&str; 12] =
    ["TopLeft", "TopRight", "BottomLeft", "BottomRight", "LeftTop", "LeftBottom", "RightTop", "RightBottom", "Top", "Bottom", "Left", "Right"];

/// Metal trim on every window border (the Heraldry frames): each rounded and
/// square frame piece repainted as a shaded metal rim inside the game's own
/// piece size, so no window changes size. Corners get a rivet.
pub fn metal_frames(b: &mut Builder) -> Result<()> {
    use rayon::prelude::*;
    let tr = trim(b);
    let mut names: Vec<String> = b.anims.keys().filter(|n| n.starts_with("A_RoundedFrame") || n.starts_with("A_BorderFrame")).cloned().collect();
    names.sort();
    struct Job {
        name: String,
        side: &'static str,
        w: u32,
        h: u32,
        solid: Vec<bool>,
        rivet: bool,
    }
    let mut jobs = vec![];
    let mut shadows = vec![];
    for name in &names {
        if name.replace("WithTitle", "").contains("Title") {
            continue;
        }
        // the "Trans" copies stay invisible, as in the game: they frame the
        // whole see-through player, target and pet windows (buff rows and
        // all), whose bars panels have their own frame
        if name.contains("Trans") {
            continue;
        }
        let core = name.replace("A_RoundedFrame", "").replace("A_BorderFrame", "").replace("WithTitle", "").replace("Tooltip", "").replace("Trans", "");
        let Some(side) = FRAME_SIDES.iter().find(|s| **s == core).copied() else { continue };
        let Some(fr) = b.rect(name) else { continue };
        if fr.w == 0 || fr.h == 0 {
            continue;
        }
        // the 1 px strip above a titled window: a soft shadow
        if name.starts_with("A_RoundedFrameWithTitleTop") {
            shadows.push((name.clone(), fr.w, fr.h));
            continue;
        }
        let Some(t) = b.fs.texture(&fr.tex) else { continue };
        let (tw, th) = t.orig.dimensions();
        if fr.x + fr.w > tw || fr.y + fr.h > th {
            continue;
        }
        // rounded window frames: the whole piece (the game draws a thin line
        // inside it), outer corners rounded; inner square frames and tooltips
        // keep the game's own shape
        let full = name.starts_with("A_RoundedFrame") && !name.contains("Tooltip");
        let thick = if side.len() > 6 {
            fr.w.min(fr.h)
        } else if side == "Top" || side == "Bottom" {
            fr.h
        } else {
            fr.w
        } as f32;
        let solid: Vec<bool> = (0..fr.h)
            .flat_map(|y| (0..fr.w).map(move |x| (x, y)))
            .map(|(x, y)| {
                if !full {
                    return t.orig.get_pixel(fr.x + x, fr.y + y)[3] > 0;
                }
                if side.len() <= 6 || side.starts_with("Left") || side.starts_with("Right") {
                    return true;
                }
                // distance from the window's outer corner, in the corner's own frame
                let cx = if side.ends_with("Left") { x as f32 + 0.5 } else { fr.w as f32 - x as f32 - 0.5 };
                let cy = if side.starts_with("Top") { y as f32 + 0.5 } else { fr.h as f32 - y as f32 - 0.5 };
                let r = thick;
                !(cx < r && cy < r && (r - cx).hypot(r - cy) > r)
            })
            .collect();
        if !solid.iter().any(|s| *s) {
            continue;
        }
        let rivet = side.len() > 6 && !side.starts_with("Left") && !side.starts_with("Right") && !name.contains("Tooltip") && fr.w.min(fr.h) >= 5;
        jobs.push(Job { name: name.clone(), side, w: fr.w, h: fr.h, solid, rivet });
    }
    let imgs: Vec<(String, RgbaImage)> = jobs
        .par_iter()
        .map(|j| {
            let f = |x: u32, y: u32| j.solid[(y.min(j.h - 1) * j.w + x.min(j.w - 1)) as usize];
            (j.name.clone(), H::frame_piece(j.w, j.h, j.side, &f, j.rivet, &tr))
        })
        .collect();
    let n = imgs.len();
    b.in_part("exact", |b| {
        for (nm, img) in &imgs {
            b.put_anim(nm, img);
        }
        for (nm, w, h) in &shadows {
            b.put_anim(nm, &RgbaImage::from_pixel(*w, *h, image::Rgba([0, 0, 0, 60])));
        }
    });
    b.say(format!("metal trim: {n} frame pieces"));
    Ok(())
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
    // the middle goes across the bar; the ends are cut from it, so the
    // scrollwork runs edge to edge (windows without buttons showed plain
    // ends): the left end is the middle's last columns, which lead into its
    // first (the pattern repeats every 64 px), the right end its first
    let mut tex = RgbaImage::new(256, 64);
    let mid = H::title_band(256, Cap::Middle, &st);
    ops::blit(&mut tex, &mid, 0, 0);
    for (w, x, right) in [(14, 0, false), (13, 16, false), (14, 32, true), (13, 48, true)] {
        let from = if right { 0 } else { 256 - w };
        ops::blit(&mut tex, &ops::crop(&mid, from, 0, w, 16), x as i64, 16);
    }
    // exact colors: the metal is already what you picked
    b.in_part("titles", |b| b.register_texture(T, tex, false))?;
    let t = T.to_string();
    b.retarget("A_RoundedFrameTitleMiddle", &[(t.clone(), 0, 0, 256, 16, 1000)]);
    b.retarget("A_WindowTitleMiddle", &[(t.clone(), 0, 0, 256, 16, 1000)]);
    b.retarget("A_RoundedFrameTitleLeft", &[(t.clone(), 0, 16, 14, 16, 1000)]);
    b.retarget("A_WindowTitleLeft", &[(t.clone(), 16, 16, 13, 16, 1000)]);
    b.retarget("A_RoundedFrameTitleRight", &[(t.clone(), 32, 16, 14, 16, 1000)]);
    b.retarget("A_WindowTitleRight", &[(t.clone(), 48, 16, 13, 16, 1000)]);
    b.say(format!("metal title bars: {metal_id} rims, scrollwork panel"));
    Ok(())
}

const TOOLBAR: [&str; 9] = ["Inventory", "PetInfo", "Options", "Hotbox", "Buff", "Actions", "CastSpell", "Friends", "Help"];
const STATES: [(&str, St); 5] =
    [("Normal", St::Normal), ("Flyby", St::Flyby), ("Pressed", St::Pressed), ("PressedFlyby", St::PFlyby), ("Disabled", St::Disabled)];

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
    let imgs: Vec<(String, RgbaImage)> =
        jobs.par_iter().map(|(nm, w, h, kind, st)| (nm.clone(), H::medallion(*w, *h, *st, &H::toolbar_glyph(kind, *w, *h), &tr))).collect();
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
    // slider bar: the stock gradient in the gem color (unless "Sliders, bars &
    // check boxes" has its own colors: the slider step paints it then)
    let gem_slider = b.recipe.look.chrome == "stock";
    if let Some(q) = b.rect("A_SliderBackground").filter(|_| gem_slider) {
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
    b.say(format!("metal icons: {n} toolbar and menu states, numeral difficulty medallions{}", if gem_slider { ", gem slider" } else { "" }));
    Ok(())
}

const SLOT_LABELS: [(&str, &str); 20] = [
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
    enum Job {
        Slot(Option<&'static str>),
        Sq(Frame, bool),
    }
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
        for (s, f) in
            [("Normal", Frame::Empty), ("Pressed", Frame::Empty), ("Flyby", Frame::Flyby), ("PressedFlyby", Frame::Flyby), ("Disabled", Frame::Disabled)]
        {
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
    if lum < 0.3 {
        H::lift(c, (0.3 - lum) / 0.3 * 0.5)
    } else {
        c
    }
}
