//! The art for the bone and holy spell bars. Both use the vine's winding
//! column of gems; what changes is what the gems hang off and what holds the
//! spellbook:
//!
//! - bones: a spine of vertebrae, the spellbook set in a big skull, and small
//!   skulls, flames on bone stubs, or flaming skulls where the vine's leaves
//!   were.
//! - holy: a gilded rod wound with a gold ribbon, the spellbook in a gold
//!   medallion on a sunburst with a pair of wings, and small gold crosses or
//!   twinkling stars along the rod.
//!
//! Unlike the vine (drawn as a column and turned on its side for a row), this
//! art is drawn straight at its final size: the path is worked out on the
//! column and mapped onto the row, but skulls, crosses, wings and flames stay
//! upright. The flames and stars are small looping animations placed on top
//! of the art.

use crate::img::canvas::Canvas;
use crate::img::ops;
use crate::paint::heraldry as H;
use image::RgbaImage;
use std::f32::consts::PI;

const K: u32 = 4;
const KF: f32 = K as f32;
const WHITE: [u8; 4] = [255, 255, 255, 255];
const BLACK: [u8; 4] = [0, 0, 0, 255];
/// Frames in the flame and star loops.
pub const FX_FRAMES: usize = 8;
/// Separate copies of a loop, each started at a different frame, so the
/// flames along the bar don't all flicker together.
pub const FX_VARIANTS: usize = 3;

/// How far the spellbook's emblem reaches from the book's center: (half
/// width, up, down).
pub fn emblem(shape: &str) -> (i64, i64, i64) {
    match shape {
        "holy" => (44, 30, 28),
        _ => (24, 21, 36),
    }
}

/// Room above the art for flames (final px): a row's top decorations sit
/// right at its edge.
pub fn headroom(decor: &str, g: i64, side: bool) -> i64 {
    let flame = match decor {
        "flaming" => if g >= 40 { 22 } else { 17 },
        "flames" => if g >= 40 { 14 } else { 10 },
        _ => 0,
    };
    if side { flame } else { flame / 4 }
}

/// The decoration picked for a shape, or the shape's first one.
pub fn decor<'a>(shape: &str, picked: &'a str) -> &'a str {
    match shape {
        "bones" if ["skulls", "flames", "flaming"].contains(&picked) => picked,
        "bones" => "skulls",
        "holy" if ["crosses", "stars"].contains(&picked) => picked,
        "holy" => "crosses",
        _ => "",
    }
}

/// Where things are. Gems are in column coordinates (before turning a row on
/// its side); the book's center and the size are final.
pub struct Geom<'a> {
    pub w: i64,
    pub h: i64,
    pub base_w: i64,
    pub gems: &'a [(i64, i64)],
    pub book_c: (f32, f32),
    pub side: bool,
    pub g: i64,
    /// Room added above everything (final px), for flames to rise into.
    pub dy: i64,
}

