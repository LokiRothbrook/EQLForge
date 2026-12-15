//! Spell bar shapes and gems. The game sizes the spell bar to fit its gem
//! layout box at run time, so a shape is one panel placed in that box: the
//! panel holds the art and every gem at a fixed spot, and the window is
//! locked to the panel's size. The same design goes into every spell bar
//! layout file (large, small and both spell-name layouts), so whichever one
//! a player has picked shows it.
//!
//! Gems: "jewel" (a square-cut gem in a claw setting: the empty setting when
//! no spell is memorized, the gem with the spell's icon inlaid when one is) or
//! "socket" (a round metal socket), in a color per slot or the accent.

use super::spellbar_motifs as M;
use crate::build::Builder;
use crate::color::parse_hex;
use crate::features::heraldry::trim;
use crate::img::canvas::Canvas;
use crate::paint::heraldry::{self as H, Frame, C3};
use crate::paint::ornate as O;
use crate::xml::{rx, XFile};
use anyhow::Result;
use image::RgbaImage;

const SLOTS: usize = 14;
const PAD: i64 = 6;
const BOOK: (i64, i64) = (22, 24);
const RAINBOW: [C3; 7] =
    [[222.0, 46.0, 46.0], [236.0, 132.0, 30.0], [232.0, 200.0, 60.0], [60.0, 186.0, 80.0], [40.0, 180.0, 200.0], [56.0, 96.0, 230.0], [168.0, 70.0, 220.0]];

/// Where everything goes in a shape: panel size, each gem's top-left and
/// the spellbook button's top-left.
#[derive(Clone)]
struct Layout {
    w: i64,
    h: i64,
    gems: Vec<(i64, i64)>,
    book: (i64, i64),
    /// Arch only: center and radius of the arc.
    arc: Option<(f32, f32, f32)>,
}

/// The spellbook button's box (22 x 24) and, inside it, the button (20 x 22,
/// moved from the game's spot 2 px above the box to its middle).
const BOOK_BTN: (i64, i64, i64, i64) = (1, 1, 20, 22);

fn layout(shape: &str, g: i64, book_right: bool) -> Layout {
    let gf = g as f32;
    match shape {
        "arch" => {
            // 14 gems on an arc over the top, from lower left to lower right
            let span = 220f32.to_radians();
            let step = span / (SLOTS as f32 - 1.0);
            let r = (gf + 4.0) / (2.0 * (step / 2.0).sin());
            let dip = r * (20f32.to_radians()).sin();
            let w0 = (2.0 * r + gf) as i64 + 2 * PAD;
            let h = (r + dip + gf) as i64 + 2 * PAD;
            let (cx0, cy) = (w0 as f32 / 2.0, PAD as f32 + gf / 2.0 + r);
            let gems0: Vec<(i64, i64)> = (0..SLOTS)
                .map(|i| {
                    let a = 200f32.to_radians() - i as f32 * step;
                    ((cx0 + r * a.cos() - gf / 2.0).round() as i64, (cy - r * a.sin() - gf / 2.0).round() as i64)
                })
                .collect();
            // the book beside the first (lower left) gem, in its medallion;
            // the panel widens on that side to make room
            let rr = medallion_r();
            let (x0, y0) = gems0[0];
            let bcx = x0 as f32 - 6.0 - rr;
            let grow = (rr + 2.0 - bcx).ceil().max(0.0) as i64;
            let w = w0 + grow;
            let mut gems: Vec<(i64, i64)> = gems0.iter().map(|&(x, y)| (x + grow, y)).collect();
            let mut book = ((bcx + grow as f32 - BOOK.0 as f32 / 2.0).round() as i64, y0 + (g - BOOK.1) / 2);
            let mut cx = cx0 + grow as f32;
            // or beside the last (lower right) one: the same, mirrored
            if book_right {
                gems = gems.iter().map(|&(x, y)| (w - x - g, y)).rev().collect();
                book.0 = w - book.0 - BOOK.0;
                cx = w as f32 - cx;
            }
            Layout { w, h, gems, book, arc: Some((cx, cy, r)) }
        }
        "vine" => {
            // a column on a winding stem: each gem hangs a little left or
            // right of the stem, which weaves to the other side of it
            let sway = (gf * 0.32).round() as i64;
            let step = g + 2;
            let w = g + 2 * sway + 2 * PAD;
            let cx = w as f32 / 2.0;
            let gems: Vec<(i64, i64)> = (0..SLOTS)
                .map(|i| {
                    let dx = if i % 2 == 0 { -sway } else { sway };
                    ((cx + dx as f32 - gf / 2.0).round() as i64, PAD + i as i64 * step)
                })
                .collect();
            let last = gems[SLOTS - 1].1 + g;
            let book = ((cx - BOOK.0 as f32 / 2.0).round() as i64, last + 8);
            Layout { w, h: last + 8 + BOOK.1 + PAD + 2, gems, book, arc: None }
        }
        "femurs" => {
            // femurs joined end to end in a zigzag, each gem in a pocket
            // of it (the joint across from it); the top bone starts above
            // the first gem and the last ends at the book's gem, below the
            // last gem
            let (sway, step) = M::femur_dims(g);
            let gem_r = M::BOOK_GEM as i64 / 2 + 1;
            let w = 2 * (sway as i64 + gem_r.max(g / 2 + 8)) + 2 * PAD;
            let cx = w as f32 / 2.0;
            let top = PAD + (M::femur_top(g) - gf / 2.0).ceil().max(0.0) as i64;
            let at = |i: usize| (cx + if i.is_multiple_of(2) { -sway } else { sway }, top as f32 + gf / 2.0 + i as f32 * step);
            let gems = (0..SLOTS).map(|i| ((at(i).0 - gf / 2.0).round() as i64, (at(i).1 - gf / 2.0).round() as i64)).collect();
            let (bx, by) = at(SLOTS - 1);
            let by = by + gf / 2.0 + gem_r as f32 + 4.0;
            let book = ((bx - BOOK.0 as f32 / 2.0).round() as i64, (by - BOOK.1 as f32 / 2.0).round() as i64);
            Layout { w, h: by as i64 + gem_r + PAD, gems, book, arc: None }
        }
        "bones" | "holy" | "lightning" | "elemental" | "galaxy" | "shields" | "beads" | "lyre" | "daggers" | "feathers" | "illusion" | "fangs" | "axes" => {
            // the vine's column, with room below it for the emblem that
            // holds the book (a skull, or a winged sunburst), and wide
            // enough for it
            let mut l = layout("vine", g, false);
            let (hw, up, down) = M::emblem(shape);
            let need = 2 * hw + 4 - l.w;
            if need > 0 {
                let d = (need + 1) / 2;
                for p in l.gems.iter_mut() {
                    p.0 += d;
                }
                l.book.0 += d;
                l.w += 2 * d;
            }
            let last = l.gems[SLOTS - 1].1 + g;
            let bcy = last + 4 + up;
            l.book.1 = bcy - BOOK.1 / 2;
            l.h = bcy + down + PAD;
            l
        }
        _ => {
            // "cluster": a honeycomb, rows of 4 and 3, the book hanging
            // below the middle
            let p = g + 4;
            let row_h = (p as f32 * 0.87).round() as i64;
            let mut gems = vec![];
            let mut row = 0;
            while gems.len() < SLOTS {
                let n = if row % 2 == 0 { 4 } else { 3 };
                for k in 0..n {
                    if gems.len() < SLOTS {
                        let x = PAD + k * p + if row % 2 == 0 { 0 } else { p / 2 };
                        gems.push((x, PAD + row * row_h));
                    }
                }
                row += 1;
            }
            let w = 4 * p - 4 + 2 * PAD;
            let bottom = PAD + (row - 1) * row_h + g;
            let book = ((w - BOOK.0) / 2, bottom + 6);
            Layout { w, h: bottom + 6 + BOOK.1 + PAD + 2, gems, book, arc: None }
        }
    }
}

