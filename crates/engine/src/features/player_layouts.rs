//! EQL Forge's own right-click layouts for the player, target and pet
//! windows. Every layout slot is replaced: a skin can't drop a slot (the
//! game fills missing files from its own `uifiles/default`), so the first
//! slot is the player's design and the rest are useful variations of it.
//! All of them are resizable, with minimum sizes that keep the stats panel
//! whole. Min/max sizes clamp the window's inside (frame excluded).

use super::windows::{clabel, crow, info_box, inv_slot};
use crate::build::Builder;
use crate::xml::XFile;
use anyhow::Result;

const SIDE_W: i64 = 100;
const COL_W: i64 = 108;
const ROW_H: i64 = 14;
const SLOT: i64 = 28;

#[derive(Clone, Copy, PartialEq, Debug)]
struct Design {
    panel: &'static str,
    buffs: &'static str,
    weapons: bool,
}

const PANELS: [&str; 5] = ["right", "left", "below", "above", "none"];
const BUFFS: [&str; 3] = ["top", "bottom", "off"];

fn st(v: &str, list: &[&'static str]) -> &'static str {
    list.iter().find(|x| **x == v).copied().unwrap_or(list[0])
}

fn valid(d: &Design) -> bool {
    !(d.panel == "below" && d.buffs == "bottom") && !(d.panel == "above" && d.buffs == "top")
}

fn norm(mut d: Design) -> Design {
    if d.panel == "none" {
        d.weapons = false;
    }
    d
}

fn buffs_text(b: &str) -> &'static str {
    match b {
        "top" => "buffs on top",
        "bottom" => "buffs on bottom",
        _ => "no buffs",
    }
}

fn cap_first(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_ascii_uppercase().to_string() + c.as_str()).unwrap_or_default()
}

fn label(d: &Design) -> String {
    let panel = match d.panel {
        "right" => "Stats right",
        "left" => "Stats left",
        "below" => "Big stats below",
        "above" => "Big stats above",
        _ => "No stats",
    };
    format!("EQL Forge - {panel}, {}{}", buffs_text(d.buffs), if d.weapons { " + weapons" } else { "" })
}

/// The design first, then variations of it, seven in all.
fn variations(d: Design) -> Vec<Design> {
    let d = norm(d);
    let mut c = vec![d, Design { weapons: !d.weapons, ..d }];
    let other = match d.buffs {
        "top" => "bottom",
        "bottom" => "top",
        _ => {
            if d.panel == "below" {
                "top"
            } else {
                "bottom"
            }
        }
    };
    c.push(Design { buffs: other, ..d });
    c.push(Design { buffs: "off", ..d });
    c.push(Design { panel: "none", ..d });
    c.push(Design { panel: if d.panel == "right" { "left" } else { "right" }, ..d });
    c.push(match (d.panel, d.buffs) {
        ("below", _) => Design { panel: "above", buffs: if d.buffs == "top" { "bottom" } else { "off" }, ..d },
        (_, "bottom") => Design { panel: "above", ..d },
        _ => Design { panel: "below", ..d },
    });
    for p in PANELS {
        for b in BUFFS {
            for w in [d.weapons, !d.weapons] {
                c.push(Design { panel: p, buffs: b, weapons: w });
            }
        }
    }
    let mut out: Vec<Design> = vec![];
    for x in c.into_iter().map(norm).filter(valid) {
        if !out.contains(&x) {
            out.push(x);
        }
        if out.len() == 7 {
            break;
        }
    }
    out
}

// ------------------------------------------------------------ geometry

#[derive(Clone, Copy)]
enum Side {
    Left,
    Right,
    Top,
    Bottom,
}

/// Anchor flags default to true when a piece doesn't say.
fn flag(x: &XFile, item: &str, tag: &str) -> bool {
    x.get(item, tag).map(|v| v.eq_ignore_ascii_case("true")).unwrap_or(true)
}

fn int(x: &XFile, item: &str, tag: &str, d: i64) -> i64 {
    x.get(item, tag).and_then(|v| v.parse().ok()).unwrap_or(d)
}

fn bump(x: &mut XFile, item: &str, tag: &str, d: i64) {
    let v = int(x, item, tag, 0);
    x.set(item, tag, v + d);
}

