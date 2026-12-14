//! The group window: either the game's (it grows as members join) or every
//! member row always shown (a party is you and 3, a raid you and 7), with
//! the F keys that target each one (F1 you, F2..F8 the members), medallions,
//! and a panel down the right side with the player window's stats and item
//! slots. A row for yourself on top works with either.
//!
//! The game has one group window layout. It lists a window size for each
//! number of members (`Size` alone, `GroupSize1..11`) and every member's
//! row is a fixed set of pieces 42 px apart, so rows are added at the top by
//! moving every top-anchored piece down, and medallions on the left by
//! moving every left-anchored row piece right.

use super::player_layouts::slot_bg;
use crate::build::Builder;
use crate::features::heraldry::trim;
use crate::paint::heraldry::{self as H, Frame};
use crate::xml::{rx, XFile};
use anyhow::Result;

const TOP: &str = "GroupWindow";
/// One member row.
const ROW: i64 = 42;
/// The Invite / Disband strip under the rows.
const BUTTONS: i64 = 38;
/// Medallion column width and medallion size.
const MED_W: i64 = 32;
const MED: i64 = 28;
const MAX_ROWS: u32 = 11;
/// Member rows when they're always shown: the whole raid (you and 7).
const RAID: i64 = 7;
/// Room the window's title bar and borders take from its height.
const PANEL_CHROME: i64 = 28;
/// The panel's stat column width, row height, gaps and padding.
const COL_W: i64 = 118;
const RH: i64 = 13;
const GAP: i64 = 8;
const PAD: i64 = 4;
/// Room for a scroll area's scrollbar.
const SCROLL_W: i64 = 16;
/// The resizable window's scroll areas.
const ROWS_AREA: &str = "EF_GWRows";

/// A see-through scroll area holding `kids`, tied to the window's edges.
#[allow(clippy::too_many_arguments)]
fn scroll_area(nl: &str, item: &str, kids: &[String], top: i64, bottom: i64, l: i64, r: i64, to_left: bool) -> String {
    let lf = if to_left { "true" } else { "false" };
    let mut d = format!(
        "\t<Screen item = \"{item}\">{nl}\t\t<ScreenID>{item}</ScreenID>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}\t\t<Style_VScroll>true</Style_VScroll>{nl}\t\t<Style_AutoVScroll>true</Style_AutoVScroll>{nl}\t\t<Style_Transparent>true</Style_Transparent>{nl}\t\t<Style_Border>false</Style_Border>{nl}\t\t<Style_Titlebar>false</Style_Titlebar>{nl}\t\t<AutoStretch>true</AutoStretch>{nl}\t\t<TopAnchorToTop>true</TopAnchorToTop>{nl}\t\t<BottomAnchorToTop>false</BottomAnchorToTop>{nl}\t\t<LeftAnchorToLeft>{lf}</LeftAnchorToLeft>{nl}\t\t<RightAnchorToLeft>{lf}</RightAnchorToLeft>{nl}\t\t<TopAnchorOffset>{top}</TopAnchorOffset>{nl}\t\t<BottomAnchorOffset>{bottom}</BottomAnchorOffset>{nl}\t\t<LeftAnchorOffset>{l}</LeftAnchorOffset>{nl}\t\t<RightAnchorOffset>{r}</RightAnchorOffset>{nl}"
    );
    for k in kids {
        d += &format!("\t\t<Pieces>{k}</Pieces>{nl}");
    }
    d + &format!("\t</Screen>{nl}")
}

/// Take `kids` out of the window's own pieces (they move into a scroll area).
fn drop_pieces(x: &mut XFile, kids: &[String]) {
    let Some(body) = x.body(TOP) else { return };
    let mut nb = body.clone();
    for k in kids {
        let r = regex::Regex::new(&format!(r"[ \t]*<Pieces>\s*{}\s*</Pieces>[ \t]*\r?\n?", regex::escape(k))).unwrap();
        nb = r.replace(&nb, "").to_string();
    }
    if nb != body {
        x.put_body(TOP, &nb);
    }
}

/// Grow every `GroupSize{n}` of `item` by dw x dh (the per-member-count sizes
/// of the group window; nothing in other windows).
pub(crate) fn bump_group_sizes(x: &mut XFile, item: &str, dw: i64, dh: i64) {
    if dw == 0 && dh == 0 {
        return;
    }
    for n in 1..=MAX_ROWS {
        let tag = format!("GroupSize{n}");
        let Some((cx, cy)) = group_size(x, item, &tag) else { continue };
        x.set_field(item, &format!("{tag}/CX"), cx + dw);
        x.set_field(item, &format!("{tag}/CY"), cy + dh);
    }
}

fn group_size(x: &XFile, item: &str, tag: &str) -> Option<(i64, i64)> {
    let (s, e) = x.span(item, None)?;
    let m = crate::xml::latin1(&x.masked()[s..e]);
    let c = rx(&format!(r"<{tag}>\s*<CX>(\d+)</CX>\s*<CY>(\d+)</CY>")).captures(m.as_bytes())?;
    Some((crate::xml::cap(&c, 1).parse().ok()?, crate::xml::cap(&c, 2).parse().ok()?))
}

fn size(x: &XFile, item: &str) -> (i64, i64) {
    let Some((s, e)) = x.span(item, None) else { return (167, 42) };
    let m = crate::xml::latin1(&x.masked()[s..e]);
    rx(r"<Size>\s*<CX>(\d+)</CX>\s*<CY>(\d+)</CY>")
        .captures(m.as_bytes())
        .map(|c| (crate::xml::cap(&c, 1).parse().unwrap_or(167), crate::xml::cap(&c, 2).parse().unwrap_or(42)))
        .unwrap_or((167, 42))
}

fn flag(x: &XFile, item: &str, tag: &str) -> bool {
    x.get(item, tag).map(|v| v.trim().eq_ignore_ascii_case("true")).unwrap_or(true)
}

fn int(x: &XFile, item: &str, tag: &str) -> i64 {
    x.get(item, tag).and_then(|v| v.trim().parse().ok()).unwrap_or(0)
}