fn medallion_r() -> f32 {
    BOOK.1 as f32 / 2.0 + 5.0
}

/// The same layout turned on its side (a column becomes a row): x and y
/// swap, the book keeps its center.
fn flip(l: &Layout) -> Layout {
    let (cx, cy) = (l.book.0 + BOOK.0 / 2, l.book.1 + BOOK.1 / 2);
    Layout { w: l.h, h: l.w, gems: l.gems.iter().map(|&(x, y)| (y, x)).collect(), book: (cy - BOOK.0 / 2, cx - BOOK.1 / 2), arc: None }
}

fn transpose(img: &RgbaImage) -> RgbaImage {
    RgbaImage::from_fn(img.height(), img.width(), |x, y| *img.get_pixel(y, x))
}

/// The shape as built: its layout and (for a row) whether the art is the
/// column's turned on its side.
fn final_layout(sb: &crate::recipe::SpellBar, shape: &str, g: i64) -> (Layout, Layout, bool) {
    let base = layout(shape, g, sb.book == "right");
    let side = (["vine", "bones", "femurs", "holy", "lightning", "elemental", "galaxy"].contains(&shape) || M::CLASS_SHAPES.iter().any(|c| c.0 == shape))
        && sb.orientation == "horizontal";
    let mut lay = if side { flip(&base) } else { base.clone() };
    if MOTIFS.contains(&shape) {
        // headroom for flames: everything moves down
        let dy = M::headroom(M::decor(shape, &sb.decor), g, side);
        for p in lay.gems.iter_mut() {
            p.1 += dy;
        }
        lay.book.1 += dy;
        lay.h += dy + if side { 4 } else { 0 };
    }
    if side && shape != "vine" {
        // the emblem stays upright in a row: past the last gem by its
        // half width, not by its height
        let (hw, up, down) = M::emblem(shape);
        lay.book.0 += (hw - up).max(0);
        let (bx, by) = (lay.book.0 + BOOK.0 / 2, lay.book.1 + BOOK.1 / 2);
        lay.w = bx + hw + PAD;
        lay.h = lay.h.max(by + down + PAD);
    }
    (lay, base, side)
}

/// The bone and holy shapes' geometry, for their art and animations.
fn geom<'a>(lay: &Layout, base: &'a Layout, side: bool, g: i64, dy: i64) -> M::Geom<'a> {
    M::Geom {
        w: lay.w,
        h: lay.h,
        base_w: base.w,
        gems: &base.gems,
        book_c: (lay.book.0 as f32 + BOOK.0 as f32 / 2.0, lay.book.1 as f32 + BOOK.1 as f32 / 2.0),
        side,
        g,
        dy,
        femurs: femur_book(base),
    }
}

/// Femurs: the book's center in column coordinates. Only the femur layout
/// sets its book off the middle.
fn femur_book(base: &Layout) -> Option<(f32, f32)> {
    let (bx, by) = (base.book.0 as f32 + BOOK.0 as f32 / 2.0, base.book.1 as f32 + BOOK.1 as f32 / 2.0);
    ((bx - base.w as f32 / 2.0).abs() > 2.0).then_some((bx, by))
}

/// The theme's main and accent colors (the galaxy bar is drawn in them).
fn palette_colors(b: &Builder) -> (C3, C3) {
    let c = |h: &str, d: (u8, u8, u8)| {
        let (r, g, b) = parse_hex(h).unwrap_or(d);
        [r as f32, g as f32, b as f32]
    };
    (c(&b.recipe.palette.main, (150, 60, 255)), c(&b.recipe.palette.accent, (255, 60, 220)))
}

/// Shapes built here (the rest get the game's own bar).
const SHAPES: [&str; 17] = [
    "arch",
    "vine",
    "cluster",
    "bones",
    "femurs",
    "holy",
    "lightning",
    "elemental",
    "galaxy",
    "shields",
    "beads",
    "lyre",
    "daggers",
    "feathers",
    "illusion",
    "fangs",
    "axes",
];
/// The shapes drawn by spellbar_motifs.
const MOTIFS: [&str; 14] =
    ["bones", "femurs", "holy", "lightning", "elemental", "galaxy", "shields", "beads", "lyre", "daggers", "feathers", "illusion", "fangs", "axes"];

/// A metal medallion behind the spellbook button.
fn medallion(c: &mut Canvas, lay: &Layout, kf: f32) {
    let (bx, by) = (lay.book.0 as f32 + BOOK.0 as f32 / 2.0, lay.book.1 as f32 + BOOK.1 as f32 / 2.0);
    let rr = medallion_r();
    c.ellipse([(bx - rr) * kf, (by - rr) * kf, (bx + rr) * kf, (by + rr) * kf], Some([255, 255, 255, 255]), None, 1.0);
}