impl Geom<'_> {
    fn m(&self, p: (f32, f32)) -> (f32, f32) {
        if self.side { (p.1, p.0 + self.dy as f32) } else { (p.0, p.1 + self.dy as f32) }
    }
    /// A direction mapped like a point, without the offset.
    fn dir(&self, u: (f32, f32)) -> (f32, f32) {
        if self.side { (u.1, u.0) } else { u }
    }
    fn gf(&self) -> f32 {
        self.g as f32
    }
    fn stem_x(&self, y: f32) -> f32 {
        let gf = self.gf();
        let cx = self.base_w as f32 / 2.0;
        let amp = (gf * 0.32).round();
        let step = gf + 2.0;
        let y0 = self.gems[0].1 as f32 + gf / 2.0;
        cx + amp * (PI * (y - y0) / step).cos()
    }
    /// The winding path in column coordinates, top to the emblem's middle.
    fn path(&self) -> Vec<(f32, f32)> {
        let gf = self.gf();
        let step = gf + 2.0;
        let cx = self.base_w as f32 / 2.0;
        let top = self.gems[0].1 as f32 + 4.0;
        let end = if self.side { self.book_c.0 } else { self.book_c.1 - self.dy as f32 } - 6.0;
        let mut pts = vec![];
        let mut y = top;
        while y < end {
            let tail = ((y - (end - 1.4 * step)) / (1.4 * step)).clamp(0.0, 1.0);
            let tail = tail * tail * (3.0 - 2.0 * tail);
            pts.push((self.stem_x(y) * (1.0 - tail) + cx * tail, y));
            y += 0.5;
        }
        pts
    }
    /// Per slot, where the vine's leaf was: the spot on the stem (final) and
    /// the decoration's spot off it (final).
    fn anchors(&self) -> Vec<((f32, f32), (f32, f32))> {
        self.anchors_at(0.42)
    }
    fn anchors_at(&self, out: f32) -> Vec<((f32, f32), (f32, f32))> {
        let gf = self.gf();
        (0..self.gems.len())
            .map(|i| {
                let y = self.gems[i].1 as f32 + gf / 2.0;
                let sx = self.stem_x(y);
                let dir = if i % 2 == 0 { 1.0 } else { -1.0 };
                (self.m((sx, y)), self.m((sx + dir * gf * out, y - 2.0)))
            })
            .collect()
    }
    fn mask(&self, f: impl FnOnce(&mut Canvas)) -> Vec<f32> {
        H::mask_of(self.w as u32 * K, self.h as u32 * K, f)
    }
    fn metal(&self, mask: &[f32], m: &H::Metal) -> RgbaImage {
        H::metal_shape(mask, self.w as u32, self.h as u32, K as usize, m)
    }
}

/// Points spaced `seg` apart along a path (by length), with the direction
/// of travel there.
fn along(pts: &[(f32, f32)], seg: f32, start: f32) -> Vec<((f32, f32), (f32, f32))> {
    let mut out = vec![];
    let mut next = start;
    let mut run = 0.0;
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let d = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
        if d == 0.0 {
            continue;
        }
        while run + d >= next {
            let t = (next - run) / d;
            out.push(((a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t), ((b.0 - a.0) / d, (b.1 - a.1) / d)));
            next += seg;
        }
        run += d;
    }
    out
}

fn k(p: (f32, f32)) -> (f32, f32) {
    (p.0 * KF, p.1 * KF)
}

fn ell(c: &mut Canvas, x: f32, y: f32, rx: f32, ry: f32, col: [u8; 4]) {
    c.ellipse([(x - rx) * KF, (y - ry) * KF, (x + rx) * KF, (y + ry) * KF], Some(col), None, 1.0);
}

/// An oval at (x, y): `a` along direction u, `b` across it.
fn oval(c: &mut Canvas, p: (f32, f32), u: (f32, f32), a: f32, b: f32, col: [u8; 4]) {
    let n = (-u.1, u.0);
    let pts: Vec<(f32, f32)> = (0..24)
        .map(|i| {
            let t = i as f32 / 24.0 * 2.0 * PI;
            let (ca, sb) = (a * t.cos(), b * t.sin());
            k((p.0 + u.0 * ca + n.0 * sb, p.1 + u.1 * ca + n.1 * sb))
        })
        .collect();
    c.polygon(&pts, Some(col), None, 1.0);
}

fn line(c: &mut Canvas, pts: &[(f32, f32)], w: f32, col: [u8; 4]) {
    c.line(&pts.iter().map(|&p| k(p)).collect::<Vec<_>>(), col, w * KF, true);
}

fn poly(c: &mut Canvas, pts: &[(f32, f32)], col: [u8; 4]) {
    c.polygon(&pts.iter().map(|&p| k(p)).collect::<Vec<_>>(), Some(col), None, 1.0);
}

/// A small skull, s across, centered at (x, y); the holes are cut out.
fn small_skull(c: &mut Canvas, x: f32, y: f32, s: f32) {
    ell(c, x, y - 0.08 * s, 0.5 * s, 0.44 * s, WHITE);
    poly(c, &[(x - 0.32 * s, y + 0.1 * s), (x + 0.32 * s, y + 0.1 * s), (x + 0.24 * s, y + 0.5 * s), (x - 0.24 * s, y + 0.5 * s)], WHITE);
    for sx in [-1.0, 1.0] {
        ell(c, x + sx * 0.19 * s, y + 0.06 * s, 0.13 * s, 0.14 * s, BLACK);
    }
    poly(c, &[(x, y + 0.2 * s), (x - 0.07 * s, y + 0.32 * s), (x + 0.07 * s, y + 0.32 * s)], BLACK);
}

