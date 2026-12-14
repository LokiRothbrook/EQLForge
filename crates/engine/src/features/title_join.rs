//! Where a border meets the title bar.
//!
//! The game's rounded windows have no top border: the title bar is the top
//! edge, and the pieces beside it (LeftTop / RightTop) hold the title's own
//! rounded ends, cut from the same spot of the texture as the title's first
//! and last columns. Our borders repaint those pieces as border, which left
//! extra lines beside the title and a border that stopped below it.
//!
//! This runs after the colors are applied, so it copies finished pixels:
//! - simple line and neon borders run over the top of the title (the 1 px
//!   strip above it, which every titled window already has);
//! - metal trim runs up beside the title to a thin metal line on top (the
//!   game draws borders with the window's fade and the title solid, so the
//!   border can't take the title's color; and the title's place and width
//!   come from the side pieces' widths, so they keep their size);
//! - the title's own ends lose the 2 columns of the game's frame edge;
//! - ornate rails lose the dark inner edge that showed as a gap.
//!
//! The window sizes don't change.

use crate::build::Builder;
use crate::img::ops;
use image::{Rgba, RgbaImage};

const TEX: &str = "eqlf_titlejoin.tga";
type Frames = Vec<(String, u32, u32, u32, u32, u32)>;

const SIDES: [&str; 5] = ["LeftTop", "RightTop", "TopLeft", "Top", "TopRight"];

fn pick(b: &mut Builder, anim: &str, i: usize) -> Option<RgbaImage> {
    let fr = b.frame(anim, i)?;
    let t = b.fs.texture(&fr.tex)?;
    let (tw, th) = t.img.dimensions();
    if fr.w == 0 || fr.h == 0 || fr.x + fr.w > tw || fr.y + fr.h > th {
        return None;
    }
    Some(ops::crop(&t.img, fr.x, fr.y, fr.w, fr.h))
}

fn frames(b: &Builder, anim: &str) -> usize {
    b.anims.get(anim).map(|a| a.frames.len()).unwrap_or(0)
}

/// The title's color down one column, per row.
fn column(img: &RgbaImage, x: u32) -> Vec<Rgba<u8>> {
    let x = x.min(img.width().saturating_sub(1));
    (0..img.height()).map(|y| *img.get_pixel(x, y)).collect()
}

/// The border's outer line: its outermost bright, solid column (middle
/// row), whose color runs along the top of the title. A line or neon side
/// has one solid column; a metal side is solid all across, with a dark
/// shadow on the outside on one side only.
fn edge(side: &RgbaImage, right: bool) -> Option<u32> {
    let y = side.height() / 2;
    let lum = |x: u32| {
        let p = side.get_pixel(x, y);
        p[0] as f32 * 0.3 + p[1] as f32 * 0.59 + p[2] as f32 * 0.11
    };
    let solid: Vec<u32> = (0..side.width()).filter(|&x| side.get_pixel(x, y)[3] == 255).collect();
    let max = solid.iter().map(|&x| lum(x)).fold(0.0, f32::max);
    let bright = |x: &&u32| lum(**x) >= max * 0.5;
    if right {
        solid.iter().rev().find(bright).copied()
    } else {
        solid.iter().find(bright).copied()
    }
}

/// The innermost solid column of a side piece (middle row): the border
/// runs up beside the title this far. The game draws borders with the
/// window's fade and the title solid, so only the see-through gap between
/// a thin line and the title takes the title's color.
fn inner(side: &RgbaImage, right: bool) -> Option<u32> {
    let y = side.height() / 2;
    let solid = |x: &u32| side.get_pixel(*x, y)[3] == 255;
    if right {
        (0..side.width()).find(solid)
    } else {
        (0..side.width()).rev().find(solid)
    }
}

