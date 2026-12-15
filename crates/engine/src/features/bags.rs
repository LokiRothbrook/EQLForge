//! Bag views: every bag in one window (any bag size up to 50), a colored
//! bag bar on top and one scrolling, color-coded flow of every bag's slots.
//! Single-screen bank windows built the same way, and a view-only Bank tab
//! in the inventory. Port of NeonNorrath's "horder" bag views; bag sizes
//! come from the recipe (or the player's /outputfile inventory), so no
//! customizer scripts are needed.

use super::neon_extras::{frame_square, Sq};
use crate::build::Builder;
use crate::color::parse_hex;
use crate::img::ops::{self, Rgb};
use crate::xml::{mask_comments, rx, XFile};
use anyhow::{Context, Result};
use image::{Rgba, RgbaImage};
use std::path::Path;

static PIECES_RX: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"<Pieces>([^<]*)</Pieces>").unwrap());
static SIZE_RX: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"<Size>\s*<CX>(\d+)</CX>\s*<CY>(\d+)</CY>").unwrap());

pub const DEFAULT_COLORS: [Rgb; 12] = [
    (168, 85, 255),
    (255, 70, 214),
    (40, 200, 255),
    (52, 232, 178),
    (255, 184, 48),
    (255, 46, 110),
    (70, 110, 255),
    (160, 255, 60),
    (255, 128, 48),
    (206, 150, 255),
    (40, 230, 230),
    (255, 120, 170),
];
const PARTS: [&str; 12] =
    ["TopLeft", "Top", "TopRight", "RightTop", "Right", "RightBottom", "BottomRight", "Bottom", "BottomLeft", "LeftTop", "Left", "LeftBottom"];
const BAGTEX: &str = "eqlf_bagcols.tga";
const S: i64 = 36;
const INV_W: i64 = 4 * 2 + 11 * (S + 5) + S + 4 + 115 + 10 + 8;
/// Height of the button row along the bottom of the redesigned inventory.
const BTN_ROW: i64 = 26;
const STOCK_INV_W: i64 = 504;
const GRID_COLS: i64 = 10;
const BANK_S: i64 = 36;
const BANK_PITCH: i64 = 41;
const BANK_X0: i64 = 6;
const BANK_COLS_Y: i64 = 24;
const BANK_W: i64 = BANK_X0 * 2 + 23 * BANK_PITCH + BANK_S + 4 + 12;
const BANK_H: i64 = BANK_COLS_Y + (BANK_S + 1 + 11 + 3) + 10 * (BANK_S + 1) + 4 + 6 + 28 + 22 + 6 + 23;
const MENU_ONEBAG: &str = "Default - One Bag View";
const MENU_TABS: &str = "Default - Bags and Bank tabs";
/// Tab pages of the game's own inventory window, which the "legacy" choice keeps as it is.
const STOCK_PAGE: (i64, i64) = (388, 401);
const MENU_EQL: &str = "Default - EQL";

/// Bag numbers when the bags aren't color-coded: the game's plain light text.
const PLAIN_TEXT: Rgb = (220, 220, 220);

/// No bag colors at all: the game's own boxes and frames.
fn plain(b: &Builder) -> bool {
    b.recipe.bags.slot_style == "plain"
}

fn colors(b: &Builder) -> Vec<Rgb> {
    if plain(b) {
        return vec![PLAIN_TEXT; 12];
    }
    (0..12).map(|i| b.recipe.bags.colors.get(i).and_then(|c| parse_hex(c)).unwrap_or(DEFAULT_COLORS[i])).collect()
}

/// Bank bag colors (one per bank slot); unset ones follow the inventory defaults in order.
fn bank_colors(b: &Builder) -> Vec<Rgb> {
    if plain(b) {
        return vec![PLAIN_TEXT; BANK_SLOTS];
    }
    (0..BANK_SLOTS).map(|i| b.recipe.bags.bank_colors.get(i).and_then(|c| parse_hex(c)).unwrap_or(DEFAULT_COLORS[i % 12])).collect()
}

/// Bank slots on EverQuest Legends. The client's windows and /outputfile still list 24 (and a
/// shared bank), but Legends has 16 bank slots, sells no more, and has no shared bank.
pub const BANK_SLOTS: usize = 16;

/// Color sets: 0..12 inventory bags, then one per bank slot.
const BANK_BASE: usize = 12;
const SETS: usize = BANK_BASE + BANK_SLOTS;

fn col_height(s: i64, n: i64) -> i64 {
    (s + 1 + 11 + 3) + n * (s + 1) + 4
}

/// Width of the inventory's bag bar and item grid (Bags and Bank tabs).
const INV_BAR_W: i64 = 11 * (S + 5) + S + 4;

fn grid_slot_for(avail: i64, per_band: i64) -> i64 {
    48.min((avail - 24 + 1) / ((GRID_COLS + 1) * per_band) - 1)
}

fn bank_window_width(n: i64) -> i64 {
    BANK_X0 * 2 + (n - 1) * (S + 5) + S + 4 + 12
}

// ------------------------------------------------------------------ XML

