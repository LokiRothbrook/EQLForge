//! Our own layouts for the buff and song windows: a compact list (small
//! icons with the spell names beside them, icons on the right or the left)
//! and an icon strip (bigger icons in rows). The one picked for a window is
//! its first layout (what it opens with); all three are in its right-click
//! menu.
//!
//! A skin can't add layout slots (the game fills missing files from its own
//! `uifiles/default`), so ours replace three of the game's eighteen: the two
//! "Static List, Full Numbering" layouts and "LEFT - Static List, No
//! Numbering". The picked one goes first and the game's first layout takes
//! its place. The names come from the game: each slot's name label has its
//! own EQType (500+ for buffs, 600+ for songs), as in the game's list layouts.

use super::player_layouts::{read_slots, write_slot};
use crate::build::Builder;
use crate::xml::{rx, XFile};
use anyhow::Result;

/// Row height and icon size in the compact list.
const ROW: i64 = 18;
/// Width of the name column.
const NAME_W: i64 = 124;
/// Icon size in the strip.
const STRIP: i64 = 30;

/// (window base name, top screen, item prefix, what it holds)
const WINDOWS: [(&str, &str, &str, &str); 2] = [("BuffWindow", "BuffWindow", "BW_", "buff"), ("ShortDurationBuffWindow", "ShortDurationBuffWindow", "SDBW_", "song")];

/// Where each of ours goes: (choice, slot).
const OURS: [(&str, usize); 3] = [("right", 2), ("left", 14), ("strip", 13)];

pub fn buff_layouts(b: &mut Builder) -> Result<()> {
    let mut done = vec![];
    let picks = [b.recipe.player_window.buff_layout.clone(), b.recipe.player_window.song_layout.clone()];
    for ((base, top, pre, what), pick) in WINDOWS.into_iter().zip(picks) {
        let Some(&(_, first)) = OURS.iter().find(|o| o.0 == pick) else { continue };
        let Some(stock) = read_slots(b, base, 18) else { continue };
        // the picked one in slot 0, the game's first layout where it would have gone
        let place = |slot: usize| if slot == first { 0 } else { slot };
        // compact lists from the resizable no-numbering lists (4 right, 16 left)
        for (slot, src, right) in [(2usize, 4usize, true), (14, 16, false)] {
            let mut x = XFile::new("b", stock[src].clone());
            if compact(&mut x, top, pre, right) {
                let name = format!("EQL Forge - Compact {what} list, icons {}", if right { "right" } else { "left" });
                x.set_field(top, "MenuName", name);
                write_slot(b, base, place(slot), x.t)?;
            }
        }
        // the strip from the large icon layout (7)
        let mut x = XFile::new("b", stock[7].clone());
        if strip(&mut x, top, pre) {
            x.set_field(top, "MenuName", format!("EQL Forge - {} icon strip", if what == "buff" { "Buff" } else { "Song" }));
            write_slot(b, base, place(13), x.t)?;
        }
        write_slot(b, base, first, stock[0].clone())?;
        done.push(format!("{what} window: {}", label(&pick)));
    }
    if !done.is_empty() {
        b.say(format!("{} (our other layouts and the game's in the right-click menu)", done.join(", ")));
    }
    Ok(())
}

fn label(pick: &str) -> &'static str {
    match pick {
        "right" => "compact list, icons right",
        "left" => "compact list, icons left",
        "strip" => "icon strip",
        _ => "the game's",
    }
}