fn pieces(x: &XFile, screen: &str) -> Vec<String> {
    let body = x.body(screen).unwrap_or_default();
    rx(r"<Pieces>\s*(?:\w+:)?([^<\s]+)\s*</Pieces>").captures_iter(body.as_bytes()).map(|c| crate::xml::cap(&c, 1)).collect()
}

fn stretches(x: &XFile, item: &str) -> bool {
    x.get(item, "AutoStretch").is_some_and(|v| v.trim().eq_ignore_ascii_case("true"))
}

/// A copy of element `item` named `new` with another EQType.
fn copy_as(x: &XFile, item: &str, new: &str, eq: u32) -> Option<String> {
    let m = x.masked();
    let open = rx(&format!(r#"<(\w+)\s+item\s*=\s*"{}"\s*>"#, crate::xml::esc(item)));
    let c = open.captures(&m)?;
    let tag = crate::xml::latin1(&c[1]);
    let start = c.get(0)?.start();
    let (_, body_end) = x.span(item, None)?;
    let close = format!("</{tag}>");
    let end = body_end + close.len();
    if x.t.get(body_end..end)? != close.as_bytes() {
        return None;
    }
    let text = crate::xml::latin1(&x.t[start..end]);
    let text = text.replacen(&format!("\"{item}\""), &format!("\"{new}\""), 1);
    let text = rx(r"<ScreenID>[^<]*</ScreenID>").replace(text.as_bytes(), format!("<ScreenID>{new}</ScreenID>").as_bytes()).to_vec();
    let text = rx(r"<EQType>\d+</EQType>").replace(&text, format!("<EQType>{eq}</EQType>").as_bytes()).to_vec();
    Some(format!("\t{}{}", crate::xml::latin1(&text), x.nl))
}

/// A label at a fixed spot.
#[allow(clippy::too_many_arguments)]
fn label(nl: &str, item: &str, text: &str, x: i64, y: i64, w: i64, h: i64, font: u32, c: (u8, u8, u8)) -> String {
    format!("\t<Label item = \"{item}\">{nl}\t\t<ScreenID>{item}</ScreenID>{nl}\t\t<Font>{font}</Font>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}\t\t<Location>{nl}\t\t\t<X>{x}</X>{nl}\t\t\t<Y>{y}</Y>{nl}\t\t</Location>{nl}\t\t<Size>{nl}\t\t\t<CX>{w}</CX>{nl}\t\t\t<CY>{h}</CY>{nl}\t\t</Size>{nl}\t\t<Text>{text}</Text>{nl}\t\t<TextColor>{nl}\t\t\t<R>{}</R>{nl}\t\t\t<G>{}</G>{nl}\t\t\t<B>{}</B>{nl}\t\t</TextColor>{nl}\t\t<NoWrap>true</NoWrap>{nl}\t\t<AlignCenter>true</AlignCenter>{nl}\t\t<AlignVCenter>true</AlignVCenter>{nl}\t\t<FontShadow>true</FontShadow>{nl}\t\t<Style_Tooltip>false</Style_Tooltip>{nl}\t</Label>{nl}", c.0, c.1, c.2)
}

fn picture(nl: &str, item: &str, anim: &str, x: i64, y: i64, s: i64) -> String {
    format!("\t<StaticAnimation item = \"{item}\">{nl}\t\t<ScreenID>{item}</ScreenID>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}\t\t<Location>{nl}\t\t\t<X>{x}</X>{nl}\t\t\t<Y>{y}</Y>{nl}\t\t</Location>{nl}\t\t<Size>{nl}\t\t\t<CX>{s}</CX>{nl}\t\t\t<CY>{s}</CY>{nl}\t\t</Size>{nl}\t\t<Animation>{anim}</Animation>{nl}\t</StaticAnimation>{nl}")
}

pub fn group_window(b: &mut Builder) -> Result<()> {
    let g = b.recipe.group.clone();
    let pw = b.recipe.player_window.clone();
    // F keys, medallions and the side panel need the rows to stay put
    let always = g.slots > 0;
    // the medallions carry the F keys, so they come with them
    let f_keys = always && g.f_keys;
    let medal = f_keys && g.style == "medallion";
    if medal {
        let t = trim(b);
        let img = H::round_socket(MED as u32, MED as u32, Frame::Empty, 12, &t);
        let mut tex = image::RgbaImage::new(32, 32);
        crate::img::ops::blit(&mut tex, &img, 0, 0);
        b.in_part("exact", |b| b.register_texture("eqlf_groupmedal.tga", tex, false))?;
        b.add_anim("A_EFGroupMedal", &[("eqlf_groupmedal.tga".into(), 0, 0, MED as u32, MED as u32, 1000)])?;
    }
    let x = b.fs.xml("EQUI_GroupWindow.xml")?;
    if !x.has(TOP) || !x.has("GW_Gauge1") {
        b.say("group window: the game's layout isn't the one we know, left as it is");
        return Ok(());
    }
    let nl = x.nl;
    let mw = if medal { MED_W } else { 0 };
    let kids = pieces(x, TOP);
    // the member rows are the pieces tied to the top
    let rows: Vec<String> = kids.iter().filter(|k| if stretches(x, k) { flag(x, k, "TopAnchorToTop") } else { true }).cloned().collect();

    // what goes above the members
    let mut defs = String::new();
    let mut added: Vec<String> = vec![];
    let mut p = 0i64;
    if g.you {
        for (src, new, eq) in [("GW_Gauge1", "EF_GWYouHP", 1), ("GW_ManaGauge1", "EF_GWYouMana", 2), ("GW_STAGauge1", "EF_GWYouEnd", 3), ("GW_HPLabel1", "EF_GWYouHPPct", 19)] {
            if let Some(d) = copy_as(x, src, new, eq) {
                defs += &d;
                added.push(new.to_string());
            }
        }
        p = ROW;
    }

    // move the member rows down past our rows and right past the medallions
    for k in &rows {
        if stretches(x, k) {
            for (to, off) in [("TopAnchorToTop", "TopAnchorOffset"), ("BottomAnchorToTop", "BottomAnchorOffset")] {
                if p > 0 && flag(x, k, to) {
                    let v = int(x, k, off);
                    x.set(k, off, v + p);
                }
            }
            if mw > 0 && flag(x, k, "LeftAnchorToLeft") {
                let v = int(x, k, "LeftAnchorOffset");
                x.set(k, "LeftAnchorOffset", v + mw);
            }
        } else {
            let (lx, ly) = (int(x, k, "X"), int(x, k, "Y"));
            if p > 0 {
                x.set_field(k, "Location/Y", ly + p);
            }
            if mw > 0 {
                x.set_field(k, "Location/X", lx + mw);
            }
        }
    }
    // medallions and F keys: you (F1), then members 1..5 (F2..F6)
    let gold = (232, 206, 140);
    // (only in the rows always shown: more would sit over the buttons)
    let n_rows = RAID;
    for r in 0..=n_rows {
        let top = if r == 0 {
            if !g.you {
                continue;
            }
            0
        } else {
            p + (r - 1) * ROW
        };
        let key = if f_keys && r <= RAID { format!("F{}", r + 1) } else { String::new() };
        if medal {
            let it = format!("EF_GWMedal{r}");
            defs += &picture(nl, &it, "A_EFGroupMedal", 2, top + 3, MED);
            added.push(it);
            if !key.is_empty() {
                let it = format!("EF_GWKey{r}");
                defs += &label(nl, &it, &key, 2, top + 3, MED, MED, 2, gold);
                added.push(it);
            }
        } else if !key.is_empty() {
            let it = format!("EF_GWKey{r}");
            defs += &label(nl, &it, &key, 1, top + 1, 18, 13, 1, gold);
            added.push(it);
        }
    }

    x.insert_before_item(TOP, &defs);
    for a in &added {
        x.add_piece(TOP, a);
    }
    // your bar would show your first and last name, which wraps onto the
    // bar: the bar's text goes (as the game's pet window does it) and a
    // one-line name label sits where it was
    if x.has("EF_GWYouHP") {
        // the name goes where the bar's text was (some skins push it right
        // to leave room for the F keys)
        let (tx, ty) = (int(x, "EF_GWYouHP", "TextOffsetX").max(0), int(x, "EF_GWYouHP", "TextOffsetY").clamp(0, 10));
        x.set("EF_GWYouHP", "TextOffsetX", -1000);
        x.set("EF_GWYouHP", "TextOffsetY", -1000);
        let top = int(x, "EF_GWYouHP", "TopAnchorOffset") + ty;
        let (l, r) = (int(x, "EF_GWYouHP", "LeftAnchorOffset"), int(x, "EF_GWYouHP", "RightAnchorOffset"));
        let l = if flag(x, "EF_GWYouHP", "LeftAnchorToLeft") { l + tx } else { l - tx };
        let (lf, rf) = (flag(x, "EF_GWYouHP", "LeftAnchorToLeft"), flag(x, "EF_GWYouHP", "RightAnchorToLeft"));
        let name = format!(
            "\t<Label item = \"EF_GWYouName\">{nl}\t\t<ScreenID>EF_GWYouName</ScreenID>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}\t\t<Location>{nl}\t\t\t<X>{l}</X>{nl}\t\t\t<Y>{top}</Y>{nl}\t\t</Location>{nl}\t\t<Size>{nl}\t\t\t<CX>120</CX>{nl}\t\t\t<CY>14</CY>{nl}\t\t</Size>{nl}\t\t<Text></Text>{nl}\t\t<TextColor>{nl}\t\t\t<R>240</R>{nl}\t\t\t<G>240</G>{nl}\t\t\t<B>240</B>{nl}\t\t</TextColor>{nl}\t\t<AutoStretch>true</AutoStretch>{nl}\t\t<TopAnchorToTop>true</TopAnchorToTop>{nl}\t\t<BottomAnchorToTop>true</BottomAnchorToTop>{nl}\t\t<LeftAnchorToLeft>{lf}</LeftAnchorToLeft>{nl}\t\t<RightAnchorToLeft>{rf}</RightAnchorToLeft>{nl}\t\t<TopAnchorOffset>{top}</TopAnchorOffset>{nl}\t\t<BottomAnchorOffset>{}</BottomAnchorOffset>{nl}\t\t<LeftAnchorOffset>{l}</LeftAnchorOffset>{nl}\t\t<RightAnchorOffset>{r}</RightAnchorOffset>{nl}\t\t<EQType>1</EQType>{nl}\t\t<NoWrap>true</NoWrap>{nl}\t</Label>{nl}",
            top + 14
        );
        x.insert_before_item(TOP, &name);
        x.add_piece(TOP, "EF_GWYouName");
    }
    // our row's pieces were copied from member 1's, so they move right with the members
    if mw > 0 {
        for k in ["EF_GWYouHP", "EF_GWYouMana", "EF_GWYouEnd", "EF_GWYouHPPct", "EF_GWYouName"] {
            if x.has(k) && flag(x, k, "LeftAnchorToLeft") {
                let v = int(x, k, "LeftAnchorOffset");
                x.set(k, "LeftAnchorOffset", v + mw);
            }
        }
    }

    // resizable: the rows (ours too) go into a scroll area above the buttons
    let resizable = always && g.resizable;
    if resizable {
        let kids: Vec<String> = pieces(x, TOP).into_iter().filter(|k| if stretches(x, k) { flag(x, k, "TopAnchorToTop") } else { true }).collect();
        drop_pieces(x, &kids);
        x.insert_before_item(TOP, &scroll_area(nl, ROWS_AREA, &kids, 0, BUTTONS, 0, 0, true).replace("<RightAnchorToLeft>true</RightAnchorToLeft>", "<RightAnchorToLeft>false</RightAnchorToLeft>"));
        x.add_piece(TOP, ROWS_AREA);
    }

    // the panel's sections, in the picked order around the rows: pieces
    // tied to the left edge move right by what's on the left, pieces tied
    // to the right edge move in by what's on the right
    let (mut left_w, mut right_w) = (0, 0);
    if always && g.side_panel {
        let lay = layout(&g, &pw, p + RAID * ROW + BUTTONS - PANEL_CHROME, resizable);
        (left_w, right_w) = (lay.left_w, lay.right_w);
        if left_w + right_w > 0 {
            for k in pieces(x, TOP) {
                if stretches(x, &k) {
                    for (to, off) in [("LeftAnchorToLeft", "LeftAnchorOffset"), ("RightAnchorToLeft", "RightAnchorOffset")] {
                        let by = if flag(x, &k, to) { left_w } else { right_w };
                        if by > 0 {
                            let v = int(x, &k, off);
                            x.set(&k, off, v + by);
                        }
                    }
                } else if left_w > 0 {
                    let lx = int(x, &k, "X");
                    x.set_field(&k, "Location/X", lx + left_w);
                }
            }
            let mut defs = String::new();
            let mut names = vec![];
            for part in &lay.parts {
                let side = if part.left { left_w } else { right_w };
                let mut kids = vec![];
                for (bx, by, blk) in &part.placed {
                    for pc in &blk.pieces {
                        // in a scroll area its pieces are placed inside it
                        let (d, item) = if resizable { pc.xml(nl, *bx, *by, 0, true) } else { pc.xml(nl, part.x0 + bx, *by, side, part.left) };
                        defs += &d;
                        kids.push(item);
                    }
                }
                if resizable {
                    let (l, r) = if part.left { (part.x0, part.x0 + part.w) } else { (side - part.x0, side - part.x0 - part.w) };
                    let area = format!("EF_GW{}Area", part.id);
                    defs += &scroll_area(nl, &area, &kids, 0, 0, l, r, part.left);
                    names.push(area);
                } else {
                    names.extend(kids);
                }
            }
            x.insert_before_item(TOP, &defs);
            for n in &names {
                x.add_piece(TOP, n);
            }
        }
    }
    let side = left_w + right_w;

    // window sizes: our row on top, the medallion column, the side panel,
    // and with all rows shown every member count uses the same height (more
    // members than that still get their rows)
    let (w, h) = size(x, TOP);
    let fixed = if always { RAID } else { 0 };
    let height = |n: i64| p + n * ROW + BUTTONS;
    if resizable {
        // the player drags the height; the game's per-member sizes would
        // undo that whenever someone joins, so they go
        let width = w + mw + side;
        x.set_size(TOP, width, height(fixed));
        for n in 1..=MAX_ROWS as i64 {
            x.remove(TOP, &format!("GroupSize{n}"));
        }
        x.set(TOP, "Style_Sizable", "true");
        x.set(TOP, "MinHSize", width);
        x.set(TOP, "MinVSize", ROW + BUTTONS + 24);
    } else if fixed > 0 {
        x.set_size(TOP, w + mw + side, height(fixed));
        for n in 1..=MAX_ROWS as i64 {
            let tag = format!("GroupSize{n}");
            if group_size(x, TOP, &tag).is_some() {
                x.set_field(TOP, &format!("{tag}/CX"), w + mw + side);
                x.set_field(TOP, &format!("{tag}/CY"), height(n.max(fixed)));
            }
        }
    } else {
        x.set_size(TOP, w + mw, h + p);
        bump_group_sizes(x, TOP, mw, p);
    }
    b.say(format!(
        "group window: {}{}{}{}{}{}",
        if fixed > 0 { format!("all {fixed} member rows always shown") } else { "rows as members join".into() },
        if f_keys { ", F keys" } else { "" },
        if g.you { ", your row" } else { "" },
        if side > 0 { ", character panel" } else { "" },
        if resizable { ", resizable" } else { "" },
        if medal { ", medallions" } else { "" },
    ));
    Ok(())
}

// ------------------------------------------------------------- the panel

const CAPTION: (u8, u8, u8) = (190, 190, 205);
const VALUE: (u8, u8, u8) = (255, 255, 255);
/// The inventory window's section headings.
const HEADING: (u8, u8, u8) = (138, 163, 255);

/// One piece of the panel, placed inside its block.
#[derive(Clone, Debug)]
enum Piece {
    Label { item: String, eq: Option<u32>, text: String, x: i64, y: i64, w: i64, align: char, color: (u8, u8, u8) },
    Slot { item: String, n: u32, x: i64, y: i64, s: i64 },
}

impl Piece {
    /// The element, tied to the panel's edge of the window (`side` px wide).
    fn xml(&self, nl: &str, bx: i64, by: i64, side: i64, left: bool) -> (String, String) {
        let (item, x, y, w, h) = match self {
            Piece::Label { item, x, y, w, .. } => (item, *x, *y, *w, RH),
            Piece::Slot { item, x, y, s, .. } => (item, *x, *y, *s, *s),
        };
        let (x, y) = (bx + x, by + y);
        let (l, r) = if left { (x, x + w) } else { (side - x, side - x - w) };
        let lf = if left { "true" } else { "false" };
        let anchors = format!(
            "\t\t<AutoStretch>true</AutoStretch>{nl}\t\t<TopAnchorToTop>true</TopAnchorToTop>{nl}\t\t<BottomAnchorToTop>true</BottomAnchorToTop>{nl}\t\t<LeftAnchorToLeft>{lf}</LeftAnchorToLeft>{nl}\t\t<RightAnchorToLeft>{lf}</RightAnchorToLeft>{nl}\t\t<TopAnchorOffset>{y}</TopAnchorOffset>{nl}\t\t<BottomAnchorOffset>{}</BottomAnchorOffset>{nl}\t\t<LeftAnchorOffset>{l}</LeftAnchorOffset>{nl}\t\t<RightAnchorOffset>{r}</RightAnchorOffset>{nl}",
            y + h
        );
        let head = format!("\t\t<ScreenID>{item}</ScreenID>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}\t\t<Location>{nl}\t\t\t<X>{x}</X>{nl}\t\t\t<Y>{y}</Y>{nl}\t\t</Location>{nl}\t\t<Size>{nl}\t\t\t<CX>{w}</CX>{nl}\t\t\t<CY>{h}</CY>{nl}\t\t</Size>{nl}");
        let d = match self {
            Piece::Label { eq, text, align, color, .. } => {
                let eq = eq.map(|e| format!("\t\t<EQType>{e}</EQType>{nl}")).unwrap_or_default();
                let al = match align {
                    'R' => format!("\t\t<AlignRight>true</AlignRight>{nl}"),
                    'C' => format!("\t\t<AlignCenter>true</AlignCenter>{nl}"),
                    _ => String::new(),
                };
                format!(
                    "\t<Label item = \"{item}\">{nl}{head}\t\t<Font>2</Font>{nl}\t\t<Text>{text}</Text>{nl}\t\t<TextColor>{nl}\t\t\t<R>{}</R>{nl}\t\t\t<G>{}</G>{nl}\t\t\t<B>{}</B>{nl}\t\t</TextColor>{nl}{anchors}{eq}\t\t<NoWrap>true</NoWrap>{nl}{al}\t\t<FontShadow>true</FontShadow>{nl}\t</Label>{nl}",
                    color.0, color.1, color.2
                )
            }
            Piece::Slot { n, .. } => format!(
                "\t<InvSlot item = \"{item}\">{nl}{head}{anchors}\t\t<Background>{}</Background>{nl}\t\t<EQType>inventory/Equip {n}</EQType>{nl}\t</InvSlot>{nl}",
                slot_bg(*n)
            ),
        };
        (d, item.clone())
    }
}

/// A heading with its rows, or a block of slots: kept together in a column.
#[derive(Clone, Debug, Default)]
struct Block {
    w: i64,
    h: i64,
    pieces: Vec<Piece>,
}

impl Block {
    fn heading(&mut self, id: &str, text: &str) {
        self.pieces.push(Piece::Label { item: format!("EF_GWP_{id}Head"), eq: None, text: text.into(), x: 0, y: self.h, w: COL_W, align: 'L', color: HEADING });
        self.h += RH + 1;
    }

    fn stat(&mut self, id: &str, caption: &str, eq: &[u32]) {
        let (y, w, r) = (self.h, COL_W, format!("EF_GWP_{id}"));
        let lab = |item: String, eq: Option<u32>, text: &str, x: i64, x1: i64, align: char, color| Piece::Label { item, eq, text: text.into(), x, y, w: x1 - x, align, color };
        if eq.len() == 2 {
            let capw = 40;
            let mid = capw + (w - capw) / 2;
            self.pieces.push(lab(format!("{r}Cap"), None, caption, 2, capw, 'L', CAPTION));
            self.pieces.push(lab(format!("{r}Cur"), Some(eq[0]), "", capw, mid - 3, 'R', VALUE));
            self.pieces.push(lab(format!("{r}Sl"), None, "/", mid - 3, mid + 3, 'C', CAPTION));
            self.pieces.push(lab(format!("{r}Max"), Some(eq[1]), "", mid + 3, w, 'L', VALUE));
        } else {
            self.pieces.push(lab(format!("{r}Cap"), None, caption, 2, w - 30, 'L', CAPTION));
            self.pieces.push(lab(format!("{r}Val"), Some(eq[0]), "", 60, w - 2, 'R', VALUE));
        }
        self.h += RH;
    }

    fn slots(&mut self, id: &str, rows: &[&[u32]], s: i64) {
        let pitch = s + 3;
        let y0 = self.h;
        for (r, row) in rows.iter().enumerate() {
            for (c, n) in row.iter().enumerate() {
                self.pieces.push(Piece::Slot { item: format!("EF_GWP_{id}{n}"), n: *n, x: c as i64 * pitch, y: y0 + r as i64 * pitch, s });
            }
        }
        let cols = rows.iter().map(|r| r.len()).max().unwrap_or(0) as i64;
        self.w = self.w.max(cols * pitch - 3);
        self.h += rows.len() as i64 * pitch - 3;
    }
}

/// A section: id, heading, and its (stat id, caption) rows.
type Section = (&'static str, &'static str, &'static [(&'static str, &'static str)]);

/// The inventory window's stats, in its sections, with its captions.
const SECTIONS: [Section; 7] = [
    ("Vitals", "Vitals", &[("hp", "HP"), ("mana", "Mana"), ("endurance", "End")]),
    ("Combat", "Combat", &[("ac", "Armor Class"), ("atk", "Attack"), ("haste", "Haste"), ("speed", "Velocity"), ("avoidance", "Avoidance"), ("accuracy", "Accuracy")]),
    ("Regen", "Regeneration", &[("hpRegen", "Health"), ("manaRegen", "Mana"), ("endRegen", "Endurance")]),
    ("Progress", "Progress", &[("weight", "Weight"), ("exp", "Experience"), ("aaExp", "AA Exp"), ("aaUnspent", "AA Points")]),
    ("Stats", "Stats", &[("str", "Strength"), ("sta", "Stamina"), ("agi", "Agility"), ("dex", "Dexterity"), ("wis", "Wisdom"), ("int", "Intelligence"), ("cha", "Charisma")]),
    ("Resists", "Resists", &[("magic", "Magic"), ("fire", "Fire"), ("cold", "Cold"), ("disease", "Disease"), ("poison", "Poison"), ("corruption", "Corruption")]),
    ("Mods", "Modifiers", &[("heal", "Heal Amount"), ("spellDamage", "Spell Damage"), ("spellShield", "Spell Shield"), ("shielding", "Shielding"), ("damageShield", "Dmg Shield"), ("strikethrough", "Strikethrough"), ("luck", "Luck")]),
];

/// The equipment slots in paper-doll order (in rows of 4: ears and head,
/// neck to back, wrists to hands, weapons and rings, chest to waist, then
/// charm, power source and ammo), and the bags.
const EQUIP_ORDER: [u32; 23] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 0, 21, 22];
const BAG_ORDER: [u32; 12] = [23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34];

fn eq_of(id: &str) -> Option<&'static [u32]> {
    crate::recipe::STAT_ROWS.iter().find(|r| r.0 == id).map(|r| r.2)
}

fn caption_of(id: &str) -> String {
    SECTIONS.iter().flat_map(|s| s.2.iter()).find(|r| r.0 == id).map(|r| r.1.to_string())
        .or_else(|| crate::recipe::STAT_ROWS.iter().find(|r| r.0 == id).map(|r| r.1.to_string()))
        .unwrap_or_default()
}

fn stat_blocks(g: &crate::recipe::Group, pw: &crate::recipe::PlayerWindow) -> Vec<Block> {
    let mut out = vec![];
    if !g.you_stats {
        return out;
    }
    // who you are: name, then level and class
    let mut who = Block { w: COL_W, ..Block::default() };
    who.pieces.push(Piece::Label { item: "EF_GWP_Name".into(), eq: Some(1), text: String::new(), x: 2, y: 0, w: COL_W - 2, align: 'L', color: (240, 225, 170) });
    who.pieces.push(Piece::Label { item: "EF_GWP_Level".into(), eq: Some(2), text: String::new(), x: 2, y: RH, w: 22, align: 'L', color: VALUE });
    who.pieces.push(Piece::Label { item: "EF_GWP_Class".into(), eq: Some(3), text: String::new(), x: 24, y: RH, w: COL_W - 24, align: 'L', color: CAPTION });
    who.h = 2 * RH;
    out.push(who);
    if g.stats_mode == "picked" {
        let ids = g.stats.clone().unwrap_or_else(|| pw.stats.clone());
        let mut blk = Block { w: COL_W, ..Block::default() };
        blk.heading("Picked", "Stats");
        for row in crate::recipe::STAT_ROWS.iter().filter(|r| ids.iter().any(|i| i == r.0)) {
            blk.stat(row.0, &caption_of(row.0), row.2);
        }
        out.push(blk);
    } else {
        for (id, head, rows) in SECTIONS {
            if g.sections.as_ref().is_some_and(|v| !v.iter().any(|x| x == id)) {
                continue;
            }
            let mut blk = Block { w: COL_W, ..Block::default() };
            blk.heading(id, head);
            for (sid, cap) in rows {
                if let Some(eq) = eq_of(sid) {
                    blk.stat(sid, cap, eq);
                }
            }
            out.push(blk);
        }
    }
    out
}

/// The picked slots in rows of 4 (all of them: the paper doll).
fn slot_rows(order: &[u32], picked: &Option<Vec<u32>>) -> Vec<Vec<u32>> {
    let ids: Vec<u32> = order.iter().copied().filter(|n| picked.as_ref().is_none_or(|v| v.contains(n))).collect();
    ids.chunks(4).map(|c| c.to_vec()).collect()
}

fn item_blocks(g: &crate::recipe::Group) -> Vec<Block> {
    let s = (g.slot_size.clamp(20, 40)) as i64;
    let mut out = vec![];
    for (on, id, head, order, picked) in [(g.equipment, "Equip", "Equipment", &EQUIP_ORDER[..], &g.equip_slots), (g.bags, "Bag", "Bags", &BAG_ORDER[..], &g.bag_slots)] {
        let rows = slot_rows(order, picked);
        if on && !rows.is_empty() {
            let rr: Vec<&[u32]> = rows.iter().map(|r| r.as_slice()).collect();
            let mut blk = Block::default();
            blk.heading(id, head);
            blk.slots(id, &rr, s);
            out.push(blk);
        }
    }
    out
}

/// The sections around the rows, as the player ordered them ("group",
/// "stats", "items"); anything missing goes after.
fn order(g: &crate::recipe::Group) -> Vec<&'static str> {
    const ALL: [&str; 3] = ["group", "stats", "items"];
    let mut v: Vec<&'static str> = vec![];
    for k in g.order.iter().filter_map(|o| ALL.iter().find(|a| *a == o).copied()).chain(ALL) {
        if !v.contains(&k) {
            v.push(k);
        }
    }
    v
}

