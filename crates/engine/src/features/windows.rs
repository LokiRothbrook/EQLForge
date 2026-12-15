//! Window features: compass with info rows or a big digital clock, wider
//! pet window, '%' after readouts, pet HP numbers. Port of extras.py
//! (compass_readout, pet_window_width, percent_suffixes, pet_hp_numbers);
//! the big clock is new.

use crate::build::Builder;
use crate::img::ops::Rgb;
use crate::xml::{mask_comments, rx, XFile};
use anyhow::Result;
use regex::Regex;

static FONT_RX: std::sync::LazyLock<Regex> = std::sync::LazyLock::new(|| Regex::new(r"<Font>(\d+)</Font>").unwrap());

const COMPASS_IN_W: i64 = 180;
const STRIP_H: i64 = 24;
const ROWS: [i64; 4] = [12, 13, 12, 16]; // location, zone, Norrath time, local time
const CLICK_THROUGH: &str = "Style_TransparentControl";

#[allow(clippy::too_many_arguments)]
pub(crate) fn clabel(nl: &str, item: &str, eq: Option<u32>, text: &str, left: i64, right: i64, align: &str, c: Rgb, h: i64, font: u32) -> String {
    let al = match align {
        "L" => "AlignLeft",
        "R" => "AlignRight",
        _ => "AlignCenter",
    };
    let eqt = eq.map(|e| format!("\t\t<EQType>{e}</EQType>{nl}")).unwrap_or_default();
    format!("\t<Label item = \"{item}\">{nl}\t\t<ScreenID>{item}</ScreenID>{nl}{eqt}\t\t<Font>{font}</Font>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}\t\t<Location>{nl}\t\t\t<X>{left}</X>{nl}\t\t\t<Y>0</Y>{nl}\t\t</Location>{nl}\t\t<Size>{nl}\t\t\t<CX>{}</CX>{nl}\t\t\t<CY>{h}</CY>{nl}\t\t</Size>{nl}\t\t<Text>{text}</Text>{nl}\t\t<TextColor>{nl}\t\t\t<R>{}</R>{nl}\t\t\t<G>{}</G>{nl}\t\t\t<B>{}</B>{nl}\t\t</TextColor>{nl}\t\t<NoWrap>true</NoWrap>{nl}\t\t<{al}>true</{al}>{nl}\t\t<AlignVCenter>true</AlignVCenter>{nl}\t\t<FontShadow>true</FontShadow>{nl}\t</Label>{nl}", right - left, c.0, c.1, c.2)
}

pub(crate) fn crow(nl: &str, item: &str, w: i64, h: i64, pieces: &[String]) -> String {
    let p: String = pieces.iter().map(|x| format!("\t\t<Pieces>{x}</Pieces>{nl}")).collect();
    format!("\t<Screen item = \"{item}\">{nl}\t\t<ScreenID>{item}</ScreenID>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}\t\t<Location>{nl}\t\t\t<X>0</X>{nl}\t\t\t<Y>0</Y>{nl}\t\t</Location>{nl}\t\t<Size>{nl}\t\t\t<CX>{w}</CX>{nl}\t\t\t<CY>{h}</CY>{nl}\t\t</Size>{nl}\t\t<Style_Transparent>true</Style_Transparent>{nl}\t\t<Style_Border>false</Style_Border>{nl}\t\t<Style_TransparentControl>true</Style_TransparentControl>{nl}{p}\t</Screen>{nl}")
}

fn cbox(nl: &str, kind: &str, item: &str, w: i64, top: i64, bottom: i64, inner: &str) -> String {
    format!("\t<{kind} item = \"{item}\">{nl}\t\t<ScreenID>{item}</ScreenID>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}\t\t<Location>{nl}\t\t\t<X>0</X>{nl}\t\t\t<Y>{top}</Y>{nl}\t\t</Location>{nl}\t\t<Size>{nl}\t\t\t<CX>{w}</CX>{nl}\t\t\t<CY>{}</CY>{nl}\t\t</Size>{nl}\t\t<Style_Transparent>true</Style_Transparent>{nl}{inner}\t</{kind}>{nl}", bottom - top)
}