fn invslot(name: &str, eq: &str, x: i64, y: i64, s: i64, bg: &str, nl: &str) -> String {
    format!("\t<InvSlot item=\"{name}\">{nl}\t\t<ScreenID>{name}</ScreenID>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}\t\t<Location>{nl}\t\t\t<X>{x}</X>{nl}\t\t\t<Y>{y}</Y>{nl}\t\t</Location>{nl}\t\t<Size>{nl}\t\t\t<CX>{s}</CX>{nl}\t\t\t<CY>{s}</CY>{nl}\t\t</Size>{nl}\t\t<Background>{bg}</Background>{nl}\t\t<EQType>{eq}</EQType>{nl}\t\t<ItemOffsetX>1</ItemOffsetX>{nl}\t\t<ItemOffsetY>1</ItemOffsetY>{nl}\t</InvSlot>{nl}")
}

#[allow(clippy::too_many_arguments)]
fn label(name: &str, text: &str, x: i64, y: i64, w: i64, h: i64, c: Rgb, nl: &str) -> String {
    format!("\t<Label item=\"{name}\">{nl}\t\t<ScreenID>{name}</ScreenID>{nl}\t\t<Font>1</Font>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}\t\t<Location>{nl}\t\t\t<X>{x}</X>{nl}\t\t\t<Y>{y}</Y>{nl}\t\t</Location>{nl}\t\t<Size>{nl}\t\t\t<CX>{w}</CX>{nl}\t\t\t<CY>{h}</CY>{nl}\t\t</Size>{nl}\t\t<Text>{text}</Text>{nl}\t\t<TextColor>{nl}\t\t\t<R>{}</R>{nl}\t\t\t<G>{}</G>{nl}\t\t\t<B>{}</B>{nl}\t\t</TextColor>{nl}\t\t<NoWrap>true</NoWrap>{nl}\t\t<AlignCenter>true</AlignCenter>{nl}\t\t<FontShadow>true</FontShadow>{nl}\t</Label>{nl}", c.0, c.1, c.2)
}

/// A tab page colored like the game's own tabs (default white text, yellow when active), so the
/// palette pass treats it the same as theirs.
fn page(name: &str, text: &str, pieces: &[String], nl: &str) -> String {
    let p: String = pieces.iter().map(|x| format!("\t\t<Pieces>{x}</Pieces>{nl}")).collect();
    format!("\t<Page item=\"{name}\">{nl}\t\t<ScreenID>{name}</ScreenID>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}\t\t<DrawTemplate>WDT_Inner</DrawTemplate>{nl}\t\t<TabText>{text}</TabText>{nl}\t\t<TabTextActiveColor>{nl}\t\t\t<R>255</R>{nl}\t\t\t<G>255</G>{nl}\t\t\t<B>0</B>{nl}\t\t</TabTextActiveColor>{nl}{p}\t</Page>{nl}")
}

/// Bag bar: one column per bag (bag slot + number), framed in its color.
#[allow(clippy::too_many_arguments)]
fn bag_columns(prefix: &str, bags: &[(String, usize)], nl: &str, cols: &[Rgb], base: usize, pitch: i64, x0: i64, y0: i64, s: i64) -> (String, Vec<String>) {
    let mut defs = String::new();
    let mut screens = vec![];
    for (c, (bag_eq, num)) in bags.iter().enumerate() {
        let ci = (num - 1) % cols.len();
        let ti = base + ci;
        let bn = format!("{prefix}Bag{num}");
        defs += &invslot(&bn, bag_eq, 0, 0, s, "A_RecessedBox", nl);
        let lab = format!("{prefix}Lbl{num}");
        defs += &label(&lab, &num.to_string(), 0, s + 1, s, 11, readable(cols[ci]), nl);
        let h = col_height(s, 0);
        let scr = format!("{prefix}Col{num}");
        defs += &format!(
            "\t<Screen item=\"{scr}\">{nl}\t\t<ScreenID>{scr}</ScreenID>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}\t\t<Location>{nl}\t\t\t<X>{}</X>{nl}\t\t\t<Y>{y0}</Y>{nl}\t\t</Location>{nl}\t\t<Size>{nl}\t\t\t<CX>{}</CX>{nl}\t\t\t<CY>{h}</CY>{nl}\t\t</Size>{nl}\t\t<DrawTemplate>WDT_EFBag{ti}</DrawTemplate>{nl}\t\t<Style_Titlebar>false</Style_Titlebar>{nl}\t\t<Style_Closebox>false</Style_Closebox>{nl}\t\t<Style_Minimizebox>false</Style_Minimizebox>{nl}\t\t<Style_Border>true</Style_Border>{nl}\t\t<Style_Transparent>false</Style_Transparent>{nl}\t\t<Pieces>{bn}</Pieces>{nl}\t\t<Pieces>{lab}</Pieces>{nl}\t</Screen>{nl}",
            x0 + c as i64 * pitch,
            s + 4
        );
        screens.push(scr);
    }
    (defs, screens)
}

/// One bag in a flow: (bag number 1.., EQType of slot k, slot count).
type FlowBag = (usize, Box<dyn Fn(usize) -> String>, usize);