/// One section beside the rows: its blocks, its width, which side of the
/// rows it's on and how far into that side it starts.
struct Part {
    id: &'static str,
    placed: Vec<(i64, i64, Block)>,
    left: bool,
    x0: i64,
    w: i64,
}

struct Layout {
    parts: Vec<Part>,
    left_w: i64,
    right_w: i64,
}

fn layout(g: &crate::recipe::Group, pw: &crate::recipe::PlayerWindow, avail: i64, scroll: bool) -> Layout {
    let ord = order(g);
    let gi = ord.iter().position(|k| *k == "group").unwrap_or(0);
    let mut lay = Layout { parts: vec![], left_w: 0, right_w: 0 };
    for (i, k) in ord.iter().enumerate() {
        let (id, blocks) = match *k {
            "stats" => ("Stats", stat_blocks(g, pw)),
            "items" => ("Items", item_blocks(g)),
            _ => continue,
        };
        // one column of stats, scrolled through
        let tall = if scroll && g.one_column && id == "Stats" { i64::MAX / 4 } else { avail };
        let (placed, w) = pack(&blocks, tall);
        if w == 0 {
            continue;
        }
        let w = if scroll { w + SCROLL_W } else { w };
        let left = i < gi;
        let at = if left { &mut lay.left_w } else { &mut lay.right_w };
        lay.parts.push(Part { id, placed, left, x0: *at, w });
        *at += w;
    }
    lay
}

