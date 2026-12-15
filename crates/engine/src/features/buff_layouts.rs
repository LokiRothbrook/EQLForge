//! The buff and song windows, each designed in the recipe (`BuffWin`):
//! icons with spell names or icons only, filling columns or rows, how many
//! columns or rows, how many slots, icon size and gap, the corner it starts
//! in, the countdown's color and size, the title bar, and a frame or none.
//!
//! The game builds both windows from one icon button repeated in a grid that
//! wraps to fit the window (names are a second grid beside it, one label per
//! slot with its own EQType: 500+ buffs, 600+ songs), so the window's size
//! sets the columns and rows. Buffs keep their slot: when one fades, the
//! rest don't move up, and the window can't resize itself while you play.
//!
//! A skin can't add layout slots (the game fills missing files from its own
//! `uifiles/default`), so ours is the first layout (what the window opens
//! with) and the game's first layout takes the place of its "Static List,
//! Full Numbering" one, which is much the same with numbers. The rest of the
//! game's layouts stay in the right-click menu.
//!
//! No frame (the default) uses the game's own see-through frame from its
//! legacy buff layouts: nothing drawn, but the window still resizes, and
//! its title bar can hide while the window is locked.

use super::player_layouts::{read_slots, write_slot};
use crate::build::Builder;
use crate::recipe::BuffWin;
use crate::xml::{rx, XFile};
use anyhow::Result;

/// (window base name, top screen, item prefix, what it holds, slots, title)
const WINDOWS: [(&str, &str, &str, &str, u32, &str); 2] = [
    ("BuffWindow", "BuffWindow", "BW_", "buff", 30, "Spell Effects"),
    ("ShortDurationBuffWindow", "ShortDurationBuffWindow", "SDBW_", "song", 15, "Song Effects"),
];

/// The game's see-through frame (title bar shown) and the one it switches
/// to while locked (title bar hidden too).
const SEE_THROUGH: &str = "WDT_RoundedNoTitleTransparentBottomArrowLeft";
const SEE_THROUGH_LOCKED: &str = "WDT_RoundedTransparentNoArrow";
/// The window's frame and title bar around the grid (about the same with
/// the game's frame and the see-through one).
const CHROME_W: i64 = 10;
const CHROME_H: i64 = 26;
/// Gap between columns of names.
const NAME_GAP: i64 = 6;
/// Slot layouts we use: the source of a names list with icons right / left,
/// the icons-only source, and the slot the game's first layout moves to.
const SRC_RIGHT: usize = 4;
const SRC_LEFT: usize = 16;
const SRC_ICONS: usize = 7;
const STOCK_TO: usize = 2;

/// Does the recipe change either window?
pub fn wanted(r: &crate::recipe::Recipe) -> bool {
    let pw = &r.player_window;
    [false, true].iter().any(|&s| pw.buff_win(s) != BuffWin::default())
}

/// Frames are off unless asked for: the ornate frames leave these windows
/// alone (the game draws none on them).
pub fn frameless(r: &crate::recipe::Recipe, file: &str) -> bool {
    let f = file.to_ascii_lowercase();
    let song = if f.starts_with("equi_shortdurationbuffwindow") {
        true
    } else if f.starts_with("equi_buffwindow") {
        false
    } else {
        return false;
    };
    !r.player_window.buff_win(song).frame
}

pub fn buff_layouts(b: &mut Builder) -> Result<()> {
    let see_through = {
        let t = b.fs.xml("EQUI_Templates.xml")?.text();
        [SEE_THROUGH, SEE_THROUGH_LOCKED].iter().all(|n| t.contains(&format!("item=\"{n}\"")))
    };
    let accent = b.recipe.palette.accent.clone();
    let mut done = vec![];
    for (k, (base, top, pre, what, slots, title)) in WINDOWS.into_iter().enumerate() {
        let w = b.recipe.player_window.buff_win(k == 1);
        if w == BuffWin::default() {
            continue;
        }
        let Some(stock) = read_slots(b, base, 18) else { continue };
        let ctx = Ctx { top, pre, slots, w: &w, see_through, accent: &accent };
        if w.style == "stock" {
            let mut x = XFile::new("b", stock[0].clone());
            window_style(&mut x, &ctx);
            write_slot(b, base, 0, x.t)?;
            done.push(format!("{what} window: the game's layout{}", if w.frame { ", framed" } else { "" }));
            continue;
        }
        let names = w.style == "names";
        let src = if !names {
            SRC_ICONS
        } else if w.icon_side == "left" {
            SRC_LEFT
        } else {
            SRC_RIGHT
        };
        let mut x = XFile::new("b", stock[src].clone());
        let ok = if names { names_list(&mut x, &ctx) } else { icon_grid(&mut x, &ctx) };
        if !ok {
            b.warn(format!("The {what} window's layout wasn't in the expected shape; it keeps the game's."));
            continue;
        }
        window_style(&mut x, &ctx);
        x.set_field(top, "Text", title);
        x.set_field(top, "MenuName", format!("EQL Forge - {} window", if k == 0 { "Buff" } else { "Song" }));
        write_slot(b, base, 0, x.t)?;
        write_slot(b, base, STOCK_TO, stock[0].clone())?;
        done.push(format!("{what} window: {}", describe(&w, slots)));
    }
    if !done.is_empty() {
        b.say(format!("{} (the game's layouts are in the right-click menu)", done.join(", ")));
    }
    Ok(())
}