pub fn join(b: &mut Builder) {
    let l = &b.recipe.look;
    let (frames_style, titles) = (l.frames.clone(), l.titles.clone());
    // the game's own title art (stock or tinted) shares its ends with the frame
    let game_title = titles == "stock" || titles == "tinted";
    let sides = match frames_style.as_str() {
        "line" | "neon" => game_title,
        "metal" => titles != "metal",
        _ => false,
    };
    if !sides && frames_style != "ornate" {
        return;
    }
    let Some(tl) = pick(b, "A_RoundedFrameTitleLeft", 0) else { return };
    let Some(tr) = pick(b, "A_RoundedFrameTitleRight", 0) else { return };
    let mut tex = RgbaImage::new(128, 256);
    let mut n_pieces = 0;

    // the title's ends: the game's frame edge out, the title's own color in
    let shared = |b: &Builder, a: &str| {
        frames(b, a) == 1 && b.rect(a).is_some_and(|f| f.tex.eq_ignore_ascii_case("window_br_pieces.tga"))
    };
    let (fl, fr) = (column(&tl, 2), column(&tr, tr.width().saturating_sub(3)));
    if game_title && shared(b, "A_RoundedFrameTitleLeft") && shared(b, "A_RoundedFrameTitleRight") {
        let (mut l2, mut r2) = (tl.clone(), tr.clone());
        for y in 0..l2.height() {
            for x in 0..2.min(l2.width()) {
                l2.put_pixel(x, y, fl[y as usize]);
            }
        }
        let rw = r2.width();
        for y in 0..r2.height() {
            for x in rw.saturating_sub(2)..rw {
                r2.put_pixel(x, y, fr[y as usize]);
            }
        }
        ops::blit(&mut tex, &l2, 96, 0);
        ops::blit(&mut tex, &r2, 112, 0);
        let t = TEX.to_string();
        let _ = b.register_texture(TEX, tex.clone(), false);
        b.retarget("A_RoundedFrameTitleLeft", &[(t.clone(), 96, 0, l2.width(), l2.height(), 1000)]);
        b.retarget("A_RoundedFrameTitleRight", &[(t, 112, 0, r2.width(), r2.height(), 1000)]);
        n_pieces += 2;
    }

    if sides {
        n_pieces += join_sides(b, &mut tex, &fl, &fr);
    }
    if frames_style == "ornate" {
        n_pieces += ornate_rails(b, &fl, &fr);
    }
    if n_pieces > 0 {
        b.say(format!("joined the borders to the title bars ({n_pieces} pieces)"));
    }
}

