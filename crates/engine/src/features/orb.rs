//! Health and mana orbs: a player window layout with round globes that fill
//! from the bottom up.
//!
//! The game's gauges only fill left to right, so the vertical fill is
//! faked. An orb is a stack of thin rows, each a small screen as wide as the
//! circle is at that height. Inside each row sits a gauge `N` times as wide
//! as the row, moved left by the row's number: only the stretch of the gauge
//! between `i/N` and `(i+1)/N` shows through the row, so the row fills once
//! your health passes its height. Rows fill from the bottom up, the topmost
//! one left to right as it goes. A metal ring with glass shading goes on top.
//!
//! This relies on a screen clipping what's inside it to its own edges. If
//! the game doesn't, the long gauges show beside the orb: test in game.

use crate::build::Builder;
use crate::features::heraldry::trim;
use crate::img::canvas::Canvas;
use crate::paint::heraldry as H;
use crate::xml::{rx, XFile};
use anyhow::Result;
use image::{Rgba, RgbaImage};

/// Orb diameter (the liquid) and ring width.
const D: i64 = 84;
const RING: i64 = 6;
/// Height of one row of the fake fill.
const ROW_H: i64 = 2;
const N: i64 = D / ROW_H;

/// Textures and animations for the orbs: a white fill (tinted per row), a
/// dark empty glass and the ring overlay.
pub fn orb_art(b: &mut Builder) -> Result<()> {
    if b.rect("A_EFOrbFill").is_some() {
        return Ok(());
    }
    let t = trim(b);
    let o = (D + 2 * RING) as u32;
    let mut tex = RgbaImage::new(128, 128);
    // overlay: ring, glass shading toward the rim, a highlight
    let ring = H::mask_of(o * 4, o * 4, |c: &mut Canvas| {
        let k = 4.0;
        let (r_out, r_in) = (o as f32 / 2.0, D as f32 / 2.0 - 0.5);
        let cc = o as f32 / 2.0;
        c.ellipse([(cc - r_out) * k, (cc - r_out) * k, (cc + r_out) * k, (cc + r_out) * k], Some([255, 255, 255, 255]), None, 1.0);
        c.ellipse([(cc - r_in) * k, (cc - r_in) * k, (cc + r_in) * k, (cc + r_in) * k], Some([0, 0, 0, 255]), None, 1.0);
    });
    let ring = H::metal_shape(&ring, o, o, 4, &t.metal);
    let mut ov = RgbaImage::new(o, o);
    let (cc, r) = (o as f32 / 2.0, D as f32 / 2.0);
    for (x, y, p) in ov.enumerate_pixels_mut() {
        let (dx, dy) = (x as f32 + 0.5 - cc, y as f32 + 0.5 - cc);
        let d = dx.hypot(dy) / r;
        if d >= 1.0 {
            continue;
        }
        // darker toward the rim: a sphere
        let mut a = (d.powf(2.2) * 150.0).min(150.0);
        let mut c = [0f32, 0.0, 0.0];
        // a soft highlight up and to the left
        let (hx, hy) = (dx / r + 0.34, dy / r + 0.42);
        let h = (1.0 - (hx * hx / 0.14 + hy * hy / 0.06)).max(0.0);
        if h > 0.0 {
            let ha = h.powf(1.8) * 105.0;
            c = [255.0; 3];
            a = ha.max(a * (1.0 - h));
        }
        *p = Rgba([c[0] as u8, c[1] as u8, c[2] as u8, a as u8]);
    }
    crate::img::ops::over(&mut ov, &ring);
    crate::img::ops::blit(&mut tex, &ov, 0, 0);
    // fill (white, tinted) and empty glass, one row tall
    for x in 0..8 {
        for y in 0..ROW_H as u32 {
            tex.put_pixel(100 + x, y, Rgba([255, 255, 255, 255]));
            tex.put_pixel(100 + x, 4 + y, Rgba([18, 12, 16, 215]));
        }
    }
    b.in_part("exact", |b| b.register_texture("eqlf_orb.tga", tex, false))?;
    b.add_anim("A_EFOrbRing", &[("eqlf_orb.tga".into(), 0, 0, o, o, 1000)])?;
    b.add_anim("A_EFOrbFill", &[("eqlf_orb.tga".into(), 100, 0, 8, ROW_H as u32, 1000)])?;
    b.add_anim("A_EFOrbEmpty", &[("eqlf_orb.tga".into(), 100, 4, 8, ROW_H as u32, 1000)])
}

/// Row i (0 = bottom): its chord and top in the orb.
fn row(i: i64) -> (i64, i64, i64) {
    let r = D as f32 / 2.0;
    let top = D - (i + 1) * ROW_H;
    let yc = top as f32 + ROW_H as f32 / 2.0 - r;
    let chord = (2.0 * (r * r - yc * yc).max(0.0).sqrt()).round().max(2.0) as i64;
    let x = (D - chord) / 2;
    (x, top, chord)
}