/// Pixels inside an ellipse, with how far in (1 at the middle, 0 at the edge).
fn each_in(img: &mut RgbaImage, cx: f32, cy: f32, rx: f32, ry: f32, mut f: impl FnMut(&mut image::Rgba<u8>, f32)) {
    let (w, h) = img.dimensions();
    let (x0, x1) = (((cx - rx).floor().max(0.0)) as u32, ((cx + rx).ceil() as u32).min(w));
    let (y0, y1) = (((cy - ry).floor().max(0.0)) as u32, ((cy + ry).ceil() as u32).min(h));
    for py in y0..y1 {
        for px in x0..x1 {
            // 4 x 4 samples for a smooth edge
            let mut cover = 0.0;
            let mut depth = 0.0;
            for sy in 0..4 {
                for sx in 0..4 {
                    let dx = (px as f32 + (sx as f32 + 0.5) / 4.0 - cx) / rx;
                    let dy = (py as f32 + (sy as f32 + 0.5) / 4.0 - cy) / ry;
                    let d = (dx * dx + dy * dy).sqrt();
                    if d < 1.0 {
                        cover += 1.0 / 16.0;
                        depth += (1.0 - d) / 16.0;
                    }
                }
            }
            if cover > 0.0 {
                let p = img.get_pixel_mut(px, py);
                let mut q = *p;
                f(&mut q, depth / cover);
                // blend by coverage
                for i in 0..4 {
                    p[i] = (p[i] as f32 * (1.0 - cover) + q[i] as f32 * cover).round() as u8;
                }
            }
        }
    }
}

/// The whole panel's art for "bones" or "holy" (w x h, transparent around it).
pub fn art(shape: &str, decor: &str, geo: &Geom, accent: (u8, u8, u8)) -> RgbaImage {
    if shape == "holy" { holy(decor, geo) } else { bones(decor, geo, accent) }
}