struct Ctx<'a> {
    top: &'a str,
    pre: &'a str,
    slots: u32,
    w: &'a BuffWin,
    see_through: bool,
    accent: &'a str,
}

fn describe(w: &BuffWin, slots: u32) -> String {
    let (n, cols, rows) = grid(w, slots);
    let kind = if w.style == "names" { "names" } else { "icons" };
    format!("{kind}, {cols}x{rows} for {n}")
}

/// (slots shown, columns, rows)
fn grid(w: &BuffWin, slots: u32) -> (u32, u32, u32) {
    let n = if w.shown == 0 { slots } else { w.shown.min(slots) }.max(1);
    let lines = w.lines.clamp(1, n);
    let per = n.div_ceil(lines);
    if w.direction == "across" {
        (n, per, lines)
    } else {
        (n, lines, per)
    }
}

/// The window's frame, title bar, countdown and empty-slot clicks.
fn window_style(x: &mut XFile, c: &Ctx) {
    let (top, w) = (c.top, c.w);
    x.set(top, "ClickThroughEmptyBuffs", "true");
    x.set(top, "Style_Titlebar", "true");
    if w.frame || !c.see_through {
        x.set(top, "DrawTemplate", "WDT_Rounded");
        x.remove(top, "LockedDrawTemplate");
        x.set(top, "Style_Border", if w.frame { "true" } else { "false" });
    } else {
        x.set(top, "DrawTemplate", SEE_THROUGH);
        x.set(top, "Style_Border", "true");
        if w.titlebar == "locked" {
            x.set(top, "LockedDrawTemplate", SEE_THROUGH_LOCKED);
        } else {
            x.remove(top, "LockedDrawTemplate");
        }
    }
    // the countdown is drawn on the icon in the button's font and text color
    let tmpl = format!("{}Player_Buff_Template", c.pre);
    if w.timer_font > 0 {
        x.set(&tmpl, "Font", w.timer_font.min(4));
    }
    let color = match w.timer.as_str() {
        "" => None,
        "accent" => crate::color::parse_hex(c.accent),
        h => crate::color::parse_hex(h),
    };
    if let Some((r, g, bl)) = color {
        set_color(x, &tmpl, (r, g, bl));
        x.set(&tmpl, "FontShadow", "true");
    }
}

fn set_color(x: &mut XFile, item: &str, (r, g, b): (u8, u8, u8)) {
    if x.body(item).is_some_and(|b| b.contains("<TextColor>")) {
        x.set_field(item, "TextColor/R", r);
        x.set_field(item, "TextColor/G", g);
        x.set_field(item, "TextColor/B", b);
    } else if let Some(body) = x.body(item) {
        let nl = x.nl;
        let nb = format!("{}{nl}\t\t<TextColor>{nl}\t\t\t<R>{r}</R>{nl}\t\t\t<G>{g}</G>{nl}\t\t\t<B>{b}</B>{nl}\t\t</TextColor>{nl}\t", body.trim_end());
        x.put_body(item, &nb);
    }
}

/// Room for the grid: a third of a slot spare so the game's wrap can't
/// drop a column or row when the frame is a pixel or two off.
fn window_size(x: &mut XFile, top: &str, cols: u32, rows: u32, pitch: (i64, i64), gaps: (i64, i64)) {
    let slack = pitch.0.min(pitch.1) / 3;
    let w = cols as i64 * pitch.0 - gaps.0 + slack + CHROME_W;
    let h = rows as i64 * pitch.1 - gaps.1 + slack + CHROME_H;
    x.set_size(top, w, h);
    x.set(top, "MinHSize", pitch.0.min(w));
    x.set(top, "MinVSize", (pitch.1 + CHROME_H).min(h));
}