/// New pieces beside and above the title, one set per frame of the border
/// (the breathing border has several).
fn join_sides(b: &mut Builder, tex: &mut RgbaImage, fl: &[Rgba<u8>], fr: &[Rgba<u8>]) -> usize {
    let name = |p: &str| format!("A_RoundedFrameWithTitle{p}");
    let (Some(lt0), Some(rt0)) = (pick(b, &name("LeftTop"), 0), pick(b, &name("RightTop"), 0)) else { return 0 };
    let n = frames(b, "A_RoundedFrameLeft").min(frames(b, "A_RoundedFrameRight")).clamp(1, 14);
    let (lw, rw, h) = (lt0.width(), rt0.width(), lt0.height().max(rt0.height()));
    if (h as usize) * n > 256 || lw > 8 || rw > 8 {
        return 0;
    }
    let mut out: Vec<Frames> = vec![vec![]; SIDES.len()];
    let ms = if n > 1 { 260 } else { 1000 };
    for i in 0..n {
        let (Some(left), Some(right)) = (pick(b, "A_RoundedFrameLeft", i), pick(b, "A_RoundedFrameRight", i)) else { return 0 };
        let (Some(el), Some(er)) = (edge(&left, false), edge(&right, true)) else { return 0 };
        let (Some(il), Some(ir)) = (inner(&left, false), inner(&right, true)) else { return 0 };
        let mid = left.height() / 2;
        let line = *left.get_pixel(el, mid);
        let y0 = i as u32 * h;
        let fill = |f: &[Rgba<u8>], y: u32| f.get(y as usize).copied().unwrap_or(line);
        // beside the title: the border's outer part, then the title's color
        let mut lt = RgbaImage::new(lw, h);
        for y in 0..h {
            for x in 0..lw {
                let p = if x <= il && x < left.width() { *left.get_pixel(x, y % left.height()) } else { fill(fl, y) };
                lt.put_pixel(x, y, p);
            }
        }
        let mut rt = RgbaImage::new(rw, h);
        let off = right.width() as i64 - rw as i64;
        for y in 0..h {
            for x in 0..rw {
                let sx = x as i64 + off;
                let p = if sx >= ir as i64 && sx >= 0 { *right.get_pixel(sx as u32, y % right.height()) } else { fill(fr, y) };
                rt.put_pixel(x, y, p);
            }
        }
        // the 1 px strip above the title: the border line (metal: its bright
        // outer edge), with the border's own outer glow at the corners
        let top_line = line;
        let mut tl = RgbaImage::new(lw, 1);
        for x in 0..lw {
            tl.put_pixel(x, 0, if x >= el { top_line } else { *left.get_pixel(x.min(left.width() - 1), 0) });
        }
        let mut tr = RgbaImage::new(rw, 1);
        for x in 0..rw {
            let sx = (x as i64 + off).max(0) as u32;
            tr.put_pixel(x, 0, if sx <= er { top_line } else { *right.get_pixel(sx.min(right.width() - 1), 0) });
        }
        // the top is stretched across the window: a margin of the same color
        // around it, so the game's smoothing doesn't pull in empty pixels
        // (a dark dot where it meets the corner)
        for yy in y0.saturating_sub(1)..y0 + 2 {
            for xx in 30..37 {
                tex.put_pixel(xx, yy, top_line);
            }
        }
        let top = RgbaImage::from_pixel(1, 1, top_line);
        let at = [(0u32, &lt), (8, &rt), (16, &tl), (33, &top), (40, &tr)];
        for (k, (x, img)) in at.iter().enumerate() {
            ops::blit(tex, img, *x as i64, y0 as i64);
            out[k].push((TEX.to_string(), *x, y0, img.width(), img.height(), ms));
        }
    }
    if b.register_texture(TEX, tex.clone(), false).is_err() {
        return 0;
    }
    let mut k = 0;
    for (p, fr) in SIDES.iter().zip(out) {
        if b.retarget(&name(p), &fr) {
            k += 1;
        }
    }
    k
}

/// Ornate rails beside the title: the dark inner edge (the bevel's shadow)
/// takes the title's color, so the title meets the rail's bright line.
fn ornate_rails(b: &mut Builder, fl: &[Rgba<u8>], fr: &[Rgba<u8>]) -> usize {
    let mut names: Vec<String> = b.anims.keys().filter(|n| n.starts_with("A_EFO") && (n.contains("RailL") || n.contains("RailR"))).cloned().collect();
    names.sort();
    let mut k = 0;
    for name in names {
        let right = name.contains("RailR");
        let Some(f) = b.rect(&name) else { continue };
        let Some(t) = b.fs.texture(&f.tex) else { continue };
        let (tw, th) = t.img.dimensions();
        if f.w == 0 || f.x + f.w > tw || f.y + f.h > th {
            continue;
        }
        let lum = |x: u32| -> f32 {
            (0..f.h)
                .map(|y| {
                    let p = t.img.get_pixel(f.x + x, f.y + y);
                    (p[0] as f32 * 0.3 + p[1] as f32 * 0.59 + p[2] as f32 * 0.11) * p[3] as f32 / 255.0
                })
                .sum::<f32>()
                / f.h as f32
        };
        let lums: Vec<f32> = (0..f.w).map(lum).collect();
        let max = lums.iter().cloned().fold(0.0, f32::max);
        // from the title side outward, while the columns stay dark
        let order: Vec<u32> = if right { (0..f.w).collect() } else { (0..f.w).rev().collect() };
        let dark: Vec<u32> = order.into_iter().take(4).take_while(|&x| lums[x as usize] < max * 0.4).collect();
        if dark.is_empty() {
            continue;
        }
        let fill = if right { fr } else { fl };
        for y in 0..f.h {
            let p = fill.get(y as usize).copied().unwrap_or(Rgba([0, 0, 0, 255]));
            for &x in &dark {
                t.img.put_pixel(f.x + x, f.y + y, p);
            }
        }
        t.touch();
        k += 1;
    }
    k
}