/// One orb at (ox, oy) (the ring's top-left): the rows, the ring and the
/// labels on top. Returns (defs, pieces).
#[allow(clippy::too_many_arguments)]
fn orb(nl: &str, name: &str, eq: u32, ox: i64, oy: i64, top_c: (f32, f32, f32), bot_c: (f32, f32, f32), labels: &[(u32, i64, u32)]) -> (String, Vec<String>) {
    let mut defs = String::new();
    let mut pieces = vec![];
    let (lx, ly) = (ox + RING, oy + RING);
    for i in 0..N {
        let (x, top, chord) = row(i);
        let t = i as f32 / (N - 1) as f32;
        let c = (bot_c.0 + (top_c.0 - bot_c.0) * t, bot_c.1 + (top_c.1 - bot_c.1) * t, bot_c.2 + (top_c.2 - bot_c.2) * t);
        let g = format!("EF_{name}G{i}");
        let s = format!("EF_{name}R{i}");
        defs += &format!(
            "\t<Gauge item = \"{g}\">{nl}\t\t<ScreenID>{g}</ScreenID>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}\t\t<Location>{nl}\t\t\t<X>{}</X>{nl}\t\t\t<Y>0</Y>{nl}\t\t</Location>{nl}\t\t<Size>{nl}\t\t\t<CX>{}</CX>{nl}\t\t\t<CY>{ROW_H}</CY>{nl}\t\t</Size>{nl}\t\t<EQType>{eq}</EQType>{nl}\t\t<FillTint>{nl}\t\t\t<R>{}</R>{nl}\t\t\t<G>{}</G>{nl}\t\t\t<B>{}</B>{nl}\t\t</FillTint>{nl}\t\t<TextOffsetY>-500</TextOffsetY>{nl}\t\t<GaugeOffsetY>0</GaugeOffsetY>{nl}\t\t<GaugeDrawTemplate>{nl}\t\t\t<Background>A_EFOrbEmpty</Background>{nl}\t\t\t<Fill>A_EFOrbFill</Fill>{nl}\t\t</GaugeDrawTemplate>{nl}\t\t<Style_Tooltip>false</Style_Tooltip>{nl}\t</Gauge>{nl}",
            -i * chord,
            N * chord,
            c.0 as u8,
            c.1 as u8,
            c.2 as u8
        );
        defs += &format!(
            "\t<Screen item = \"{s}\">{nl}\t\t<ScreenID>{s}</ScreenID>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}\t\t<Location>{nl}\t\t\t<X>{}</X>{nl}\t\t\t<Y>{}</Y>{nl}\t\t</Location>{nl}\t\t<Size>{nl}\t\t\t<CX>{chord}</CX>{nl}\t\t\t<CY>{ROW_H}</CY>{nl}\t\t</Size>{nl}\t\t<Style_Transparent>true</Style_Transparent>{nl}\t\t<Style_Border>false</Style_Border>{nl}\t\t<Style_TransparentControl>true</Style_TransparentControl>{nl}\t\t<Pieces>{g}</Pieces>{nl}\t</Screen>{nl}",
            lx + x,
            ly + top
        );
        pieces.push(format!("Screen:{s}"));
    }
    let ring = format!("EF_{name}Ring");
    let o = D + 2 * RING;
    defs += &format!("\t<StaticAnimation item = \"{ring}\">{nl}\t\t<ScreenID>{ring}</ScreenID>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}\t\t<Location>{nl}\t\t\t<X>{ox}</X>{nl}\t\t\t<Y>{oy}</Y>{nl}\t\t</Location>{nl}\t\t<Size>{nl}\t\t\t<CX>{o}</CX>{nl}\t\t\t<CY>{o}</CY>{nl}\t\t</Size>{nl}\t\t<Animation>A_EFOrbRing</Animation>{nl}\t</StaticAnimation>{nl}");
    pieces.push(ring);
    // numbers in the middle: (EQType, y from the orb's center, font)
    for (k, (leq, dy, font)) in labels.iter().enumerate() {
        let it = format!("EF_{name}L{k}");
        let h = if *font >= 3 { 18 } else { 13 };
        defs += &label(nl, &it, *leq, ox, oy + o / 2 + dy - h / 2, o, h, *font);
        pieces.push(it);
    }
    (defs, pieces)
}

#[allow(clippy::too_many_arguments)]
fn label(nl: &str, item: &str, eq: u32, x: i64, y: i64, w: i64, h: i64, font: u32) -> String {
    format!("\t<Label item = \"{item}\">{nl}\t\t<ScreenID>{item}</ScreenID>{nl}\t\t<EQType>{eq}</EQType>{nl}\t\t<Font>{font}</Font>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}\t\t<Location>{nl}\t\t\t<X>{x}</X>{nl}\t\t\t<Y>{y}</Y>{nl}\t\t</Location>{nl}\t\t<Size>{nl}\t\t\t<CX>{w}</CX>{nl}\t\t\t<CY>{h}</CY>{nl}\t\t</Size>{nl}\t\t<Text></Text>{nl}\t\t<TextColor>{nl}\t\t\t<R>255</R>{nl}\t\t\t<G>255</G>{nl}\t\t\t<B>255</B>{nl}\t\t</TextColor>{nl}\t\t<NoWrap>true</NoWrap>{nl}\t\t<AlignCenter>true</AlignCenter>{nl}\t\t<AlignVCenter>true</AlignVCenter>{nl}\t\t<FontShadow>true</FontShadow>{nl}\t\t<Style_Tooltip>false</Style_Tooltip>{nl}\t</Label>{nl}")
}