type Column = (Vec<(i64, Block)>, i64, i64);

/// Blocks into columns no taller than `avail`: each into the first column it
/// fits (your name stays on top of the first). Returns each block's spot and
/// the section's width (0 = empty).
fn pack(blocks: &[Block], avail: i64) -> (Vec<(i64, i64, Block)>, i64) {
    let is_slots = |b: &Block| b.pieces.iter().any(|p| matches!(p, Piece::Slot { .. }));
    // each column: its blocks with their y, the height used, its width
    let mut cols: Vec<Column> = vec![];
    for group in [false, true] {
        let first = cols.len();
        for b in blocks.iter().filter(|b| is_slots(b) == group) {
            let at = cols[first..].iter().position(|c| c.1 + b.h <= avail).map(|i| i + first);
            let i = at.unwrap_or_else(|| {
                cols.push((vec![], PAD, 0));
                cols.len() - 1
            });
            let c = &mut cols[i];
            c.0.push((c.1, b.clone()));
            c.1 += b.h + 6;
            c.2 = c.2.max(b.w);
        }
    }
    let mut placed = vec![];
    let mut x = PAD;
    for (bs, _, w) in &cols {
        for (y, b) in bs {
            placed.push((x, *y, b.clone()));
        }
        x += w + GAP;
    }
    if placed.is_empty() {
        return (placed, 0);
    }
    (placed, x - GAP + PAD)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inventory_panel_packs_into_columns() {
        let g = crate::recipe::Group { slots: 7, side_panel: true, ..Default::default() };
        let pw = crate::recipe::PlayerWindow::default();
        let avail = 7 * ROW + BUTTONS - PANEL_CHROME;
        let (placed, w) = pack(&stat_blocks(&g, &pw), avail);
        for (_, y, b) in &placed {
            assert!(y + b.h <= avail.max(b.h + PAD), "block runs off the bottom");
        }
        let cols = placed.iter().map(|p| p.0).collect::<std::collections::BTreeSet<_>>().len();
        assert!((2..=3).contains(&cols), "{cols} stat columns");
        assert!(w > COL_W * 2 && w < 420, "stats {w} wide");
        for (_, _, rows) in SECTIONS {
            for (id, _) in rows {
                assert!(eq_of(id).is_some(), "{id}");
            }
        }
        // all 23 equipment slots and 12 bags, once each
        let mut n: Vec<u32> = EQUIP_ORDER.iter().chain(BAG_ORDER.iter()).copied().collect();
        n.sort();
        assert_eq!(n, (0..=34).collect::<Vec<_>>());
    }

    #[test]
    fn sections_go_where_the_order_says() {
        let pw = crate::recipe::PlayerWindow::default();
        let avail = 7 * ROW + BUTTONS - PANEL_CHROME;
        let g = crate::recipe::Group { slots: 7, side_panel: true, order: vec!["items".into(), "group".into(), "stats".into()], ..Default::default() };
        let lay = layout(&g, &pw, avail, false);
        assert!(lay.left_w > 0 && lay.right_w > 0);
        let items = lay.parts.iter().find(|p| p.placed.iter().any(|b| b.2.pieces.iter().any(|q| matches!(q, Piece::Slot { .. })))).unwrap();
        assert!(items.left);
        // both on the right: stats first, then items further right
        let g = crate::recipe::Group { order: vec!["group".into(), "stats".into(), "items".into()], ..g };
        let lay = layout(&g, &pw, avail, false);
        assert_eq!(lay.left_w, 0);
        assert!(lay.parts.iter().all(|p| !p.left) && lay.parts[0].x0 == 0 && lay.parts[1].x0 > 0);
        // a bad order keeps every section once
        let g = crate::recipe::Group { order: vec!["stats".into(), "stats".into(), "nope".into()], ..g };
        assert_eq!(order(&g), vec!["stats", "group", "items"]);
        // picked slots only, in rows of 4
        assert_eq!(slot_rows(&BAG_ORDER, &Some(vec![34, 23, 30])), vec![vec![23, 30, 34]]);
    }
}