/// A bordered frame with all bags' slots in one continuous, color-tinted flow.
#[allow(clippy::too_many_arguments)]
fn framed_flow(
    name: &str,
    bags: &[FlowBag],
    nl: &str,
    s: i64,
    loc: (i64, i64),
    size: (i64, i64),
    prefix: &str,
    sets: (usize, usize),
) -> (String, Vec<String>, usize) {
    let (scrollbar, border) = (18, 2);
    let (fx, fy) = loc;
    let (fw, fh) = size;
    let inner = fw - 2 * border;
    let cols = ((inner - 2 * scrollbar + 1) / (s + 1)).max(1);
    let cells = cols * (s + 1) - 1;
    let pad = (inner - cells) / 2;
    let frame = format!("{name}Frame");
    let mut defs = format!("\t<Screen item=\"{frame}\">{nl}\t\t<ScreenID>{frame}</ScreenID>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}\t\t<Location>{nl}\t\t\t<X>{fx}</X>{nl}\t\t\t<Y>{fy}</Y>{nl}\t\t</Location>{nl}\t\t<Size>{nl}\t\t\t<CX>{fw}</CX>{nl}\t\t\t<CY>{fh}</CY>{nl}\t\t</Size>{nl}\t\t<DrawTemplate>WDT_Inner</DrawTemplate>{nl}\t\t<Style_Border>true</Style_Border>{nl}\t\t<Style_Transparent>true</Style_Transparent>{nl}\t</Screen>{nl}");
    let mut kids = vec![];
    for (num, eq, n) in bags {
        let ci = sets.0 + (num - 1) % sets.1;
        for k in 0..*n {
            let sn = format!("{prefix}B{num}S{k}");
            defs += &invslot(&sn, &eq(k), 0, 0, s, &format!("A_EFSlotFill{ci}"), nl);
            kids.push(sn);
        }
    }
    let (gx, gy, gw, gh) = (fx + border + pad, fy + border + 3, cells + scrollbar, fh - 2 * border - 6);
    let p: String = kids.iter().map(|k| format!("\t\t<Pieces>{k}</Pieces>{nl}")).collect();
    defs += &format!("\t<TileLayoutBox item=\"{name}\">{nl}\t\t<ScreenID>{name}</ScreenID>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}\t\t<Location>{nl}\t\t\t<X>{gx}</X>{nl}\t\t\t<Y>{gy}</Y>{nl}\t\t</Location>{nl}\t\t<Size>{nl}\t\t\t<CX>{gw}</CX>{nl}\t\t\t<CY>{gh}</CY>{nl}\t\t</Size>{nl}\t\t<DrawTemplate>WDT_Inner</DrawTemplate>{nl}\t\t<Style_Border>false</Style_Border>{nl}\t\t<Style_Transparent>true</Style_Transparent>{nl}\t\t<Style_VScroll>true</Style_VScroll>{nl}\t\t<Style_AutoVScroll>true</Style_AutoVScroll>{nl}\t\t<Spacing>1</Spacing>{nl}\t\t<SecondarySpacing>1</SecondarySpacing>{nl}\t\t<HorizontalFirst>true</HorizontalFirst>{nl}\t\t<AnchorToTop>true</AnchorToTop>{nl}\t\t<AnchorToLeft>true</AnchorToLeft>{nl}\t\t<FirstPieceTemplate>true</FirstPieceTemplate>{nl}{p}\t</TileLayoutBox>{nl}");
    (defs, vec![format!("Screen:{frame}"), format!("TileLayoutBox:{name}")], kids.len())
}

fn inv_bag_eq(bag: usize, k: usize) -> String {
    if (23..=32).contains(&bag) && k < 10 {
        (32 + bag * 10 + k).to_string()
    } else {
        format!("inventory/Equip {bag}/{k}")
    }
}

// --------------------------------------------------------------- assets

fn frame_part(part: &str, bright: Rgb, dim: Rgb) -> RgbaImage {
    let mut a = RgbaImage::from_pixel(2, 2, Rgba([dim.0, dim.1, dim.2, 255]));
    let br = Rgba([bright.0, bright.1, bright.2, 255]);
    let top = matches!(part, "Top" | "TopLeft" | "TopRight");
    let bot = matches!(part, "Bottom" | "BottomLeft" | "BottomRight");
    let left = part.starts_with("Left") || matches!(part, "TopLeft" | "BottomLeft");
    let right = part.starts_with("Right") || matches!(part, "TopRight" | "BottomRight");
    for i in 0..2 {
        if top {
            a.put_pixel(i, 0, br);
        }
        if bot {
            a.put_pixel(i, 1, br);
        }
        if left {
            a.put_pixel(0, i, br);
        }
        if right {
            a.put_pixel(1, i, br);
        }
    }
    a
}

/// A bag color for its number label: deep colors (azure, purpure) are
/// lifted toward white so the number reads on a dark window.
fn readable(c: Rgb) -> Rgb {
    if c == PLAIN_TEXT {
        return c;
    }
    let l = (0.2126 * c.0 as f32 + 0.7152 * c.1 as f32 + 0.0722 * c.2 as f32) / 255.0;
    if l < 0.5 {
        ops::lerp_rgb(c, (255, 255, 255), ((0.5 - l) / 0.5 * 0.6).min(0.45))
    } else {
        c
    }
}

fn scale(c: Rgb, k: f32) -> Rgb {
    ((c.0 as f32 * k) as u8, (c.1 as f32 * k) as u8, (c.2 as f32 * k) as u8)
}

