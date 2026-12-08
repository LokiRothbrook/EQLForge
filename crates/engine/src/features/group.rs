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

use super::player_layouts::{column, slot_bg};
use super::windows::inv_slot;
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
/// The side panel's width.
const SIDE_W: i64 = 108;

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
    let medal = always && g.style == "medallion";
    let f_keys = always && g.f_keys;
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
    // our row's pieces were copied from member 1's, so they move right with the members
    if mw > 0 {
        for k in ["EF_GWYouHP", "EF_GWYouMana", "EF_GWYouEnd", "EF_GWYouHPPct"] {
            if x.has(k) && flag(x, k, "LeftAnchorToLeft") {
                let v = int(x, k, "LeftAnchorOffset");
                x.set(k, "LeftAnchorOffset", v + mw);
            }
        }
    }

    // the side panel: everything already there keeps its place (pieces tied
    // to the right edge move in by the panel's width), the panel is tied to
    // the right edge
    let mut side = 0;
    if always && g.side_panel {
        let stats = g.stats.clone().unwrap_or_else(|| pw.stats.clone());
        let slot_ids = g.slot_ids.clone().unwrap_or_else(|| pw.slots.clone());
        let st: Vec<(&str, &str, &[u32])> = if g.you_stats { stats.iter().filter_map(|id| crate::recipe::STAT_ROWS.iter().find(|r| r.0 == id).copied()).collect() } else { vec![] };
        let ids: Vec<u32> = if g.you_slots { slot_ids.iter().copied().filter(|n| *n <= 34).collect() } else { vec![] };
        if !st.is_empty() || !ids.is_empty() {
            side = SIDE_W;
            for k in pieces(x, TOP) {
                if !stretches(x, &k) {
                    continue;
                }
                for (to, off) in [("LeftAnchorToLeft", "LeftAnchorOffset"), ("RightAnchorToLeft", "RightAnchorOffset")] {
                    if !flag(x, &k, to) {
                        let v = int(x, &k, off);
                        x.set(&k, off, v + side);
                    }
                }
            }
            let inner = SIDE_W - 8;
            let mut defs = String::new();
            let mut added = vec![];
            let mut y = 4;
            if !st.is_empty() {
                let (d, item, h) = column(nl, "EF_GWStats", &st, inner, y);
                defs += &d;
                added.push((format!("VerticalLayoutBox:{item}"), item, y, h, 4));
                y += h + 6;
            }
            let s = (pw.slot_size.clamp(20, 40)) as i64;
            let per = ((inner + 4) / (s + 4)).max(1) as usize;
            for (i, n) in ids.iter().enumerate() {
                let it = format!("EF_GWSlot{i}");
                let (r, c) = ((i / per) as i64, (i % per) as i64);
                defs += &inv_slot(nl, &it, *n, slot_bg(*n), 0, 0, s);
                added.push((it.clone(), it, y + r * (s + 4), s, 4 + c * (s + 4)));
            }
            x.insert_before_item(TOP, &defs);
            for (piece, item, top, h, left) in &added {
                x.add_piece(TOP, piece);
                // from the right edge: the panel's left side is SIDE_W in
                let w = if item.starts_with("EF_GWSlot") { *h } else { inner };
                x.anchors(item, *top, top + h, SIDE_W - left, SIDE_W - left - w, true, true, false, false);
            }
        }
    }

    // window sizes: our row on top, the medallion column, the side panel,
    // and with all rows shown every member count uses the same height (more
    // members than that still get their rows)
    let (w, h) = size(x, TOP);
    let fixed = if always { RAID } else { 0 };
    let height = |n: i64| p + n * ROW + BUTTONS;
    if fixed > 0 {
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
        "group window: {}{}{}{}{}",
        if fixed > 0 { format!("all {fixed} member rows always shown") } else { "rows as members join".into() },
        if f_keys { ", F keys" } else { "" },
        if g.you { ", your row" } else { "" },
        if side > 0 { ", stats panel" } else { "" },
        if medal { ", medallions" } else { "" },
    ));
    Ok(())
}