/// Make room for `d` pixels added on `side` of the window: whatever is tied
/// to that side moves with it, so the old contents keep their place.
fn grow(x: &mut XFile, item: &str, side: Side, d: i64) {
    if x.get(item, "AutoStretch").is_some_and(|v| v.eq_ignore_ascii_case("true")) {
        let (a, b, oa, ob, want) = match side {
            Side::Left => ("LeftAnchorToLeft", "RightAnchorToLeft", "LeftAnchorOffset", "RightAnchorOffset", true),
            Side::Right => ("LeftAnchorToLeft", "RightAnchorToLeft", "LeftAnchorOffset", "RightAnchorOffset", false),
            Side::Top => ("TopAnchorToTop", "BottomAnchorToTop", "TopAnchorOffset", "BottomAnchorOffset", true),
            Side::Bottom => ("TopAnchorToTop", "BottomAnchorToTop", "TopAnchorOffset", "BottomAnchorOffset", false),
        };
        if flag(x, item, a) == want {
            bump(x, item, oa, d);
        }
        if flag(x, item, b) == want {
            bump(x, item, ob, d);
        }
    } else {
        match side {
            Side::Left => {
                let v = int(x, item, "X", 0);
                x.set_field(item, "Location/X", v + d);
            }
            Side::Top => {
                let v = int(x, item, "Y", 0);
                x.set_field(item, "Location/Y", v + d);
            }
            _ => {}
        }
    }
}

fn pieces(x: &XFile, screen: &str) -> Vec<String> {
    let body = x.body(screen).unwrap_or_default();
    crate::xml::rx(r"<Pieces>\s*([^<]*?)\s*</Pieces>")
        .captures_iter(body.as_bytes())
        .map(|c| crate::xml::cap(&c, 1))
        .map(|p| p.rsplit(':').next().unwrap_or("").to_string())
        .filter(|p| !p.is_empty())
        .collect()
}

fn size(x: &XFile, item: &str) -> (i64, i64) {
    let body = x.body(item).unwrap_or_default();
    crate::xml::rx(r"<Size>\s*<CX>(\d+)</CX>\s*<CY>(\d+)</CY>")
        .captures(body.as_bytes())
        .map(|c| (crate::xml::cap(&c, 1).parse().unwrap_or(326), crate::xml::cap(&c, 2).parse().unwrap_or(190)))
        .unwrap_or((326, 190))
}

#[allow(clippy::too_many_arguments)]
fn anchored_screen(nl: &str, item: &str, tmpl: Option<&str>, a: (bool, i64, bool, i64, bool, i64, bool, i64), border: bool, pieces: &[String]) -> String {
    let (tt, to, bt, bo, ll, lo, rl, ro) = a;
    let p: String = pieces.iter().map(|p| format!("\t\t<Pieces>{p}</Pieces>{nl}")).collect();
    let dt = tmpl.map(|t| format!("\t\t<DrawTemplate>{t}</DrawTemplate>{nl}")).unwrap_or_default();
    format!(
        "\t<Screen item = \"{item}\">{nl}\t\t<ScreenID>{item}</ScreenID>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}{dt}\t\t<AutoStretch>true</AutoStretch>{nl}\t\t<TopAnchorToTop>{tt}</TopAnchorToTop>{nl}\t\t<BottomAnchorToTop>{bt}</BottomAnchorToTop>{nl}\t\t<LeftAnchorToLeft>{ll}</LeftAnchorToLeft>{nl}\t\t<RightAnchorToLeft>{rl}</RightAnchorToLeft>{nl}\t\t<TopAnchorOffset>{to}</TopAnchorOffset>{nl}\t\t<BottomAnchorOffset>{bo}</BottomAnchorOffset>{nl}\t\t<LeftAnchorOffset>{lo}</LeftAnchorOffset>{nl}\t\t<RightAnchorOffset>{ro}</RightAnchorOffset>{nl}\t\t<Style_VScroll>false</Style_VScroll>{nl}\t\t<Style_HScroll>false</Style_HScroll>{nl}\t\t<Style_Transparent>{}</Style_Transparent>{nl}\t\t<Style_TransparentControl>{}</Style_TransparentControl>{nl}\t\t<Style_Titlebar>false</Style_Titlebar>{nl}\t\t<Style_Closebox>false</Style_Closebox>{nl}\t\t<Style_Minimizebox>false</Style_Minimizebox>{nl}\t\t<Style_Border>{border}</Style_Border>{nl}{p}\t</Screen>{nl}",
        tmpl.is_none(),
        tmpl.is_none()
    )
}

