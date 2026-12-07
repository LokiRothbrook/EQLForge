//! Gauge end caps and round hotbutton sockets.

use crate::build::Builder;
use crate::color::parse_hex;
use crate::features::heraldry::trim;
use crate::paint::heraldry::{self as H, Frame};
use anyhow::Result;
use image::{Rgba, RgbaImage};

const CAPS_TEX: &str = "eqlf_caps.tga";
const CAP_W: u32 = 7;

/// End caps on every health, mana, endurance, experience and casting bar.
/// `style`: "metal" (your trim metal with a small gem) or "rounded" (a glowing
/// rounded end in your accent color). The game has `A_GaugeEndCapLeft/Right`
/// (sized 0 in stock, so invisible); we paint them and give every gauge that
/// lacks them the two lines that use them.
pub fn end_caps(b: &mut Builder) -> Result<()> {
    let style = b.recipe.gauges.end_caps.clone();
    let h = b.rect("A_GaugeBackground").map(|q| q.h).filter(|h| *h >= 4).unwrap_or(10);
    let (l, r) = match style.as_str() {
        "metal" => {
            let tr = trim(b);
            (H::gauge_cap(CAP_W, h, false, &tr), H::gauge_cap(CAP_W, h, true, &tr))
        }
        _ => {
            let acc = parse_hex(&b.recipe.palette.accent).unwrap_or((255, 80, 200));
            (rounded_cap(CAP_W, h, false, acc), rounded_cap(CAP_W, h, true, acc))
        }
    };
    let mut tex = RgbaImage::new(32, 32.max(h.next_power_of_two()));
    crate::img::ops::blit(&mut tex, &l, 0, 0);
    crate::img::ops::blit(&mut tex, &r, 16, 0);
    b.in_part("exact", |b| b.register_texture(CAPS_TEX, tex, false))?;
    let t = CAPS_TEX.to_string();
    b.retarget("A_GaugeEndCapLeft", &[(t.clone(), 0, 0, CAP_W, h, 1000)]);
    b.retarget("A_GaugeEndCapRight", &[(t, 16, 0, CAP_W, h, 1000)]);
    let mut n = 0;
    for name in b.fs.xml_names() {
        if !name.to_ascii_lowercase().starts_with("equi_") {
            continue;
        }
        let x = b.fs.xml(&name)?;
        if !x.contains("<GaugeDrawTemplate>") {
            continue;
        }
        let nl = x.nl;
        n += x.replace_all(r"(?s)<GaugeDrawTemplate>(.*?)</GaugeDrawTemplate>", |c| {
            let body = crate::xml::cap(c, 1);
            if body.contains("EndCapLeft") || !body.contains("<Fill>") {
                return None;
            }
            let ind = body.rsplit('\n').next().filter(|s| s.trim().is_empty()).unwrap_or("\t\t");
            let inner_ind = format!("{ind}\t");
            Some(format!(
                "<GaugeDrawTemplate>{}{inner_ind}<EndCapLeft>A_GaugeEndCapLeft</EndCapLeft>{nl}{inner_ind}<EndCapRight>A_GaugeEndCapRight</EndCapRight>{nl}{ind}</GaugeDrawTemplate>",
                body.trim_end_matches(['\t', ' ']),
            ))
        });
    }
    b.say(format!("gauge end caps: {} style on {n} bars", if style == "metal" { "metal" } else { "rounded" }));
    Ok(())
}

/// A rounded, softly glowing end in the accent color.
fn rounded_cap(w: u32, h: u32, right: bool, c: (u8, u8, u8)) -> RgbaImage {
    let k = 4u32;
    let (bw, bh) = (w * k, h * k);
    let r = h as f32 / 2.0;
    let mut big = RgbaImage::new(bw, bh);
    for y in 0..bh {
        for x in 0..bw {
            let xs = (x as f32 + 0.5) / k as f32;
            let ys = (y as f32 + 0.5) / k as f32;
            let from_in = if right { xs } else { w as f32 - xs };
            let cx = (w as f32 - r).max(0.0);
            let d = (from_in - cx).max(0.0).hypot(ys - r);
            let cover = (r - d).clamp(0.0, 1.0);
            if cover <= 0.0 {
                continue;
            }
            // bright rim, darker core, a highlight on top
            let rim = (1.0 - ((r - d) / 1.6).clamp(0.0, 1.0)) * 0.8;
            let top = (1.0 - (ys / h as f32 * 2.2).clamp(0.0, 1.0)) * 0.35;
            let mix = |ch: u8| ((ch as f32 * (0.35 + rim + top)).min(255.0)) as u8;
            big.put_pixel(x, y, Rgba([mix(c.0), mix(c.1), mix(c.2), (cover * 255.0) as u8]));
        }
    }
    image::imageops::resize(&big, w, h, image::imageops::FilterType::Triangle)
}