pub(crate) fn info_box(nl: &str, item: &str, w: i64, top: i64, bottom: i64, rows: &[&str]) -> String {
    let inner = format!(
        "\t\t<Style_Border>false</Style_Border>{nl}\t\t<Style_VScroll>false</Style_VScroll>{nl}\t\t<Style_Dividers>false</Style_Dividers>{nl}\t\t<Style_TransparentControl>true</Style_TransparentControl>{nl}\t\t<ResizeLast>false</ResizeLast>{nl}\t\t<Spacing>0</Spacing>{nl}{}",
        rows.iter().map(|r| format!("\t\t<Pieces>Screen:{r}</Pieces>{nl}")).collect::<String>()
    );
    cbox(nl, "VerticalLayoutBox", item, w, top, bottom, &inner)
}

/// Compass with toggleable rows: location (X Y Z), zone, Norrath time and
/// local time. Fixed width, height adjustable, drag from anywhere.
pub fn compass(b: &mut Builder) -> Result<()> {
    let c = b.recipe.compass.clone();
    if c.mode == "clock" {
        return big_clock(b);
    }
    let x = b.fs.xml("EQUI_CompassWindow.xml")?;
    let nl = x.nl;
    let w = COMPASS_IN_W;
    let (zone_c, cap_c, time_c) = ((226, 206, 255), (226, 206, 255), (236, 228, 255));
    let loc_c = [("X", (150, 200, 255)), ("Y", (255, 150, 236)), ("Z", (190, 160, 255))];
    let p = "EF";
    let rows = [format!("{p}_CmpLoc"), format!("{p}_CmpZone"), format!("{p}_CmpNorrath"), format!("{p}_CmpLocal")];
    let mut defs = clabel(nl, &format!("{p}_ZoneLabel"), Some(1020), "", 0, w, "C", zone_c, 13, 1);
    let (cap, gap) = (11, 6);
    let slots = [("X", 1021, 30), ("Y", 1022, 30), ("Z", 1023, 25)];
    let mut xx = (w - slots.iter().map(|s| cap + s.2).sum::<i64>() - gap * 2) / 2;
    let mut loc = vec![];
    for (axis, eq, slot) in slots {
        let colr = loc_c.iter().find(|l| l.0 == axis).unwrap().1;
        defs += &clabel(nl, &format!("{p}_Loc{axis}Cap"), None, &format!("{axis}:"), xx, xx + cap, "L", cap_c, 12, 1);
        defs += &clabel(nl, &format!("{p}_Loc{axis}"), Some(eq), "", xx + cap, xx + cap + slot, "L", colr, 12, 1);
        loc.push(format!("{p}_Loc{axis}Cap"));
        loc.push(format!("{p}_Loc{axis}"));
        xx += cap + slot + gap;
    }
    defs += &clabel(nl, &format!("{p}_NorrathTime"), Some(1025), "", 0, w, "C", time_c, ROWS[2], 1);
    defs += &clabel(nl, &format!("{p}_LocalTime"), Some(1024), "", 0, w, "C", time_c, ROWS[3], 3);
    defs += &crow(nl, &rows[0], w, ROWS[0], &loc);
    defs += &crow(nl, &rows[1], w, ROWS[1], &[format!("{p}_ZoneLabel")]);
    defs += &crow(nl, &rows[2], w, ROWS[2], &[format!("{p}_NorrathTime")]);
    defs += &crow(nl, &rows[3], w, ROWS[3], &[format!("{p}_LocalTime")]);
    // Only the rows switched on in the app: <Menus> toggles on the compass
    // show up in every window's right-click menu in EQL.
    let on = [c.show_location, c.show_zone, c.show_norrath_time, c.show_local_time];
    let start_h = STRIP_H + if on.iter().any(|v| *v) { 1 } else { 0 } + ROWS.iter().zip(on).filter(|(_, o)| *o).map(|(h, _)| *h).sum::<i64>();
    let in_h = start_h;
    let rr: Vec<&str> = rows.iter().zip(on).filter(|(_, o)| *o).map(|(s, _)| s.as_str()).collect();
    defs += &info_box(nl, &format!("{p}_CmpInfo"), w, STRIP_H + 1, in_h.max(STRIP_H + 1), &rr);
    defs += &cbox(nl, "DragBox", &format!("{p}_CmpDrag"), w, 0, in_h, "");
    x.insert_before_item("CompassWindow", &defs);
    x.anchors("CMPW_Overlay", 0, STRIP_H, 0, 0, true, true, true, false);
    x.set_size("CompassWindow", w + 10, start_h + 10);
    x.set("CompassWindow", "Style_Sizable", "true");
    for (tag, v) in [("MinHSize", w), ("MaxHSize", w), ("MinVSize", STRIP_H), ("MaxVSize", in_h)] {
        x.set("CompassWindow", tag, v);
    }
    x.add_piece("CompassWindow", &format!("VerticalLayoutBox:{p}_CmpInfo"));
    x.add_piece("CompassWindow", &format!("DragBox:{p}_CmpDrag"));
    b.say("compass: location, zone, Norrath + local time rows");
    Ok(())
}