/// The close-up: the buff and song windows side by side in the layouts
/// picked (made-up spells, the icons as colored squares).
pub fn scene(b: &mut Builder) -> image::RgbaImage {
    use crate::preview::text;
    use image::{Rgba, RgbaImage};
    let (sw, sh) = (560u32, 300u32);
    let mut im = crate::img::ops::vgrad(sw, sh, (46, 58, 52), (20, 26, 24), 255);
    let main = crate::color::parse_hex(&b.recipe.palette.main).unwrap_or((120, 110, 90));
    let names = ["Shield of Stone", "Quickening", "Clarity", "Regrowth", "Strength of Oak", "See Invisible", "Warding Light", "Resist Frost", "Swift Feet", "Inner Fire"];
    let songs = ["Chant of Battle", "Hymn of Mending", "Song of Haste", "Cantata of Ice", "Psalm of Warmth", "Lullaby"];
    let tints = [(150, 70, 200), (60, 120, 220), (210, 120, 50), (70, 170, 90), (200, 60, 60), (200, 180, 60)];
    let pw = &b.recipe.player_window;
    let panels = [("Buffs", pw.buff_layout.as_str(), &names[..]), ("Songs", pw.song_layout.as_str(), &songs[..])];
    let icon = |im: &mut RgbaImage, x: i64, y: i64, s: u32, i: usize| {
        let c = tints[i % tints.len()];
        let ic = RgbaImage::from_fn(s, s, |px, py| {
            let f = 1.2 - 0.6 * (px + py) as f32 / (2 * s) as f32;
            Rgba([(c.0 as f32 * f).min(255.0) as u8, (c.1 as f32 * f).min(255.0) as u8, (c.2 as f32 * f).min(255.0) as u8, 255])
        });
        crate::img::ops::over_at(im, &ic, x, y);
    };
    let pw_ = 250i64;
    for (k, (title, pick, list)) in panels.iter().enumerate() {
        let (x0, y0) = (20 + k as i64 * (pw_ + 20), 22i64);
        text(&mut im, &format!("{title}: {}", label(pick)), x0 as f32, 4.0, 12.0, (220, 214, 196), true);
        let (w, h) = (pw_, sh as i64 - y0 - 12);
        let mut panel = RgbaImage::from_pixel(w as u32, h as u32, Rgba([24, 22, 28, 220]));
        for px in 0..w as u32 {
            for py in [0, h as u32 - 1] {
                panel.put_pixel(px, py, Rgba([main.0, main.1, main.2, 255]));
            }
        }
        for py in 0..h as u32 {
            for px in [0, w as u32 - 1] {
                panel.put_pixel(px, py, Rgba([main.0, main.1, main.2, 255]));
            }
        }
        let fg = (226, 220, 204);
        match *pick {
            "right" | "left" => {
                for (i, n) in list.iter().enumerate() {
                    let y = 6 + i as i64 * ROW;
                    let (ix, tx) = if *pick == "right" { (6 + NAME_W, 8) } else { (6, 6 + ROW + 4) };
                    icon(&mut panel, ix, y, ROW as u32, i);
                    text(&mut panel, n, tx as f32, y as f32 + 2.0, 11.0, fg, false);
                }
            }
            "strip" => {
                let per = ((w - 12) / (STRIP + 2)) as usize;
                for i in 0..list.len() {
                    icon(&mut panel, 6 + (i % per) as i64 * (STRIP + 2), 6 + (i / per) as i64 * (STRIP + 2), STRIP as u32, i);
                }
            }
            _ => {
                // the game's first layout: names with the icons on the right, numbered
                for (i, n) in list.iter().enumerate() {
                    let y = 6 + i as i64 * 25;
                    icon(&mut panel, w - 6 - 23, y, 23, i);
                    text(&mut panel, &format!("{}", i + 1), 6.0, y as f32 + 4.0, 11.0, (170, 166, 150), false);
                    text(&mut panel, n, 24.0, y as f32 + 4.0, 11.0, fg, false);
                }
            }
        }
        crate::img::ops::over_at(&mut im, &panel, x0, y0);
    }
    im
}