/// The group window as designed, drawn for the Forge's close-up: member
/// rows in the group bar colors, your row, and the panel laid out as built.
pub fn scene(b: &mut Builder) -> image::RgbaImage {
    use crate::preview::{text, text_width};
    use image::{Rgba, RgbaImage};
    let g = b.recipe.group.clone();
    let pw = b.recipe.player_window.clone();
    let r = b.recipe.clone();
    let hex = |s: &str, d| crate::color::parse_hex(s).unwrap_or(d);
    let player = [hex(&r.gauges.hp, (200, 40, 40)), hex(&r.gauges.mana, (28, 118, 236)), hex(&r.gauges.endurance, (228, 138, 22))];
    let [hp, mana, end, pet] = super::tints::group_bar_colors(&r, player);
    let main = hex(&r.palette.main, (120, 110, 90));
    let always = g.slots > 0;
    let medal = always && g.f_keys && g.style == "medallion";
    let mw = if medal { MED_W } else { 0 };
    let p = if g.you { ROW } else { 0 };
    let members = if always { RAID } else { 3 };
    let rows_h = p + members * ROW + BUTTONS;
    let resizable = always && g.resizable;
    let lay = if always && g.side_panel { layout(&g, &pw, p + RAID * ROW + BUTTONS - PANEL_CHROME, resizable) } else { Layout { parts: vec![], left_w: 0, right_w: 0 } };
    let side = lay.left_w + lay.right_w;
    let (title_h, base_w) = (18i64, 167i64);
    let (w, h) = (base_w + mw + side, rows_h + title_h);
    let mut im = RgbaImage::from_pixel(w as u32, h as u32, Rgba([24, 22, 28, 255]));
    let fill = |im: &mut RgbaImage, x: i64, y: i64, ww: i64, hh: i64, c: (u8, u8, u8), a: u8| {
        for yy in y.max(0)..(y + hh).min(im.height() as i64) {
            for xx in x.max(0)..(x + ww).min(im.width() as i64) {
                let d = im.get_pixel(xx as u32, yy as u32).0;
                let m = |s: u8, t: u8| ((s as u32 * (255 - a as u32) + t as u32 * a as u32) / 255) as u8;
                im.put_pixel(xx as u32, yy as u32, Rgba([m(d[0], c.0), m(d[1], c.1), m(d[2], c.2), 255]));
            }
        }
    };
    fill(&mut im, 0, 0, w, title_h, (main.0 / 3, main.1 / 3, main.2 / 3), 255);
    text(&mut im, "Group", 6.0, 3.0, 11.0, (226, 220, 204), true);
    let rx0 = lay.left_w;
    let names = ["Brannoc", "Elowen", "Grimtusk", "Ysolde", "Kerrin", "Talwyn", "Odessa"];
    let fills = [0.92, 0.64, 0.38, 1.0, 0.81, 0.55, 0.73];
    let row = |im: &mut RgbaImage, y: i64, name: &str, k: usize, you: bool| {
        let (x0, x1) = (rx0 + mw + 20, rx0 + mw + base_w - 6);
        let bw = x1 - x0;
        text(im, name, x0 as f32, (y + 1) as f32, 11.0, (240, 240, 240), false);
        let f = fills[k % fills.len()];
        fill(im, x0, y + 15, bw, 6, (40, 36, 40), 255);
        fill(im, x0, y + 15, (bw as f32 * f) as i64, 6, hp, 255);
        fill(im, x0, y + 23, bw, 3, (40, 36, 40), 255);
        fill(im, x0, y + 23, (bw as f32 * (1.0 - f * 0.4)) as i64, 3, mana, 255);
        fill(im, x0, y + 28, bw, 3, (40, 36, 40), 255);
        fill(im, x0, y + 28, (bw as f32 * 0.9) as i64, 3, end, 255);
        if !you && k % 3 == 1 {
            fill(im, x0, y + 33, bw / 2, 3, pet, 255);
        }
    };
    let mut y = title_h + 2;
    if g.you {
        row(&mut im, y, "You", 3, true);
        y += ROW;
    }
    for i in 0..members {
        let filled = (i as usize) < if always { 5 } else { 3 };
        if filled {
            row(&mut im, y, names[i as usize], i as usize, false);
        }
        y += ROW;
    }
    // the F keys: on the medallions, or in the gap left of each name
    if always && g.f_keys {
        for r in 0..=RAID {
            if r == 0 && !g.you {
                continue;
            }
            let top = title_h + 2 + if r == 0 { 0 } else { p + (r - 1) * ROW };
            let key = format!("F{}", r + 1);
            let tw = text_width(&key, if medal { 11.0 } else { 9.0 }, true) as i64;
            if medal {
                fill(&mut im, rx0 + 4, top + 7, MED - 4, MED - 4, (150, 130, 90), 255);
                text(&mut im, &key, (rx0 + 2 + (MED - 4) / 2 + 2 - tw / 2) as f32, (top + 7 + (MED - 4) / 2 - 7) as f32, 11.0, (40, 30, 20), true);
            } else {
                text(&mut im, &key, (rx0 + 10 - tw / 2) as f32, (top + 2) as f32, 9.0, (232, 206, 140), true);
            }
        }
    }
    // Invite / Disband strip
    let by = title_h + rows_h - BUTTONS + 8;
    for (i, t) in ["Invite", "Disband"].iter().enumerate() {
        let bx = rx0 + mw + 8 + i as i64 * 76;
        fill(&mut im, bx, by, 70, 20, (60, 56, 64), 255);
        let tw = text_width(t, 11.0, false) as i64;
        text(&mut im, t, (bx + 35 - tw / 2) as f32, (by + 4) as f32, 11.0, (230, 230, 230), false);
    }
    // the panel
    if lay.left_w > 0 {
        fill(&mut im, 0, title_h, lay.left_w, rows_h, (12, 12, 16), 110);
    }
    if lay.right_w > 0 {
        fill(&mut im, lay.left_w + base_w + mw, title_h, lay.right_w, rows_h, (12, 12, 16), 110);
    }
    for part in &lay.parts {
        let px0 = part.x0 + if part.left { 0 } else { lay.left_w + base_w + mw };
        for (bx, byy, blk) in &part.placed {
            for pc in &blk.pieces {
                match pc {
                    Piece::Label { eq, text: t, x, y, w: lw, align, color, .. } => {
                        let s = match eq {
                            None => t.clone(),
                            Some(1) => "Tamsin".into(),
                            Some(2) => "65".into(),
                            Some(3) => "Paladin".into(),
                            Some(17 | 124 | 126) => "4520".into(),
                            Some(18 | 125 | 127) => "4880".into(),
                            Some(24) => "112".into(),
                            Some(25) => "205".into(),
                            Some(26 | 27) => "42%".into(),
                            Some(211) => "38%".into(),
                            Some(n) => format!("{}", 40 + (n * 37) % 260),
                        };
                        let tw = text_width(&s, 10.0, false) as i64;
                        let tx = px0 + bx + x + match align {
                            'R' => lw - tw,
                            'C' => (lw - tw) / 2,
                            _ => 0,
                        };
                        text(&mut im, &s, tx as f32, (title_h + byy + y) as f32, 10.0, *color, false);
                    }
                    Piece::Slot { x, y, s, .. } => {
                        let (sx, sy) = (px0 + bx + x, title_h + byy + y);
                        fill(&mut im, sx, sy, *s, *s, (70, 66, 74), 255);
                        fill(&mut im, sx + 1, sy + 1, s - 2, s - 2, (30, 28, 34), 255);
                    }
                }
            }
        }
        // its own scrollbar when it runs past the bottom
        let tall = part.placed.iter().map(|(_, y, b)| y + b.h).max().unwrap_or(0) + PAD;
        if resizable && tall > rows_h {
            let sx = px0 + part.w - SCROLL_W + 3;
            fill(&mut im, sx, title_h + 2, SCROLL_W - 6, rows_h - 4, (50, 46, 54), 255);
            fill(&mut im, sx + 1, title_h + 3, SCROLL_W - 8, (rows_h - 6) * rows_h / tall, (130, 122, 110), 255);
        }
    }
    // the resizable window's grip
    if resizable {
        for i in 0..4 {
            fill(&mut im, w - 4 - i * 3, h - 4, 2, 2, (170, 160, 140), 255);
            fill(&mut im, w - 4, h - 4 - i * 3, 2, 2, (170, 160, 140), 255);
        }
    }
    im
}