fn bones(decor: &str, geo: &Geom, accent: (u8, u8, u8)) -> RgbaImage {
    let gf = geo.gf();
    let bone = H::metal("bone");
    let path = geo.path();
    let mapped: Vec<(f32, f32)> = path.iter().map(|&p| geo.m(p)).collect();
    // a cord under the vertebrae, then the vertebrae with small side spurs
    let cord = geo.mask(|c| line(c, &mapped, (gf * 0.07).max(2.0), WHITE));
    // vertebrae: a rounded body with a short stubby spur each side, swept
    // back a little, a gap between each
    let seg = (gf * 0.24).max(7.0);
    let verts = geo.mask(|c| {
        for (p, u) in along(&path, seg, seg * 0.5) {
            let (p, u) = (geo.m(p), geo.dir(u));
            let n = (-u.1, u.0);
            let across = gf * 0.12;
            oval(c, p, u, seg * 0.33, across, WHITE);
            for s in [-1.0, 1.0] {
                let tip = (p.0 + n.0 * s * across * 1.45 - u.0 * seg * 0.18, p.1 + n.1 * s * across * 1.45 - u.1 * seg * 0.18);
                line(c, &[p, tip], (gf * 0.075).max(2.0), WHITE);
            }
        }
    });
    // what sits where the leaves were
    let s = gf * 0.42;
    let deco = geo.mask(|c| {
        for (stem, a) in geo.anchors() {
            match decor {
                "flames" => {
                    // a bone stub with a knob for the flame to sit on
                    line(c, &[stem, a], (gf * 0.08).max(2.2), WHITE);
                    ell(c, a.0, a.1, gf * 0.075, gf * 0.06, WHITE);
                }
                _ => {
                    line(c, &[stem, a], (gf * 0.06).max(1.8), WHITE);
                    small_skull(c, a.0, a.1, s);
                }
            }
        }
    });
    // the big skull holding the book
    let (bx, by) = geo.book_c;
    let skull = geo.mask(|c| {
        ell(c, bx, by + 1.0, 24.0, 22.0, WHITE);
        poly(c, &[(bx - 20.0, by + 8.0), (bx + 20.0, by + 8.0), (bx + 17.0, by + 27.0), (bx + 12.0, by + 35.0), (bx - 12.0, by + 35.0), (bx - 17.0, by + 27.0)], WHITE);
        // cheekbones flare a little past the cranium
        for sx in [-1.0, 1.0] {
            ell(c, bx + sx * 17.0, by + 21.0, 6.0, 4.0, WHITE);
        }
        poly(c, &[(bx, by + 23.0), (bx - 3.5, by + 29.0), (bx + 3.5, by + 29.0)], BLACK);
        line(c, &[(bx - 10.0, by + 31.5), (bx + 10.0, by + 31.5)], 1.4, BLACK);
        for t in -2..=2 {
            let x = bx + t as f32 * 4.0;
            line(c, &[(x, by + 29.5), (x, by + 34.0)], 1.0, BLACK);
        }
    });
    let mut img = geo.metal(&cord, &H::metal_from((112, 96, 74)));
    ops::over(&mut img, &geo.metal(&verts, &bone));
    ops::over(&mut img, &geo.metal(&deco, &bone));
    ops::over(&mut img, &geo.metal(&skull, &bone));
    // the eyes: dark sockets with an ember in the accent color
    let glow = [accent.0 as f32, accent.1 as f32, accent.2 as f32];
    for sx in [-1.0, 1.0] {
        each_in(&mut img, bx + sx * 9.5, by + 19.5, 6.0, 5.0, |p, d| {
            let t = ((d - 0.25) / 0.6).clamp(0.0, 1.0).powf(1.3);
            *p = image::Rgba([(10.0 + glow[0] * t) as u8, (8.0 + glow[1] * t) as u8, (8.0 + glow[2] * t) as u8, 255]);
        });
    }
    // a dark hollow in the brow for the book to sit in
    each_in(&mut img, bx, by, 14.0, 15.0, |p, d| {
        let rim = (1.0 - (d / 0.12).min(1.0)) * 50.0;
        *p = image::Rgba([(22.0 + rim) as u8, (17.0 + rim * 0.9) as u8, (14.0 + rim * 0.8) as u8, 255]);
    });
    img
}