/// The compass window as a big digital clock (local time), with optional
/// small rows for Norrath time and the zone. The compass strip pieces stay
/// defined (the window code expects them) but are shrunk to nothing.
fn big_clock(b: &mut Builder) -> Result<()> {
    let c = b.recipe.compass.clone();
    let x = b.fs.xml("EQUI_CompassWindow.xml")?;
    let nl = x.nl;
    // the clock alone ("12:34:56 PM" in the big font, Norrath time under it) needs about 140 px;
    // zone names can be long, so the zone row gets the full width
    let w = if c.show_zone { 200 } else { 150 };
    let big_h = 34;
    for it in ["CMPW_Strip1", "CMPW_Strip2", "CMPW_Overlay"] {
        x.set_size(it, 0, 0);
    }
    let p = "EF";
    // the time in the accent color, exactly ("Lbl" keeps the palette pass off it); very dark
    // accents are lifted just enough to read on a dark window
    let accent = crate::color::parse_hex(&b.recipe.palette.accent).unwrap_or(crate::color::DESIGN_ACCENT);
    let lum = (0.2126 * accent.0 as f32 + 0.7152 * accent.1 as f32 + 0.0722 * accent.2 as f32) / 255.0;
    let time_c = if lum < 0.12 { crate::img::ops::lerp_rgb(accent, (255, 255, 255), (0.12 - lum) / 0.12 * 0.45) } else { accent };
    let rows = [format!("{p}_ClkLocal"), format!("{p}_ClkNorrath"), format!("{p}_ClkZone")];
    let mut defs = clabel(nl, &format!("{p}_ClkTimeLbl"), Some(1024), "", 0, w, "C", time_c, big_h, 6);
    defs += &clabel(nl, &format!("{p}_ClkNorrathTime"), Some(1025), "", 0, w, "C", (206, 196, 236), 13, 1);
    defs += &clabel(nl, &format!("{p}_ClkZoneLabel"), Some(1020), "", 0, w, "C", (226, 206, 255), 13, 1);
    defs += &crow(nl, &rows[0], w, big_h, &[format!("{p}_ClkTimeLbl")]);
    defs += &crow(nl, &rows[1], w, 13, &[format!("{p}_ClkNorrathTime")]);
    defs += &crow(nl, &rows[2], w, 13, &[format!("{p}_ClkZoneLabel")]);
    // Only the rows switched on in the app (no <Menus> toggles: EQL shows
    // them in every window's right-click menu).
    let on = [true, c.show_norrath_time, c.show_zone];
    let start_h = big_h + if c.show_norrath_time { 13 } else { 0 } + if c.show_zone { 13 } else { 0 };
    let in_h = start_h;
    let rr: Vec<&str> = rows.iter().zip(on).filter(|(_, o)| *o).map(|(s, _)| s.as_str()).collect();
    defs += &info_box(nl, &format!("{p}_ClkInfo"), w, 0, in_h, &rr);
    defs += &cbox(nl, "DragBox", &format!("{p}_ClkDrag"), w, 0, in_h, "");
    x.insert_before_item("CompassWindow", &defs);
    x.set_size("CompassWindow", w + 10, start_h + 10);
    x.set("CompassWindow", "Style_Sizable", "true");
    for (tag, v) in [("MinHSize", w), ("MaxHSize", w), ("MinVSize", big_h), ("MaxVSize", in_h)] {
        x.set("CompassWindow", tag, v);
    }
    x.add_piece("CompassWindow", &format!("VerticalLayoutBox:{p}_ClkInfo"));
    x.add_piece("CompassWindow", &format!("DragBox:{p}_ClkDrag"));
    b.say("compass replaced by a big digital clock (new: test in game)");
    Ok(())
}