/// The orb layout, built on the game's "No Buffs" player window: its window
/// keeps the attack indicator and drag boxes, the bars panel and buffs give
/// way to the orbs.
pub fn orb_layout(base: &[u8]) -> Vec<u8> {
    let mut x = XFile::new("EQUI_PlayerWindow.xml", base.to_vec());
    let nl = x.nl;
    let top = "PlayerWindow";
    let o = D + 2 * RING;
    let (pad, gap) = (6, 10);
    let name_h = 16;
    let w = 2 * o + gap + 2 * pad;
    let end_h = 6;
    let h = pad + name_h + o + 4 + end_h + pad;
    let mut defs = String::new();
    let mut pieces: Vec<String> = vec![];
    // your name and level over the orbs
    defs +=
        &label(nl, "EF_OrbName", 1, pad, pad, w - 2 * pad - 40, name_h, 3).replace("<AlignCenter>", "<AlignLeft>").replace("</AlignCenter>", "</AlignLeft>");
    defs += &label(nl, "EF_OrbLevel", 2, w - pad - 40, pad, 40, name_h, 2).replace("<AlignCenter>", "<AlignRight>").replace("</AlignCenter>", "</AlignRight>");
    pieces.extend(["EF_OrbName".to_string(), "EF_OrbLevel".to_string()]);
    let oy = pad + name_h;
    let (d, p) = orb(nl, "OrbHP", 1, pad, oy, (226.0, 54.0, 46.0), (120.0, 10.0, 14.0), &[(19, -6, 3), (70, 10, 1)]);
    defs += &d;
    pieces.extend(p);
    let (d, p) = orb(nl, "OrbMP", 2, pad + o + gap, oy, (70.0, 130.0, 240.0), (16.0, 34.0, 120.0), &[(20, -6, 3), (1006, 10, 1)]);
    defs += &d;
    pieces.extend(p);
    // endurance: a thin bar under the orbs
    let ey = oy + o + 4;
    defs += &format!(
        "\t<Gauge item = \"EF_OrbEnd\">{nl}\t\t<ScreenID>EF_OrbEnd</ScreenID>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}\t\t<Location>{nl}\t\t\t<X>{pad}</X>{nl}\t\t\t<Y>{ey}</Y>{nl}\t\t</Location>{nl}\t\t<Size>{nl}\t\t\t<CX>{}</CX>{nl}\t\t\t<CY>{end_h}</CY>{nl}\t\t</Size>{nl}\t\t<EQType>3</EQType>{nl}\t\t<FillTint>{nl}\t\t\t<R>220</R>{nl}\t\t\t<G>180</G>{nl}\t\t\t<B>40</B>{nl}\t\t</FillTint>{nl}\t\t<TextOffsetY>-500</TextOffsetY>{nl}\t\t<GaugeOffsetY>0</GaugeOffsetY>{nl}\t\t<GaugeDrawTemplate>{nl}\t\t\t<Background>A_GaugeBackground</Background>{nl}\t\t\t<Fill>A_GaugeFill</Fill>{nl}\t\t</GaugeDrawTemplate>{nl}\t</Gauge>{nl}",
        w - 2 * pad
    );
    pieces.push("EF_OrbEnd".into());
    x.insert_before_item(top, &defs);
    // the window: our pieces, then the game's attack indicator and drag boxes
    if let Some(body) = x.body(top) {
        let keep: Vec<String> = rx(r"<Pieces>\s*([^<\s]+)\s*</Pieces>")
            .captures_iter(body.as_bytes())
            .map(|c| crate::xml::cap(&c, 1))
            .filter(|p| p.starts_with("A_AttackIndicator") || p.starts_with("DragBox:"))
            .collect();
        // drop every piece and the menus (their pieces live in the bars panel)
        let nb = rx(r"[ \t]*<Menus>.*?</Menus>[ \t]*\r?\n?").replace_all(body.as_bytes(), &b""[..]);
        let nb = rx(r"[ \t]*<Pieces>[^<]*</Pieces>[ \t]*\r?\n?").replace_all(&nb, &b""[..]);
        let mut nb = crate::xml::latin1(&nb).trim_end().to_string();
        for p in pieces.iter().chain(keep.iter()) {
            nb += &format!("{nl}\t\t<Pieces>{p}</Pieces>");
        }
        nb += &format!("{nl}\t");
        x.put_body(top, &nb);
    }
    x.set_field(top, "MenuName", "EQL Forge - Health and mana orbs");
    x.set(top, "Style_Sizable", "false");
    x.set_size(top, w, h);
    for (tag, v) in [("MinHSize", 60), ("MaxHSize", w), ("MinVSize", 60), ("MaxVSize", h)] {
        x.set(top, tag, v);
    }
    x.t
}