fn holy(decor: &str, geo: &Geom) -> RgbaImage {
    let gf = geo.gf();
    let gold = H::metal("gold");
    let path = geo.path();
    let mapped: Vec<(f32, f32)> = path.iter().map(|&p| geo.m(p)).collect();
    let rod = geo.mask(|c| line(c, &mapped, (gf * 0.09).max(2.6), WHITE));
    // a ribbon wound around the rod
    let ribbon = geo.mask(|c| {
        let wind = gf * 0.36;
        let pts = along(&path, 0.5, 0.0);
        let mut run = vec![];
        for (j, (p, u)) in pts.iter().enumerate() {
            let t = j as f32 * 0.5 / wind * 2.0 * PI;
            let off = gf * 0.085 * t.sin();
            let q = geo.m((p.0 - u.1 * off, p.1 + u.0 * off));
            // only the half of each turn that passes in front of the rod
            if t.cos() > -0.1 {
                run.push(q);
            } else if run.len() > 1 {
                line(c, &run, (gf * 0.045).max(1.4), WHITE);
                run.clear();
            } else {
                run.clear();
            }
        }
        if run.len() > 1 {
            line(c, &run, (gf * 0.045).max(1.4), WHITE);
        }
    });
    let s = gf * 0.42;
    let deco = geo.mask(|c| {
        let near = geo.anchors_at(0.36);
        for (j, (stem, a)) in geo.anchors().into_iter().enumerate() {
            match decor {
                "stars" => {
                    line(c, &[stem, a], (gf * 0.05).max(1.6), WHITE);
                    ell(c, a.0, a.1, gf * 0.08, gf * 0.08, WHITE);
                }
                _ => {
                    // upright and free of the rod (a stalk made it read
                    // as lying on its side)
                    let a = near[j].1;
                    // a cross with flared ends
                    let (x, y) = (a.0, a.1 - 0.05 * s);
                    let (arm, bar) = (0.11 * s, 0.17 * s);
                    poly(c, &[(x - arm, y - 0.5 * s), (x + arm, y - 0.5 * s), (x + arm * 0.6, y - 0.15 * s), (x + arm * 0.6, y + 0.4 * s), (x + arm, y + 0.55 * s), (x - arm, y + 0.55 * s), (x - arm * 0.6, y + 0.4 * s), (x - arm * 0.6, y - 0.15 * s)], WHITE);
                    let cy = y - 0.12 * s;
                    poly(c, &[(x - 0.38 * s, cy - bar * 0.7), (x - 0.25 * s, cy - bar * 0.4), (x + 0.25 * s, cy - bar * 0.4), (x + 0.38 * s, cy - bar * 0.7), (x + 0.38 * s, cy + bar * 0.7), (x + 0.25 * s, cy + bar * 0.4), (x - 0.25 * s, cy + bar * 0.4), (x - 0.38 * s, cy + bar * 0.7)], WHITE);
                }
            }
        }
    });
    let (bx, by) = geo.book_c;
    // a sunburst behind the medallion
    let rays = geo.mask(|c| {
        for i in 0..16 {
            let a = i as f32 * PI / 8.0 - PI / 2.0;
            let (len, half) = if i % 2 == 0 { (30.0, 0.15) } else { (23.0, 0.11) };
            poly(c, &[(bx + 12.0 * (a - half).cos(), by + 12.0 * (a - half).sin()), (bx + len * a.cos(), by + len * a.sin()), (bx + 12.0 * (a + half).cos(), by + 12.0 * (a + half).sin())], WHITE);
        }
    });
    // a pair of wings, feathers fanning out and down from the medallion
    let wings = geo.mask(|c| {
        for sx in [-1.0f32, 1.0] {
            let root = (bx + sx * 12.0, by - 4.0);
            // long flight feathers fanning from up and out to down and out,
            // each a separate quill so the outline shows between them
            for f in 0..6 {
                let ang = (-42.0 + f as f32 * 13.0).to_radians();
                let len = 31.0 - f as f32 * 3.0;
                let u = (sx * ang.cos(), ang.sin());
                oval(c, (root.0 + u.0 * len * 0.52, root.1 + u.1 * len * 0.52), u, len * 0.5, 3.0, WHITE);
            }
            // the wing's arm along the top
            let ang = (-34f32).to_radians();
            let u = (sx * ang.cos(), ang.sin());
            oval(c, (root.0 + u.0 * 11.0, root.1 + u.1 * 11.0 - 1.5), u, 12.0, 4.4, WHITE);
        }
    });
    let med = geo.mask(|c| ell(c, bx, by, 17.0, 17.0, WHITE));
    let mut img = geo.metal(&rod, &gold);
    ops::over(&mut img, &geo.metal(&ribbon, &H::metal("brass")));
    ops::over(&mut img, &geo.metal(&deco, &gold));
    ops::over(&mut img, &geo.metal(&rays, &gold));
    ops::over(&mut img, &geo.metal(&wings, &H::metal("silver")));
    ops::over(&mut img, &geo.metal(&med, &gold));
    img
}

/// The looping animation for a decoration, if it has one: frame size, the
/// frames and each frame's time in ms.
pub fn fx(decor: &str, g: i64) -> Option<(u32, u32, Vec<RgbaImage>, u32)> {
    let large = g >= 40;
    match decor {
        "flames" | "flaming" => {
            let (w, h) = if large { (14, 22) } else { (11, 17) };
            Some((w, h, (0..FX_FRAMES).map(|f| flame(w, h, f)).collect(), 90))
        }
        "stars" => {
            let n = if large { 17 } else { 13 };
            Some((n, n, (0..FX_FRAMES).map(|f| twinkle(n, f)).collect(), 110))
        }
        _ => None,
    }
}