fn files_matching(b: &Builder, pat: &str) -> Vec<String> {
    let r = Regex::new(&format!("(?i)^{pat}$")).unwrap();
    b.fs.xml_names().into_iter().filter(|n| r.is_match(n)).collect()
}

/// Wider pet window by default (stock 140 is cramped).
pub fn pet_window_width(b: &mut Builder) -> Result<()> {
    let mut n = 0;
    for f in files_matching(b, r"EQUI_PetInfoWindow\d*\.xml") {
        let x = b.fs.xml(&f)?;
        if let Some((s, e)) = x.span("PetInfoWindow", None) {
            let m = mask_comments(&x.t);
            if let Some(c) = rx(r"<Size>\s*<CX>(\d+)</CX>\s*<CY>(\d+)</CY>").captures(&m[s..e]) {
                let h: i64 = crate::xml::cap(&c, 2).parse().unwrap_or(0);
                x.set_size("PetInfoWindow", 280, h);
                n += 1;
            }
        }
    }
    b.say(format!("pet window 280px wide ({n} layouts)"));
    Ok(())
}

// ------------------------------------------------------------ '%' labels

const PCT_W: i64 = 12;

#[allow(clippy::too_many_arguments)]
fn bar_label(
    nl: &str,
    item: &str,
    eq: Option<u32>,
    text: &str,
    top: i64,
    bottom: i64,
    left: i64,
    right: i64,
    l2l: bool,
    r2l: bool,
    align: &str,
    font: &str,
    colr: Rgb,
    vcenter: bool,
) -> String {
    let eqt = eq.map(|e| format!("\t\t<EQType>{e}</EQType>{nl}")).unwrap_or_default();
    let vc = if vcenter { format!("\t\t<AlignVCenter>true</AlignVCenter>{nl}") } else { String::new() };
    format!("\t<Label item=\"{item}\">{nl}\t\t<ScreenID>{item}</ScreenID>{nl}{eqt}\t\t<Font>{font}</Font>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}\t\t<AutoStretch>true</AutoStretch>{nl}\t\t<TopAnchorToTop>true</TopAnchorToTop>{nl}\t\t<BottomAnchorToTop>true</BottomAnchorToTop>{nl}\t\t<LeftAnchorToLeft>{l2l}</LeftAnchorToLeft>{nl}\t\t<RightAnchorToLeft>{r2l}</RightAnchorToLeft>{nl}\t\t<TopAnchorOffset>{top}</TopAnchorOffset>{nl}\t\t<BottomAnchorOffset>{bottom}</BottomAnchorOffset>{nl}\t\t<LeftAnchorOffset>{left}</LeftAnchorOffset>{nl}\t\t<RightAnchorOffset>{right}</RightAnchorOffset>{nl}\t\t<Text>{text}</Text>{nl}\t\t<TextColor>{nl}\t\t\t<R>{}</R>{nl}\t\t\t<G>{}</G>{nl}\t\t\t<B>{}</B>{nl}\t\t</TextColor>{nl}\t\t<NoWrap>true</NoWrap>{nl}\t\t<{align}>true</{align}>{nl}{vc}\t\t<FontShadow>true</FontShadow>{nl}\t\t<{CLICK_THROUGH}>true</{CLICK_THROUGH}>{nl}\t</Label>{nl}", colr.0, colr.1, colr.2)
}

