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
    // a large panel takes the side the buffs would use
    !(d.panel == "below" && d.buffs == "bottom" || d.panel == "above" && d.buffs == "top")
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
    format!("EQL Forge - {panel}, {}{}", buffs_text(d.buffs), if d.weapons { " + slots" } else { "" })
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

fn bump(x: &mut XFile, item: &str, tag: &str, d: i64) {
    let v = x.int(item, tag, 0);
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
        if x.flag(item, a) == want {
            bump(x, item, oa, d);
        }
        if x.flag(item, b) == want {
            bump(x, item, ob, d);
        }
    } else {
        match side {
            Side::Left => {
                let v = x.int(item, "X", 0);
                x.set_field(item, "Location/X", v + d);
            }
            Side::Top => {
                let v = x.int(item, "Y", 0);
                x.set_field(item, "Location/Y", v + d);
            }
            _ => {}
        }
    }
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
pub(crate) fn column(nl: &str, name: &str, rows: &[(&str, &str, &[u32])], w: i64, top: i64) -> (String, String, i64) {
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

/// The item slots shown in the stats panel (see `PlayerWindow::slots`).
#[derive(Clone, Debug)]
struct Slots {
    ids: Vec<u32>,
    size: i64,
    align: &'static str,
    /// The slots go above the stats instead of below them.
    above: bool,
}

impl Slots {
    fn from(pw: &crate::recipe::PlayerWindow) -> Slots {
        let ids: Vec<u32> = pw.slots.iter().copied().filter(|n| *n <= 34).collect();
        Slots { ids, size: pw.slot_size.clamp(20, 48) as i64, align: st(&pw.slot_align, &["left", "center", "right"]), above: pw.slots_above }
    }
    fn per_row(&self, avail: i64) -> usize {
        (((avail + 4) / (self.size + 4)).max(1) as usize).min(self.ids.len().max(1))
    }
    /// Height of the slot rows in a panel `avail` wide (0 with no slots).
    fn height(&self, avail: i64) -> i64 {
        if self.ids.is_empty() {
            return 0;
        }
        let rows = self.ids.len().div_ceil(self.per_row(avail)) as i64;
        rows * (self.size + 4) - 4 + 6
    }
}

/// The background art of an equipment slot (23-34 are the bags).
pub(crate) fn slot_bg(n: u32) -> &'static str {
    const BG: [&str; 23] = [
        "A_InvCharm",
        "A_InvEar",
        "A_InvHead",
        "A_InvFace",
        "A_InvEar",
        "A_InvNeck",
        "A_InvShoulders",
        "A_InvArms",
        "A_InvAboutBody",
        "A_InvWrist",
        "A_InvWrist",
        "A_InvRange",
        "A_InvHands",
        "A_InvPrimary",
        "A_InvSecondary",
        "A_InvRing",
        "A_InvRing",
        "A_InvChest",
        "A_InvLegs",
        "A_InvFeet",
        "A_InvWaist",
        "A_InvPowerSource",
        "A_InvAmmo",
    ];
    BG.get(n as usize).copied().unwrap_or("A_RecessedBox")
}

/// The slots in rows (wrapping to fit `avail`), aligned left, centered or right, in a screen
/// tied to the bottom of its parent, `bottom` px up, or with `top`, to its top, `top` px down.
fn slot_block(nl: &str, s: &Slots, avail: i64, bottom: i64, top: Option<i64>) -> (String, String) {
    let mut defs = String::new();
    let mut p = vec![];
    let per = s.per_row(avail);
    let pitch = s.size + 4;
    for (i, n) in s.ids.iter().enumerate() {
        let (row, col) = (i / per, i % per);
        let in_row = (s.ids.len() - row * per).min(per) as i64;
        let row_w = in_row * pitch - 4;
        let x0 = match s.align {
            "center" => (avail - row_w) / 2,
            "right" => avail - row_w,
            _ => 0,
        };
        let it = format!("EF_PWSlot{i}");
        defs += &inv_slot(nl, &it, *n, slot_bg(*n), x0 + col as i64 * pitch, row as i64 * pitch, s.size);
        p.push(it);
    }
    let h = s.height(avail) - 6;
    // right-aligned rows follow the panel's right edge when the window is resized
    let (tt, to, bt, bo) = match top {
        Some(t) => (true, t, true, t + h),
        None => (false, bottom + h, false, bottom),
    };
    let a = if s.align == "right" { (tt, to, bt, bo, false, 4 + avail, false, 4) } else { (tt, to, bt, bo, true, 4, true, 4 + avail) };
    defs += &anchored_screen(nl, "EF_PWWeapons", None, a, false, &p);
    (defs, "Screen:EF_PWWeapons".into())
}