/// The art behind the gems: a metal arch, a vine with leaves, or just the
/// book's medallion for the cluster.
fn shape_art(shape: &str, lay: &Layout, g: i64, metal: &H::Metal, leaf: (u8, u8, u8)) -> Option<RgbaImage> {
    let k = 4u32;
    let (w, h) = (lay.w as u32, lay.h as u32);
    let kf = k as f32;
    let gf = g as f32;
    match shape {
        "arch" => {
            let (cx, cy, r) = lay.arc?;
            let band = gf * 0.42;
            let mask = H::mask_of(w * k, h * k, |c: &mut Canvas| {
                let b = [(cx - r) * kf, (cy - r) * kf, (cx + r) * kf, (cy + r) * kf];
                c.arc(b, 160.0, 380.0, [255, 255, 255, 255], band * kf);
                medallion(c, lay, kf);
            });
            Some(H::metal_shape(&mask, w, h, k as usize, metal))
        }
        "vine" => {
            let cx = w as f32 / 2.0;
            let amp = (gf * 0.32).round();
            let step = gf + 2.0;
            let y0 = lay.gems[0].1 as f32 + gf / 2.0;
            let stem_x = |y: f32| cx + amp * (std::f32::consts::PI * (y - y0) / step).cos();
            let top = lay.gems[0].1 as f32 + 4.0;
            let end = lay.book.1 as f32 + BOOK.1 as f32 / 2.0;
            let stem = H::mask_of(w * k, h * k, |c: &mut Canvas| {
                let mut pts = vec![];
                let mut y = top;
                while y < end {
                    // ease into the middle for the last stretch to the book
                    let tail = ((y - (end - step)) / step).clamp(0.0, 1.0);
                    let x = stem_x(y) * (1.0 - tail) + cx * tail;
                    pts.push((x * kf, y * kf));
                    y += 1.0;
                }
                c.line(&pts, [255, 255, 255, 255], (gf * 0.13).max(3.5) * kf, true);
            });
            let leaves = H::mask_of(w * k, h * k, |c: &mut Canvas| {
                for (i, gem) in lay.gems.iter().enumerate().take(SLOTS) {
                    // a leaf off the stem on the side away from the gem,
                    // tilted up, and a smaller one tilted down
                    let y = gem.1 as f32 + gf / 2.0;
                    let sx = stem_x(y);
                    let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
                    for (len, ang, dy) in [(gf * 0.46, 38f32, -2.0), (gf * 0.32, -30f32, 3.0)] {
                        let (ca, sa) = (ang.to_radians().cos(), ang.to_radians().sin());
                        let (ux, uy) = (dir * ca, -sa);
                        let (nx, ny) = (-uy, ux);
                        let wid = len * 0.24;
                        let mut pts = vec![];
                        for s in 0..=16 {
                            let t = s as f32 / 16.0;
                            let half = wid * (std::f32::consts::PI * t).sin().max(0.0).powf(0.8);
                            pts.push((sx + ux * len * t + nx * half, y + dy + uy * len * t + ny * half));
                        }
                        for s in (1..16).rev() {
                            let t = s as f32 / 16.0;
                            let half = wid * (std::f32::consts::PI * t).sin().max(0.0).powf(0.8);
                            pts.push((sx + ux * len * t - nx * half, y + dy + uy * len * t - ny * half));
                        }
                        c.polygon(&pts.iter().map(|(a, b)| (a * kf, b * kf)).collect::<Vec<_>>(), Some([255, 255, 255, 255]), None, 1.0);
                    }
                }
            });
            let med = H::mask_of(w * k, h * k, |c: &mut Canvas| medallion(c, lay, kf));
            let mut img = H::metal_shape(&stem, w, h, k as usize, &H::metal_from((104, 74, 42)));
            let l = H::metal_shape(&leaves, w, h, k as usize, &H::metal_from(leaf));
            crate::img::ops::over(&mut img, &l);
            let m = H::metal_shape(&med, w, h, k as usize, metal);
            crate::img::ops::over(&mut img, &m);
            Some(img)
        }
        _ => {
            let mask = H::mask_of(w * k, h * k, |c: &mut Canvas| medallion(c, lay, kf));
            Some(H::metal_shape(&mask, w, h, k as usize, metal))
        }
    }
}

/// Holder (empty) and one Background per slot, g x g.
fn gem_art(style: &str, g: u32, colors: &[C3], t: &H::Trim) -> (RgbaImage, Vec<RgbaImage>) {
    if style == "socket" {
        let icon = (g as f32 * 0.55).round() as u32;
        let empty = H::round_socket(g, g, Frame::Empty, icon, t);
        let filled =
            colors.iter().map(|c| H::round_socket(g, g, Frame::Flyby, icon, &H::Trim { metal: t.metal, gem: *c, tile: RgbaImage::new(1, 1) })).collect();
        return (empty, filled);
    }
    let empty = O::jewel(g, colors[0], false, &t.metal);
    (empty, colors.iter().map(|c| O::jewel(g, *c, true, &t.metal)).collect())
}

fn icon_for(style: &str, g: i64) -> i64 {
    match style {
        "socket" => (g as f32 * 0.55).round() as i64,
        "jewel" => (g as f32 * 0.56).round() as i64,
        _ => g - 4,
    }
}

/// Gap between gems in the Mythos-style bars.
const SPACE: i64 = 5;
/// A gem with its name plate (the game's spell-name slot size).
const PLAQUE: (i64, i64) = (155, 30);

/// The Mythos-style bars: the game's own gem layout box (so slots that are
/// still locked fold away), with spaced gems in a column or a row ("gems"),
/// or gems with a name plate in one or two columns ("names").
fn native_bar(b: &mut Builder, sb: &crate::recipe::SpellBar, colors: &[C3], tr: &H::Trim) -> Result<()> {
    use super::player_layouts::{read_slots, write_slot};
    let names = sb.shape == "names";
    let style = if sb.gems == "socket" {
        "socket"
    } else if sb.gems == "jewel" || names {
        "jewel"
    } else {
        ""
    };
    let g: i64 = if names || sb.size == "small" { 30 } else { 40 };
    let Some(stock) = read_slots(b, "CastSpellWnd", 4) else { return Ok(()) };
    // gem (and plate) art
    if !style.is_empty() {
        let (holder, bgs) = gem_art(style, g as u32, colors, tr);
        let (holder, bgs) = if names { (plaque(&holder, tr), bgs.iter().map(|i| plaque(i, tr)).collect()) } else { (holder, bgs) };
        let (w, h) = holder.dimensions();
        let per = 1024 / (w + 1);
        let rows = (SLOTS as u32 + 1).div_ceil(per);
        let mut tex = RgbaImage::new(1024, (rows * (h + 1)).next_power_of_two().max(64));
        let tag = if names { "Plaque" } else { "Gem" };
        let mut anims = vec![];
        for (k, img) in std::iter::once(&holder).chain(bgs.iter()).enumerate() {
            let (x, y) = ((k as u32 % per) * (w + 1), (k as u32 / per) * (h + 1));
            crate::img::ops::blit(&mut tex, img, x as i64, y as i64);
            let n = if k == 0 { format!("A_EFN{tag}Empty{g}") } else { format!("A_EFN{tag}{g}_{}", k - 1) };
            anims.push((n, x, y, w, h));
        }
        b.in_part("exact", |b| b.register_texture("eqlf_spellnative.tga", tex, false))?;
        for (n, x, y, w, h) in anims {
            b.add_anim(&n, &[("eqlf_spellnative.tga".into(), x, y, w, h, 1000)])?;
        }
    }
    // the game's layout to start from: large / small gems, or the spell-name one
    let src = if names {
        2
    } else if g == 40 {
        0
    } else {
        1
    };
    let (cw, ch) = if names { PLAQUE } else { (g, g) };
    let tag = if names { "Plaque" } else { "Gem" };
    let icon = if style.is_empty() { g - 4 } else { icon_for(style, g) };
    let off = (g - icon) / 2;
    let side = !names && sb.orientation == "horizontal";
    let cols = if names {
        sb.columns.clamp(1, 2) as i64
    } else if side {
        SLOTS as i64
    } else {
        1
    };
    let rows = (SLOTS as i64 + cols - 1) / cols;
    // the window: the gems plus the book and the frame (the game resizes it
    // to the gems it shows, this is where it starts)
    let (w, h) = if side { (cols * (cw + SPACE) + 34, ch + 14) } else { (cols * (cw + SPACE) + 14, rows * (ch + SPACE) + 34) };
    let menu = if names {
        format!("EQL Forge - Spell names, {}", if cols == 2 { "two columns" } else { "one column" })
    } else {
        format!("EQL Forge - Spaced gems, {} ({})", if side { "row" } else { "column" }, if g == 40 { "large" } else { "small" })
    };
    for slot in 0..4 {
        let mut x = XFile::new("c", stock[src].clone());
        if !x.has("CastSpellWnd") {
            continue;
        }
        for i in 0..SLOTS {
            let it = format!("CSPW_Spell{i}");
            if !x.has(&it) {
                continue;
            }
            x.set_size(&it, cw, ch);
            if !style.is_empty() {
                x.set_field(&it, "SpellGemDrawTemplate/Holder", format!("A_EFN{tag}Empty{g}"));
                x.set_field(&it, "SpellGemDrawTemplate/Background", format!("A_EFN{tag}{g}_{i}"));
                for (t, v) in [("SpellIconOffsetX", off), ("SpellIconOffsetY", off), ("SpellIconSizeX", icon), ("SpellIconSizeY", icon)] {
                    x.set(&it, t, v);
                }
            }
            // the name starts past the gem
            let lab = format!("CSPW_Spell_{i}_Label");
            if names && x.has(&lab) {
                x.set_loc(&lab, g + 4, 0);
                x.set_size(&lab, PLAQUE.0 - g - 10, PLAQUE.1);
            }
        }
        x.set("CSPW_SpellGemLayout", "Spacing", SPACE);
        x.set("CSPW_SpellGemLayout", "SecondarySpacing", SPACE);
        x.set("CastSpellWnd", "MenuName", &menu);
        x.set_size("CastSpellWnd", w, h);
        write_slot(b, "CastSpellWnd", slot, x.t)?;
    }
    b.say(format!("spell bar: {menu}{}", if style.is_empty() { String::new() } else { format!(", {style} gems") }));
    Ok(())
}