/// Round hotbutton sockets: every hotbutton (and the spell gem and item slot
/// shown on it) becomes a round metal socket, the icon shrunk to fit inside.
pub fn round_hotbuttons(b: &mut Builder) -> Result<()> {
    use rayon::prelude::*;
    let tr = trim(b);
    // the hotbuttons' own art (12 sets x 5 states)
    let mut jobs: Vec<(String, u32, u32, Frame)> = vec![];
    for i in 1..=12 {
        for (s, f) in [("Normal", Frame::Empty), ("Pressed", Frame::Empty), ("Flyby", Frame::Flyby), ("PressedFlyby", Frame::Flyby), ("Disabled", Frame::Disabled)] {
            let nm = format!("A_HotButton{i}{s}");
            if let Some(q) = b.rect(&nm).filter(|q| q.w > 0 && q.h > 0) {
                jobs.push((nm, q.w, q.h, f));
            }
        }
    }
    let icon_for = |w: u32, h: u32| ((w.min(h) as f32) * 0.55).round() as u32;
    let imgs: Vec<(String, RgbaImage)> = jobs.par_iter().map(|(nm, w, h, f)| (nm.clone(), H::round_socket(*w, *h, *f, icon_for(*w, *h), &tr))).collect();
    b.in_part("exact", |b| {
        for (nm, img) in &imgs {
            b.put_anim(nm, img);
        }
    });
    // shrink the icons into the socket's well
    let mut n = 0;
    if b.fs.exists("EQUI_HotButtonWnd.xml") {
        let x = b.fs.xml("EQUI_HotButtonWnd.xml")?;
        let nl = x.nl;
        n += x.replace_all(r#"(?s)(<HotButton item\s*=\s*"[^"]+">.*?</HotButton>)"#, |c| {
            let body = crate::xml::cap(c, 1);
            let size = |t: &str| crate::xml::rx(&format!(r"<Size>\s*<CX>(\d+)</CX>\s*<CY>(\d+)</CY>\s*</Size>{t}")).captures(body.as_bytes()).map(|c| (crate::xml::cap(&c, 1).parse::<u32>().unwrap_or(40), crate::xml::cap(&c, 2).parse::<u32>().unwrap_or(40)));
            let (w, h) = size("").unwrap_or((40, 40));
            let d = icon_for(w, h);
            let (ox, oy) = ((w - d) / 2, (h - d) / 2);
            let mut out = crate::xml::rx(r"<DecalOffset>\s*<X>-?\d+</X>\s*<Y>-?\d+</Y>\s*</DecalOffset>")
                .replace_all(body.as_bytes(), format!("<DecalOffset>{nl}\t\t\t<X>{ox}</X>{nl}\t\t\t<Y>{oy}</Y>{nl}\t\t</DecalOffset>").as_bytes())
                .into_owned();
            out = crate::xml::rx(r"<DecalSize>\s*<CX>\d+</CX>\s*<CY>\d+</CY>\s*</DecalSize>")
                .replace_all(&out, format!("<DecalSize>{nl}\t\t\t<CX>{d}</CX>{nl}\t\t\t<CY>{d}</CY>{nl}\t\t</DecalSize>").as_bytes())
                .into_owned();
            Some(crate::xml::latin1(&out))
        });
        // the spell gem drawn on a hotbutton: its own round art (the spell bar keeps its gems)
        let (w, h) = (40u32, 40u32);
        let d = icon_for(w, h);
        let o = (w - d) / 2;
        for (tag, v) in [("SpellIconOffsetX", o), ("SpellIconOffsetY", o), ("SpellIconSizeX", d), ("SpellIconSizeY", d)] {
            x.set("HB_SpellGem", tag, v);
        }
        let body = x.body("HB_SpellGem").unwrap_or_default();
        let body = body.replace("<Holder>A_SpellGemHolder</Holder>", "<Holder>A_EFHBGemHolder</Holder>").replace("<Background>A_SpellGemBackground</Background>", "<Background>A_EFHBGemBackground</Background>");
        x.put_body("HB_SpellGem", &body);
        let body = x.body("HB_InvSlot").unwrap_or_default().replace("<Background>A_RecessedBox</Background>", "<Background>A_EFHBSlot</Background>");
        x.put_body("HB_InvSlot", &body);
    }
    // art for the gem and the item slot on a hotbutton
    let gem_bg = H::round_socket(40, 40, Frame::Empty, icon_for(40, 40), &tr);
    let mut holder = RgbaImage::new(40, 40);
    // the holder sits on top of the icon: only the ring, the well left open
    for (x, y, p) in gem_bg.enumerate_pixels() {
        let d = ((x as f32 + 0.5 - 20.0).hypot(y as f32 + 0.5 - 20.0)) as u32;
        if d >= icon_for(40, 40) * 7 / 10 {
            holder.put_pixel(x, y, *p);
        }
    }
    let mut tex = RgbaImage::new(128, 64);
    crate::img::ops::blit(&mut tex, &gem_bg, 0, 0);
    crate::img::ops::blit(&mut tex, &holder, 40, 0);
    b.in_part("exact", |b| b.register_texture("eqlf_hbsockets.tga", tex, false))?;
    let t = "eqlf_hbsockets.tga".to_string();
    for (nm, x0) in [("A_EFHBGemBackground", 0), ("A_EFHBGemHolder", 40), ("A_EFHBSlot", 0)] {
        if b.rect(nm).is_none() {
            b.add_anim(nm, &[(t.clone(), x0, 0, 40, 40, 1000)])?;
        }
    }
    b.say(format!("round hotbutton sockets: {} pieces, {n} hotbuttons with the icon set into the socket", imgs.len()));
    Ok(())
}