/// Every item named like `{pre}Buff{n}{suffix}`.
fn numbered(x: &XFile, pre: &str, suffix: &str) -> Vec<String> {
    let re = rx(&format!(r#"item\s*=\s*"({}Buff\d+{})""#, crate::xml::esc(pre), crate::xml::esc(suffix)));
    let m = x.masked();
    re.captures_iter(&m).map(|c| crate::xml::cap(&c, 1)).collect()
}

fn compact(x: &mut XFile, top: &str, pre: &str, right: bool) -> bool {
    let tmpl = format!("{pre}Player_Buff_Template");
    let (buttons, labels, numbers) = (format!("{pre}Buttons"), format!("{pre}Label"), format!("{pre}Number"));
    if !x.has(top) || !x.has(&tmpl) || !x.has(&buttons) || !x.has(&labels) {
        return false;
    }
    // the icon button: a square icon and a 2 px gap on the names' side
    let bw = ROW + 2;
    x.set_size(&tmpl, bw, ROW);
    x.set_field(&tmpl, "DecalOffset/X", if right { 2 } else { 0 });
    x.set_field(&tmpl, "DecalOffset/Y", 0);
    x.set_field(&tmpl, "DecalSize/CX", ROW);
    x.set_field(&tmpl, "DecalSize/CY", ROW);
    // names: one row each, the text centered on the row
    for s in numbered(x, pre, "_LabelScreen") {
        x.set_size(&s, NAME_W, ROW);
    }
    for l in numbered(x, pre, "_Label") {
        x.set_size(&l, NAME_W - 4, ROW - 2);
        x.set_loc(&l, if right { 0 } else { 3 }, 2);
        x.set(&l, "Font", 2);
        x.set(&l, "NoWrap", "true");
    }
    // a column wraps to the next one when the window is short: both boxes
    // step by the same pitch so names stay beside their icons
    x.set(&buttons, "SecondarySpacing", NAME_W);
    x.set(&labels, "SecondarySpacing", bw);
    x.set(&labels, if right { "RightAnchorOffset" } else { "LeftAnchorOffset" }, bw);
    // no slot numbers
    let piece = rx(&format!(r"[ \t]*<Pieces>\s*TileLayoutBox:{}\s*</Pieces>[ \t]*\r?\n?", crate::xml::esc(&numbers)));
    if let Some((s, e)) = x.span(top, None) {
        let m = x.masked();
        if let Some(f) = piece.find(&m[s..e]) {
            let (a, b) = (s + f.start(), s + f.end());
            x.splice(a, b, b"");
        }
    }
    let w = bw + NAME_W + 12;
    x.set(top, "MinHSize", w - 10);
    x.set(top, "MinVSize", ROW + 10);
    let (_, h) = size(x, top);
    x.set_size(top, w, h.clamp(12 * ROW, 20 * ROW + 30));
    true
}

fn strip(x: &mut XFile, top: &str, pre: &str) -> bool {
    let tmpl = format!("{pre}Player_Buff_Template");
    let buttons = format!("{pre}Buttons");
    if !x.has(top) || !x.has(&tmpl) || !x.has(&buttons) {
        return false;
    }
    x.set_size(&tmpl, STRIP, STRIP);
    x.set_field(&tmpl, "DecalOffset/X", 1);
    x.set_field(&tmpl, "DecalOffset/Y", 1);
    x.set_field(&tmpl, "DecalSize/CX", STRIP - 2);
    x.set_field(&tmpl, "DecalSize/CY", STRIP - 2);
    // fill rows left to right, wrapping down
    x.set(&buttons, "HorizontalFirst", "true");
    x.set(&buttons, "AnchorToLeft", "true");
    x.set(&buttons, "AnchorToTop", "true");
    x.set(top, "MinHSize", STRIP);
    x.set(top, "MinVSize", STRIP);
    x.set_size(top, 12 * STRIP + 12, 2 * STRIP + 14);
    true
}

fn size(x: &XFile, item: &str) -> (i64, i64) {
    let Some((s, e)) = x.span(item, None) else { return (0, 0) };
    let m = crate::xml::latin1(&x.masked()[s..e]);
    rx(r"<Size>\s*<CX>(\d+)</CX>\s*<CY>(\d+)</CY>")
        .captures(m.as_bytes())
        .map(|c| (crate::xml::cap(&c, 1).parse().unwrap_or(0), crate::xml::cap(&c, 2).parse().unwrap_or(0)))
        .unwrap_or((0, 0))
}