/// Top-left of each animation piece, one per slot.
pub fn fx_spots(decor: &str, geo: &Geom, fw: u32, fh: u32) -> Vec<(i64, i64)> {
    let s = geo.gf() * 0.42;
    geo.anchors()
        .into_iter()
        .map(|(_, a)| {
            let base = match decor {
                "flaming" => a.1 - 0.42 * s + 3.0,
                "stars" => a.1 + fh as f32 / 2.0,
                _ => a.1 + 1.0,
            };
            ((a.0 - fw as f32 / 2.0).round() as i64, (base - fh as f32 + 1.0).round() as i64)
        })
        .collect()
}

/// One frame of a flame w x h, its base at the bottom middle.
fn flame(w: u32, h: u32, f: usize) -> RgbaImage {
    let mut c = Canvas::new(w, h, K);
    let ph = f as f32 / FX_FRAMES as f32 * 2.0 * PI;
    let (wf, hf) = (w as f32, h as f32);
    let shape = |scale: f32, lift: f32| -> Vec<(f32, f32)> {
        let tall = (hf - 1.5) * (0.84 + 0.12 * (ph * 2.0 + 0.7).sin() + 0.04 * (ph * 3.0).sin()) * scale;
        let maxw = wf * 0.42 * scale;
        let base = hf - 1.0 - lift;
        let r = |t: f32| maxw * (1.0 - t).powf(1.15) * (1.0 - (1.0 - (t / 0.28).min(1.0)).powi(2)).sqrt();
        let dx = |t: f32| wf * 0.16 * t.powf(1.4) * (ph + t * 4.5).sin();
        let mut pts = vec![];
        for i in 0..=20 {
            let t = i as f32 / 20.0;
            pts.push(k((wf / 2.0 + dx(t) + r(t), base - t * tall)));
        }
        for i in (0..20).rev() {
            let t = i as f32 / 20.0;
            pts.push(k((wf / 2.0 + dx(t) - r(t), base - t * tall)));
        }
        pts
    };
    c.polygon(&shape(1.0, 0.0), Some([214, 62, 18, 225]), None, 1.0);
    c.polygon(&shape(0.72, 0.5), Some([248, 146, 34, 240]), None, 1.0);
    c.polygon(&shape(0.42, 1.0), Some([255, 232, 150, 255]), None, 1.0);
    c.finish()
}

/// One frame of a twinkling star n x n: a soft glow and four long and four
/// short points that grow and fade.
fn twinkle(n: u32, f: usize) -> RgbaImage {
    let mut c = Canvas::new(n, n, K);
    let ph = f as f32 / FX_FRAMES as f32 * 2.0 * PI;
    let b = 0.5 + 0.5 * ph.sin();
    let (cx, cy) = (n as f32 / 2.0, n as f32 / 2.0);
    let r = n as f32 / 2.0 - 0.5;
    for i in 0..5 {
        let rr = r * (0.35 + 0.13 * i as f32) * (0.75 + 0.25 * b);
        c.ellipse([(cx - rr) * KF, (cy - rr) * KF, (cx + rr) * KF, (cy + rr) * KF], Some([255, 214, 120, (22.0 + 26.0 * b) as u8]), None, 1.0);
    }
    let spin = ph * 0.08;
    for i in 0..8 {
        let a = i as f32 * PI / 4.0 + spin;
        let len = if i % 2 == 0 { r * (0.62 + 0.38 * b) } else { r * (0.32 + 0.2 * b) };
        let half = if i % 2 == 0 { 0.2 } else { 0.28 };
        let base = r * 0.16;
        let pts = [(cx + base * (a - PI / 2.0).cos() * half * 4.0, cy + base * (a - PI / 2.0).sin() * half * 4.0), (cx + len * a.cos(), cy + len * a.sin()), (cx + base * (a + PI / 2.0).cos() * half * 4.0, cy + base * (a + PI / 2.0).sin() * half * 4.0)];
        poly(&mut c, &pts, [255, 246, 210, (170.0 + 85.0 * b) as u8]);
    }
    let core = r * (0.16 + 0.06 * b);
    c.ellipse([(cx - core) * KF, (cy - core) * KF, (cx + core) * KF, (cy + core) * KF], Some([255, 255, 240, 255]), None, 1.0);
    c.finish()
}