/// Texture, animations and one WindowDrawTemplate per bag color.
pub fn assets(b: &mut Builder) -> Result<()> {
    if plain(b) {
        return plain_assets(b);
    }
    let mut cols = colors(b);
    cols.extend(bank_colors(b));
    let border_only = b.recipe.bags.slot_style == "border";
    // rows of 12 color sets, 96 px each; the height must be a power of two or the game stretches
    // the texture and every slot frame comes out squashed and shifted
    let mut tex = RgbaImage::new(512, (96 * SETS.div_ceil(12) as u32).next_power_of_two());
    for (i, &c) in cols.iter().enumerate() {
        let (x0, y0) = ((i % 12) as i64 * 42, (i / 12) as i64 * 96);
        let dim = scale(c, 0.35);
        for (p, part) in PARTS.iter().enumerate() {
            ops::blit(&mut tex, &frame_part(part, c, dim), x0 + p as i64 * 3, y0);
        }
        let d = scale(c, 0.5);
        let bg = Sq {
            fill: Some([10, 5, 18, 150]),
            border: Some([d.0, d.1, d.2, 230]),
            bw: 1.6,
            brackets: Some([c.0, c.1, c.2, 255]),
            blen: 4.0,
            ..Default::default()
        };
        ops::blit(&mut tex, &frame_square(36, 36, &bg), x0, y0 + 4);
        let f = scale(c, 0.30);
        let e = scale(c, 0.75);
        // border only: the bag's color on the edge, a plain dark inside
        let inside = if border_only { [10, 8, 12, 190] } else { [f.0, f.1, f.2, 200] };
        let fill =
            Sq { fill: Some(inside), border: Some([e.0, e.1, e.2, 255]), bw: 1.6, brackets: Some([c.0, c.1, c.2, 255]), blen: 4.0, ..Default::default() };
        ops::blit(&mut tex, &frame_square(36, 36, &fill), x0, y0 + 44);
    }
    b.register_texture(BAGTEX, tex, false)?;
    for (i, &c) in cols.iter().enumerate() {
        let k = if border_only { 0.0 } else { 0.06 };
        let bg = RgbaImage::from_pixel(16, 16, Rgba([(9.0 + c.0 as f32 * k) as u8, (4.0 + c.1 as f32 * k) as u8, (16.0 + c.2 as f32 * k) as u8, 170]));
        b.register_texture(&format!("eqlf_bagcolbg{i}.tga"), bg, false)?;
    }
    for i in 0..SETS as u32 {
        let (x0, y0) = ((i % 12) * 42, (i / 12) * 96);
        for (p, part) in PARTS.iter().enumerate() {
            b.add_anim(&format!("A_EFBag{i}{part}"), &[(BAGTEX.into(), x0 + p as u32 * 3, y0, 2, 2, 1000)])?;
        }
        b.add_anim(&format!("A_EFSlot{i}"), &[(BAGTEX.into(), x0, y0 + 4, 36, 36, 1000)])?;
        b.add_anim(&format!("A_EFSlotFill{i}"), &[(BAGTEX.into(), x0, y0 + 44, 36, 36, 1000)])?;
    }
    // templates: clones of WDT_Inner with the bag's border + background
    let xt = b.fs.xml("EQUI_Templates.xml")?;
    let m = mask_comments(&xt.t);
    let r = rx(r#"\t?<WindowDrawTemplate item="WDT_Inner">.*?</WindowDrawTemplate>"#);
    let f = r.find(&m).context("WDT_Inner template not found")?;
    let base = crate::xml::latin1(&xt.t[f.start()..f.end()]);
    let bgr = regex::Regex::new(r"<Background>[^<]*</Background>").unwrap();
    let frr = regex::Regex::new(r"A_InnerFrame(\w+?)(</)").unwrap();
    let mut tpls = String::new();
    for i in 0..SETS {
        let t = base.replace("item=\"WDT_Inner\"", &format!("item=\"WDT_EFBag{i}\""));
        let t = bgr.replace_all(&t, format!("<Background>eqlf_bagcolbg{i}.tga</Background>").as_str()).to_string();
        let t = frr.replace_all(&t, |c: &regex::Captures| format!("A_EFBag{i}{}{}", &c[1], &c[2])).to_string();
        tpls += &format!("\t{}{}", t.trim(), xt.nl);
    }
    let pos = xt.t.windows(6).rposition(|w| w == b"</XML>").unwrap_or(xt.t.len());
    xt.splice(pos, pos, &crate::xml::to_latin1(&tpls));
    Ok(())
}

/// No colors: every bag's template is the game's own inner frame and every
/// item slot its recessed box, under the same names the colored ones use.
fn plain_assets(b: &mut Builder) -> Result<()> {
    let boxed = b.rect("A_RecessedBox").context("A_RecessedBox animation not found")?;
    for i in 0..SETS {
        for name in [format!("A_EFSlot{i}"), format!("A_EFSlotFill{i}")] {
            b.add_anim(&name, &[(boxed.tex.clone(), boxed.x, boxed.y, boxed.w, boxed.h, 1000)])?;
        }
    }
    let xt = b.fs.xml("EQUI_Templates.xml")?;
    let m = mask_comments(&xt.t);
    let r = rx(r#"\t?<WindowDrawTemplate item="WDT_Inner">.*?</WindowDrawTemplate>"#);
    let f = r.find(&m).context("WDT_Inner template not found")?;
    let base = crate::xml::latin1(&xt.t[f.start()..f.end()]);
    let tpls: String = (0..SETS).map(|i| format!("\t{}{}", base.replace("item=\"WDT_Inner\"", &format!("item=\"WDT_EFBag{i}\"")).trim(), xt.nl)).collect();
    let pos = xt.t.windows(6).rposition(|w| w == b"</XML>").unwrap_or(xt.t.len());
    xt.splice(pos, pos, &crate::xml::to_latin1(&tpls));
    Ok(())
}

// --------------------------------------------------------------- windows

/// Right-click layouts: ours first ("Default - One Bag View", or the game's own window with our
/// tabs added); the stock default stays available as "Default - EQL". Must run before any
/// inventory edit.
pub fn layout_names(b: &mut Builder) -> Result<()> {
    let legacy = b.recipe.bags.mode == "legacy";
    let x = b.fs.xml("EQUI_InventoryWindow.xml")?;
    let stock = x.t.clone();
    x.set_field("InventoryWindow", "MenuName", if legacy { MENU_TABS } else { MENU_ONEBAG });
    let name = b.fs.real_name("EQUI_InventoryWindow1.xml").unwrap_or_else(|| "EQUI_InventoryWindow1.xml".into());
    let eql = b.fs.add_xml(&name, stock);
    eql.set_field("InventoryWindow", "MenuName", MENU_EQL);
    Ok(())
}

fn shift_piece(x: &mut XFile, item: &str, dx: i64) -> bool {
    let Some(body) = x.body(item) else { return false };
    let get = |re: &str, d: &str| regex::Regex::new(re).unwrap().captures(&body).map(|c| c[1].to_string()).unwrap_or(d.to_string());
    if body.contains("<AutoStretch>true") {
        let lo: i64 = get(r"<LeftAnchorOffset>(-?\d+)", "0").parse().unwrap_or(0);
        let ro: i64 = get(r"<RightAnchorOffset>(-?\d+)", "0").parse().unwrap_or(0);
        x.set(item, "LeftAnchorOffset", lo + dx);
        x.set(item, "RightAnchorOffset", ro + dx);
        return true;
    }
    if let Some(c) = regex::Regex::new(r"<Location>\s*<X>(-?\d+)</X>\s*<Y>(-?\d+)</Y>").unwrap().captures(&body) {
        let (lx, ly): (i64, i64) = (c[1].parse().unwrap_or(0), c[2].parse().unwrap_or(0));
        x.set_loc(item, lx + dx, ly);
        return true;
    }
    false
}

pub fn inventory(b: &mut Builder) -> Result<()> {
    let cols = colors(b);
    let sizes = b.recipe.bags.inventory.clone();
    let bank_sizes = b.recipe.bags.bank.clone();
    let preview = b.recipe.bags.bank_preview;
    let bank_cols = bank_colors(b);
    let legacy = b.recipe.bags.mode == "legacy";
    let x = b.fs.xml("EQUI_InventoryWindow.xml")?;
    let nl = x.nl;
    // Tab sizes: (bag bar and grid width, bag bar slot size, height used on a tab page). With
    // "legacy" the game's own layout gets just wide enough for every tab name.
    let (bar_w, bar_s, used_h) = if legacy {
        let w = STOCK_PAGE.0 + legacy_wider(x, if preview { 6 } else { 5 }) - 20;
        (w, ((w - 4 - 11 * 5) / 12).min(S), STOCK_PAGE.1 - 20)
    } else {
        (INV_BAR_W, S, 370 + col_height(S, 0) + 10)
    };
    if !legacy {
        default_layout(x);
    }
    // Bags tab: bag bar + one flow of every bag's slots
    let bar: Vec<(String, usize)> = (0..12).map(|i| (format!("inventory/Equip {}", 23 + i), i + 1)).collect();
    let (bar_defs, bar_cols) = bag_columns("EF_WIB", &bar, nl, &cols, 0, bar_s + 5, 4, 4, bar_s);
    let top = 4 + col_height(bar_s, 0) + 6;
    let bags: Vec<FlowBag> = (0..12)
        .map(|i| (i + 1, Box::new(move |k| inv_bag_eq(23 + i, k)) as Box<dyn Fn(usize) -> String>, sizes.get(i).copied().unwrap_or(0) as usize))
        .collect();
    let gs = grid_slot_for(bar_w, 1);
    let (grid, gpieces, nslots) = framed_flow("EF_WIGrid", &bags, nl, gs, (4, top), (bar_w, used_h - top), "EF_WIG", (0, 12));
    let mut pieces: Vec<String> = bar_cols.iter().map(|c| format!("Screen:{c}")).collect();
    pieces.extend(gpieces);
    let mut defs = bar_defs + &grid + &page("EF_InvBagsPage", "Bags", &pieces, nl);
    let mut pages = format!("<Pages>Page:IW_InvPage</Pages>{nl}\t\t<Pages>Page:EF_InvBagsPage</Pages>");
    // view-only Bank tab: the bank bags' contents, readable anywhere
    if preview {
        let bbags: Vec<FlowBag> = bank_sizes
            .iter()
            .enumerate()
            .filter(|(_, n)| **n > 0)
            .map(|(i, n)| (i + 1, Box::new(move |k| format!("inventory/Bank {i}/{k}")) as Box<dyn Fn(usize) -> String>, *n as usize))
            .collect();
        // bank bag bar: all 16 bank bags in one row (smaller than the Bags tab's 12)
        let bs = ((bar_w - 4 - 15 * 5) / BANK_SLOTS as i64).min(bar_s);
        let bbar: Vec<(String, usize)> = (0..BANK_SLOTS).map(|i| (format!("inventory/Bank {i}"), i + 1)).collect();
        let (bb_defs, bb_cols) = bag_columns("EF_WIBB", &bbar, nl, &bank_cols, BANK_BASE, bs + 5, 4, 4, bs);
        let gtop = 4 + col_height(bs, 0) + 6;
        let h = used_h - gtop;
        let (g, gp, _) = framed_flow("EF_WIBankGrid", &bbags, nl, gs, (4, gtop), (bar_w, h), "EF_WIBK", (BANK_BASE, BANK_SLOTS));
        let note = label("EF_WIBankNote", "View only - visit a banker to move items", 4, gtop + h + 2, bar_w, 12, (176, 160, 210), nl);
        defs += &bb_defs;
        defs += &g;
        defs += &note;
        let mut pp: Vec<String> = bb_cols.iter().map(|c| format!("Screen:{c}")).collect();
        pp.extend(gp);
        pp.push("EF_WIBankNote".into());
        defs += &page("EF_InvBankPage", "Bank", &pp, nl);
        pages += &format!("{nl}\t\t<Pages>Page:EF_InvBankPage</Pages>");
    }
    x.insert_before_item("IW_Subwindows", &defs);
    if let Some(body) = x.body("IW_Subwindows") {
        let nb = body.replacen("<Pages>Page:IW_InvPage</Pages>", &pages, 1);
        x.put_body("IW_Subwindows", &nb);
    }
    b.say(format!(
        "inventory: {} with a Bags tab ({nslots} slots){}",
        if legacy { "the game's own window" } else { "default layout" },
        if preview { " and a Bank preview tab" } else { "" }
    ));
    Ok(())
}

/// The default layout made wider: coins move to the right column, the stock bag tile collapses
/// to 0x0 (the client still needs the InvSlot23-34 controls) and the stock tabs re-center.
fn default_layout(x: &mut XFile) {
    x.set_size("InventoryWindow", INV_W, 495);
    x.set("IW_Subwindows", "BottomAnchorOffset", 4);
    x.set_size("InvSlot23", 0, 0);
    for tag in [
        "AutoStretch",
        "TopAnchorToTop",
        "BottomAnchorToTop",
        "LeftAnchorToLeft",
        "RightAnchorToLeft",
        "TopAnchorOffset",
        "BottomAnchorOffset",
        "LeftAnchorOffset",
        "RightAnchorOffset",
    ] {
        x.remove("IW_Slots", tag);
    }
    x.set_loc("IW_Slots", 0, 0);
    x.set_size("IW_Slots", 0, 0);
    for i in 0..4 {
        x.anchors(&format!("IW_Money{i}"), 138 + i * 24, 160 + i * 24, 113, 2, true, true, false, false);
    }
    // the buttons take the coins' old place: one row along the bottom with
    // full names, Done on its own at the right
    x.set_size("InventoryWindow", INV_W, 495 + BTN_ROW);
    x.set("IW_Subwindows", "BottomAnchorOffset", 4 + BTN_ROW);
    let buttons = [
        ("IW_FacePick", "Appearance", 78),
        ("IW_Skills", "Skills", 52),
        ("IW_AltAdvBtn", "Alternate Advancement", 136),
        ("IW_Achievements", "Achievements", 90),
        ("IW_Collections", "Collections", 80),
        ("IW_FindItemButton", "Find Items", 74),
    ];
    let mut left = 2;
    for (it, text, w) in buttons {
        if !x.has(it) {
            continue;
        }
        x.anchors(it, 24, 2, left, left + w, false, false, true, true);
        x.set(it, "Text", text);
        x.set(it, "Font", 2);
        left += w + 3;
    }
    x.anchors("IW_DoneButton", 24, 2, 72, 2, false, false, false, false);
    // stock tabs re-centered in the wider window
    let dx = ((INV_W - 10 - 115) - (STOCK_INV_W - 10 - 115)) / 2;
    for pg in ["IW_InvPage", "IW_PetInvPage", "IW_LoadoutPage"] {
        let Some(body) = x.body(pg) else { continue };
        let items: Vec<String> = PIECES_RX.captures_iter(&body).map(|c| c[1].rsplit(':').next().unwrap().to_string()).collect();
        for it in items {
            if it.starts_with("NN_") || it.starts_with("EF_") || !x.has(&it) {
                continue;
            }
            shift_piece(x, &it, dx);
        }
    }
}

/// Room for each tab's name in the inventory's tab strip (the wider layout's tabs fit at this).
const TAB_W: i64 = 85;

/// The game's own layout, widened so `tabs` tab names fit: the tab box follows the window's
/// right edge and the right column is anchored there, so only the size limits and the tab
/// pages' contents (re-centered) change. Returns the added width.
fn legacy_wider(x: &mut XFile, tabs: i64) -> i64 {
    let dw = (tabs * TAB_W - (STOCK_PAGE.0 + 1)).max(0);
    if dw == 0 {
        return 0;
    }
    let (w, h) = x.get_size("InventoryWindow").unwrap_or((STOCK_INV_W, 495));
    x.set_size("InventoryWindow", w + dw, h);
    for tag in ["MinHSize", "MaxHSize"] {
        if let Some(v) = x.get("InventoryWindow", tag).and_then(|v| v.parse::<i64>().ok()) {
            x.set("InventoryWindow", tag, v + dw);
        }
    }
    // the bag slots under Destroy sit at a fixed spot: move them with the right column
    if let Some((lx, ly)) = x.get_loc("IW_Slots") {
        x.set_loc("IW_Slots", lx + dw, ly);
    }
    for pg in ["IW_InvPage", "IW_PetInvPage", "IW_LoadoutPage", "IW_StoragePage"] {
        let Some(body) = x.body(pg) else { continue };
        if let Some(c) = SIZE_RX.captures(&body) {
            let (pw, ph): (i64, i64) = (c[1].parse().unwrap_or(0), c[2].parse().unwrap_or(0));
            x.set_size(pg, pw + dw, ph);
        }
        let items: Vec<String> = PIECES_RX.captures_iter(&body).map(|c| c[1].rsplit(':').next().unwrap().to_string()).collect();
        for it in items {
            if it.starts_with("EF_") || !x.has(&it) {
                continue;
            }
            shift_piece(x, &it, dw / 2);
        }
    }
    dw
}

/// Bank control strip, two rows (coins + Change / Auto-Bank, then the
/// storage buttons / Done).
fn bank_controls(x: &mut XFile, p: &str, client_w: i64, y1: i64) {
    let right = client_w - 6;
    let y2 = y1 + 28;
    for k in 0..4 {
        let it = format!("{p}_Money{k}");
        if x.has(&it) {
            x.set_loc(&it, 6 + k * 96, y1);
            x.set_size(&it, 92, 24);
            x.set(&it, "TextAlignCenter", "false");
            x.set(&it, "TextAlignRight", "false");
            x.set(&it, "TextOffsetX", 24);
        }
    }
    let row2 = [
        (format!("{p}_AltStorageButton"), 100),
        (format!("{p}_FindItemButton"), 100),
        (format!("{p}_DragonHoard"), 130),
        (format!("{p}_TradeskillDepot"), 140),
    ];
    let row2_end = 6 + row2.iter().map(|r| r.1).sum::<i64>() + 6 * (row2.len() as i64 - 1);
    let change_x = 6 + 3 * 96 + 92 + 6;
    for (it, xx, w) in [(format!("{p}_ChangeButton"), change_x, row2_end - change_x), (format!("{p}_AutoButton"), right - 100, 100)] {
        if x.has(&it) {
            x.set_loc(&it, xx, y1 + 1);
            x.set_size(&it, w, 22);
        }
    }
    let mut xx = 6;
    for (it, w) in &row2 {
        if x.has(it) {
            x.set_loc(it, xx, y2);
            x.set_size(it, *w, 22);
        }
        xx += w + 6;
    }
    let done = format!("{p}_DoneButton");
    if x.has(&done) {
        x.set_loc(&done, right - 100, y2);
        x.set_size(&done, 100, 22);
    }
}

#[allow(clippy::too_many_arguments)]
fn bank_window(
    b: &mut Builder,
    file: &str,
    screen: &str,
    pfx: &str,
    n_bags: usize,
    grid: Option<(i64, i64)>,
    banker: &str,
    ctl: &str,
    hidden: &[String],
) -> Result<()> {
    let cols = bank_colors(b);
    let sizes = b.recipe.bags.bank.clone();
    let x = b.fs.xml(file)?;
    let nl = x.nl;
    let (x0, cy) = (6, 24);
    let (grid_s, w, pitch) = match grid {
        // item slots the size of the inventory's Bags and Bank tabs
        None => (grid_slot_for(INV_BAR_W, 1), bank_window_width(n_bags as i64), S + 5),
        Some((gs, w)) => {
            let gw = (GRID_COLS + 1) * 2 * (gs + 1) - 1 + 6 + 18;
            (gs, w, (S + 5).max((gw - (S + 4)) / (n_bags as i64 - 1)))
        }
    };
    let bar_h = col_height(S, 0);
    let (scroll_y, scroll_h) = (cy + bar_h + 6, 330);
    let y1 = scroll_y + scroll_h + 6;
    let h = y1 + 28 + 22 + 6 + 23;
    x.set_size(screen, w, h);
    x.set_loc(banker, 0, 2);
    x.set_size(banker, w - 14, 20);
    for it in hidden {
        if x.has(it) {
            x.set_loc(it, 0, 0);
            x.set_size(it, 0, 0);
        }
    }
    bank_controls(x, ctl, w - 10, y1);
    let bar: Vec<(String, usize)> = (0..n_bags).map(|i| (format!("inventory/Bank {i}"), i + 1)).collect();
    let (bar_defs, bar_cols) = bag_columns(&format!("{pfx}B"), &bar, nl, &cols, BANK_BASE, pitch, x0, cy, S);
    let bags: Vec<FlowBag> = (0..n_bags)
        .map(|i| (i + 1, Box::new(move |k| format!("inventory/Bank {i}/{k}")) as Box<dyn Fn(usize) -> String>, sizes.get(i).copied().unwrap_or(0) as usize))
        .collect();
    let (g, gp, n) =
        framed_flow(&format!("{pfx}Grid"), &bags, nl, grid_s, (x0, scroll_y), (w - 2 * x0 - 12, scroll_h), &format!("{pfx}G"), (BANK_BASE, BANK_SLOTS));
    x.insert_before_item(screen, &(bar_defs + &g));
    for c in bar_cols {
        x.add_piece(screen, &format!("Screen:{c}"));
    }
    for p in gp {
        x.add_piece(screen, &p);
    }
    b.say(format!("{screen}: {n_bags}-bag bar + color-coded flow ({n} slots), {w}x{h}"));
    Ok(())
}

pub fn banks(b: &mut Builder) -> Result<()> {
    // big bank first sized like the classic NeonNorrath single screen
    if let Ok(x) = b.fs.xml("EQUI_BigBankWnd.xml") {
        x.set_size("BigBankWnd", BANK_W, BANK_H);
    }
    let mut hidden: Vec<String> = vec!["BW_SharedBankLabel".into(), "BW_SharedMoney0".into(), "BW_SharedBankSlot0".into(), "BW_SharedBankSlot1".into()];
    hidden.extend((0..16).map(|i| format!("BW_BankSlot{i}")));
    bank_window(b, "EQUI_BankWnd.xml", "BankWnd", "EF_WCB", 16, None, "BW_BankerName", "BW", &hidden)?;
    let mut hidden: Vec<String> = vec!["BIGB_SharedBankLabel".into(), "BIGB_SharedMoney0".into()];
    hidden.extend((0..6).map(|j| format!("BIGB_SharedBankSlot{j}")));
    hidden.extend((0..24).map(|i| format!("BIGB_BankSlot{i}")));
    bank_window(b, "EQUI_BigBankWnd.xml", "BigBankWnd", "EF_WBB", BANK_SLOTS, Some((grid_slot_for(1007 - 24, 2), 1007)), "BIGB_BankerName", "BIGB", &hidden)?;
    Ok(())
}

// ------------------------------------------------------------ outputfile

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputFile {
    pub file: String,
    pub character: String,
    pub modified: String,
    pub inventory: Vec<u8>,
    pub bank: Vec<u8>,
    pub inventory_bags: Vec<String>,
    pub bank_bags: Vec<String>,
}

/// Bag sizes from a `/outputfile inventory` file (Name_server-Inventory.txt).
pub fn read_outputfile(path: &Path) -> Result<OutputFile> {
    let modified = std::fs::metadata(path)
        .and_then(|m| m.modified())
        .map(|t| chrono::DateTime::<chrono::Local>::from(t).format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_default();
    let mut o = parse_outputfile(&path.file_name().unwrap().to_string_lossy(), &std::fs::read(path)?)?;
    o.file = path.to_string_lossy().to_string();
    o.modified = modified;
    Ok(o)
}

/// The same from the file's name and contents (no path or date).
pub fn parse_outputfile(name: &str, raw: &[u8]) -> Result<OutputFile> {
    let t = crate::xml::latin1(raw);
    let mut inv = vec![0u8; 12];
    let mut bank = vec![0u8; BANK_SLOTS];
    let mut inv_names = vec![String::new(); 12];
    let mut bank_names = vec![String::new(); BANK_SLOTS];
    let gen = regex::Regex::new(r"^General (\d+)$").unwrap();
    let bk = regex::Regex::new(r"^Bank(\d+)$").unwrap();
    let mut found = false;
    for line in t.lines() {
        let f: Vec<&str> = line.trim_end_matches('\r').split('\t').collect();
        if f.len() < 5 {
            continue;
        }
        let slots: u8 = f[4].trim().parse::<u32>().unwrap_or(0).min(crate::recipe::MAX_BAG_SLOTS as u32) as u8;
        if let Some(c) = gen.captures(f[0]) {
            let i: usize = c[1].parse().unwrap_or(0);
            if (1..=12).contains(&i) {
                inv[i - 1] = slots;
                inv_names[i - 1] = f[1].to_string();
                found = true;
            }
        } else if let Some(c) = bk.captures(f[0]) {
            let i: usize = c[1].parse().unwrap_or(0);
            if (1..=BANK_SLOTS).contains(&i) {
                bank[i - 1] = slots;
                bank_names[i - 1] = f[1].to_string();
                found = true;
            }
        }
    }
    if !found {
        anyhow::bail!("That file has no bag information. Make it in game with /outputfile inventory");
    }
    let character = name.trim_end_matches("-Inventory.txt").replace('_', " (") + ")";
    Ok(OutputFile { file: name.to_string(), character, modified: String::new(), inventory: inv, bank, inventory_bags: inv_names, bank_bags: bank_names })
}

/// Every `*-Inventory.txt` in the game folder, newest first.
pub fn find_outputfiles(game: &Path) -> Vec<OutputFile> {
    let mut out = vec![];
    if let Ok(rd) = std::fs::read_dir(game) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            if n.ends_with("-Inventory.txt") {
                if let Ok(o) = read_outputfile(&e.path()) {
                    out.push(o);
                }
            }
        }
    }
    out.sort_by(|a, b| b.modified.cmp(&a.modified));
    out
}