/// A gem with a name plate hanging out to its right (PLAQUE size): a dark
/// plate in a metal rim, the gem over its left end.
fn plaque(gem: &RgbaImage, tr: &H::Trim) -> RgbaImage {
    let (w, h) = (PLAQUE.0 as u32, PLAQUE.1 as u32);
    let k = 4u32;
    let kf = k as f32;
    let g = gem.height() as f32;
    let (x0, y0, x1, y1) = (g * 0.6, 3.0, w as f32 - 1.0, h as f32 - 3.0);
    let rim = H::mask_of(w * k, h * k, |c: &mut Canvas| c.rrect([x0 * kf, y0 * kf, x1 * kf, y1 * kf], 5.0 * kf, None, Some([255, 255, 255, 255]), 2.0 * kf));
    let fill = H::mask_of(w * k, h * k, |c: &mut Canvas| c.rrect([x0 * kf, y0 * kf, x1 * kf, y1 * kf], 5.0 * kf, Some([255, 255, 255, 255]), None, 1.0));
    let mut img = RgbaImage::new(w, h);
    for (i, p) in img.pixels_mut().enumerate() {
        let (px, py) = (i as u32 % w, i as u32 / w);
        let mut a = 0.0;
        for dy in 0..k {
            for dx in 0..k {
                a += fill[((py * k + dy) * w * k + px * k + dx) as usize];
            }
        }
        let a = a / (k * k) as f32;
        let shade = 1.0 - 0.35 * py as f32 / h as f32;
        *p = image::Rgba([(26.0 * shade) as u8, (22.0 * shade) as u8, (30.0 * shade) as u8, (a * 235.0) as u8]);
    }
    let r = H::metal_shape(&rim, w, h, k as usize, &tr.metal);
    crate::img::ops::over(&mut img, &r);
    crate::img::ops::over_at(&mut img, gem, 0, (h as i64 - gem.height() as i64) / 2);
    img
}

/// The "gems" (spaced) and "names" bars aren't right yet: off for now, so
/// recipes that picked them get the game's own bar (with their gem style).
const NATIVE_SHAPES: bool = false;

