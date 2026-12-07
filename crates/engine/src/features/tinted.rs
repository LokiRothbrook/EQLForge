//! "Tinted": the game's own art, gently shifted toward your colors. Gray
//! pixels take the design violet at a modest saturation (keeping their
//! brightness), so the palette pass then turns them into your main color.
//! Colored details (gold trim, icons) are left alone.

use crate::build::Builder;
use crate::color::{hsv, rgb_from_hsv, smooth, VIOLET};
use anyhow::Result;
use image::RgbaImage;

/// Tint the gray pixels of a rectangle in place (toward your main color).
pub fn tint_rect(img: &mut RgbaImage, x: u32, y: u32, w: u32, h: u32, strength: f32) {
    tint_rect_hue(img, x, y, w, h, strength, VIOLET);
}

/// Tint gray pixels toward a design hue: VIOLET becomes your main color,
/// MAGENTA your accent once the palette pass runs.
pub fn tint_rect_hue(img: &mut RgbaImage, x: u32, y: u32, w: u32, h: u32, strength: f32, hue: f32) {
    let (tw, th) = img.dimensions();
    let sat = (0.85 * strength).clamp(0.0, 1.0);
    for yy in y..(y + h).min(th) {
        for xx in x..(x + w).min(tw) {
            let p = img.get_pixel_mut(xx, yy);
            if p[3] == 0 {
                continue;
            }
            let (r, g, b) = (p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0);
            let (_, s, v) = hsv(r, g, b);
            let wn = 1.0 - smooth(0.10, 0.30, s);
            if wn <= 0.0 {
                continue;
            }
            let (nr, ng, nb) = rgb_from_hsv(hue, sat, v);
            let mix = |o: f32, n: f32| ((o * (1.0 - wn) + n * wn) * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
            p[0] = mix(r, nr);
            p[1] = mix(g, ng);
            p[2] = mix(b, nb);
        }
    }
}

/// All window art (the chrome atlases), except protected art (coins, logos...).
pub fn tint_chrome(b: &mut Builder) -> Result<()> {
    let strength = b.recipe.look.tint_strength;
    let atlases = super::neon_base::chrome_atlases(b);
    let n = atlases.len();
    for (f, protect) in atlases {
        b.in_part("chrome", |b| b.tag_texture(&f));
        let Some(t) = b.fs.texture(&f) else { continue };
        let (w, h) = t.img.dimensions();
        tint_rect(&mut t.img, 0, 0, w, h, strength);
        for fr in protect {
            let pw = fr.w.min(t.orig.width().saturating_sub(fr.x));
            let ph = fr.h.min(t.orig.height().saturating_sub(fr.y));
            let piece = crate::img::ops::crop(&t.orig, fr.x, fr.y, pw, ph);
            crate::img::ops::blit(&mut t.img, &piece, fr.x as i64, fr.y as i64);
        }
        t.dirty = true;
    }
    b.say(format!("tinted the game's art in {n} atlases"));
    Ok(())
}

/// Only the window borders (frames, inner frames).
pub fn tint_frames(b: &mut Builder) -> Result<()> {
    let strength = b.recipe.look.tint_strength;
    let mut names: Vec<String> = b
        .anims
        .keys()
        .filter(|n| n.starts_with("A_RoundedFrame") || n.starts_with("A_BorderFrame") || n.starts_with("A_InnerFrame"))
        .filter(|n| !n.replace("WithTitle", "").contains("Title"))
        .cloned()
        .collect();
    names.sort();
    let mut done = std::collections::HashSet::new();
    let mut n = 0;
    b.in_part("frames", |b| {
        for name in names {
            let Some(fr) = b.rect(&name) else { continue };
            if fr.w == 0 || !done.insert((fr.tex.to_ascii_lowercase(), fr.x, fr.y, fr.w, fr.h)) {
                continue;
            }
            b.tag_rect(&fr.tex, fr.x, fr.y, fr.w, fr.h);
            let Some(t) = b.fs.texture(&fr.tex) else { continue };
            tint_rect(&mut t.img, fr.x, fr.y, fr.w, fr.h, strength);
            t.dirty = true;
            n += 1;
        }
    });
    b.say(format!("tinted {n} border pieces"));
    Ok(())
}

/// Lift black and gray pixels to `color` at `brightness` (lighter pixels
/// keep their order above it). Pass a design color and the palette pass
/// turns it into the matching picked color at the same brightness.
pub fn fill_rect_color(img: &mut RgbaImage, x: u32, y: u32, w: u32, h: u32, color: crate::img::ops::Rgb, brightness: f32) {
    let (tw, th) = img.dimensions();
    let (hue, sat, val) = hsv(color.0 as f32 / 255.0, color.1 as f32 / 255.0, color.2 as f32 / 255.0);
    let floor = (val * brightness).clamp(0.0, 1.0);
    for yy in y..(y + h).min(th) {
        for xx in x..(x + w).min(tw) {
            let p = img.get_pixel_mut(xx, yy);
            if p[3] == 0 {
                continue;
            }
            let (r, g, b) = (p[0] as f32 / 255.0, p[1] as f32 / 255.0, p[2] as f32 / 255.0);
            let (_, s, v) = hsv(r, g, b);
            let wn = 1.0 - smooth(0.10, 0.30, s);
            if wn <= 0.0 {
                continue;
            }
            let nv = floor + v * (1.0 - floor);
            let (nr, ng, nb) = rgb_from_hsv(hue, sat, nv);
            let mix = |o: f32, n: f32| ((o * (1.0 - wn) + n * wn) * 255.0 + 0.5).clamp(0.0, 255.0) as u8;
            p[0] = mix(r, nr);
            p[1] = mix(g, ng);
            p[2] = mix(b, nb);
        }
    }
}

/// The game's own title bars in your title color (or your accent). Each piece
/// starts again from the game's art, so this works whatever the window art
/// around it is set to.
pub fn tint_titles(b: &mut Builder) -> Result<()> {
    let brightness = b.recipe.title_bars.brightness.clamp(0.1, 1.0);
    const KINDS: [&str; 5] = ["A_WindowTitle", "A_RoundedFrameTitle", "A_ChatWindowTitle", "A_ResizeTitle", "A_FiligreeFrameTitle"];
    let mut names: Vec<String> = b
        .anims
        .keys()
        .filter(|n| KINDS.iter().any(|k| n.starts_with(k)) && ["Left", "Middle", "Right"].iter().any(|e| n.ends_with(e)))
        .cloned()
        .collect();
    names.sort();
    let mut done = std::collections::HashSet::new();
    let mut n = 0;
    b.in_part("titles", |b| {
        for name in names {
            let Some(fr) = b.rect(&name) else { continue };
            if fr.w == 0 || !done.insert((fr.tex.to_ascii_lowercase(), fr.x, fr.y, fr.w, fr.h)) {
                continue;
            }
            b.tag_rect(&fr.tex, fr.x, fr.y, fr.w, fr.h);
            let Some(t) = b.fs.texture(&fr.tex) else { continue };
            let pw = fr.w.min(t.orig.width().saturating_sub(fr.x));
            let ph = fr.h.min(t.orig.height().saturating_sub(fr.y));
            let piece = crate::img::ops::crop(&t.orig, fr.x, fr.y, pw, ph);
            crate::img::ops::blit(&mut t.img, &piece, fr.x as i64, fr.y as i64);
            // the design accent: the palette pass (with the title color as
            // this part's accent) turns it into your color
            fill_rect_color(&mut t.img, fr.x, fr.y, pw, ph, crate::color::DESIGN_ACCENT, brightness);
            t.dirty = true;
            n += 1;
        }
    });
    b.say(format!("tinted {n} title bar pieces"));
    Ok(())
}

/// Tint the game's own art for one part (anims by name prefix plus whole
/// textures) so the part's own color shows on it.
pub fn tint_part(b: &mut Builder, part: &str, prefixes: &[&str], textures: &[&str]) -> usize {
    let mut names: Vec<String> = b.anims.keys().filter(|n| prefixes.iter().any(|p| n.starts_with(p))).cloned().collect();
    names.sort();
    let mut done = std::collections::HashSet::new();
    let mut n = 0;
    b.in_part(part, |b| {
        for name in names {
            let Some(fr) = b.rect(&name) else { continue };
            if fr.w == 0 || !done.insert((fr.tex.to_ascii_lowercase(), fr.x, fr.y, fr.w, fr.h)) {
                continue;
            }
            b.tag_rect(&fr.tex, fr.x, fr.y, fr.w, fr.h);
            let Some(t) = b.fs.texture(&fr.tex) else { continue };
            tint_rect(&mut t.img, fr.x, fr.y, fr.w, fr.h, 0.9);
            t.dirty = true;
            n += 1;
        }
        for f in textures {
            b.tag_texture(f);
            let Some(t) = b.fs.texture(f) else { continue };
            let (w, h) = t.img.dimensions();
            tint_rect(&mut t.img, 0, 0, w, h, 0.9);
            t.dirty = true;
            n += 1;
        }
    });
    n
}

pub fn tint_scrollbars(b: &mut Builder) -> Result<()> {
    let n = tint_part(b, "scrollbars", &["A_VSB", "A_HSB"], &["scrollbar_gutter.tga", "scrollbar_Hgutter.tga"]);
    b.say(format!("tinted {n} scrollbar pieces"));
    Ok(())
}

pub fn tint_slots(b: &mut Builder) -> Result<()> {
    let n = tint_part(b, "slots", &["A_Inv", "A_RecessedBox", "A_SpellGem", "A_HotButton"], &[]);
    b.say(format!("tinted {n} slot and hotbutton pieces"));
    Ok(())
}