/// One stat row `w` wide: caption, then one value or current / max.
fn stat_row(nl: &str, prefix: &str, id: &str, caption: &str, eq: &[u32], w: i64) -> (String, String) {
    let (cap_c, val_c) = ((190, 190, 205), (255, 255, 255));
    let r = format!("{prefix}{id}");
    let mut defs = String::new();
    let mut pieces = vec![format!("{r}Cap")];
    if eq.len() == 2 {
        let capw = 28;
        let mid = capw + (w - capw) / 2;
        defs += &clabel(nl, &format!("{r}Cap"), None, caption, 2, capw, "L", cap_c, ROW_H, 2);
        defs += &clabel(nl, &format!("{r}Cur"), Some(eq[0]), "", capw, mid - 3, "R", val_c, ROW_H, 2);
        defs += &clabel(nl, &format!("{r}Sl"), None, "/", mid - 3, mid + 3, "C", cap_c, ROW_H, 2);
        defs += &clabel(nl, &format!("{r}Max"), Some(eq[1]), "", mid + 3, w, "L", val_c, ROW_H, 2);
        pieces.extend([format!("{r}Cur"), format!("{r}Sl"), format!("{r}Max")]);
    } else {
        defs += &clabel(nl, &format!("{r}Cap"), None, caption, 2, 50, "L", cap_c, ROW_H, 2);
        defs += &clabel(nl, &format!("{r}Val"), Some(eq[0]), "", 44, w - 2, "R", val_c, ROW_H, 2);
        pieces.push(format!("{r}Val"));
    }
    defs += &crow(nl, &r, w, ROW_H, &pieces);
    (defs, r)
}

/// A column of stat rows as a VerticalLayoutBox `top` px down its parent;
/// returns (defs, box item, height).
fn column(nl: &str, name: &str, rows: &[(&str, &str, &[u32])], w: i64, top: i64) -> (String, String, i64) {
    let mut defs = String::new();
    let mut names = vec![];
    for (id, caption, eq) in rows {
        let (d, r) = stat_row(nl, "EF_PWS_", id, caption, eq, w);
        defs += &d;
        names.push(r);
    }
    let rr: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    let h = rr.len() as i64 * ROW_H;
    defs += &info_box(nl, name, w, top, top + h, &rr);
    (defs, name.to_string(), h)
}

/// The weapon slots in a row, in a screen tied to the bottom left of its parent.
fn weapons(nl: &str, bottom: i64) -> (String, String) {
    let mut defs = String::new();
    let mut p = vec![];
    for (i, (n, bg)) in [(13, "A_InvPrimary"), (14, "A_InvSecondary"), (11, "A_InvRange")].iter().enumerate() {
        let it = format!("EF_PWSlot{n}");
        defs += &inv_slot(nl, &it, *n, bg, i as i64 * (SLOT + 4), 0, SLOT);
        p.push(it);
    }
    let w = 3 * SLOT + 8;
    defs += &anchored_screen(nl, "EF_PWWeapons", None, (false, bottom + SLOT, false, bottom, true, 4, true, 4 + w), false, &p);
    (defs, "Screen:EF_PWWeapons".into())
}