pub fn spell_bar(b: &mut Builder) -> Result<()> {
    let sb = b.recipe.spell_bar.clone();
    if NATIVE_SHAPES && (sb.shape == "gems" || sb.shape == "names") {
        let tr = trim(b);
        let accent = parse_hex(&b.recipe.palette.accent).unwrap_or((220, 40, 40));
        let colors: Vec<C3> =
            (0..SLOTS).map(|i| if sb.colors == "accent" { [accent.0 as f32, accent.1 as f32, accent.2 as f32] } else { RAINBOW[i % RAINBOW.len()] }).collect();
        return native_bar(b, &sb, &colors, &tr);
    }
    let shape = if SHAPES.contains(&sb.shape.as_str()) { sb.shape.as_str() } else { "" };
    let style = if ["jewel", "socket"].contains(&sb.gems.as_str()) { sb.gems.as_str() } else { "" };
    if shape.is_empty() && style.is_empty() {
        return Ok(());
    }
    let tr = trim(b);
    let accent = parse_hex(&b.recipe.palette.accent).unwrap_or((220, 40, 40));
    let colors: Vec<C3> =
        (0..SLOTS).map(|i| if sb.colors == "accent" { [accent.0 as f32, accent.1 as f32, accent.2 as f32] } else { RAINBOW[i % RAINBOW.len()] }).collect();
    let large = sb.size != "small";

    // gem art for the sizes in use: 40 (large) and 30 (small)
    let sizes: Vec<u32> = if shape.is_empty() {
        vec![40, 30]
    } else if large {
        vec![40]
    } else {
        vec![30]
    };
    if !style.is_empty() {
        let mut tex = RgbaImage::new(1024, 128);
        let mut anims = vec![];
        for (row, g) in sizes.iter().enumerate() {
            let (holder, bgs) = gem_art(style, *g, &colors, &tr);
            let y = row as u32 * 64;
            crate::img::ops::blit(&mut tex, &holder, 0, y as i64);
            anims.push((format!("A_EFGemEmpty{g}"), 0u32, y, *g));
            for (i, img) in bgs.iter().enumerate() {
                let x = (i as u32 + 1) * (g + 1);
                crate::img::ops::blit(&mut tex, img, x as i64, y as i64);
                anims.push((format!("A_EFGem{g}_{i}"), x, y, *g));
            }
        }
        b.in_part("exact", |b| b.register_texture("eqlf_spellgems.tga", tex, false))?;
        for (n, x, y, g) in anims {
            if b.rect(&n).is_none() {
                b.add_anim(&n, &[("eqlf_spellgems.tga".into(), x, y, g, g, 1000)])?;
            }
        }
    }

    // the shape's panel art
    let g: i64 = if large { 40 } else { 30 };
    let built = (!shape.is_empty()).then(|| final_layout(&sb, shape, g));
    let lay = built.as_ref().map(|b| &b.0);
    let mut art = false;
    let mut fx = None;
    let mut stem = false;
    let decor = M::decor(shape, &sb.decor);
    let colors = palette_colors(b);
    if let Some((lay, base, side)) = &built {
        let leaf = parse_hex(&b.recipe.palette.main)
            .map(|c| ((c.0 as f32 * 0.5 + 40.0) as u8, (c.1 as f32 * 0.5 + 80.0).min(255.0) as u8, (c.2 as f32 * 0.5 + 30.0) as u8))
            .unwrap_or((64, 120, 44));
        let img = if decor.is_empty() {
            shape_art(shape, base, g, &tr.metal, leaf).map(|i| if *side { transpose(&i) } else { i })
        } else {
            let geo = geom(lay, base, *side, g, M::headroom(decor, g, *side));
            // flames and stars: a small looping animation, three copies
            // started at different frames
            if let Some((fw, fh, frames, ms)) = M::fx(decor, g, colors) {
                let mut tex = RgbaImage::new((fw * M::FX_FRAMES as u32).next_power_of_two(), fh.next_power_of_two());
                for (i, f) in frames.iter().enumerate() {
                    crate::img::ops::blit(&mut tex, f, (i as u32 * fw) as i64, 0);
                }
                b.in_part("exact", |b| b.register_texture("eqlf_spellfx.tga", tex, false))?;
                for v in 0..M::FX_VARIANTS {
                    let at = v * M::FX_FRAMES / M::FX_VARIANTS;
                    let seq: Vec<(String, u32, u32, u32, u32, u32)> =
                        (0..M::FX_FRAMES).map(|i| ("eqlf_spellfx.tga".into(), ((i + at) % M::FX_FRAMES) as u32 * fw, 0, fw, fh, ms)).collect();
                    b.add_anim(&format!("A_EFSpellFx{v}"), &seq)?;
                }
                fx = Some((fw, fh, M::fx_spots(decor, &geo, fw, fh)));
            }
            // lightning and elemental: the stem itself loops, a whole panel
            // per frame
            if let Some((frames, ms)) = M::stem_frames(shape, &geo, colors) {
                let (fw, fh) = (lay.w as u32, lay.h as u32);
                let per = (1024 / fw).max(1);
                let rows = (frames.len() as u32).div_ceil(per);
                let mut tex = RgbaImage::new((fw * per.min(frames.len() as u32)).next_power_of_two(), (fh * rows).next_power_of_two());
                let mut seq = vec![];
                for (i, f) in frames.iter().enumerate() {
                    let (x, y) = ((i as u32 % per) * fw, (i as u32 / per) * fh);
                    crate::img::ops::blit(&mut tex, f, x as i64, y as i64);
                    seq.push(("eqlf_spellstem.tga".to_string(), x, y, fw, fh, ms));
                }
                b.in_part("exact", |b| b.register_texture("eqlf_spellstem.tga", tex, false))?;
                b.add_anim("A_EFSpellStem", &seq)?;
                stem = true;
            }
            Some(M::art(shape, decor, &geo, colors))
        };
        if let Some(img) = img {
            let (w, h) = img.dimensions();
            let mut tex = RgbaImage::new(w.next_power_of_two().max(64), h.next_power_of_two().max(64));
            crate::img::ops::blit(&mut tex, &img, 0, 0);
            b.in_part("exact", |b| b.register_texture("eqlf_spellshape.tga", tex, false))?;
            b.add_anim("A_EFSpellShape", &[("eqlf_spellshape.tga".into(), 0, 0, w, h, 1000)])?;
            art = true;
        }
    }

    let mut n_files = 0;
    let mut names = b.fs.xml_names();
    names.sort();
    for f in names {
        let lower = f.to_ascii_lowercase();
        if !(lower.starts_with("equi_castspellwnd") && rx(r"^equi_castspellwnd\d*\.xml$").is_match(lower.as_bytes())) {
            continue;
        }
        let x = b.fs.xml(&f)?;
        if !x.has("CastSpellWnd") {
            continue;
        }
        for i in 0..SLOTS {
            let it = format!("CSPW_Spell{i}");
            if !x.has(&it) {
                continue;
            }
            // this layout's gem size (stock layouts keep theirs; the wide
            // spell-name gems keep the game's art)
            let cur = gem_size(x, &it);
            let gs = if lay.is_some() { g } else { cur.0 };
            if lay.is_some() {
                x.set_size(&it, gs, gs);
            } else if cur.0 != cur.1 {
                continue;
            }
            let (holder, bg) = if !style.is_empty() {
                (format!("A_EFGemEmpty{gs}"), format!("A_EFGem{gs}_{i}"))
            } else if gs <= 30 {
                ("A_SpellGemHolder_small".into(), "A_SpellGemBackground_small".into())
            } else {
                ("A_SpellGemHolder".into(), "A_SpellGemBackground".into())
            };
            x.set_field(&it, "SpellGemDrawTemplate/Holder", &holder);
            x.set_field(&it, "SpellGemDrawTemplate/Background", &bg);
            let icon = if style.is_empty() { gs - 4 } else { icon_for(style, gs) };
            let off = (gs - icon) / 2;
            for (tag, v) in [("SpellIconOffsetX", off), ("SpellIconOffsetY", off), ("SpellIconSizeX", icon), ("SpellIconSizeY", icon)] {
                x.set(&it, tag, v);
            }
            if let Some(l) = lay {
                x.set_loc(&it, l.gems[i].0, l.gems[i].1);
            }
        }
        if let Some(l) = lay {
            place_shape(x, l, art, stem, shape, large, fx.as_ref());
        }
        n_files += 1;
    }
    b.say(format!(
        "spell bar: {}{}{} in {n_files} layouts",
        if shape.is_empty() {
            "the game's layouts".to_string()
        } else {
            format!("{shape}{} ({})", if decor.is_empty() { String::new() } else { format!(" with {decor}") }, if large { "large" } else { "small" })
        },
        if style.is_empty() { String::new() } else { format!(", {style} gems") },
        if style.is_empty() { String::new() } else { format!(" ({})", if sb.colors == "accent" { "accent color" } else { "a color per slot" }) },
    ));
    Ok(())
}

fn gem_size(x: &XFile, item: &str) -> (i64, i64) {
    let Some((s, e)) = x.span(item, None) else { return (40, 40) };
    let m = crate::xml::latin1(&x.masked()[s..e]);
    rx(r"<Size>\s*<CX>(\d+)</CX>\s*<CY>(\d+)</CY>")
        .captures(m.as_bytes())
        .map(|c| (crate::xml::cap(&c, 1).parse().unwrap_or(40), crate::xml::cap(&c, 2).parse().unwrap_or(40)))
        .unwrap_or((40, 40))
}

/// Put the art and the gems straight on the window at fixed spots, the way
/// the game's older spell bars were built, and lock the window to the
/// shape's size. Not inside the gem layout box: the game shrinks the window
/// to that box, which comes out empty when some slots are still locked (the
/// whole bar vanished). Locked gems just hide.
/// Animated decoration over the gems: (frame width, frame height, spots in the window).
type SpellFx = (u32, u32, Vec<(i64, i64)>);