/// Build one player window layout from the stock one with the same buffs.
fn player_layout(base: &[u8], d: &Design, rows: &[(&str, &str, &[u32])], slots: &Slots, large: bool, buff_size: u32) -> Vec<u8> {
    let mut x = XFile::new("EQUI_PlayerWindow.xml", base.to_vec());
    let nl = x.nl;
    let top = "PlayerWindow";
    let (w, h) = size(&x, top);
    let (mut minh, mut maxh, mut minv, mut maxv) =
        (x.int(top, "MinHSize", 188), x.int(top, "MaxHSize", w), x.int(top, "MinVSize", h - 34), x.int(top, "MaxVSize", h));
    x.set_field(top, "MenuName", label(d));
    x.set(top, "Style_Sizable", "true");
    let kids = x.pieces(top);
    // The bars box (PlayerSubWindow) is tied to both window edges, so when it isn't moved it
    // stretches over the new panel: the stats share its background and border, and the buffs
    // stay outside. Its own contents move instead, so they keep their place.
    let sub = "PlayerSubWindow";
    let sub_kids = x.pieces(sub);
    // The game lists a few pieces (the mana tick, attack timers, pet health) in both the window
    // and the bars box; they sit inside the bars box, so they move with it, not with the window.
    let outer: Vec<&String> = kids.iter().filter(|k| k.as_str() != "PW_BuffWindow" && k.as_str() != sub && !sub_kids.contains(k)).collect();
    let slot_avail = |panel_w: i64| panel_w - 8;
    let slots_h = |panel_w: i64| if d.weapons { slots.height(slot_avail(panel_w)) } else { 0 };
    match d.panel {
        "right" | "left" => {
            let side = if d.panel == "right" { Side::Right } else { Side::Left };
            for k in outer.iter().copied().chain(sub_kids.iter()) {
                grow(&mut x, k, side, SIDE_W);
            }
            x.set_size(top, w + SIDE_W, h);
            // the panel spans the same height as the bars
            let (tt, to, bt, bo) =
                (x.flag(sub, "TopAnchorToTop"), x.int(sub, "TopAnchorOffset", 0), x.flag(sub, "BottomAnchorToTop"), x.int(sub, "BottomAnchorOffset", 0));
            let top_px = if tt { to } else { h - to };
            let bottom_px = if bt { bo } else { h - bo };
            let panel_h = bottom_px - top_px;
            let inner = SIDE_W - 8;
            let slots_h = slots_h(SIDE_W);
            let fit = ((panel_h - 8 - slots_h) / ROW_H).max(0) as usize;
            let shown = &rows[..rows.len().min(fit)];
            // slots above the stats push the rows down by their height
            let up = d.weapons && !slots.ids.is_empty() && slots.above;
            let (mut defs, col, rows_h) = column(nl, "EF_PWStatRows", shown, inner, if up { 4 + slots_h } else { 4 });
            let mut p = vec![format!("VerticalLayoutBox:{col}")];
            if d.weapons && !slots.ids.is_empty() {
                let (wd, wp) = slot_block(nl, slots, slot_avail(SIDE_W), 6, up.then_some(4));
                defs += &wd;
                p.push(wp);
            }
            let slack = panel_h - (8 + rows_h + slots_h);
            minv = minv.max(h - slack.max(0)).min(maxv);
            minh += SIDE_W;
            maxh += SIDE_W;
            // inside the stretched bars box, drawn over its background
            let (ll, lo, rl, ro) = if d.panel == "right" { (false, SIDE_W, false, 0) } else { (true, 0, true, SIDE_W) };
            defs += &anchored_screen(nl, "EF_PWStats", None, (tt, to, bt, bo, ll, lo, rl, ro), false, &p);
            x.insert_before_item(top, &defs);
            x.add_piece(top, "Screen:EF_PWStats");
        }
        "below" | "above" => {
            let half = rows.len().div_ceil(2);
            let (left, right) = rows.split_at(half);
            let (mut defs, lcol, lh) = column(nl, "EF_PWStatsL", left, COL_W, 0);
            let (rd, rcol, _) = column(nl, "EF_PWStatsR", right, COL_W, 0);
            defs += &rd;
            let slots_h = slots_h(w);
            let big_h = (8 + lh + slots_h).max(30);
            let side = if d.panel == "below" { Side::Bottom } else { Side::Top };
            for k in outer.iter().copied().chain(sub_kids.iter()) {
                grow(&mut x, k, side, big_h);
            }
            x.set_size(top, w, h + big_h);
            // slots above the stats push both columns down by their height
            let up = d.weapons && !slots.ids.is_empty() && slots.above;
            let ct = if up { 4 + slots_h } else { 4 };
            defs += &anchored_screen(nl, "EF_PWColL", None, (true, ct, true, ct + lh, true, 2, true, 2 + COL_W), false, &[format!("VerticalLayoutBox:{lcol}")]);
            defs +=
                &anchored_screen(nl, "EF_PWColR", None, (true, ct, true, ct + lh, false, COL_W + 4, false, 4), false, &[format!("VerticalLayoutBox:{rcol}")]);
            let mut p = vec!["Screen:EF_PWColL".to_string(), "Screen:EF_PWColR".to_string()];
            if d.weapons && !slots.ids.is_empty() {
                let (wd, wp) = slot_block(nl, slots, slot_avail(w), 4, up.then_some(4));
                defs += &wd;
                p.push(wp);
            }
            // inside the stretched bars box (between it and the buffs), drawn over its background
            let (tt, to, bt, bo) =
                (x.flag(sub, "TopAnchorToTop"), x.int(sub, "TopAnchorOffset", 0), x.flag(sub, "BottomAnchorToTop"), x.int(sub, "BottomAnchorOffset", 0));
            let a = match (d.panel == "below", bt, tt) {
                (true, false, _) => (false, bo + big_h, false, bo, true, 0, false, 0),
                (false, _, true) => (true, to, true, to + big_h, true, 0, false, 0),
                (true, _, _) => (false, big_h, false, 0, true, 0, false, 0),
                (false, _, _) => (true, 0, true, big_h, true, 0, false, 0),
            };
            defs += &anchored_screen(nl, "EF_PWStats", None, a, false, &p);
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
    attack_border(&mut x, top, large);
    bright_timers(&mut x);
    bigger_buffs(&mut x, top, "PW_BuffWindow", "PW_Player_Buff_Template", buff_size as i64);
    x.t
}

/// The border bands copy the game's own target and player windows: its regular layouts draw a
/// 1 px line 2 px inside the bars box, its "Large" ones (a box moved in by 2 px, in a window 4 px
/// bigger) a 3 px band along the box edge. Returns (inset from the box edge, thickness).
fn band(large: bool) -> (i64, i64) {
    if large {
        (0, 3)
    } else {
        (2, 1)
    }
}

/// Size of the border images' frames (the game stretches them to the band).
const EDGE_PX: u32 = 8;

/// Auto attack: the game shows (and flashes) the four A_AttackIndicatorAnim pieces while it is on.
/// They keep the game's own animations and sit where its layouts put them, along the inside of the
/// bars box (not the buffs); framed panels leave that strip see-through (see `ornate::pad_panels`).
fn attack_border(x: &mut XFile, top: &str, large: bool) {
    edge_bands(x, top, "PlayerSubWindow", "A_AttackIndicatorAnim", None, large);
}

/// Anchor offsets (top, bottom, left, right), then whether each is measured from the top / left.
type EdgeAnchors = (i64, i64, i64, i64, bool, bool, bool, bool);

/// Four `prefix{Top,Bottom,Left,Right}` bands (see `band`) along the inside of the `sub` box
/// (the bars box, so the buffs stay outside), in `top`'s coordinates.
fn edge_bands(x: &mut XFile, top: &str, sub: &str, prefix: &str, anim: Option<&str>, large: bool) {
    let (inset, t) = band(large);
    let (tt, to, bt, bo, ll, lo, rl, ro) = if x.has(sub) {
        let (ll, rl) = (x.flag(sub, "LeftAnchorToLeft"), x.flag(sub, "RightAnchorToLeft"));
        let (lo, ro) = (x.int(sub, "LeftAnchorOffset", 0), x.int(sub, "RightAnchorOffset", 0));
        (x.flag(sub, "TopAnchorToTop"), x.int(sub, "TopAnchorOffset", 0), x.flag(sub, "BottomAnchorToTop"), x.int(sub, "BottomAnchorOffset", 0), ll, lo, rl, ro)
    } else {
        (true, 0, false, 0, true, 0, false, 0)
    };
    // move each edge `inset` px into the box
    let inward_by = |start_side: bool, o: i64, d: i64| if start_side { o + d } else { o - d };
    let (to, bo, lo, ro) = (inward_by(tt, to, inset), inward_by(!bt, bo, inset), inward_by(ll, lo, inset), inward_by(!rl, ro, inset));
    // stock boxes hang 1px past the window edge: keep the band inside
    let lo = if ll { lo.max(0) } else { lo };
    let ro = if rl { ro } else { ro.max(0) };
    // the far side of a band `t` in from an edge at offset `o` (tied to the start side or not)
    let inward = |start_side: bool, o: i64| if start_side { o + t } else { o - t };
    let outward = |start_side: bool, o: i64| if start_side { o - t } else { o + t };
    let sides: [(&str, EdgeAnchors); 4] = [
        ("Top", (to, inward(tt, to), lo, ro, tt, tt, ll, rl)),
        ("Bottom", (outward(bt, bo), bo, lo, ro, bt, bt, ll, rl)),
        ("Left", (to, bo, lo, inward(ll, lo), tt, bt, ll, ll)),
        ("Right", (to, bo, outward(rl, ro), ro, tt, bt, rl, rl)),
    ];
    for (side, a) in sides {
        edge_band(x, top, &format!("{prefix}{side}"), a, anim);
    }
}

/// The thin swing timers (along the endurance bar's bottom) and the mana tick (along the mana
/// bar's) in bright colors: the game's gray barely shows on the bars.
pub(crate) fn bright_timers(x: &mut XFile) {
    for (it, c) in [("Mainhand_Timer", [255, 255, 255]), ("Offhand_Timer", [90, 230, 255]), ("Server_Tick", [255, 255, 255])] {
        if x.has(it) && x.body(it).is_some_and(|b| b.contains("<FillTint>")) {
            for (tag, v) in ["R", "G", "B"].iter().zip(c) {
                x.set_field(it, &format!("FillTint/{tag}"), v);
            }
        }
    }
}

/// The animation the con border uses: plain white, which the game tints to the con color.
pub const CON_ANIM: &str = "A_EFConEdge";

/// The game tints the four A_TargetBoxStaticAnim edges to the target's con color. They become a
/// band along the edge of the bars box (not the buffs), drawn on top; the con square's fill is dropped.
fn con_border(x: &mut XFile, top: &str, large: bool) {
    edge_bands(x, top, "TargetSubWindow", "A_TargetBoxStaticAnim", Some(CON_ANIM), large);
    drop_piece(x, top, "A_TargetBoxStaticAnimFill");
}

/// The game's target buff icon size.
const STOCK_BUFF: i64 = 23;
/// Most rows a bigger-icon buff area gets.
const MAX_BUFF_ROWS: i64 = 5;

/// Bigger buff icons in the `area` box of a player or target window: the icon `template` grows
/// to `s` px and the box gets enough rows to show about as many buffs as the game's does,
/// growing the window on the buffs' side.
fn bigger_buffs(x: &mut XFile, top: &str, area: &str, template: &str, s: i64) {
    if s <= STOCK_BUFF || !x.has(area) || !x.has(template) {
        return;
    }
    x.set_size(template, s, s);
    x.set_field(template, "DecalSize/CX", s - 2);
    x.set_field(template, "DecalSize/CY", s - 2);
    let (tt, bt) = (x.flag(area, "TopAnchorToTop"), x.flag(area, "BottomAnchorToTop"));
    let (to, bo) = (x.int(area, "TopAnchorOffset", 0), x.int(area, "BottomAnchorOffset", 0));
    if tt != bt {
        return; // a buff area that stretches with the window: nothing to size
    }
    let (w, h) = size(x, top);
    let avail = w - x.int(area, "LeftAnchorOffset", 0) - x.int(area, "RightAnchorOffset", 0);
    let h0 = (bo - to).abs();
    if h0 < STOCK_BUFF {
        return; // the "No buffs" layouts
    }
    let stock_count = (avail / STOCK_BUFF) * (h0 / STOCK_BUFF);
    let per_row = (avail / s).max(1);
    let rows = ((stock_count + per_row - 1) / per_row).clamp(1, MAX_BUFF_ROWS);
    let dh = rows * s - h0;
    if dh <= 0 {
        return;
    }
    // the buffs sit at the top (offsets from the top) or the bottom (from the bottom); pieces the
    // game also lists inside a box (the mana tick...) move with that box instead
    let side = if tt { Side::Top } else { Side::Bottom };
    let kids = x.pieces(top);
    let nested: Vec<String> = kids.iter().flat_map(|k| x.pieces(k)).collect();
    for k in kids {
        if k != area && !nested.contains(&k) {
            grow(x, &k, side, dh);
        }
    }
    bump(x, area, if tt { "BottomAnchorOffset" } else { "TopAnchorOffset" }, dh);
    x.set_size(top, w, h + dh);
    for tag in ["MinVSize", "MaxVSize"] {
        if let Some(v) = x.get(top, tag).and_then(|v| v.trim().parse::<i64>().ok()) {
            x.set(top, tag, v + dh);
        }
    }
}

/// Bigger buff icons in the pet window. The buffs sit in the pet panel (a
/// fixed-size screen the game copies for each pet), tied to the panel's
/// bottom even when they're near its top, so rather than growing a side the
/// panel gets taller at the buff area's bottom edge: everything below that
/// edge moves down, everything above stays. The window grows to match.
fn bigger_pet_buffs(x: &mut XFile, s: i64) {
    let (top, panel, area, template) = ("PetInfoWindow", "PIW_PetPanel", "PIW_PetBuffArea", "PIW_PetBuff_Template");
    if s <= STOCK_BUFF || !x.has(area) || !x.has(template) || !x.has(panel) || !x.pieces(panel).iter().any(|p| p == area) {
        return;
    }
    x.set_size(template, s, s);
    x.set_field(template, "DecalSize/CX", s - 2);
    x.set_field(template, "DecalSize/CY", s - 2);
    let (w, h) = size(x, panel);
    // edges in panel coordinates
    let edge = |x: &XFile, item: &str, to_top: &str, off: &str| -> i64 {
        let o = x.int(item, off, 0);
        if x.flag(item, to_top) {
            o
        } else {
            h - o
        }
    };
    let a_top = edge(x, area, "TopAnchorToTop", "TopAnchorOffset");
    let a_bot = edge(x, area, "BottomAnchorToTop", "BottomAnchorOffset");
    let h0 = a_bot - a_top;
    if h0 < STOCK_BUFF {
        return; // the "No buffs" layout
    }
    let avail = w - x.int(area, "LeftAnchorOffset", 0) - x.int(area, "RightAnchorOffset", 0);
    let stock_count = (avail / STOCK_BUFF) * (h0 / STOCK_BUFF);
    let per_row = (avail / s).max(1);
    let rows = ((stock_count + per_row - 1) / per_row).clamp(1, MAX_BUFF_ROWS);
    let dh = rows * s - h0;
    if dh <= 0 {
        return;
    }
    for k in x.pieces(panel) {
        if x.get(&k, "AutoStretch").is_some_and(|v| v.eq_ignore_ascii_case("true")) {
            for (to_top, off) in [("TopAnchorToTop", "TopAnchorOffset"), ("BottomAnchorToTop", "BottomAnchorOffset")] {
                let y = edge(x, &k, to_top, off);
                // the area's own bottom edge goes down with what's below it
                let below = if k == area { off == "BottomAnchorOffset" } else { y >= a_bot };
                if below == x.flag(&k, to_top) {
                    bump(x, &k, off, dh);
                }
            }
        } else if x.int(&k, "Y", 0) >= a_bot {
            let v = x.int(&k, "Y", 0);
            x.set_field(&k, "Location/Y", v + dh);
        }
    }
    x.set_size(panel, w, h + dh);
    let (ww, wh) = size(x, top);
    x.set_size(top, ww, wh + dh);
    for tag in ["MinVSize", "MaxVSize"] {
        if let Some(v) = x.get(top, tag).and_then(|v| v.trim().parse::<i64>().ok()) {
            x.set(top, tag, v + dh);
        }
    }
}

/// Insert `d` px of room at `y0` inside `screen` (`h` tall): edges below y0
/// move down, edges above stay, and an edge exactly at y0 moves when `at`
/// says so (piece, is its top edge).
fn insert_rows(x: &mut XFile, screen: &str, h: i64, y0: i64, d: i64, at: impl Fn(&str, bool) -> bool) {
    let edge = |x: &XFile, item: &str, to_top: &str, off: &str| -> i64 {
        let o = x.int(item, off, 0);
        if x.flag(item, to_top) {
            o
        } else {
            h - o
        }
    };
    for k in x.pieces(screen) {
        if x.get(&k, "AutoStretch").is_some_and(|v| v.eq_ignore_ascii_case("true")) {
            for (to_top, off, is_top) in [("TopAnchorToTop", "TopAnchorOffset", true), ("BottomAnchorToTop", "BottomAnchorOffset", false)] {
                let y = edge(x, &k, to_top, off);
                let moves = y > y0 || (y == y0 && at(&k, is_top));
                // an edge measured from the top moves by its offset; one measured
                // from the bottom moves by itself as the screen grows
                if moves == x.flag(&k, to_top) {
                    bump(x, &k, off, d);
                }
            }
        } else {
            let y = x.int(&k, "Y", 0);
            if y > y0 || (y == y0 && at(&k, true)) {
                x.set_field(&k, "Location/Y", y + d);
            }
        }
    }
}

/// `d` px of room along the pet window's top or bottom edge: the pieces tied
/// to that edge move with it (the backing frame and the drag box stay).
fn pet_window_edge_room(x: &mut XFile, at_top: bool, d: i64) {
    let top = "PetInfoWindow";
    for k in x.pieces(top) {
        if k == "PetInfoBacking" || k.starts_with("PIWDragBox") {
            continue;
        }
        grow(x, &k, if at_top { Side::Top } else { Side::Bottom }, d);
    }
    grow_pet_window(x, d);
}

fn grow_pet_window(x: &mut XFile, d: i64) {
    let top = "PetInfoWindow";
    let (ww, wh) = size(x, top);
    x.set_size(top, ww, wh + d);
    for tag in ["MinVSize", "MaxVSize"] {
        if let Some(v) = x.get(top, tag).and_then(|v| v.trim().parse::<i64>().ok()) {
            if v > 0 {
                x.set(top, tag, v + d);
            }
        }
    }
}

/// Room between the pet buffs and the window border. The visible frame (the
/// backing screen's) wraps the pet's bars and command buttons, and the buffs
/// sit just outside it, 2 px from its edge: the panel gets `pad` taller
/// between the buff area and the bars, so the buffs move away from the frame
/// (up when they sit above it, down when below). The buffs also line up with
/// the frame's outer left edge, like the player and target windows' buffs.
fn pet_buff_room(x: &mut XFile, pad: i64) -> bool {
    let (panel, area, status) = ("PIW_PetPanel", "PIW_PetBuffArea", "PIW_PetStatus");
    if pad <= 0 || !x.has(area) || !x.has(panel) || !x.pieces(panel).iter().any(|p| p == area) {
        return false;
    }
    let (w, h) = size(x, panel);
    let edge = |x: &XFile, item: &str, to_top: &str, off: &str| -> i64 {
        let o = x.int(item, off, 0);
        if x.flag(item, to_top) {
            o
        } else {
            h - o
        }
    };
    let a_top = edge(x, area, "TopAnchorToTop", "TopAnchorOffset");
    let a_bot = edge(x, area, "BottomAnchorToTop", "BottomAnchorOffset");
    if a_bot - a_top < STOCK_BUFF {
        return false; // the "No buffs" layout
    }
    // the bars sit on the side of the buff area away from the panel edge it's near
    let near_top = a_top <= h - a_bot;
    let y0 = if near_top { a_bot } else { a_top };
    insert_rows(x, panel, h, y0, pad, |k, _| if near_top { k != area } else { k == area });
    x.set_size(panel, w, h + pad);
    grow_pet_window(x, pad);
    // flush left: the buffs at the panel's left edge, the frame's outer edge there too
    if x.flag(area, "LeftAnchorToLeft") {
        x.set(area, "LeftAnchorOffset", 0);
    }
    if x.has("PetInfoBacking") && x.flag("PetInfoBacking", "LeftAnchorToLeft") {
        let d = -x.int("PetInfoBacking", "LeftAnchorOffset", 0);
        x.set("PetInfoBacking", "LeftAnchorOffset", 0);
        if x.has(status) && x.flag(status, "LeftAnchorToLeft") {
            bump(x, status, "LeftAnchorOffset", d);
        }
    }
    true
}

/// Ornate borders: room inside the pet window's frame (the backing screen)
/// for the thicker ornate frame, `inset` px from its outer edge on the left
/// and right and `e` px more at the top and bottom. Returns the frame's
/// expected height.
pub(crate) fn pet_frame_room(x: &mut XFile, inset: i64, e: i64) -> Option<i64> {
    let (panel, status, controls, backing) = ("PIW_PetPanel", "PIW_PetStatus", "PetInfoControlsPart", "PetInfoBacking");
    if !x.has(panel) || !x.has(status) || !x.has(controls) || !x.has(backing) {
        return None;
    }
    x.set(backing, "LeftAnchorOffset", 0);
    x.set(backing, "RightAnchorOffset", 0);
    for k in [status, controls] {
        x.set(k, "LeftAnchorOffset", inset);
        x.set(k, "RightAnchorOffset", inset);
    }
    let (w, h) = size(x, panel);
    let edge = |x: &XFile, item: &str, to_top: &str, off: &str| -> i64 {
        let o = x.int(item, off, 0);
        if x.flag(item, to_top) {
            o
        } else {
            h - o
        }
    };
    let (s_top, s_bot) = (edge(x, status, "TopAnchorToTop", "TopAnchorOffset"), edge(x, status, "BottomAnchorToTop", "BottomAnchorOffset"));
    let c_h = {
        let (t, b) = (x.int(controls, "TopAnchorOffset", 0), x.int(controls, "BottomAnchorOffset", 0));
        (t - b).abs()
    };
    if !x.flag(controls, "TopAnchorToTop") {
        // the buttons below the bars: the frame's top is the bars' top. Room
        // at the top of the bars screen (its contents move down) ...
        insert_rows(x, panel, h, s_top, e, |k, is_top| !(k == status && is_top));
        for k in x.pieces(status) {
            grow(x, &k, Side::Top, e);
        }
        x.set_size(panel, w, h + e);
        grow_pet_window(x, e);
        // ... and at the window's bottom, under the buttons
        pet_window_edge_room(x, false, e);
    } else {
        // the buttons above the bars: room at the window's top, and under the bars
        pet_window_edge_room(x, true, e);
        insert_rows(x, panel, h, s_bot, e, |k, is_top| k == status && !is_top);
        x.set_size(panel, w, h + e);
        grow_pet_window(x, e);
    }
    Some(s_bot - s_top + c_h + 2 * e + 8)
}

/// Pet buffs clear of themed borders, in every pet window layout.
pub fn pet_buff_spacing(b: &mut Builder) -> Result<()> {
    // metal trim is drawn wide over the panel's edge; the neon and line borders a few pixels
    let pad = match b.recipe.look.frames.as_str() {
        "metal" | "ornate" => 6,
        _ => 4,
    };
    let mut n = 0;
    for f in b.fs.xml_names() {
        if !f.to_ascii_lowercase().starts_with("equi_petinfowindow") {
            continue;
        }
        let x = b.fs.xml(&f)?;
        if pet_buff_room(x, pad) {
            n += 1;
        }
    }
    b.say(format!("pet window: buffs {pad} px clear of the border ({n} layouts)"));
    Ok(())
}

/// The thin pet health bar in the player window: hidden, or in your color.
fn pet_bar(x: &mut XFile, pw: &crate::recipe::PlayerWindow) {
    // hiding it gave an XML error in game: off for now (drop_pet_hp kept for later)
    if let Some((r, g, b)) = pw.pet_bar_color.as_deref().and_then(crate::color::parse_hex) {
        x.set_field("Pet_HP", "FillTint/R", r);
        x.set_field("Pet_HP", "FillTint/G", g);
        x.set_field("Pet_HP", "FillTint/B", b);
    }
}

/// Pet bar options for the game's own player layouts (no stats layouts).
pub fn pet_bar_stock(b: &mut Builder) -> Result<()> {
    let pw = b.recipe.player_window.clone();
    if let Some(slots) = read_slots(b, "PlayerWindow", 7) {
        for (i, t) in slots.into_iter().enumerate() {
            let mut x = XFile::new("EQUI_PlayerWindow.xml", t);
            pet_bar(&mut x, &pw);
            write_slot(b, "PlayerWindow", i, x.t)?;
        }
    }
    Ok(())
}

/// No pet health bar over the player's. The gauge leaves every piece list,
/// with the right-click menu entry that toggles it.
#[allow(dead_code)]
fn drop_pet_hp(x: &mut XFile) {
    loop {
        let m = x.masked();
        let mut cut = None;
        let mut at = 0;
        while let Some(o) = crate::xml::find(&m[at..], b"<Menus>") {
            let st = at + o;
            let Some(c) = crate::xml::find(&m[st..], b"</Menus>") else { break };
            let en = st + c + b"</Menus>".len();
            if crate::xml::find(&m[st..en], b">Pet_HP<").is_some() {
                cut = Some((st, en));
                break;
            }
            at = en;
        }
        let Some((st, en)) = cut else { break };
        x.splice(st, en, b"");
    }
    let piece = crate::xml::rx(r"[ \t]*<Pieces>\s*Pet_HP\s*</Pieces>[ \t]*\r?\n?");
    loop {
        let m = x.masked();
        let Some(f) = piece.find(&m) else { break };
        let (a, b) = (f.start(), f.end());
        x.splice(a, b, b"");
    }
}

/// Remove `<Pieces>item</Pieces>` from a screen's list; true when it was there.
fn drop_piece(x: &mut XFile, _top: &str, item: &str) -> bool {
    let piece = crate::xml::rx(&format!(r"[ \t]*<Pieces>\s*{}\s*</Pieces>[ \t]*\r?\n?", crate::xml::esc(item)));
    let m = x.masked();
    let Some(f) = piece.find(&m) else { return false };
    let (a, b) = (f.start(), f.end());
    x.splice(a, b, b"");
    true
}

/// Anchor `item` as one edge band (with `anim`, else its own), moved to the end of the piece list.
fn edge_band(x: &mut XFile, top: &str, item: &str, a: (i64, i64, i64, i64, bool, bool, bool, bool), anim: Option<&str>) {
    if !x.has(item) {
        return;
    }
    let (to, bo, lo, ro, tt, bt, ll, rl) = a;
    x.anchors(item, to, bo, lo, ro, tt, bt, ll, rl);
    if let Some(anim) = anim {
        x.set(item, "Animation", anim);
    }
    x.set(item, "AutoDraw", "false");
    if drop_piece(x, top, item) {
        x.add_piece(top, item);
    }
}

fn con_edge(b: &mut Builder) -> Result<()> {
    let e = EDGE_PX;
    b.register_texture("eqlf_conedge.tga", image::RgbaImage::from_pixel(e, e, image::Rgba([255, 255, 255, 255])), false)?;
    b.add_anim(CON_ANIM, &[("eqlf_conedge.tga".into(), 0, 0, e, e, 1000)])
}

/// The auto attack sign's image for `style` (see `PlayerWindow::attack_style`), on a
/// power-of-two canvas (the game draws other sizes wrong). Returns (canvas, shown width, height).
fn attack_label_art(style: &str) -> (image::RgbaImage, u32, u32) {
    match style {
        "swords" => (crossed_swords(true), 16, 16),
        "swords_red" => (crossed_swords(false), 16, 16),
        _ => attack_text_art(),
    }
}

/// Two red swords crossed, tips up, 16 x 16 (about the size of the mail icon), with a dark
/// outline; the hilts gold or red.
fn crossed_swords(gold: bool) -> image::RgbaImage {
    use crate::img::canvas::Canvas;
    const N: u32 = 16;
    const S: f32 = 8.0;
    let (lit, dark) = ([255, 70, 60, 255], [170, 12, 12, 255]);
    let (hilt, grip) = if gold { ([230, 180, 70, 255], [90, 40, 20, 255]) } else { ([200, 30, 30, 255], [100, 10, 10, 255]) };
    let line = [20, 0, 0, 255];
    let mut c = Canvas::new(N, N, S as u32);
    // the back sword first, then the front one with its outline over it
    for (h, t) in [((14.0f32, 14.0f32), (1.4f32, 1.4f32)), ((2.0, 14.0), (14.6, 1.4))] {
        let len = ((t.0 - h.0).powi(2) + (t.1 - h.1).powi(2)).sqrt();
        let (ux, uy) = ((t.0 - h.0) / len, (t.1 - h.1) / len);
        let (px, py) = (-uy, ux);
        // `a` along the sword from the pommel, `c` across it, in icon pixels
        let p = |a: f32, c: f32| ((h.0 + ux * a + px * c) * S, (h.1 + uy * a + py * c) * S);
        let (b0, gd, bw, tip) = (4.4, 3.8, 1.2, 2.8);
        let blade = [p(b0, -bw), p(len - tip, -bw), p(len, 0.0), p(len - tip, bw), p(b0, bw)];
        let left = [p(b0, -bw), p(len - tip, -bw), p(len, 0.0), p(b0, 0.0)];
        let right = [p(b0, 0.0), p(len, 0.0), p(len - tip, bw), p(b0, bw)];
        let guard = [p(gd - 0.6, -2.6), p(gd + 0.6, -2.6), p(gd + 0.6, 2.6), p(gd - 0.6, 2.6)];
        let handle = [p(1.3, -0.75), p(gd, -0.75), p(gd, 0.75), p(1.3, 0.75)];
        let (cx, cy) = p(0.9, 0.0);
        let r = S;
        let ball = |grow: f32| [cx - r - grow, cy - r - grow, cx + r + grow, cy + r + grow];
        // outline: the whole sword drawn dark, 0.7 px bigger all round
        let o = 0.7 * S;
        for poly in [&blade[..], &guard[..], &handle[..]] {
            c.polygon(poly, Some(line), Some(line), 2.0 * o);
        }
        c.ellipse(ball(o), Some(line), None, 1.0);
        c.polygon(&left, Some(lit), None, 1.0);
        c.polygon(&right, Some(dark), None, 1.0);
        c.polygon(&handle, Some(grip), None, 1.0);
        c.polygon(&guard, Some(hilt), None, 1.0);
        c.ellipse(ball(0.0), Some(hilt), None, 1.0);
    }
    crate::img::ops::resize(&c.to_rgba(), N, N)
}

/// "Attack On" in red bold text with a dark outline. Returns (canvas, text width, text height).
fn attack_text_art() -> (image::RgbaImage, u32, u32) {
    use crate::img::font;
    let (txt, px) = ("Attack On", 11.0);
    let w = font::width(txt, px, true).ceil() as u32 + 4;
    let h = 15u32;
    let mut m = image::GrayImage::new(128, 16);
    font::draw(&mut m, txt, 2.0, 1.0, px, true);
    let mut img = image::RgbaImage::new(128, 16);
    for (x, y, p) in img.enumerate_pixels_mut() {
        let a = m.get_pixel(x, y)[0] as f32 / 255.0;
        // the outline: the most text coverage within a pixel
        let mut o = 0u8;
        for dy in -1i64..=1 {
            for dx in -1i64..=1 {
                let (nx, ny) = (x as i64 + dx, y as i64 + dy);
                if nx >= 0 && ny >= 0 && nx < 128 && ny < 16 {
                    o = o.max(m.get_pixel(nx as u32, ny as u32)[0]);
                }
            }
        }
        let oa = o as f32 / 255.0;
        let out_a = a + oa * (1.0 - a);
        if out_a > 0.0 {
            let c = |v: f32| (v * a / out_a).round() as u8;
            *p = image::Rgba([c(255.0), c(40.0), c(40.0), (out_a * 255.0).round() as u8]);
        }
    }
    (img, w.min(128), h)
}

pub const ATTACK_LABEL_ANIM: &str = "A_EFAttackOnLabel";

/// "Attack On" in red next to the class name while auto attack is on. The game shows the
/// player window's A_AttackIndicatorAnimFill piece then (the game's own skin leaves it empty);
/// it becomes the label, inside the bars box so it's drawn over the box's background. The game
/// also draws these pieces a second time, at the same offsets from the window's own corner,
/// under the box: the label is measured from whichever box edge puts that copy out of sight
/// under the box, and the window's height is locked so the two stay put.
pub fn attack_label(b: &mut Builder) -> Result<()> {
    let style = b.recipe.player_window.attack_style.clone();
    let (img, lw, lh) = attack_label_art(&style);
    let (lw, lh) = (lw as i64, lh as i64);
    let mut done = 0;
    let (top, sub, fill) = ("PlayerWindow", "PlayerSubWindow", "A_AttackIndicatorAnimFill");
    let mut files: Vec<String> = b.fs.xml_names().into_iter().filter(|f| f.to_ascii_lowercase().starts_with("equi_playerwindow")).collect();
    files.sort();
    let mut art = false;
    for f in files {
        let tpl = b.fs.xml(&f)?.get(sub, "DrawTemplate").unwrap_or_default();
        let fr = crate::features::ornate::frame_widths(b, &tpl).unwrap_or([0; 4]);
        let x = b.fs.xml(&f)?;
        let Some((_, h)) = x.get_size(top) else { continue };
        if !x.has(sub) || !x.has(fill) || !x.has("PW_Class") || !x.pieces(top).iter().any(|p| p == fill) {
            continue;
        }
        // a box tied to all four window edges the usual way
        let tied = x.flag(sub, "TopAnchorToTop") && !x.flag(sub, "BottomAnchorToTop") && x.get(sub, "AutoStretch").as_deref() == Some("true");
        if !tied {
            continue;
        }
        let (bt, bb) = (x.int(sub, "TopAnchorOffset", 0), x.int(sub, "BottomAnchorOffset", 0));
        let inner_h = h - bt - bb - fr[2] - fr[3];
        // the text: after the class name and the mail / parcel icons that
        // follow it. The swords: right after the class name, where those
        // icons start, and the icons move over to make room (when the box
        // is wide enough for that)
        let left_tied = |it: &str| x.has(it) && x.flag(it, "LeftAnchorToLeft") && x.flag(it, "RightAnchorToLeft");
        let icons: Vec<&str> = ["PW_NewMailIcon", "PW_ParcelsIcon", "PW_ParcelsOverLimitIcon"].into_iter().filter(|it| left_tied(it)).collect();
        let mut lx = 0;
        for it in std::iter::once("PW_Class").chain(icons.iter().copied()) {
            if left_tied(it) {
                lx = lx.max(x.int(it, "RightAnchorOffset", 0));
            }
        }
        let mut lx = lx + 5;
        let mut shift = 0;
        if style.starts_with("swords") && !icons.is_empty() {
            let first = icons.iter().map(|it| x.int(it, "LeftAnchorOffset", 0)).min().unwrap_or(0);
            let end = icons.iter().map(|it| x.int(it, "RightAnchorOffset", 0)).max().unwrap_or(0);
            let (w, _) = x.get_size(top).unwrap_or((0, 0));
            let inner_w = w - x.int(sub, "LeftAnchorOffset", 0) - x.int(sub, "RightAnchorOffset", 0) - fr[0] - fr[1];
            if end + lw + 2 <= inner_w {
                lx = first;
                shift = lw + 2;
            }
        }
        let ct = x.int("PW_Class", "TopAnchorOffset", 0);
        let cb = x.int("PW_Class", "BottomAnchorOffset", ct + 16);
        // the game's own layouts start the class name 1 px above the box
        let ly = (ct + ((cb - ct) - lh) / 2).max(0);
        if !x.flag("PW_Class", "TopAnchorToTop") || ly + lh > inner_h {
            continue;
        }
        // the copy at the window's corner is hidden when it falls on the box
        let hidden = |y: i64| y >= bt && y + lh <= h - bb;
        let a = if hidden(ly) { (ly, ly + lh, true, true) } else { (inner_h - ly, inner_h - ly - lh, false, false) };
        if !art {
            b.register_texture("eqlf_attackon.tga", img.clone(), false)?;
            b.add_anim(ATTACK_LABEL_ANIM, &[("eqlf_attackon.tga".into(), 0, 0, lw as u32, lh as u32, 1000)])?;
            art = true;
        }
        let x = b.fs.xml(&f)?;
        let nl = x.nl;
        x.put_body(fill, &format!("{nl}\t\t<ScreenID>{fill}</ScreenID>{nl}\t\t<Animation>{ATTACK_LABEL_ANIM}</Animation>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}\t\t<AutoDraw>false</AutoDraw>{nl}\t\t<Style_Transparent>true</Style_Transparent>{nl}\t"));
        x.anchors(fill, a.0, a.1, lx, lx + lw, a.2, a.3, true, true);
        for it in &icons {
            if shift > 0 {
                for tag in ["LeftAnchorOffset", "RightAnchorOffset"] {
                    let v = x.int(it, tag, 0);
                    x.set(it, tag, v + shift);
                }
            }
        }
        if drop_piece(x, top, fill) {
            x.add_piece(sub, fill);
        }
        x.set(top, "MinVSize", h);
        x.set(top, "MaxVSize", h);
        done += 1;
    }
    let what = if style.starts_with("swords") { "Crossed swords" } else { "\"Attack On\" label" };
    b.say(format!("{what} on {done} player window layouts (their height is locked)"));
    Ok(())
}

fn slot_name(base: &str, i: usize) -> String {
    if i == 0 {
        format!("EQUI_{base}.xml")
    } else {
        format!("EQUI_{base}{i}.xml")
    }
}

/// Current text of every stock slot, or None when one is missing.
pub(crate) fn read_slots(b: &mut Builder, base: &str, n: usize) -> Option<Vec<Vec<u8>>> {
    (0..n).map(|i| b.fs.xml(&slot_name(base, i)).ok().map(|x| x.t.clone())).collect()
}

pub(crate) fn write_slot(b: &mut Builder, base: &str, i: usize, text: Vec<u8>) -> Result<()> {
    let x = b.fs.xml(&slot_name(base, i))?;
    x.t = text;
    x.touch();
    Ok(())
}

pub fn own_layouts(b: &mut Builder) -> Result<()> {
    let mut pw = b.recipe.player_window.clone();
    // older recipes picked a thickness instead
    pw.large_attack_border |= pw.attack_border_size > 3;
    pw.large_con_border |= pw.con_border_size > 3;
    let (panel, buffs) = pw.design();
    let rows: Vec<(&str, &str, &[u32])> = pw.stats.iter().filter_map(|id| crate::recipe::STAT_ROWS.iter().find(|r| r.0 == id).copied()).collect();
    // player: built from the game's resizable layouts (1 buffs below, 3 on top, 5 none; the
    // "Large Attack Indicator" ones are 2, 4 and 6)
    if !pw.stats_layout {
        // the game's own player window
    } else if let Some(stock) = read_slots(b, "PlayerWindow", 7) {
        let design = Design { panel: st(&panel, &PANELS), buffs: st(&buffs, &BUFFS), weapons: pw.weapon_slots };
        let slots = Slots::from(&pw);
        let vs = variations(design);
        // the orbs take the first slot, the bars designs follow
        let first = if pw.orb {
            crate::features::orb::orb_art(b)?;
            write_slot(b, "PlayerWindow", 0, crate::features::orb::orb_layout(&stock[5 + pw.large_attack_border as usize]))?;
            1
        } else {
            0
        };
        for (i, d) in vs.iter().enumerate().take(7 - first) {
            let i = i + first;
            let large = pw.large_attack_border as usize;
            let base = match d.buffs {
                "bottom" => &stock[1 + large],
                "off" => &stock[5 + large],
                _ => &stock[3 + large],
            };
            let text = player_layout(base, d, &rows, &slots, pw.large_attack_border, pw.player_buff_size);
            write_slot(b, "PlayerWindow", i, text)?;
        }
        b.say(format!(
            "player window: {} layouts, first \"{}\" ({} stat rows)",
            vs.len(),
            if pw.orb { "EQL Forge - Health and mana orbs".to_string() } else { label(&vs[0]) },
            rows.len()
        ));
    } else {
        b.say("player window: the game's layout files are incomplete, left as they are");
    }
    // target: the game's own layouts (without the large con square), with or without the con
    // border, yours first, all renamed; the last slot is the game's fixed-size one
    let tb = st(&pw.target_buffs, &BUFFS);
    if let Some(stock) = read_slots(b, "TargetWindow", 7).filter(|_| pw.forge_target()) {
        con_edge(b)?;
        // the "Large Target Con Indicator" layouts follow each regular one
        let large = pw.target_con_border && pw.large_con_border;
        let idx = |b: &str, border: bool| {
            let i = match b {
                "bottom" => 1,
                "top" => 3,
                _ => 5,
            };
            i + (border && large) as usize
        };
        let mut order: Vec<(&str, bool)> = vec![(tb, pw.target_con_border)];
        for border in [pw.target_con_border, !pw.target_con_border] {
            for b_ in BUFFS {
                if !order.contains(&(b_, border)) {
                    order.push((b_, border));
                }
            }
        }
        let with = |text: &[u8], border: bool, name: String| {
            let mut x = XFile::new("t", text.to_vec());
            x.set_field("TargetWindow", "MenuName", name);
            if border {
                con_border(&mut x, "TargetWindow", large);
            }
            bigger_buffs(&mut x, "TargetWindow", "Target_BuffWindow", "Target_Buff_Template", pw.target_buff_size as i64);
            x.t
        };
        let border_name = |border: bool| match (border, large) {
            (false, _) => "",
            (true, false) => ", con border",
            (true, true) => ", large con border",
        };
        for (i, (b_, border)) in order.iter().enumerate() {
            let name = format!("EQL Forge - {}{}", cap_first(buffs_text(b_)), border_name(*border));
            write_slot(b, "TargetWindow", i, with(&stock[idx(b_, *border)], *border, name))?;
        }
        let name = format!("EQL Forge - Buffs on top (fixed size){}", border_name(pw.target_con_border));
        write_slot(b, "TargetWindow", 6, with(&stock[0], pw.target_con_border, name))?;
    }
    // pet: buffs on top (0), below (1) or none (2), yours first
    let pb = st(&pw.pet_buffs, &BUFFS);
    if let Some(stock) = read_slots(b, "PetInfoWindow", 3).filter(|_| pw.forge_pet()) {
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
            bigger_pet_buffs(&mut x, pw.pet_buff_size as i64);
            write_slot(b, "PetInfoWindow", i, x.t)?;
        }
    }
    b.say(format!(
        "target window: buffs {tb}{}{}; pet window: buffs {pb}",
        if pw.target_con_border { ", con border" } else { "" },
        if pw.target_buff_size > STOCK_BUFF as u32 { format!(", {} px buff icons", pw.target_buff_size) } else { String::new() }
    ));
    if pw.pet_buff_size > STOCK_BUFF as u32 {
        b.say(format!("pet window: {} px buff icons", pw.pet_buff_size));
    }
    if pw.player_buff_size > STOCK_BUFF as u32 {
        b.say(format!("player window: {} px buff icons", pw.player_buff_size));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn crossed_swords_fill_their_square() {
        for (style, gold) in [("swords", true), ("swords_red", false)] {
            let (img, w, h) = super::attack_label_art(style);
            assert_eq!((img.width(), img.height(), w, h), (16, 16, 16, 16));
            let red = img.pixels().filter(|p| p[3] > 200 && p[0] > 200 && p[1] < 110).count();
            let goldish = img.pixels().filter(|p| p[3] > 200 && p[0] > 180 && p[1] > 130 && p[2] < 120).count();
            assert!(red > 10, "{style}: {red} red pixels");
            assert_eq!(goldish > 0, gold, "{style}: {goldish} gold pixels");
            // see-through corners between the blades and the hilts
            assert_eq!(img.get_pixel(8, 0)[3], 0);
            if let Ok(dir) = std::env::var("EQLF_SWORDS_OUT") {
                img.save(format!("{dir}/{style}.png")).unwrap();
            }
        }
        assert!(super::attack_label_art("text").1 > 16);
    }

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