/// Build one player window layout from the stock one with the same buffs.
fn player_layout(base: &[u8], d: &Design, rows: &[(&str, &str, &[u32])]) -> Vec<u8> {
    let mut x = XFile::new("EQUI_PlayerWindow.xml", base.to_vec());
    let nl = x.nl;
    let top = "PlayerWindow";
    let (w, h) = size(&x, top);
    let (mut minh, mut maxh, mut minv, mut maxv) = (int(&x, top, "MinHSize", 188), int(&x, top, "MaxHSize", w), int(&x, top, "MinVSize", h - 34), int(&x, top, "MaxVSize", h));
    x.set_field(top, "MenuName", label(d));
    x.set(top, "Style_Sizable", "true");
    let kids = pieces(&x, top);
    let slots_h = if d.weapons { SLOT + 6 } else { 0 };
    match d.panel {
        "right" | "left" => {
            let side = if d.panel == "right" { Side::Right } else { Side::Left };
            for k in kids.iter().filter(|k| k.as_str() != "PW_BuffWindow") {
                grow(&mut x, k, side, SIDE_W);
            }
            x.set_size(top, w + SIDE_W, h);
            // the panel spans the same height as the bars
            let sub = "PlayerSubWindow";
            let (tt, to, bt, bo) = (flag(&x, sub, "TopAnchorToTop"), int(&x, sub, "TopAnchorOffset", 0), flag(&x, sub, "BottomAnchorToTop"), int(&x, sub, "BottomAnchorOffset", 0));
            let top_px = if tt { to } else { h - to };
            let bottom_px = if bt { bo } else { h - bo };
            let panel_h = bottom_px - top_px;
            let inner = SIDE_W - 8;
            let fit = ((panel_h - 8 - slots_h) / ROW_H).max(0) as usize;
            let shown = &rows[..rows.len().min(fit)];
            let (mut defs, col, rows_h) = column(nl, "EF_PWStatRows", shown, inner, 4);
            let mut p = vec![format!("VerticalLayoutBox:{col}")];
            if d.weapons {
                let (wd, wp) = weapons(nl, 6);
                defs += &wd;
                p.push(wp);
            }
            let slack = panel_h - (8 + rows_h + slots_h);
            minv = minv.max(h - slack.max(0)).min(maxv);
            minh += SIDE_W;
            maxh += SIDE_W;
            let (ll, lo, rl, ro) = if d.panel == "right" { (false, SIDE_W - 1, false, -1) } else { (true, -1, true, SIDE_W - 1) };
            defs += &anchored_screen(nl, "EF_PWStats", Some("WDT_RoundedNoTitle"), (tt, to, bt, bo, ll, lo, rl, ro), true, &p);
            x.insert_before_item(top, &defs);
            x.add_piece(top, "Screen:EF_PWStats");
        }
        "below" | "above" => {
            let half = rows.len().div_ceil(2);
            let (left, right) = rows.split_at(half);
            let (mut defs, lcol, lh) = column(nl, "EF_PWStatsL", left, COL_W, 0);
            let (rd, rcol, _) = column(nl, "EF_PWStatsR", right, COL_W, 0);
            defs += &rd;
            let big_h = (8 + lh + slots_h).max(30);
            let side = if d.panel == "below" { Side::Bottom } else { Side::Top };
            for k in &kids {
                grow(&mut x, k, side, big_h);
            }
            x.set_size(top, w, h + big_h);
            defs += &anchored_screen(nl, "EF_PWColL", None, (true, 4, true, 4 + lh, true, 2, true, 2 + COL_W), false, &[format!("VerticalLayoutBox:{lcol}")]);
            defs += &anchored_screen(nl, "EF_PWColR", None, (true, 4, true, 4 + lh, false, COL_W + 4, false, 4), false, &[format!("VerticalLayoutBox:{rcol}")]);
            let mut p = vec!["Screen:EF_PWColL".to_string(), "Screen:EF_PWColR".to_string()];
            if d.weapons {
                let (wd, wp) = weapons(nl, 4);
                defs += &wd;
                p.push(wp);
            }
            let a = if d.panel == "below" { (false, big_h + 2, false, 2, true, -1, false, -1) } else { (true, 2, true, 2 + big_h, true, -1, false, -1) };
            defs += &anchored_screen(nl, "EF_PWStats", Some("WDT_RoundedNoTitle"), a, true, &p);
            x.insert_before_item(top, &defs);
            x.add_piece(top, "Screen:EF_PWStats");
            minv += big_h;
            maxv += big_h;
            minh = minh.max(2 * COL_W + 12);
        }
        _ => {}
    }
    for (tag, v) in [("MinHSize", minh), ("MaxHSize", maxh), ("MinVSize", minv), ("MaxVSize", maxv)] {
        x.set(top, tag, v);
    }
    x.t
}

fn slot_name(base: &str, i: usize) -> String {
    if i == 0 {
        format!("EQUI_{base}.xml")
    } else {
        format!("EQUI_{base}{i}.xml")
    }
}

/// Current text of every stock slot, or None when one is missing.
fn read_slots(b: &mut Builder, base: &str, n: usize) -> Option<Vec<Vec<u8>>> {
    (0..n).map(|i| b.fs.xml(&slot_name(base, i)).ok().map(|x| x.t.clone())).collect()
}