fn place_shape(x: &mut XFile, l: &Layout, art: bool, stem: bool, shape: &str, large: bool, fx: Option<&SpellFx>) {
    let nl = x.nl;
    // an invisible drag box over the whole window, under everything else:
    // the game's own way (player, target, pet windows, the minimap) to make
    // a window's empty space drag it and open its menu (display type,
    // lock, fades) on a right-click. Without it the shaped bars showed the
    // drag cursor but wouldn't move, and the menu only opened by luck. The
    // gems and the book sit over it and keep their own clicks.
    let drag = format!("\t<DragBox item=\"EF_SpellDrag\">{nl}\t\t<ScreenID>EF_SpellDrag</ScreenID>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}\t\t<AutoStretch>true</AutoStretch>{nl}\t\t<TopAnchorToTop>true</TopAnchorToTop>{nl}\t\t<BottomAnchorToTop>false</BottomAnchorToTop>{nl}\t\t<LeftAnchorToLeft>true</LeftAnchorToLeft>{nl}\t\t<RightAnchorToLeft>false</RightAnchorToLeft>{nl}\t\t<TopAnchorOffset>0</TopAnchorOffset>{nl}\t\t<BottomAnchorOffset>0</BottomAnchorOffset>{nl}\t\t<LeftAnchorOffset>0</LeftAnchorOffset>{nl}\t\t<RightAnchorOffset>0</RightAnchorOffset>{nl}\t\t<Style_Transparent>true</Style_Transparent>{nl}\t</DragBox>{nl}");
    x.insert_before_item("CastSpellWnd", &drag);
    if stem {
        let defs = format!("\t<StaticAnimation item=\"EF_SpellStem\">{nl}\t\t<ScreenID>EF_SpellStem</ScreenID>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}\t\t<Location>{nl}\t\t\t<X>0</X>{nl}\t\t\t<Y>0</Y>{nl}\t\t</Location>{nl}\t\t<Size>{nl}\t\t\t<CX>{}</CX>{nl}\t\t\t<CY>{}</CY>{nl}\t\t</Size>{nl}\t\t<Animation>A_EFSpellStem</Animation>{nl}\t</StaticAnimation>{nl}", l.w, l.h);
        x.insert_before_item("CastSpellWnd", &defs);
    }
    // the flames or stars, each a small looping animation over the art
    let fx_items: Vec<String> = fx.map(|(_, _, spots)| (0..spots.len()).map(|n| format!("EF_SpellFx{n}")).collect()).unwrap_or_default();
    if let Some((fw, fh, spots)) = fx {
        let mut defs = String::new();
        for (n, &(px, py)) in spots.iter().enumerate() {
            defs += &format!("\t<StaticAnimation item=\"EF_SpellFx{n}\">{nl}\t\t<ScreenID>EF_SpellFx{n}</ScreenID>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}\t\t<Location>{nl}\t\t\t<X>{px}</X>{nl}\t\t\t<Y>{py}</Y>{nl}\t\t</Location>{nl}\t\t<Size>{nl}\t\t\t<CX>{fw}</CX>{nl}\t\t\t<CY>{fh}</CY>{nl}\t\t</Size>{nl}\t\t<Animation>A_EFSpellFx{}</Animation>{nl}\t</StaticAnimation>{nl}", n % M::FX_VARIANTS);
        }
        x.insert_before_item("CastSpellWnd", &defs);
    }
    if art {
        let defs = format!("\t<StaticAnimation item=\"EF_SpellShapeArt\">{nl}\t\t<ScreenID>EF_SpellShapeArt</ScreenID>{nl}\t\t<RelativePosition>true</RelativePosition>{nl}\t\t<Location>{nl}\t\t\t<X>0</X>{nl}\t\t\t<Y>0</Y>{nl}\t\t</Location>{nl}\t\t<Size>{nl}\t\t\t<CX>{}</CX>{nl}\t\t\t<CY>{}</CY>{nl}\t\t</Size>{nl}\t\t<Animation>A_EFSpellShape</Animation>{nl}\t</StaticAnimation>{nl}", l.w, l.h);
        x.insert_before_item("CastSpellWnd", &defs);
    }
    // the gem layout box stays (empty, out of the way): the gems leave it
    if let Some(body) = x.body("CSPW_SpellGemLayout") {
        let nb = rx(r"[ \t]*<Pieces>\s*SpellGem:[^<]*</Pieces>[ \t]*\r?\n?").replace_all(body.as_bytes(), &b""[..]);
        x.put_body("CSPW_SpellGemLayout", &crate::xml::latin1(&nb));
    }
    for t in ["UseInLayoutVertical", "UseInLayoutHorizontal"] {
        x.set("CSPW_SpellGemLayout", t, "false");
    }
    x.anchors("CSPW_SpellGemLayout", 0, 0, 0, 0, true, true, true, true);
    // no automatic sizing: the window is the shape
    x.remove("CastSpellWnd", "Layout");
    // the art first (drawn under the gems), then the gems
    if let Some(body) = x.body("CastSpellWnd") {
        let mut add = format!("{nl}\t\t<Pieces>DragBox:EF_SpellDrag</Pieces>");
        if stem {
            add += &format!("{nl}\t\t<Pieces>EF_SpellStem</Pieces>");
        }
        if art {
            add += &format!("{nl}\t\t<Pieces>EF_SpellShapeArt</Pieces>");
        }
        for it in &fx_items {
            add += &format!("{nl}\t\t<Pieces>{it}</Pieces>");
        }
        for i in 0..SLOTS {
            add += &format!("{nl}\t\t<Pieces>SpellGem:CSPW_Spell{i}</Pieces>");
        }
        let nb = match body.find("<Pieces>") {
            Some(p) => {
                let ls = body[..p].rfind('\n').map(|k| k + 1).unwrap_or(p);
                format!("{}{}{nl}{}", body[..ls].trim_end(), add, &body[ls..])
            }
            None => format!("{}{add}{nl}\t", body.trim_end()),
        };
        x.put_body("CastSpellWnd", &nb);
    }
    // the game's two orientation templates are empty screens over nearly
    // the whole window, listed last so they sit on top: stretched over the
    // shape they swallowed every drag and right-click. The shape doesn't
    // use them, so they shrink to nothing in the corner, click-through.
    for t in ["CSPW_HorizontalOrientationTemplate", "CSPW_VerticalOrientationTemplate"] {
        if x.has(t) {
            x.anchors(t, 0, 0, 0, 0, true, true, true, true);
            x.set(t, "Style_TransparentControl", "true");
        }
    }
    // the book: centered in its medallion or gem
    for t in ["CSPW_HorizontalOrientationBook", "CSPW_VerticalOrientationBook"] {
        if x.has(t) {
            x.anchors(t, l.book.1, l.book.1 + BOOK.1, l.book.0, l.book.0 + BOOK.0, true, true, true, true);
        }
    }
    for t in ["CSPW_SpellBookH", "CSPW_SpellBookV"] {
        if x.has(t) {
            x.set_loc(t, BOOK_BTN.0, BOOK_BTN.1);
            x.set_size(t, BOOK_BTN.2, BOOK_BTN.3);
        }
    }
    let name = match shape {
        "arch" => "Arch",
        "vine" => "Vine",
        "bones" => "Bones",
        "femurs" => "Femurs",
        "lightning" => "Lightning",
        "elemental" => "Elemental",
        "galaxy" => "Galaxy",
        "shields" => "Shields",
        "beads" => "Beads",
        "lyre" => "Lyre",
        "daggers" => "Daggers",
        "feathers" => "Feathers",
        "illusion" => "Illusion",
        "fangs" => "Fangs",
        "axes" => "Axes",
        "holy" => "Holy",
        _ => "Cluster",
    };
    x.set("CastSpellWnd", "MenuName", format!("EQL Forge {name} ({})", if large { "Large" } else { "Small" }));
    x.set("CastSpellWnd", "Style_Sizable", "false");
    x.set("CastSpellWnd", "Style_Border", "false");
    x.set("CastSpellWnd", "Style_Transparent", "true");
    x.set_size("CastSpellWnd", l.w, l.h);
}