fn holder(x: &XFile, item: &str) -> Option<String> {
    let m = mask_comments(&x.t);
    let open = rx(r#"<(Screen|Page)\s+item\s*=\s*"([^"]+)"\s*>"#);
    let piece = Regex::new(&format!(r"<Pieces>\s*{}\s*</Pieces>", regex::escape(item))).unwrap();
    let mut pos = 0;
    while let Some(c) = open.captures_at(&m, pos) {
        let g = c.get(0).unwrap();
        let tag = crate::xml::cap(&c, 1);
        let close = format!("</{tag}>");
        let Some(rel) = crate::xml::find(&m[g.end()..], close.as_bytes()) else { break };
        let body = crate::xml::latin1(&m[g.end()..g.end() + rel]);
        if piece.is_match(&body) {
            return Some(crate::xml::cap(&c, 2));
        }
        pos = g.end() + rel + close.len();
    }
    None
}

struct Geo {
    top: i64,
    bottom: i64,
    t2t: bool,
    b2t: bool,
    left: i64,
    right: i64,
    font: String,
    vcenter: bool,
    col: Rgb,
}

fn num(body: &str, tag: &str, d: i64) -> i64 {
    Regex::new(&format!(r"<{tag}>(-?\d+)")).unwrap().captures(body).and_then(|c| c[1].parse().ok()).unwrap_or(d)
}

/// Move the number box PCT_W left (keeping its width) and return the % box.
fn make_room(x: &mut XFile, item: &str) -> Option<Geo> {
    let body = x.body(item)?;
    if !body.contains("<AlignRight>true") || !body.contains("<AutoStretch>true") || body.contains("<RightAnchorToLeft>true") {
        return None;
    }
    let (ro, lo) = (num(&body, "RightAnchorOffset", 0), num(&body, "LeftAnchorOffset", 0));
    x.set(item, "RightAnchorOffset", ro + PCT_W);
    if body.contains("<LeftAnchorToLeft>false") {
        x.set(item, "LeftAnchorOffset", lo + PCT_W);
    } else if lo >= PCT_W {
        x.set(item, "LeftAnchorOffset", lo - PCT_W);
    }
    x.set(item, CLICK_THROUGH, "true");
    let flag = |t: &str| Regex::new(&format!(r"<{t}>(\w+)")).unwrap().captures(&body).map(|c| &c[1] == "true").unwrap_or(true);
    let font = Regex::new(r"<Font>(\d+)</Font>").unwrap().captures(&body).map(|c| c[1].to_string()).unwrap_or("2".into());
    let col = Regex::new(r"<TextColor>\s*(?:<Alpha>\d+</Alpha>\s*)?<R>(\d+)</R>\s*<G>(\d+)</G>\s*<B>(\d+)")
        .unwrap()
        .captures(&body)
        .map(|c| (c[1].parse().unwrap_or(240), c[2].parse().unwrap_or(240), c[3].parse().unwrap_or(240)))
        .unwrap_or((240, 240, 240));
    Some(Geo {
        top: num(&body, "TopAnchorOffset", 0),
        bottom: num(&body, "BottomAnchorOffset", 14),
        t2t: flag("TopAnchorToTop"),
        b2t: flag("BottomAnchorToTop"),
        left: ro + PCT_W,
        right: ro,
        font,
        vcenter: body.contains("<AlignVCenter>true"),
        col,
    })
}

fn style_pct(x: &mut XFile, pct: &str, g: &Geo) {
    x.anchors(pct, g.top, g.bottom, g.left, g.right, g.t2t, g.b2t, false, false);
    for (tag, v) in [("Text", "%"), ("Font", g.font.as_str()), ("NoWrap", "true"), ("AlignLeft", "true"), ("FontShadow", "true"), (CLICK_THROUGH, "true")] {
        x.set(pct, tag, v);
    }
    if g.vcenter {
        x.set(pct, "AlignVCenter", "true");
    }
    let nl = x.nl;
    if let Some(body) = x.body(pct) {
        let b2 = Regex::new(r"(?s)\s*<TextColor>.*?</TextColor>").unwrap().replace_all(&body, "").to_string();
        let nb = format!(
            "{}{nl}\t\t<TextColor>{nl}\t\t\t<R>{}</R>{nl}\t\t\t<G>{}</G>{nl}\t\t\t<B>{}</B>{nl}\t\t</TextColor>{nl}\t",
            b2.trim_end(),
            g.col.0,
            g.col.1,
            g.col.2
        );
        x.put_body(pct, &nb);
    }
}

/// '%' after percentage readouts: the game's own % pieces where they exist,
/// our own label where the number is always there.
pub fn percent_suffixes(b: &mut Builder) -> Result<()> {
    // each window has its own switch
    let pw = b.recipe.player_window.clone();
    let mut game_pct: Vec<(&str, Vec<(String, String)>)> = vec![];
    let mut own: Vec<(&str, Vec<&str>)> = vec![];
    if pw.percent_labels {
        game_pct.push((
            r"EQUI_PlayerWindow\d*\.xml",
            vec![
                ("Player_HPLabel".into(), "Player_HPPercLabel".into()),
                ("Player_ManaLabel".into(), "Player_ManaPercLabel".into()),
                ("Player_FatigueLabel".into(), "Player_FatiguePercLabel".into()),
            ],
        ));
        own.push((r"EQUI_PlayerWindow\d*\.xml", vec!["PW_ExpLabel", "PW_AltAdvLabel"]));
    }
    if pw.pct_target() {
        game_pct.push((r"EQUI_TargetOfTargetWindow\d*\.xml", vec![("TargetOfTarget_HPLabel".into(), "TargetOfTarget_HPPercLabel".into())]));
        own.push((r"EQUI_TargetWindow\d*\.xml", vec!["Target_HPLabel", "Target_MPNumbers", "Target_FatigueLabel", "TTargetOfTarget_HPLabel"]));
    }
    if pw.pct_group() {
        game_pct.push((r"EQUI_GroupWindow\d*\.xml", (1..12).map(|i| (format!("GW_HPLabel{i}"), format!("GW_HPPercLabel{i}"))).collect()));
        // your own row (features::group) has no % piece of the game's
        own.push((r"EQUI_GroupWindow\d*\.xml", vec!["EF_GWYouHPPct"]));
    }
    if pw.pct_pet() {
        own.push((r"EQUI_PetInfoWindow\d*\.xml", vec!["PIW_PetCellPct"]));
    }
    let (mut ng, mut no) = (0, 0);
    let names = b.fs.xml_names();
    for f in names {
        let fm = |p: &str| Regex::new(&format!("(?i)^{p}$")).unwrap().is_match(&f);
        let pairs: Vec<(String, String)> = game_pct.iter().filter(|(p, _)| fm(p)).flat_map(|(_, v)| v.clone()).collect();
        let owns: Vec<&str> = own.iter().filter(|(p, _)| fm(p)).flat_map(|(_, v)| v.clone()).collect();
        if pairs.is_empty() && owns.is_empty() {
            continue;
        }
        let x = b.fs.xml(&f)?;
        let nl = x.nl;
        for (numl, pct) in pairs {
            if !(x.has(&numl) && x.has(&pct)) {
                continue;
            }
            let (hn, hp) = (holder(x, &numl), holder(x, &pct));
            let Some(hn) = hn else { continue };
            let Some(g) = make_room(x, &numl) else { continue };
            style_pct(x, &pct, &g);
            if hp.as_deref() != Some(hn.as_str()) {
                if let Some(hp) = hp {
                    if let Some(hb) = x.body(&hp) {
                        let r = Regex::new(&format!(r"[ \t]*<Pieces>\s*{}\s*</Pieces>[ \t]*\r?\n", regex::escape(&pct))).unwrap();
                        let nb = r.replace(&hb, "").to_string();
                        x.put_body(&hp, &nb);
                    }
                }
                x.add_piece(&hn, &pct);
            }
            ng += 1;
        }
        for numl in owns {
            if !x.has(numl) {
                continue;
            }
            let Some(h) = holder(x, numl) else { continue };
            let Some(g) = make_room(x, numl) else { continue };
            let pct = format!("EF_Pct_{numl}");
            x.insert_before_item(&h, &bar_label(nl, &pct, None, "%", g.top, g.bottom, g.left, g.right, false, false, "AlignLeft", &g.font, g.col, g.vcenter));
            x.add_piece(&h, &pct);
            no += 1;
        }
    }
    b.say(format!("'%': game pieces on {ng} readouts, ours on {no}"));
    Ok(())
}

/// 'current/max' on the pet's health bar and the pet's target's health.
pub fn pet_hp_numbers(b: &mut Builder) -> Result<()> {
    let mut n = 0;
    for f in files_matching(b, r"EQUI_PetInfoWindow\d*\.xml") {
        let x = b.fs.xml(&f)?;
        if !(x.has("PIW_PetStatus") && x.has("PIW_PetRowGauge")) {
            continue;
        }
        let nl = x.nl;
        let g = x.body("PIW_PetRowGauge").unwrap_or_default();
        let (top, bottom) = (num(&g, "TopAnchorOffset", 2), num(&g, "BottomAnchorOffset", 16));
        let pct = x.body("PIW_PetCellPct").unwrap_or_default();
        let edge = num(&pct, "LeftAnchorOffset", 50) + 4;
        let (maxw, sl, curw) = (40, 6, 44);
        let white = (255, 255, 255);
        let mut defs = bar_label(nl, "EF_PetHPMax", Some(339), "", top, bottom, edge + maxw, edge, false, false, "AlignLeft", "2", white, true);
        defs += &bar_label(nl, "EF_PetHPSlash", None, "/", top, bottom, edge + maxw + sl, edge + maxw, false, false, "AlignCenter", "2", white, true);
        defs +=
            &bar_label(nl, "EF_PetHPCur", Some(338), "", top, bottom, edge + maxw + sl + curw, edge + maxw + sl, false, false, "AlignRight", "2", white, true);
        let items = ["EF_PetHPCur", "EF_PetHPSlash", "EF_PetHPMax"];
        let mut tgt: Vec<&str> = vec![];
        if let Some(t_) = x.body("PIW_PetCellTarget") {
            let (tt, tb) = (num(&t_, "TopAnchorOffset", 19), num(&t_, "BottomAnchorOffset", 32));
            let (pl, pr) = (num(&pct, "LeftAnchorOffset", 50), num(&pct, "RightAnchorOffset", 14));
            let pfont = FONT_RX.captures(&pct).map(|c| c[1].to_string()).unwrap_or("3".into());
            defs += &bar_label(nl, "EF_PetTargetHP", Some(301), "", tt, tb, pl, pr, false, false, "AlignRight", &pfont, white, true);
            let ppct = x.body("EF_Pct_PIW_PetCellPct").unwrap_or_default();
            let (ql, qr) = (num(&ppct, "LeftAnchorOffset", pr), num(&ppct, "RightAnchorOffset", 2));
            defs += &bar_label(nl, "EF_PetTargetPct", None, "%", tt, tb, ql, qr, false, false, "AlignLeft", &pfont, white, pct.contains("<AlignVCenter>true"));
            tgt = vec!["EF_PetTargetHP", "EF_PetTargetPct"];
        }
        x.insert_before_item("PIW_PetStatus", &defs);
        for it in items.iter().chain(tgt.iter()) {
            x.add_piece("PIW_PetStatus", it);
        }
        if x.has("PetInfoWindow") {
            let m = format!(
                "\t\t<Menus>{nl}\t\t\t<ID>2</ID>{nl}{}\t\t\t<Text>Show pet HP numbers</Text>{nl}\t\t\t<Default>true</Default>{nl}\t\t</Menus>{nl}",
                items.iter().map(|i| format!("\t\t\t<Pieces>{i}</Pieces>{nl}")).collect::<String>()
            );
            let body = x.body("PetInfoWindow").unwrap();
            let nb = format!("{}{nl}{m}\t", body.trim_end());
            x.put_body("PetInfoWindow", &nb);
        }
        n += 1;
    }
    b.say(format!("pet window: HP numbers + pet's target health ({n} layouts)"));
    Ok(())
}

// ------------------------------------------------------------ stats layouts

pub(crate) fn inv_slot(nl: &str, item: &str, slot: u32, bg: &str, x: i64, y: i64, s: i64) -> String {
    format!("\t<InvSlot item = \"{item}\">{nl}\t\t<ScreenID>{item}</ScreenID>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}\t\t<Location>{nl}\t\t\t<X>{x}</X>{nl}\t\t\t<Y>{y}</Y>{nl}\t\t</Location>{nl}\t\t<Size>{nl}\t\t\t<CX>{s}</CX>{nl}\t\t\t<CY>{s}</CY>{nl}\t\t</Size>{nl}\t\t<Background>{bg}</Background>{nl}\t\t<EQType>inventory/Equip {slot}</EQType>{nl}\t</InvSlot>{nl}")
}

/// The game's Alternate Advancement window places its right panel (experience,
/// AA counts, Train buttons, filters) at fixed spots, while the ability list
/// stretches with the window. The game remembers each window's size and opens
/// the AA window wider than the layout (and wider still for themed borders
/// that grow it), so the list and its scrollbar slid under the panel. The
/// panel now hangs from the window's right edge, so it moves over as the
/// window widens and the list fills the rest.
pub fn aa_right_panel(b: &mut Builder) -> Result<()> {
    let (file, top, list) = ("EQUI_AAWindow.xml", "AAWindow", "AAW_Subwindows");
    let Ok(x) = b.fs.xml(file) else { return Ok(()) };
    let tpl = x.get(top, "DrawTemplate").unwrap_or_default();
    let fr = crate::features::ornate::frame_widths(b, &tpl).unwrap_or([5; 4]);
    let x = b.fs.xml(file)?;
    let Some((ww, _)) = x.get_size(top) else { return Ok(()) };
    // the client width the layout was made for, and where the list ends
    let cw = ww - fr[0] - fr[1];
    let from_right = x.get(list, "RightAnchorToLeft").is_some_and(|v| v.trim().eq_ignore_ascii_case("false"));
    let Some(gap) = x.get(list, "RightAnchorOffset").and_then(|v| v.trim().parse::<i64>().ok()).filter(|_| from_right) else { return Ok(()) };
    let split = cw - gap;
    let body = x.body(top).unwrap_or_default();
    let kids: Vec<String> = rx(r"<Pieces>\s*(?:\w+:)?([^<\s]+)\s*</Pieces>").captures_iter(body.as_bytes()).map(|c| crate::xml::cap(&c, 1)).collect();
    let mut n = 0;
    for k in kids {
        if x.get(&k, "AutoStretch").is_some_and(|v| v.trim().eq_ignore_ascii_case("true")) {
            continue;
        }
        let (Some((lx, ly)), Some((w, h))) = (x.get_loc(&k), x.get_size(&k)) else { continue };
        if lx < split - 4 {
            continue; // not in the right panel
        }
        x.set(&k, "AutoStretch", "true");
        x.set(&k, "LeftAnchorToLeft", "false");
        x.set(&k, "LeftAnchorOffset", cw - lx);
        x.set(&k, "RightAnchorToLeft", "false");
        x.set(&k, "RightAnchorOffset", cw - lx - w);
        x.set(&k, "TopAnchorToTop", "true");
        x.set(&k, "TopAnchorOffset", ly);
        x.set(&k, "BottomAnchorToTop", "true");
        x.set(&k, "BottomAnchorOffset", ly + h);
        n += 1;
    }
    b.say(format!("AA window: right panel follows the window's right edge ({n} pieces)"));
    Ok(())
}