fn write_slot(b: &mut Builder, base: &str, i: usize, text: Vec<u8>) -> Result<()> {
    let x = b.fs.xml(&slot_name(base, i))?;
    x.t = text;
    x.dirty = true;
    Ok(())
}

pub fn own_layouts(b: &mut Builder) -> Result<()> {
    let pw = b.recipe.player_window.clone();
    let (panel, buffs) = pw.design();
    let rows: Vec<(&str, &str, &[u32])> = pw.stats.iter().filter_map(|id| crate::recipe::STAT_ROWS.iter().find(|r| r.0 == id).copied()).collect();
    // player: built from the game's resizable layouts (1 buffs below, 3 on top, 5 none)
    if let Some(stock) = read_slots(b, "PlayerWindow", 7) {
        let design = Design { panel: st(&panel, &PANELS), buffs: st(&buffs, &BUFFS), weapons: pw.weapon_slots };
        let vs = variations(design);
        for (i, d) in vs.iter().enumerate() {
            let base = match d.buffs {
                "bottom" => &stock[1],
                "off" => &stock[5],
                _ => &stock[3],
            };
            let text = player_layout(base, d, &rows);
            write_slot(b, "PlayerWindow", i, text)?;
        }
        b.say(format!("player window: {} layouts, first \"{}\" ({} stat rows)", vs.len(), label(&vs[0]), rows.len()));
    } else {
        b.say("player window: the game's layout files are incomplete, left as they are");
    }
    // target: the game's own layouts, yours first, all renamed
    let tb = st(&pw.target_buffs, &BUFFS);
    if let Some(stock) = read_slots(b, "TargetWindow", 7) {
        let idx = |b: &str, large: bool| match (b, large) {
            ("bottom", false) => 1,
            ("bottom", true) => 2,
            ("top", false) => 3,
            ("top", true) => 4,
            ("off", false) => 5,
            _ => 6,
        };
        let mut order: Vec<(&str, bool)> = vec![(tb, pw.target_large_con)];
        for b_ in BUFFS {
            for l in [false, true] {
                if !order.contains(&(b_, l)) {
                    order.push((b_, l));
                }
            }
        }
        for (i, (b_, l)) in order.iter().enumerate() {
            let mut x = XFile::new("t", stock[idx(b_, *l)].clone());
            let first = cap_first(buffs_text(b_));
            x.set_field("TargetWindow", "MenuName", format!("EQL Forge - {first}{}", if *l { ", large con" } else { "" }));
            write_slot(b, "TargetWindow", i, x.t)?;
        }
        let mut x = XFile::new("t", stock[0].clone());
        x.set_field("TargetWindow", "MenuName", "EQL Forge - Buffs on top (fixed size)");
        write_slot(b, "TargetWindow", 6, x.t)?;
    }
    // pet: buffs on top (0), below (1) or none (2), yours first
    let pb = st(&pw.pet_buffs, &BUFFS);
    if let Some(stock) = read_slots(b, "PetInfoWindow", 3) {
        let mut order = vec![pb];
        order.extend(BUFFS.iter().filter(|x| **x != pb));
        for (i, b_) in order.iter().enumerate() {
            let src = match *b_ {
                "top" => 0,
                "bottom" => 1,
                _ => 2,
            };
            let mut x = XFile::new("p", stock[src].clone());
            let first = cap_first(buffs_text(b_));
            x.set_field("PetInfoWindow", "MenuName", format!("EQL Forge - {first}"));
            write_slot(b, "PetInfoWindow", i, x.t)?;
        }
    }
    b.say(format!("target window: buffs {tb}{}; pet window: buffs {pb}", if pw.target_large_con { ", large con" } else { "" }));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seven_valid_unique_variations() {
        for p in PANELS {
            for bf in BUFFS {
                for w in [false, true] {
                    let d = Design { panel: p, buffs: bf, weapons: w };
                    if !valid(&d) {
                        continue;
                    }
                    let v = variations(d);
                    assert_eq!(v.len(), 7, "{d:?}");
                    assert_eq!(v[0], norm(d));
                    assert!(v.iter().all(valid));
                    let labels: std::collections::HashSet<String> = v.iter().map(label).collect();
                    assert_eq!(labels.len(), 7);
                }
            }
        }
    }
}