/// The close-up: the spell bar as built, ten slots with a spell and four
/// empty, fitted into the close-up frame.
pub fn scene(b: &mut Builder) -> RgbaImage {
    use crate::preview::piece;
    let (sw, sh) = (560u32, 300u32);
    let mut im = crate::img::ops::vgrad(sw, sh, (46, 58, 52), (20, 26, 24), 255);
    let sb = b.recipe.spell_bar.clone();
    if NATIVE_SHAPES && (sb.shape == "gems" || sb.shape == "names") {
        let panel = native_scene(b, &sb);
        let (pw, ph) = panel.dimensions();
        let k = ((sw - 24) as f32 / pw as f32).min((sh - 24) as f32 / ph as f32).min(1.0);
        let panel = if k < 1.0 {
            image::imageops::resize(&panel, (pw as f32 * k) as u32, (ph as f32 * k) as u32, image::imageops::FilterType::Lanczos3)
        } else {
            panel
        };
        let (pw, ph) = panel.dimensions();
        crate::img::ops::over_at(&mut im, &panel, (sw - pw) as i64 / 2, (sh - ph) as i64 / 2);
        return im;
    }
    let shape = if SHAPES.contains(&sb.shape.as_str()) { sb.shape.as_str() } else { "" };
    let style = ["jewel", "socket"].contains(&sb.gems.as_str());
    let g: i64 = if shape.is_empty() || sb.size != "small" { 40 } else { 30 };
    let built = (!shape.is_empty()).then(|| final_layout(&sb, shape, g));
    let lay = if shape.is_empty() {
        // the game's row of gems, the book on the end
        let gems = (0..SLOTS).map(|i| (PAD + i as i64 * (g + 2), PAD)).collect();
        Layout { w: PAD * 2 + SLOTS as i64 * (g + 2) + BOOK.0, h: g + 2 * PAD, gems, book: (PAD + SLOTS as i64 * (g + 2), PAD + (g - BOOK.1) / 2), arc: None }
    } else {
        built.as_ref().unwrap().0.clone()
    };
    let mut panel = RgbaImage::new(lay.w as u32, lay.h as u32);
    if !shape.is_empty() {
        if let Some(p) = piece(b, "A_EFSpellStem", 0) {
            crate::img::ops::over(&mut panel, &p);
        }
        if let Some(p) = piece(b, "A_EFSpellShape", 0) {
            crate::img::ops::over(&mut panel, &p);
        }
        let decor = M::decor(shape, &sb.decor);
        if let (Some((lay, base, side)), Some((fw, fh, _, _))) = (&built, M::fx(decor, g, palette_colors(b))) {
            for (n, (x, y)) in M::fx_spots(decor, &geom(lay, base, *side, g, M::headroom(decor, g, *side)), fw, fh).into_iter().enumerate() {
                if let Some(p) = piece(b, &format!("A_EFSpellFx{}", n % M::FX_VARIANTS), 0) {
                    crate::img::ops::over_at(&mut panel, &p, x, y);
                }
            }
        }
    }
    let icon = if style { icon_for(&sb.gems, g) } else { g - 4 };
    let tints = [(150, 70, 200), (60, 120, 220), (210, 120, 50), (70, 170, 90), (200, 60, 60)];
    for (i, &(x, y)) in lay.gems.iter().enumerate() {
        let filled = i < 10;
        let (holder, bg) = if style {
            (format!("A_EFGemEmpty{g}"), format!("A_EFGem{g}_{i}"))
        } else if g <= 30 {
            ("A_SpellGemHolder_small".to_string(), "A_SpellGemBackground_small".to_string())
        } else {
            ("A_SpellGemHolder".to_string(), "A_SpellGemBackground".to_string())
        };
        if let Some(p) = piece(b, if filled { &bg } else { &holder }, 0) {
            let p = if p.width() as i64 != g { image::imageops::resize(&p, g as u32, g as u32, image::imageops::FilterType::Triangle) } else { p };
            crate::img::ops::over_at(&mut panel, &p, x, y);
        }
        if filled {
            let col = tints[i % tints.len()];
            let n = icon as u32;
            let ic = RgbaImage::from_fn(n, n, |px, py| {
                let f = 1.15 - 0.6 * (px + py) as f32 / (2 * n) as f32;
                image::Rgba([(col.0 as f32 * f).min(255.0) as u8, (col.1 as f32 * f).min(255.0) as u8, (col.2 as f32 * f).min(255.0) as u8, 255])
            });
            let off = (g - icon) / 2;
            crate::img::ops::over_at(&mut panel, &ic, x + off, y + off);
        }
    }
    if let Some(p) = piece(b, "A_BookBtnNormal", 0) {
        let p = image::imageops::resize(&p, BOOK_BTN.2 as u32, BOOK_BTN.3 as u32, image::imageops::FilterType::Triangle);
        crate::img::ops::over_at(&mut panel, &p, lay.book.0 + BOOK_BTN.0, lay.book.1 + BOOK_BTN.1);
    }
    // a tall column (the vine) is shown in two halves side by side
    let (pw, ph) = panel.dimensions();
    let panel = if ph > sh - 24 && pw * 3 < sw {
        let cut = (lay.gems[SLOTS / 2].1 - 1).max(0) as u32;
        let gap = 40;
        let mut two = RgbaImage::new(pw * 2 + gap, cut.max(ph - cut));
        crate::img::ops::over_at(&mut two, &image::imageops::crop_imm(&panel, 0, 0, pw, cut).to_image(), 0, 0);
        crate::img::ops::over_at(&mut two, &image::imageops::crop_imm(&panel, 0, cut, pw, ph - cut).to_image(), (pw + gap) as i64, 0);
        two
    } else {
        panel
    };
    // fit: shapes taller or wider than the frame are shown smaller
    let (pw, ph) = panel.dimensions();
    let k = ((sw - 24) as f32 / pw as f32).min((sh - 24) as f32 / ph as f32).min(1.0);
    let panel =
        if k < 1.0 { image::imageops::resize(&panel, (pw as f32 * k) as u32, (ph as f32 * k) as u32, image::imageops::FilterType::Lanczos3) } else { panel };
    let (pw, ph) = panel.dimensions();
    crate::img::ops::over_at(&mut im, &panel, (sw - pw) as i64 / 2, (sh - ph) as i64 / 2);
    im
}