/// Every item named like `{pre}Buff{n}{suffix}`.
fn numbered(x: &XFile, pre: &str, suffix: &str) -> Vec<String> {
    let re = rx(&format!(r#"item\s*=\s*"({}Buff\d+{})""#, crate::xml::esc(pre), crate::xml::esc(suffix)));
    let m = x.masked();
    re.captures_iter(&m).map(|c| crate::xml::cap(&c, 1)).collect()
}

/// Icons with the spell names beside them (from the game's resizable lists
/// without numbers).
fn names_list(x: &mut XFile, c: &Ctx) -> bool {
    let (top, pre, w) = (c.top, c.pre, c.w);
    let right = w.icon_side != "left";
    let tmpl = format!("{pre}Player_Buff_Template");
    let buttons = format!("{pre}Buttons");
    // the label grid is "BW_Label" in the game's lists, "BW_Labels" in older files
    let Some(labels) = [format!("{pre}Label"), format!("{pre}Labels")].into_iter().find(|n| x.has(n)) else { return false };
    if !x.has(top) || !x.has(&tmpl) || !x.has(&buttons) {
        return false;
    }
    let row = w.icon_px() as i64;
    let gap = w.gap.min(20) as i64;
    let name_w = (w.name_width as i64).clamp(40, 320);
    // the icon button: a square icon and a 2 px gap on the names' side
    let bw = row + 2;
    x.set_size(&tmpl, bw, row);
    x.set_field(&tmpl, "DecalOffset/X", if right { 2 } else { 0 });
    x.set_field(&tmpl, "DecalOffset/Y", 0);
    x.set_field(&tmpl, "DecalSize/CX", row);
    x.set_field(&tmpl, "DecalSize/CY", row);
    // names: one row each, the text centered on the row
    let font = if row < 16 {
        1
    } else if row < 24 {
        2
    } else {
        3
    };
    let text_h = [0, 11, 13, 15][font as usize];
    for s in numbered(x, pre, "_LabelScreen") {
        x.set_size(&s, name_w, row);
    }
    for l in numbered(x, pre, "_Label") {
        x.set_size(&l, name_w - 4, text_h + 2);
        x.set_loc(&l, if right { 0 } else { 3 }, ((row - text_h) / 2).max(0));
        x.set(&l, "Font", font);
        x.set(&l, "NoWrap", "true");
    }
    // both grids step by the same pitch, so names stay beside their icons:
    // the icons skip a name's width, the names an icon's
    let across = w.direction == "across";
    for (bx, skip) in [(&buttons, name_w + NAME_GAP), (&labels, bw + NAME_GAP)] {
        x.set(bx, "HorizontalFirst", across);
        x.set(bx, "Spacing", if across { skip } else { gap });
        x.set(bx, "SecondarySpacing", if across { gap } else { skip });
        x.set(bx, "AnchorToTop", !w.start.starts_with("bottom"));
    }
    x.set(&labels, if right { "RightAnchorOffset" } else { "LeftAnchorOffset" }, bw);
    // no slot numbers
    let numbers = format!("{pre}Number");
    let piece = rx(&format!(r"[ \t]*<Pieces>\s*TileLayoutBox:{}\s*</Pieces>[ \t]*\r?\n?", crate::xml::esc(&numbers)));
    if let Some((s, e)) = x.span(top, None) {
        let m = x.masked();
        if let Some(f) = piece.find(&m[s..e]) {
            let (a, b) = (s + f.start(), s + f.end());
            x.splice(a, b, b"");
        }
    }
    let (_, cols, rows) = grid(w, c.slots);
    window_size(x, top, cols, rows, (bw + name_w + NAME_GAP, row + gap), (NAME_GAP, gap));
    true
}

/// Icons only (from the game's large icon layout).
fn icon_grid(x: &mut XFile, c: &Ctx) -> bool {
    let (top, pre, w) = (c.top, c.pre, c.w);
    let tmpl = format!("{pre}Player_Buff_Template");
    let buttons = format!("{pre}Buttons");
    if !x.has(top) || !x.has(&tmpl) || !x.has(&buttons) {
        return false;
    }
    let s = w.icon_px() as i64;
    let gap = w.gap.min(20) as i64;
    x.set_size(&tmpl, s, s);
    x.set_field(&tmpl, "DecalOffset/X", 1);
    x.set_field(&tmpl, "DecalOffset/Y", 1);
    x.set_field(&tmpl, "DecalSize/CX", s - 2);
    x.set_field(&tmpl, "DecalSize/CY", s - 2);
    x.set(&buttons, "HorizontalFirst", w.direction == "across");
    x.set(&buttons, "Spacing", gap);
    x.set(&buttons, "SecondarySpacing", gap);
    x.set(&buttons, "AnchorToTop", !w.start.starts_with("bottom"));
    x.set(&buttons, "AnchorToLeft", !w.start.ends_with("right"));
    let (_, cols, rows) = grid(w, c.slots);
    window_size(x, top, cols, rows, (s + gap, s + gap), (gap, gap));
    true
}

/// The close-up: the buff and song windows as designed, a few made-up
/// spells in their first slots (icons as colored squares).
pub fn scene(b: &mut Builder) -> image::RgbaImage {
    use crate::preview::text;
    use image::{Rgba, RgbaImage};
    let main = crate::color::parse_hex(&b.recipe.palette.main).unwrap_or((120, 110, 90));
    let accent = crate::color::parse_hex(&b.recipe.palette.accent).unwrap_or((230, 220, 200));
    let buffs = [
        "Shield of Stone",
        "Quickening",
        "Clarity",
        "Regrowth",
        "Strength of Oak",
        "See Invisible",
        "Warding Light",
        "Resist Frost",
        "Swift Feet",
        "Inner Fire",
        "Spirit of Wolf",
        "Aegis",
    ];
    let songs = ["Chant of Battle", "Hymn of Mending", "Song of Haste", "Cantata of Ice", "Psalm of Warmth"];
    let timers = ["54m", "12m", "38m", "6m", "1h", "27m", "9m", "44m", "3m", "19m", "31m", "2h"];
    let tints = [(150, 70, 200), (60, 120, 220), (210, 120, 50), (70, 170, 90), (200, 60, 60), (200, 180, 60)];
    let pw = b.recipe.player_window.clone();
    let mut panels: Vec<(String, RgbaImage)> = vec![];
    for (k, (_, _, _, _, slots, title)) in WINDOWS.into_iter().enumerate() {
        let w = pw.buff_win(k == 1);
        let list: &[&str] = if k == 0 { &buffs } else { &songs };
        let timer_c = match w.timer.as_str() {
            "" => (255, 255, 255),
            "accent" => accent,
            h => crate::color::parse_hex(h).unwrap_or((255, 255, 255)),
        };
        let names = w.style != "icons";
        let row = if w.style == "stock" { 23 } else { w.icon_px() as i64 };
        let gap = if w.style == "stock" { 0 } else { w.gap.min(20) as i64 };
        let name_w = if w.style == "stock" { 150 } else { (w.name_width as i64).clamp(40, 320) };
        let stock_w = BuffWin { lines: 1, direction: "down".into(), ..w.clone() };
        let (_, cols, rows) = grid(if w.style == "stock" { &stock_w } else { &w }, slots);
        let (px, py) = if names { (row + 2 + name_w + NAME_GAP, row + gap) } else { (row + gap, row + gap) };
        let title_h = 18i64;
        let (pw_, ph) = ((cols as i64 * px - gap.max(NAME_GAP * names as i64)).max(60) + 8, rows as i64 * py + title_h + 8);
        let mut im = RgbaImage::from_pixel(pw_ as u32, ph as u32, Rgba([20, 18, 24, 120]));
        if w.titlebar != "locked" || w.frame {
            for x in 0..pw_ as u32 {
                for y in 0..title_h as u32 {
                    im.put_pixel(x, y, Rgba([main.0 / 3, main.1 / 3, main.2 / 3, 220]));
                }
            }
            text(&mut im, title, 6.0, 3.0, 11.0, (226, 220, 204), true);
        }
        if w.frame {
            let c = Rgba([main.0, main.1, main.2, 255]);
            for x in 0..pw_ as u32 {
                for y in [0, ph as u32 - 1, 1, ph as u32 - 2] {
                    im.put_pixel(x, y, c);
                }
            }
            for y in 0..ph as u32 {
                for x in [0, pw_ as u32 - 1, 1, pw_ as u32 - 2] {
                    im.put_pixel(x, y, c);
                }
            }
        }
        let across = w.direction == "across" && w.style != "stock";
        let (bottom, right) = (w.start.starts_with("bottom") && w.style != "stock", w.start.ends_with("right") && w.style == "icons");
        for (i, n) in list.iter().enumerate() {
            let i = i as u32;
            let per = if across { cols } else { rows };
            let (c, r) = if across { (i % per, i / per) } else { (i / per, i % per) };
            if c >= cols || r >= rows {
                break;
            }
            let c = if right { cols - 1 - c } else { c } as i64;
            let r = if bottom { rows - 1 - r } else { r } as i64;
            let (x0, y0) = (4 + c * px, title_h + 4 + r * py);
            let icon_left = w.icon_side == "left" && w.style != "stock";
            let (ix, tx) = if !names {
                (x0, 0)
            } else if icon_left {
                (x0, x0 + row + 6)
            } else {
                (x0 + name_w + NAME_GAP - 4, x0 + 2)
            };
            let t = tints[i as usize % tints.len()];
            let ic = RgbaImage::from_fn(row as u32, row as u32, |a, bb| {
                let f = 1.2 - 0.6 * (a + bb) as f32 / (2 * row) as f32;
                Rgba([(t.0 as f32 * f).min(255.0) as u8, (t.1 as f32 * f).min(255.0) as u8, (t.2 as f32 * f).min(255.0) as u8, 255])
            });
            crate::img::ops::over_at(&mut im, &ic, ix, y0);
            let tm = timers[i as usize % timers.len()];
            let fpx = (row as f32 * 0.42).clamp(8.0, 13.0);
            text(&mut im, tm, ix as f32 + 1.0, (y0 + row) as f32 - fpx - 1.0, fpx, timer_c, true);
            if names {
                text(&mut im, n, tx as f32, y0 as f32 + (row as f32 - 11.0) / 2.0, 11.0, (226, 220, 204), false);
            }
        }
        let label = format!("{}: {}", if k == 0 { "Buffs" } else { "Songs" }, if w.style == "stock" { "the game's".to_string() } else { describe(&w, slots) });
        panels.push((label, im));
    }
    // side by side, scaled down if very wide
    let gap = 24i64;
    let total_w: i64 = panels.iter().map(|p| (p.1.width() as i64).max(crate::preview::text_width(&p.0, 12.0, true) as i64 + 8)).sum::<i64>() + gap * 3;
    let max_h = panels.iter().map(|p| p.1.height() as i64).max().unwrap_or(100) + 30;
    let k = (1000.0 / total_w as f32).min(700.0 / max_h as f32).min(1.0);
    let (sw, sh) = (((total_w as f32 * k) as u32).max(420), ((max_h as f32 * k) as u32 + 10).max(200));
    let mut out = crate::img::ops::vgrad(sw, sh, (46, 58, 52), (20, 26, 24), 255);
    let mut x = (gap as f32 * k) as i64;
    for (label, im) in panels {
        let (w, h) = (((im.width() as f32 * k) as u32).max(1), ((im.height() as f32 * k) as u32).max(1));
        let im = if k < 1.0 { crate::img::ops::resize(&im, w, h) } else { im };
        text(&mut out, &label, x as f32, 6.0, 12.0, (220, 214, 196), true);
        crate::img::ops::over_at(&mut out, &im, x, 26);
        x += (w as i64).max(crate::preview::text_width(&label, 12.0, true) as i64 + 8) + (gap as f32 * k) as i64;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_shapes() {
        let w = |dir: &str, lines: u32, shown: u32| BuffWin { style: "icons".into(), direction: dir.into(), lines, shown, ..BuffWin::default() };
        assert_eq!(grid(&w("down", 2, 0), 30), (30, 2, 15));
        assert_eq!(grid(&w("across", 1, 0), 15), (15, 15, 1));
        assert_eq!(grid(&w("across", 3, 10), 30), (10, 4, 3));
        // more lines than slots, more slots than the window holds
        assert_eq!(grid(&w("down", 40, 99), 15), (15, 15, 1));
    }

    #[test]
    fn old_layouts_carry_over() {
        let pw = crate::recipe::PlayerWindow { buff_layout: "strip".into(), song_layout: "left".into(), ..Default::default() };
        assert_eq!(pw.buff_win(false).style, "icons");
        let s = pw.buff_win(true);
        assert_eq!((s.style.as_str(), s.icon_side.as_str()), ("names", "left"));
        assert!(!s.frame);
        assert_eq!(crate::recipe::PlayerWindow::default().buff_win(false), BuffWin::default());
    }
}