/// The close-up of a Mythos-style bar: ten slots with a spell, four empty,
/// the spellbook after them. A column of gems is shown as two halves.
fn native_scene(b: &mut Builder, sb: &crate::recipe::SpellBar) -> RgbaImage {
    use crate::preview::piece;
    let names = sb.shape == "names";
    let style = if sb.gems == "socket" {
        "socket"
    } else if sb.gems == "jewel" || names {
        "jewel"
    } else {
        ""
    };
    let g: i64 = if names || sb.size == "small" { 30 } else { 40 };
    let (cw, ch) = if names { PLAQUE } else { (g, g) };
    let side = !names && sb.orientation == "horizontal";
    // a long column is drawn as two columns side by side so it fits
    let cols = if names {
        sb.columns.clamp(1, 2) as i64
    } else if side {
        SLOTS as i64
    } else {
        2
    };
    let rows = (SLOTS as i64 + cols - 1) / cols;
    let (w, h) = (cols * (cw + SPACE) + 6 + if side { BOOK.0 + 4 } else { 0 }, rows * (ch + SPACE) + 6 + if side { 0 } else { BOOK.1 + 4 });
    let mut panel = RgbaImage::from_pixel(w as u32, h as u32, image::Rgba([30, 26, 34, 210]));
    let tag = if names { "Plaque" } else { "Gem" };
    let icon = if style.is_empty() { g - 4 } else { icon_for(style, g) };
    let tints = [(150, 70, 200), (60, 120, 220), (210, 120, 50), (70, 170, 90), (200, 60, 60)];
    for i in 0..SLOTS {
        // the game fills rows first, except our split column (top to bottom)
        let (c, r) = if !names && !side { (i as i64 / rows, i as i64 % rows) } else { (i as i64 % cols, i as i64 / cols) };
        let (x, y) = (3 + c * (cw + SPACE), 3 + r * (ch + SPACE));
        let filled = i < 10;
        let n = if style.is_empty() {
            if g <= 30 {
                if filled {
                    "A_SpellGemBackground_small"
                } else {
                    "A_SpellGemHolder_small"
                }
            } else if filled {
                "A_SpellGemBackground"
            } else {
                "A_SpellGemHolder"
            }
            .to_string()
        } else if filled {
            format!("A_EFN{tag}{g}_{i}")
        } else {
            format!("A_EFN{tag}Empty{g}")
        };
        if let Some(p) = piece(b, &n, 0) {
            let p = if p.width() as i64 != cw || p.height() as i64 != ch {
                image::imageops::resize(&p, cw as u32, ch as u32, image::imageops::FilterType::Triangle)
            } else {
                p
            };
            crate::img::ops::over_at(&mut panel, &p, x, y);
        }
        if filled {
            let col = tints[i % tints.len()];
            let s = icon as u32;
            let ic = RgbaImage::from_fn(s, s, |px, py| {
                let f = 1.15 - 0.6 * (px + py) as f32 / (2 * s) as f32;
                image::Rgba([(col.0 as f32 * f).min(255.0) as u8, (col.1 as f32 * f).min(255.0) as u8, (col.2 as f32 * f).min(255.0) as u8, 255])
            });
            let off = (g - icon) / 2;
            crate::img::ops::over_at(&mut panel, &ic, x + off, y + off);
            if names {
                // a stand-in for the spell's name
                let bar = RgbaImage::from_pixel(40 + (i as u32 * 23) % 50, 4, image::Rgba([210, 200, 180, 200]));
                crate::img::ops::over_at(&mut panel, &bar, x + g + 6, y + ch / 2 - 2);
            }
        }
    }
    if let Some(p) = piece(b, "A_BookBtnNormal", 0) {
        let p = image::imageops::resize(&p, 20, 22, image::imageops::FilterType::Triangle);
        let (bx, by) = if side { (w - BOOK.0 - 3, (h - 22) / 2) } else { ((w - 20) / 2, h - BOOK.1 - 2) };
        crate::img::ops::over_at(&mut panel, &p, bx, by);
    }
    panel
}

#[cfg(test)]
mod motif_tests {
    use super::*;

    /// Every bone and holy bar, both directions and sizes: the gems, the
    /// book's emblem and the flames or stars all sit inside the panel, and
    /// no gem overlaps another.
    #[test]
    fn bones_and_holy_fit_their_panels() {
        let bone_decor = &["skulls", "flames", "flaming", "wisps"][..];
        let colors = ([165.0, 29.0, 45.0], [40.0, 200.0, 255.0]);
        for (shape, decors) in [
            ("bones", bone_decor),
            ("femurs", bone_decor),
            ("holy", &["crosses", "stars"][..]),
            ("lightning", &["sparks"][..]),
            ("elemental", &["orbs"][..]),
            ("galaxy", &["starlight"][..]),
            ("shields", &["shields"][..]),
            ("beads", &["tassels"][..]),
            ("lyre", &["notes"][..]),
            ("daggers", &["smoke"][..]),
            ("feathers", &["spirits"][..]),
            ("illusion", &["crystals"][..]),
            ("fangs", &["paws"][..]),
            ("axes", &["axeheads"][..]),
        ] {
            for decor in decors {
                for orientation in ["vertical", "horizontal"] {
                    for (size, g) in [("large", 40), ("small", 30)] {
                        let sb = crate::recipe::SpellBar {
                            shape: shape.into(),
                            decor: decor.to_string(),
                            orientation: orientation.into(),
                            size: size.into(),
                            ..Default::default()
                        };
                        let (lay, base, side) = final_layout(&sb, shape, g);
                        let what = format!("{shape} {decor} {orientation} {size}");
                        for &(x, y) in &lay.gems {
                            assert!(x >= 0 && y >= 0 && x + g <= lay.w && y + g <= lay.h, "{what}: gem at {x},{y} outside {}x{}", lay.w, lay.h);
                        }
                        for (i, a) in lay.gems.iter().enumerate() {
                            for b in &lay.gems[i + 1..] {
                                assert!((a.0 - b.0).abs() >= g || (a.1 - b.1).abs() >= g, "{what}: gems overlap");
                            }
                        }
                        let (hw, up, down) = M::emblem(shape);
                        let (bx, by) = (lay.book.0 + BOOK.0 / 2, lay.book.1 + BOOK.1 / 2);
                        assert!(bx - hw >= 0 && bx + hw <= lay.w && by - up >= 0 && by + down <= lay.h, "{what}: emblem outside the panel");
                        let geo = geom(&lay, &base, side, g, M::headroom(decor, g, side));
                        if let Some((fw, fh, frames, _)) = M::fx(decor, g, colors) {
                            assert_eq!(frames.len(), M::FX_FRAMES);
                            for (x, y) in M::fx_spots(decor, &geo, fw, fh) {
                                assert!(
                                    x >= 0 && y >= 0 && x + fw as i64 <= lay.w && y + fh as i64 <= lay.h,
                                    "{what}: animation at {x},{y} outside {}x{}",
                                    lay.w,
                                    lay.h
                                );
                            }
                        }
                        let img = M::art(shape, decor, &geo, colors);
                        assert_eq!(img.dimensions(), (lay.w as u32, lay.h as u32), "{what}");
                        if let Some((frames, _)) = M::stem_frames(shape, &geo, colors) {
                            assert!(frames.iter().all(|f| f.dimensions() == img.dimensions()), "{what}: stem frames");
                        }
                    }
                }
            }
        }
    }
}
