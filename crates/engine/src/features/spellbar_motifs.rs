//! The art for the bone and holy spell bars. Both use the vine's winding
//! column of gems; what changes is what the gems hang off and what holds the
//! spellbook:
//!
//! - bones: a spine of vertebrae, the spellbook set in a red gem in a bone
//!   bezel, and small skulls, flames on bone stubs, flaming skulls or soul
//!   wisps where the vine's leaves were.
//! - femurs: the gems sit in the joints of staggered femur bones that
//!   zigzag from gem to gem (their knobbed ends poking out past each gem),
//!   the red gem with the spellbook the last joint; the decorations sit in
//!   the gaps beside the gems.
//! - holy: a gilded rod wound with a gold ribbon, the spellbook in a gold
//!   medallion on a sunburst with a pair of wings, and small gold crosses or
//!   twinkling stars along the rod.
//!
//! - lightning: a crackling bolt for the stem (animated), blue sparks and a
//!   sapphire for the book.
//! - elemental: fire, water, earth and air strands braided along the stem
//!   and flowing (animated), glowing orbs of each, and a four-element gem.
//! - the class bars (shields, beads, lyre, daggers, feathers, illusion,
//!   fangs, axes): see `class_art`.
//! - galaxy: a glowing neon tube in the theme's main color through a soft
//!   nebula, stardust drifting along it (animated), twinkling stars, and the
//!   spellbook inside a neon star in the accent color.
//!
//! Unlike the vine (drawn as a column and turned on its side for a row), this
//! art is drawn straight at its final size: the path is worked out on the
//! column and mapped onto the row, but skulls, crosses, wings and flames stay
//! upright. The flames and stars are small looping animations placed on top
//! of the art.

use crate::img::canvas::Canvas;
use crate::img::ops;
use crate::paint::heraldry::{self as H, C3};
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
        "galaxy" => (STAR_R as i64 + 4, STAR_R as i64 + 4, STAR_R as i64 + 4),
        "shields" => (36, 32, 30),
        // wider than the lyre itself, so a small row is tall enough for it
        "lyre" => (34, 34, 28),
        "feathers" => (28, 24, 42),
        "illusion" => (26, 24, 30),
        "fangs" => (30, 31, 20),
        "axes" => (41, 34, 30),
        _ => (BOOK_GEM as i64 / 2 + 1, BOOK_GEM as i64 / 2 + 1, BOOK_GEM as i64 / 2 + 1),
    }
}

/// The red gem the spellbook sits on (bones and femurs), across.
pub const BOOK_GEM: u32 = 54;

/// Femurs: gem centers this far either side of the middle and this far
/// apart down the column. The bones zigzag between joints across from the
/// gems, wide enough apart to clear them.
pub fn femur_dims(g: i64) -> (f32, f32) {
    let gf = g as f32;
    ((gf * 0.55).round(), gf + 4.0)
}

/// Femurs: how far above the first gem's center the top joint's knob
/// reaches.
pub fn femur_top(g: i64) -> f32 {
    let gf = g as f32;
    femur_dims(g).1 * 0.7 + gf * 0.115 * 1.8
}

/// Room above the art for flames (final px): a row's top decorations sit
/// right at its edge.
pub fn headroom(decor: &str, g: i64, side: bool) -> i64 {
    let flame = match decor {
        "flaming" => {
            if g >= 40 {
                22
            } else {
                17
            }
        }
        "flames" => {
            if g >= 40 {
                14
            } else {
                10
            }
        }
        _ => 0,
    };
    if side {
        flame
    } else {
        flame / 4
    }
}

/// The decoration picked for a shape, or the shape's first one.
pub fn decor<'a>(shape: &str, picked: &'a str) -> &'a str {
    match shape {
        "bones" | "femurs" if ["skulls", "flames", "flaming", "wisps"].contains(&picked) => picked,
        "bones" => "skulls",
        "femurs" => "wisps",
        "holy" if ["crosses", "stars"].contains(&picked) => picked,
        "holy" => "crosses",
        "lightning" => "sparks",
        "elemental" => "orbs",
        "galaxy" => "starlight",
        _ => CLASS_SHAPES.iter().find(|c| c.0 == shape).map(|c| c.1).unwrap_or(""),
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
    /// Femurs: the book's center in column coordinates (the last joint).
    pub femurs: Option<(f32, f32)>,
}

impl Geom<'_> {
    fn m(&self, p: (f32, f32)) -> (f32, f32) {
        if self.side {
            (p.1, p.0 + self.dy as f32)
        } else {
            (p.0, p.1 + self.dy as f32)
        }
    }
    /// A direction mapped like a point, without the offset.
    fn dir(&self, u: (f32, f32)) -> (f32, f32) {
        if self.side {
            (u.1, u.0)
        } else {
            u
        }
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
        if self.femurs.is_some() {
            // just outside each joint across from a gem
            let (gf, cx) = (self.gf(), self.base_w as f32 / 2.0);
            return self.joints()[1..=self.gems.len()]
                .iter()
                .map(|&(x, y)| {
                    let out = if x > cx { 1.0 } else { -1.0 };
                    (self.m((x, y)), self.m((x + out * gf * 0.3, y)))
                })
                .collect();
        }
        self.anchors_at(0.42)
    }
    /// Femurs: the zigzag's joints, top to bottom, in column coordinates:
    /// one above the first gem, one across from each gem, then the book's
    /// gem below the last.
    fn joints(&self) -> Vec<(f32, f32)> {
        let (gf, cx) = (self.gf(), self.base_w as f32 / 2.0);
        let (_, step) = femur_dims(self.g);
        let c = |&(x, y): &(i64, i64)| (x as f32 + gf / 2.0, y as f32 + gf / 2.0);
        let first = c(&self.gems[0]);
        let mut j = vec![(first.0, first.1 - step * 0.7)];
        j.extend(self.gems.iter().map(|p| {
            let (x, y) = c(p);
            (2.0 * cx - x, y)
        }));
        j.extend(self.femurs);
        j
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

/// A round brilliant-cut gem seen from above, `size` across, in a bone
/// bezel: an octagonal table in the middle, star and kite facets around it
/// and the small upper girdle facets at the edge. Each facet is flat and
/// lit on its own (by its tilt toward the light and a touch of fire from
/// inside), with fine dark lines between facets and a couple of glints.
pub fn brilliant(size: u32, color_at: &dyn Fn(f32) -> C3, metal: &H::Metal) -> RgbaImage {
    // the bezel from the cabochon painter (its stone is painted over)
    let mut img = H::gem(size, color_at(0.0), 0.0, metal, true);
    let k = 4usize;
    let n = size as usize * k;
    let c = n as f32 / 2.0;
    let rad = n as f32 * 0.362;
    let deg = |d: f32| d.to_radians();
    let at = |a: f32, r: f32| (r * a.cos(), r * a.sin());
    // facets in unit coordinates (radius 1), each with its tilt direction
    // (angle) and amount
    let rv = 0.5 / deg(22.5).cos();
    // (outline, tilt direction, tilt amount)
    type Facet = (Vec<(f32, f32)>, f32, f32);
    let mut facets: Vec<Facet> = vec![];
    facets.push(((0..8).map(|i| at(deg(i as f32 * 45.0), rv)).collect(), 0.0, 0.0));
    for i in 0..8 {
        let a = i as f32 * 45.0;
        let tip = |b: f32| at(deg(b), 0.80);
        // star: on the table's edge, its point out between two kites
        facets.push((vec![at(deg(a), rv), at(deg(a + 45.0), rv), tip(a + 22.5)], deg(a + 22.5), 0.32));
        // kite: from a corner of the table out to the girdle
        facets.push((vec![at(deg(a), rv), tip(a + 22.5), at(deg(a), 1.08), tip(a - 22.5)], deg(a), 0.48));
        // two upper girdle facets past each star's point
        facets.push((vec![tip(a + 22.5), at(deg(a), 1.08), at(deg(a + 22.5), 1.08)], deg(a + 11.0), 0.68));
        facets.push((vec![tip(a + 22.5), at(deg(a + 22.5), 1.08), at(deg(a + 45.0), 1.08)], deg(a + 34.0), 0.68));
    }
    let inside = |p: (f32, f32), poly: &[(f32, f32)]| {
        let mut win = false;
        let m = poly.len();
        for i in 0..m {
            let (a, b) = (poly[i], poly[(i + 1) % m]);
            if (a.1 > p.1) != (b.1 > p.1) && p.0 < a.0 + (p.1 - a.1) / (b.1 - a.1) * (b.0 - a.0) {
                win = !win;
            }
        }
        win
    };
    // which facet each fine pixel is on (-1: off the stone)
    let mut id = vec![-1i32; n * n];
    for y in 0..n {
        for x in 0..n {
            let p = ((x as f32 + 0.5 - c) / rad, (y as f32 + 0.5 - c) / rad);
            if p.0 * p.0 + p.1 * p.1 > 1.0 {
                continue;
            }
            id[y * n + x] = facets.iter().position(|f| inside(p, &f.0)).map(|i| i as i32).unwrap_or(0);
        }
    }
    // each facet's brightness: its tilt against a light from the upper
    // left, and a fixed scatter so neighbors differ the way cut stones do
    let light = {
        let l: (f32, f32, f32) = (-0.45, -0.6, 0.66);
        let m = (l.0 * l.0 + l.1 * l.1 + l.2 * l.2).sqrt();
        (l.0 / m, l.1 / m, l.2 / m)
    };
    let scatter = [1.0, 0.42, 1.3, 0.6, 1.5, 0.48, 0.85, 1.2, 0.38, 1.35, 0.7, 0.52, 1.1, 0.34, 1.42, 0.8];
    let bright: Vec<f32> = facets
        .iter()
        .enumerate()
        .map(|(i, (_, ang, tilt))| {
            let nz = (1.0 - tilt * tilt).sqrt();
            let lam = (ang.cos() * tilt * light.0 + ang.sin() * tilt * light.1 + nz * light.2).max(0.0);
            // light passing through comes out on the far side: facets
            // facing away get some back
            let fire = 0.35 * (-(ang.cos() * tilt * light.0 + ang.sin() * tilt * light.1)).max(0.0);
            let b = (lam * 0.9 + fire) * scatter[i % scatter.len()];
            // one upper girdle facet at the upper left catches the light
            let a = ang.to_degrees().rem_euclid(360.0);
            if *tilt > 0.6 && (a - 214.0).abs() < 6.0 {
                1.65
            } else {
                b
            }
        })
        .collect();
    let shade = |b: f32, color: C3| -> [f32; 3] {
        // dark wine red, through the color, up to a hot pink-white
        let dark = [color[0] * 0.16, color[1] * 0.1, color[2] * 0.14];
        let hot = [255.0, (color[1] + 150.0).min(235.0), (color[2] + 140.0).min(225.0)];
        if b < 0.75 {
            let t = (b / 0.75).clamp(0.0, 1.0);
            [dark[0] + (color[0] - dark[0]) * t, dark[1] + (color[1] - dark[1]) * t, dark[2] + (color[2] - dark[2]) * t]
        } else {
            let t = ((b - 0.75) / 0.6).clamp(0.0, 1.0).powf(1.6);
            [color[0] + (hot[0] - color[0]) * t, color[1] + (hot[1] - color[1]) * t, color[2] + (hot[2] - color[2]) * t]
        }
    };
    let mut fine = vec![[0f32; 4]; n * n];
    for y in 0..n {
        for x in 0..n {
            let i = y * n + x;
            let f = id[i];
            if f < 0 {
                continue;
            }
            // a gentle fall-off across each facet toward the lower right
            let (px, py) = ((x as f32 - c) / rad, (y as f32 - c) / rad);
            let mut b = bright[f as usize] * (1.0 - 0.12 * (px + py));
            // a small sharp sparkle on the table's upper left
            let g = 1.0 - ((px + 0.24).powi(2) + (py + 0.26).powi(2)).sqrt() / 0.09;
            b += g.max(0.0) * 2.0;
            let mut col = shade(b, color_at(facets[f as usize].1));
            // fine dark lines where facets meet
            let edge = [(1i32, 0i32), (0, 1), (-1, 0), (0, -1)].iter().any(|&(dx, dy)| {
                let (xx, yy) = (x as i32 + dx, y as i32 + dy);
                xx >= 0 && yy >= 0 && (xx as usize) < n && (yy as usize) < n && id[yy as usize * n + xx as usize] != f
            });
            if edge {
                col = col.map(|v| v * 0.55);
            }
            fine[i] = [col[0], col[1], col[2], 255.0];
        }
    }
    // down to size and over the bezel's stone
    for y in 0..size as usize {
        for x in 0..size as usize {
            let mut acc = [0f32; 4];
            for sy in 0..k {
                for sx in 0..k {
                    let p = fine[(y * k + sy) * n + x * k + sx];
                    let a = p[3] / 255.0;
                    acc[0] += p[0] * a;
                    acc[1] += p[1] * a;
                    acc[2] += p[2] * a;
                    acc[3] += a;
                }
            }
            if acc[3] == 0.0 {
                continue;
            }
            let a = acc[3] / (k * k) as f32;
            let px = img.get_pixel_mut(x as u32, y as u32);
            for ch in 0..3 {
                let v = acc[ch] / acc[3];
                px[ch] = (px[ch] as f32 * (1.0 - a) + v * a).round().clamp(0.0, 255.0) as u8;
            }
            px[3] = ((px[3] as f32 / 255.0 * (1.0 - a) + a) * 255.0).round() as u8;
        }
    }
    img
}

/// The whole panel's art for "bones" or "holy" (w x h, transparent around it).
pub fn art(shape: &str, decor: &str, geo: &Geom, colors: (C3, C3)) -> RgbaImage {
    match shape {
        "holy" => holy(decor, geo),
        "lightning" | "elemental" => energy(shape, geo),
        "galaxy" => galaxy_art(geo, colors),
        _ if CLASS_SHAPES.iter().any(|c| c.0 == shape) => class_art(shape, geo, colors),
        _ => bones(decor, geo),
    }
}

fn bones(decor: &str, geo: &Geom) -> RgbaImage {
    let gf = geo.gf();
    let bone = H::metal("bone");
    let mut img = if geo.femurs.is_some() { femurs(geo) } else { spine(geo) };
    // what sits where the leaves were (wisps are all animation)
    let s = gf * 0.42;
    let deco = geo.mask(|c| {
        for (stem, a) in geo.anchors() {
            let stub = stem != a;
            match decor {
                "wisps" => {}
                "flames" => {
                    // a bone stub with a knob for the flame to sit on (or
                    // just a knucklebone, in the femurs' gaps)
                    if stub {
                        line(c, &[stem, a], (gf * 0.08).max(2.2), WHITE);
                        ell(c, a.0, a.1, gf * 0.075, gf * 0.06, WHITE);
                    } else {
                        ell(c, a.0, a.1 + 1.0, gf * 0.13, gf * 0.07, WHITE);
                    }
                }
                _ => {
                    if stub {
                        line(c, &[stem, a], (gf * 0.06).max(1.8), WHITE);
                    }
                    small_skull(c, a.0, a.1, s);
                }
            }
        }
    });
    ops::over(&mut img, &geo.metal(&deco, &bone));
    // the spellbook sits on a cut red gem in a bone bezel
    let gem = brilliant(BOOK_GEM, &|_| [200.0, 18.0, 30.0], &H::metal("bone"));
    let (bx, by) = geo.book_c;
    ops::over_at(&mut img, &gem, (bx - BOOK_GEM as f32 / 2.0).round() as i64, (by - BOOK_GEM as f32 / 2.0).round() as i64);
    img
}

/// A winding spine: a cord with vertebrae on it.
fn spine(geo: &Geom) -> RgbaImage {
    let gf = geo.gf();
    let path = geo.path();
    let mapped: Vec<(f32, f32)> = path.iter().map(|&p| geo.m(p)).collect();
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
    let mut img = geo.metal(&cord, &H::metal_from((112, 96, 74)));
    ops::over(&mut img, &geo.metal(&verts, &H::metal("bone")));
    img
}

/// Femurs from joint to joint, their knobbed ends just touching the gems'
/// rims. Every other bone is drawn as its own layer, so neighbors read as
/// separate bones.
fn femurs(geo: &Geom) -> RgbaImage {
    let gf = geo.gf();
    let joints = geo.joints();
    let bone = H::metal("bone");
    let kr = gf * 0.115;
    let draw = |c: &mut Canvas, a: (f32, f32), b: (f32, f32), last: bool| {
        let d = ((b.0 - a.0).powi(2) + (b.1 - a.1).powi(2)).sqrt();
        let u = ((b.0 - a.0) / d, (b.1 - a.1) / d);
        // end to end: each bone stops short of the joint so its knobs come
        // up to the next bone's without overlapping; the last bone stops
        // at the book's gem's rim
        let ra = kr * 2.1;
        let rb = if last { BOOK_GEM as f32 * 0.49 + kr * 0.95 } else { kr * 2.1 };
        let p = (a.0 + u.0 * ra, a.1 + u.1 * ra);
        let q = (b.0 - u.0 * rb, b.1 - u.1 * rb);
        let (p, q, u) = (geo.m(p), geo.m(q), geo.dir(u));
        let n = (-u.1, u.0);
        // the shaft, thinner in the middle
        let (wide, thin) = (gf * 0.13, gf * 0.085);
        let mut pts = vec![];
        for side in [1.0f32, -1.0] {
            for k in 0..=16 {
                let i = if side > 0.0 { k } else { 16 - k };
                let t = i as f32 / 16.0;
                let half = thin + (wide - thin) * (2.0 * t - 1.0).powi(2);
                pts.push((p.0 + (q.0 - p.0) * t + n.0 * half * side, p.1 + (q.1 - p.1) * t + n.1 * half * side));
            }
        }
        poly(c, &pts, WHITE);
        // the knobs: two rounded condyles side by side at each end
        for e in [p, q] {
            for sd in [-1.0f32, 1.0] {
                ell(c, e.0 + n.0 * sd * kr * 0.8, e.1 + n.1 * sd * kr * 0.8, kr, kr, WHITE);
            }
        }
    };
    let n = joints.len();
    let mut img = RgbaImage::new(geo.w as u32, geo.h as u32);
    for parity in [0, 1] {
        let mask = geo.mask(|c| {
            for j in (parity..n - 1).step_by(2) {
                draw(c, joints[j], joints[j + 1], j + 2 == n);
            }
        });
        ops::over(&mut img, &geo.metal(&mask, &bone));
    }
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
                    poly(
                        c,
                        &[
                            (x - arm, y - 0.5 * s),
                            (x + arm, y - 0.5 * s),
                            (x + arm * 0.6, y - 0.15 * s),
                            (x + arm * 0.6, y + 0.4 * s),
                            (x + arm, y + 0.55 * s),
                            (x - arm, y + 0.55 * s),
                            (x - arm * 0.6, y + 0.4 * s),
                            (x - arm * 0.6, y - 0.15 * s),
                        ],
                        WHITE,
                    );
                    let cy = y - 0.12 * s;
                    poly(
                        c,
                        &[
                            (x - 0.38 * s, cy - bar * 0.7),
                            (x - 0.25 * s, cy - bar * 0.4),
                            (x + 0.25 * s, cy - bar * 0.4),
                            (x + 0.38 * s, cy - bar * 0.7),
                            (x + 0.38 * s, cy + bar * 0.7),
                            (x + 0.25 * s, cy + bar * 0.4),
                            (x - 0.25 * s, cy + bar * 0.4),
                            (x - 0.38 * s, cy + bar * 0.7),
                        ],
                        WHITE,
                    );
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
            poly(
                c,
                &[
                    (bx + 12.0 * (a - half).cos(), by + 12.0 * (a - half).sin()),
                    (bx + len * a.cos(), by + len * a.sin()),
                    (bx + 12.0 * (a + half).cos(), by + 12.0 * (a + half).sin()),
                ],
                WHITE,
            );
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
pub fn fx(decor: &str, g: i64, colors: (C3, C3)) -> Option<(u32, u32, Vec<RgbaImage>, u32)> {
    let large = g >= 40;
    match decor {
        "flames" | "flaming" => {
            let (w, h) = if large { (14, 22) } else { (11, 17) };
            Some((w, h, (0..FX_FRAMES).map(|f| flame(w, h, f)).collect(), 90))
        }
        "wisps" => {
            let (w, h) = if large { (22, 30) } else { (17, 23) };
            Some((w, h, (0..FX_FRAMES).map(|f| wisp(w, h, f)).collect(), 100))
        }
        "stars" => {
            let n = if large { 17 } else { 13 };
            Some((n, n, (0..FX_FRAMES).map(|f| twinkle(n, f, false)).collect(), 110))
        }
        "sparks" => {
            let n = if large { 17 } else { 13 };
            Some((n, n, (0..FX_FRAMES).map(|f| twinkle(n, f, true)).collect(), 70))
        }
        "notes" => {
            let (w, h) = if large { (14, 20) } else { (11, 16) };
            let col = mix(lift(colors.1), [255.0; 3], 0.3);
            Some((w, h, (0..FX_FRAMES).map(|f| note(w, h, f, col)).collect(), 140))
        }
        "smoke" => {
            let (w, h) = if large { (20, 26) } else { (16, 20) };
            Some((w, h, (0..FX_FRAMES).map(|f| smoke(w, h, f)).collect(), 130))
        }
        "spirits" => {
            let (w, h) = if large { (20, 26) } else { (15, 20) };
            Some((w, h, (0..FX_FRAMES).map(|f| wisp_in(w, h, f, [[130, 200, 255], [110, 170, 255], [180, 225, 255]])).collect(), 110))
        }
        "starlight" => {
            // stars in the theme's accent color
            let n = if large { 17 } else { 13 };
            let a = lift(colors.1);
            let (ray, hot) = (mix(a, [255.0; 3], 0.7), mix(a, [255.0; 3], 0.92));
            Some((n, n, (0..FX_FRAMES).map(|f| twinkle_in(n, f, rgb(a), rgb(ray), rgb(hot))).collect(), 120))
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
                "stars" | "sparks" | "starlight" => a.1 + fh as f32 / 2.0,
                "wisps" | "smoke" => a.1 + fh as f32 * 0.58,
                "notes" => a.1 + fh as f32 / 2.0,
                // above the feather that hangs from the same spot
                "spirits" => a.1 + fh as f32 * 0.2,
                _ => a.1 + 1.0,
            };
            // kept inside the panel (a wisp is wider than the leaf it replaces)
            let x = ((a.0 - fw as f32 / 2.0).round() as i64).clamp(0, geo.w - fw as i64);
            let y = ((base - fh as f32 + 1.0).round() as i64).clamp(0, geo.h - fh as i64);
            (x, y)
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

/// One frame of a soul wisp w x h: a pale green ghost light bobbing in a
/// small circle, a wavering tail trailing under it.
fn wisp(w: u32, h: u32, f: usize) -> RgbaImage {
    wisp_in(w, h, f, [[120, 250, 200], [100, 240, 180], [150, 255, 210]])
}

/// A wisp in other colors: its tail, glow and light.
fn wisp_in(w: u32, h: u32, f: usize, cols: [[u8; 3]; 3]) -> RgbaImage {
    let [tail, haze, light] = cols;
    let mut c = Canvas::new(w, h, K);
    let ph = f as f32 / FX_FRAMES as f32 * 2.0 * PI;
    let (wf, hf) = (w as f32, h as f32);
    let b = 0.82 + 0.18 * (ph * 2.0).sin();
    let (ox, oy) = (wf / 2.0 + 1.2 * ph.sin(), hf * 0.36 + 1.2 * ph.cos());
    let r = wf * 0.21;
    // the tail: fading blobs trailing down and swaying
    for k in (1..7).rev() {
        let t = k as f32 / 6.0;
        let x = ox + (ph + t * 3.2).sin() * wf * 0.14 * t;
        let y = oy + t * hf * 0.55;
        let rr = r * (1.0 - t * 0.75);
        c.ellipse(
            [(x - rr) * KF, (y - rr) * KF, (x + rr) * KF, (y + rr) * KF],
            Some([tail[0], tail[1], tail[2], ((1.0 - t * 0.85) * 170.0 * b) as u8]),
            None,
            1.0,
        );
    }
    // the glow, then the light
    for i in 0..4 {
        let rr = r * (2.2 - i as f32 * 0.3) * b;
        c.ellipse([(ox - rr) * KF, (oy - rr) * KF, (ox + rr) * KF, (oy + rr) * KF], Some([haze[0], haze[1], haze[2], (34.0 * b) as u8]), None, 1.0);
    }
    c.ellipse([(ox - r) * KF, (oy - r) * KF, (ox + r) * KF, (oy + r) * KF], Some([light[0], light[1], light[2], 235]), None, 1.0);
    let core = r * 0.5;
    c.ellipse([(ox - core) * KF, (oy - core) * KF, (ox + core) * KF, (oy + core) * KF], Some([240, 255, 248, 255]), None, 1.0);
    c.finish()
}

/// One frame of a twinkling star n x n: a soft glow and four long and four
/// short points that grow and fade.
fn twinkle(n: u32, f: usize, blue: bool) -> RgbaImage {
    let (haze, ray, hot) = if blue { ([120, 170, 255], [220, 235, 255], [245, 250, 255]) } else { ([255, 214, 120], [255, 246, 210], [255, 255, 240]) };
    twinkle_in(n, f, haze, ray, hot)
}

/// A twinkling star in the given glow, ray and middle colors.
fn twinkle_in(n: u32, f: usize, haze: [u8; 3], ray: [u8; 3], hot: [u8; 3]) -> RgbaImage {
    let mut c = Canvas::new(n, n, K);
    let ph = f as f32 / FX_FRAMES as f32 * 2.0 * PI;
    let b = 0.5 + 0.5 * ph.sin();
    let (cx, cy) = (n as f32 / 2.0, n as f32 / 2.0);
    let r = n as f32 / 2.0 - 0.5;
    for i in 0..5 {
        let rr = r * (0.35 + 0.13 * i as f32) * (0.75 + 0.25 * b);
        c.ellipse([(cx - rr) * KF, (cy - rr) * KF, (cx + rr) * KF, (cy + rr) * KF], Some([haze[0], haze[1], haze[2], (22.0 + 26.0 * b) as u8]), None, 1.0);
    }
    let spin = ph * 0.08;
    for i in 0..8 {
        let a = i as f32 * PI / 4.0 + spin;
        let len = if i % 2 == 0 { r * (0.62 + 0.38 * b) } else { r * (0.32 + 0.2 * b) };
        let half = if i % 2 == 0 { 0.2 } else { 0.28 };
        let base = r * 0.16;
        let pts = [
            (cx + base * (a - PI / 2.0).cos() * half * 4.0, cy + base * (a - PI / 2.0).sin() * half * 4.0),
            (cx + len * a.cos(), cy + len * a.sin()),
            (cx + base * (a + PI / 2.0).cos() * half * 4.0, cy + base * (a + PI / 2.0).sin() * half * 4.0),
        ];
        poly(&mut c, &pts, [ray[0], ray[1], ray[2], (170.0 + 85.0 * b) as u8]);
    }
    let core = r * (0.16 + 0.06 * b);
    c.ellipse([(cx - core) * KF, (cy - core) * KF, (cx + core) * KF, (cy + core) * KF], Some([hot[0], hot[1], hot[2], 255]), None, 1.0);
    c.finish()
}

// ------------------------------------------------------- lightning, elemental

/// The four elements' colors: fire, water, earth, air.
const ELEMENTS: [[f32; 3]; 4] = [[255.0, 112.0, 28.0], [40.0, 140.0, 255.0], [96.0, 206.0, 70.0], [226.0, 238.0, 255.0]];

/// Frames in the lightning and elemental stems' loops.
const STEM_FRAMES: usize = 6;

/// A soft glow around what's drawn on `core` (premultiplied blur), tinted
/// if asked, with the core drawn back on top.
fn glow(core: &RgbaImage, sigma: f32, strength: f32, tint: Option<[f32; 3]>) -> RgbaImage {
    let mut out = soft(core, sigma, strength, tint);
    ops::over(&mut out, core);
    out
}

/// Just the soft glow of what's drawn on `core` (premultiplied blur).
fn soft(core: &RgbaImage, sigma: f32, strength: f32, tint: Option<[f32; 3]>) -> RgbaImage {
    let (w, h) = (core.width() as usize, core.height() as usize);
    let a: Vec<f32> = core.pixels().map(|p| p[3] as f32 / 255.0).collect();
    let ch = |i: usize| -> Vec<f32> { core.pixels().map(|p| p[i] as f32 / 255.0 * p[3] as f32 / 255.0).collect() };
    let ba = ops::blur_plane(&a, w, h, sigma, false);
    let bc: Vec<Vec<f32>> = (0..3).map(|i| ops::blur_plane(&ch(i), w, h, sigma, false)).collect();
    let mut out = RgbaImage::new(w as u32, h as u32);
    for (i, p) in out.pixels_mut().enumerate() {
        let al = (ba[i] * strength).min(1.0);
        if al <= 0.0 {
            continue;
        }
        let col: [f32; 3] = match tint {
            Some(t) => t,
            None => [bc[0][i] / ba[i].max(1e-4) * 255.0, bc[1][i] / ba[i].max(1e-4) * 255.0, bc[2][i] / ba[i].max(1e-4) * 255.0],
        };
        *p = image::Rgba([col[0].min(255.0) as u8, col[1].min(255.0) as u8, col[2].min(255.0) as u8, (al * 255.0) as u8]);
    }
    out
}

/// Lightning and elemental: the stem is a looping animation, one whole
/// panel per frame, and each frame's time in ms.
pub fn stem_frames(shape: &str, geo: &Geom, colors: (C3, C3)) -> Option<(Vec<RgbaImage>, u32)> {
    match shape {
        "illusion" => {
            let (main, accent) = (lift(colors.0), lift(colors.1));
            Some(((0..STEM_FRAMES).map(|f| illusion(geo, f, main, accent)).collect(), 130))
        }
        "galaxy" => {
            let (main, accent) = (lift(colors.0), lift(colors.1));
            let neb = nebula(geo, main, accent);
            Some(((0..GALAXY_FRAMES).map(|f| stardust(geo, f, main, accent, &neb)).collect(), 110))
        }
        "lightning" => Some(((0..STEM_FRAMES).map(|f| bolt(geo, f)).collect(), 80)),
        "elemental" => Some(((0..STEM_FRAMES).map(|f| braid(geo, f)).collect(), 120)),
        _ => None,
    }
}

/// One frame of the lightning: a jagged bolt along the stem's path with a
/// fainter second bolt and a few short forks, all in a blue glow.
fn bolt(geo: &Geom, f: usize) -> RgbaImage {
    use rand::{Rng, SeedableRng};
    let mut rng = rand_pcg::Pcg64::seed_from_u64(7 + f as u64 * 31);
    let gf = geo.gf();
    let path = geo.path();
    let pts = along(&path, (gf * 0.14).max(4.0), 0.0);
    let jag = gf * 0.09;
    let mut c = Canvas::new(geo.w as u32, geo.h as u32, K);
    let bolt_line = |c: &mut Canvas, rng: &mut rand_pcg::Pcg64, amt: f32, width: f32, col: [u8; 4]| {
        let line_pts: Vec<(f32, f32)> = pts
            .iter()
            .map(|&(p, u)| {
                let o = rng.gen_range(-amt..amt);
                geo.m((p.0 - u.1 * o, p.1 + u.0 * o))
            })
            .collect();
        line(c, &line_pts, width, col);
    };
    bolt_line(&mut c, &mut rng, jag * 0.6, 1.0, [150, 190, 255, 170]);
    bolt_line(&mut c, &mut rng, jag, (gf * 0.05).max(1.6), [235, 245, 255, 255]);
    // forks off the main bolt
    for _ in 0..4 {
        let (p, u) = pts[rng.gen_range(0..pts.len() as u32) as usize]; // u32: the same draws in the app and the browser (usize is 32-bit there)
        let side = if rng.gen_bool(0.5) { 1.0 } else { -1.0 };
        let mut a = (u.1 * -side, u.0 * side);
        let mut at = p;
        let mut fork = vec![geo.m(at)];
        for _ in 0..rng.gen_range(3u32..5) {
            let turn: f32 = rng.gen_range(-0.7..0.7);
            a = (a.0 * turn.cos() - a.1 * turn.sin(), a.0 * turn.sin() + a.1 * turn.cos());
            let len = rng.gen_range(gf * 0.08..gf * 0.16);
            at = (at.0 + a.0 * len + u.0 * len * 0.5, at.1 + a.1 * len + u.1 * len * 0.5);
            fork.push(geo.m(at));
        }
        line(&mut c, &fork, 1.0, [200, 220, 255, 220]);
    }
    let b = rng.gen_range(0.75..1.0);
    glow(&c.finish(), gf * 0.09, 1.6 * b, Some([70.0, 130.0, 255.0]))
}

/// One frame of the elemental braid: four strands (fire, water, earth, air)
/// winding around the stem's path, flowing down it as the loop plays.
fn braid(geo: &Geom, f: usize) -> RgbaImage {
    let gf = geo.gf();
    let path = geo.path();
    let pts = along(&path, 1.0, 0.0);
    let (amp, wave) = (gf * 0.1, gf * 1.3);
    let flow = f as f32 / STEM_FRAMES as f32 * 2.0 * PI;
    let mut c = Canvas::new(geo.w as u32, geo.h as u32, K);
    let width = (gf * 0.055).max(1.6);
    // draw the back halves of all strands first, then the front halves
    for front in [false, true] {
        for (k, col) in ELEMENTS.iter().enumerate() {
            let mut run: Vec<(f32, f32)> = vec![];
            let colr = [col[0] as u8, col[1] as u8, col[2] as u8, 255];
            for (j, &(p, u)) in pts.iter().enumerate() {
                let t = j as f32 / wave * 2.0 * PI - flow + k as f32 * PI / 2.0;
                let o = amp * t.sin();
                let q = geo.m((p.0 - u.1 * o, p.1 + u.0 * o));
                if (t.cos() > 0.0) == front {
                    run.push(q);
                } else {
                    if run.len() > 1 {
                        line(&mut c, &run, width, colr);
                    }
                    run.clear();
                }
            }
            if run.len() > 1 {
                line(&mut c, &run, width, colr);
            }
        }
    }
    glow(&c.finish(), gf * 0.08, 1.3, None)
}

fn energy(shape: &str, geo: &Geom) -> RgbaImage {
    let gf = geo.gf();
    let mut img = RgbaImage::new(geo.w as u32, geo.h as u32);
    if shape == "elemental" {
        // a glowing orb of one element where each leaf was, in turn
        let mut c = Canvas::new(geo.w as u32, geo.h as u32, K);
        for (i, (_, a)) in geo.anchors_at(0.36).into_iter().enumerate() {
            let col = ELEMENTS[i % 4];
            let r = gf * 0.1;
            ell(&mut c, a.0, a.1, r, r, [col[0] as u8, col[1] as u8, col[2] as u8, 255]);
            ell(&mut c, a.0 - r * 0.3, a.1 - r * 0.3, r * 0.4, r * 0.4, [255, 255, 255, 220]);
        }
        img = glow(&c.finish(), gf * 0.1, 1.5, None);
    }
    // the book's gem: a sapphire in silver, or the four elements in gold
    let gem = if shape == "lightning" {
        brilliant(BOOK_GEM, &|_| [40.0, 100.0, 255.0], &H::metal("silver"))
    } else {
        brilliant(BOOK_GEM, &|a| ELEMENTS[((a.to_degrees().rem_euclid(360.0) + 45.0) / 90.0) as usize % 4], &H::metal("gold"))
    };
    let (bx, by) = geo.book_c;
    ops::over_at(&mut img, &gem, (bx - BOOK_GEM as f32 / 2.0).round() as i64, (by - BOOK_GEM as f32 / 2.0).round() as i64);
    img
}

// ------------------------------------------------------------------ galaxy

/// Frames in the galaxy's loop.
const GALAXY_FRAMES: usize = 8;

/// A theme color made bright enough to glow (dark grays and blacks would
/// vanish against the game).
fn lift(c: C3) -> C3 {
    let m = c[0].max(c[1]).max(c[2]);
    if m < 1.0 {
        return [200.0, 205.0, 225.0];
    }
    let s = (190.0 / m).max(1.0);
    c.map(|v| (v * s).min(255.0))
}

fn mix(a: C3, b: C3, t: f32) -> C3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn rgb(c: C3) -> [u8; 3] {
    c.map(|v| v.round().clamp(0.0, 255.0) as u8)
}

fn rgba(c: C3, a: f32) -> [u8; 4] {
    let [r, g, b] = rgb(c);
    [r, g, b, (a * 255.0).round().clamp(0.0, 255.0) as u8]
}

/// The nebula band along the stem: soft clouds in the two colors, the same
/// in every frame.
fn nebula(geo: &Geom, main: C3, accent: C3) -> RgbaImage {
    use rand::{Rng, SeedableRng};
    let mut rng = rand_pcg::Pcg64::seed_from_u64(11);
    let gf = geo.gf();
    let pts = along(&geo.path(), gf * 0.16, 0.0);
    let mut c = Canvas::new(geo.w as u32, geo.h as u32, K);
    for (j, &(p, u)) in pts.iter().enumerate() {
        let o = rng.gen_range(-gf * 0.18..gf * 0.18);
        let q = geo.m((p.0 - u.1 * o, p.1 + u.0 * o));
        let t = 0.5 + 0.5 * (j as f32 * 0.55).sin();
        let r = rng.gen_range(gf * 0.17..gf * 0.3);
        ell(&mut c, q.0, q.1, r, r * 0.8, rgba(mix(main, accent, t), 0.7));
    }
    soft(&c.finish(), gf * 0.17, 1.15, None)
}

/// One frame of the galaxy: the nebula, a thin bright thread shimmering
/// down it, and stardust that drifts along it, each grain fading in and out
/// over the loop (so the loop has no jump).
fn stardust(geo: &Geom, f: usize, main: C3, accent: C3, neb: &RgbaImage) -> RgbaImage {
    use rand::{Rng, SeedableRng};
    let gf = geo.gf();
    let path = geo.path();
    let pts = along(&path, 1.0, 0.0);
    let phase = f as f32 / GALAXY_FRAMES as f32;
    let mut img = neb.clone();
    // the neon tube, up to the star's top point, humming a little
    let (bx, by) = geo.book_c;
    let tube: Vec<(f32, f32)> = pts.iter().map(|&(p, _)| geo.m(p)).filter(|q| ((q.0 - bx).powi(2) + (q.1 - by).powi(2)).sqrt() > STAR_R - 1.0).collect();
    let hum = 0.88 + 0.12 * (phase * 2.0 * PI).sin();
    ops::over(&mut img, &neon(geo.w as u32, geo.h as u32, &[tube], (gf * 0.085).max(2.6), main, gf * 0.11, 1.5 * hum));
    // stardust: the same grains every frame (same seed), each at its own
    // point in the loop
    let mut rng = rand_pcg::Pcg64::seed_from_u64(23);
    let n = (pts.len() as f32 / (gf * 0.2)) as u32;
    let drift = gf * 0.6;
    let mut c = Canvas::new(geo.w as u32, geo.h as u32, K);
    for _ in 0..n {
        let base = rng.gen_range(0.0..(pts.len() as f32 - drift).max(1.0));
        let off = rng.gen_range(-gf * 0.26..gf * 0.26);
        let p0: f32 = rng.gen_range(0.0..1.0);
        let size = rng.gen_range(0.5..1.25);
        let tint = mix(mix(main, accent, rng.gen_range(0.0..1.0)), [255.0; 3], 0.6);
        let ph = (p0 + phase).fract();
        let a = (PI * ph).sin();
        let at = ((base + ph * drift) as usize).min(pts.len() - 1);
        let (p, u) = pts[at];
        let q = geo.m((p.0 - u.1 * off, p.1 + u.0 * off));
        ell(&mut c, q.0, q.1, size, size, rgba(tint, a));
        if size > 1.0 {
            // the bigger grains get a white middle
            ell(&mut c, q.0, q.1, size * 0.45, size * 0.45, rgba([255.0; 3], a));
        }
    }
    ops::over(&mut img, &glow(&c.finish(), gf * 0.04, 0.9, None));
    img
}

/// The neon star around the spellbook: its points this far from the middle.
const STAR_R: f32 = 31.0;

/// Neon tubes along each line of points: a colored tube with a near-white
/// core, in a glow of the tube's color.
fn neon(w: u32, h: u32, runs: &[Vec<(f32, f32)>], width: f32, color: C3, sigma: f32, strength: f32) -> RgbaImage {
    let mut c = Canvas::new(w, h, K);
    for pts in runs.iter().filter(|p| p.len() > 1) {
        line(&mut c, pts, width, rgba(color, 1.0));
    }
    for pts in runs.iter().filter(|p| p.len() > 1) {
        line(&mut c, pts, width * 0.42, rgba(mix(color, [255.0; 3], 0.75), 1.0));
    }
    glow(&c.finish(), sigma, strength, Some(color))
}

/// The galaxy's fixed art: a five-pointed star outlined in neon (the accent
/// color) around the spellbook, darkened inside so the book stands out.
fn galaxy_art(geo: &Geom, colors: (C3, C3)) -> RgbaImage {
    let accent = lift(colors.1);
    let (bx, by) = geo.book_c;
    let pts: Vec<(f32, f32)> = (0..10)
        .map(|i| {
            let a = -PI / 2.0 + i as f32 * PI / 5.0;
            let r = if i % 2 == 0 { STAR_R } else { STAR_R * 0.5 };
            (bx + r * a.cos(), by + r * a.sin())
        })
        .collect();
    let mut c = Canvas::new(geo.w as u32, geo.h as u32, K);
    poly(&mut c, &pts, [8, 6, 16, 200]);
    let mut img = c.finish();
    let mut ring = pts.clone();
    ring.push(pts[0]);
    ring.push(pts[1]);
    ops::over(&mut img, &neon(geo.w as u32, geo.h as u32, &[ring], 2.6, accent, geo.gf() * 0.1, 1.6));
    img
}

// ------------------------------------------------------------- class bars

/// The class bars: each shape and what runs along it.
pub const CLASS_SHAPES: [(&str, &str); 8] = [
    ("shields", "shields"),
    ("beads", "tassels"),
    ("lyre", "notes"),
    ("daggers", "smoke"),
    ("feathers", "spirits"),
    ("illusion", "crystals"),
    ("fangs", "paws"),
    ("axes", "axeheads"),
];

/// A color at full strength, shaded like a metal (painted enamel): the
/// metals made from colors hold their color down.
fn enamel(c: C3) -> H::Metal {
    [c.map(|v| v * 0.25), c.map(|v| v * 0.68), c, mix(c, [255.0; 3], 0.55)]
}

/// A mask's shape in a metal, over what's there.
fn put(img: &mut RgbaImage, geo: &Geom, mask: &[f32], m: &H::Metal) {
    ops::over(img, &geo.metal(mask, m));
}

fn norm(v: (f32, f32)) -> (f32, f32) {
    let d = (v.0 * v.0 + v.1 * v.1).sqrt().max(1e-4);
    (v.0 / d, v.1 / d)
}

/// Points at `off` to the side of the path (final coordinates).
fn beside(geo: &Geom, path: &[(f32, f32)], off: f32) -> Vec<(f32, f32)> {
    along(path, 1.0, 0.0).into_iter().map(|(p, u)| geo.m((p.0 - u.1 * off, p.1 + u.0 * off))).collect()
}

/// A sword from hilt end `h` to tip `t`: blade, crossguard and pommel, grip.
fn sword(blade: &mut Canvas, guard: &mut Canvas, grip: &mut Canvas, h: (f32, f32), t: (f32, f32), bw: f32) {
    let u = norm((t.0 - h.0, t.1 - h.1));
    let n = (-u.1, u.0);
    let len = ((t.0 - h.0).powi(2) + (t.1 - h.1).powi(2)).sqrt();
    let at = |a: f32, c: f32| (h.0 + u.0 * a + n.0 * c, h.1 + u.1 * a + n.1 * c);
    let g = len * 0.2;
    poly(blade, &[at(g, -bw), at(len - bw * 2.5, -bw), at(len, 0.0), at(len - bw * 2.5, bw), at(g, bw)], WHITE);
    line(guard, &[at(g, -bw * 3.0), at(g, bw * 3.0)], bw * 1.1, WHITE);
    ell(guard, h.0 + u.0 * 1.5, h.1 + u.1 * 1.5, bw * 1.1, bw * 1.1, WHITE);
    line(grip, &[at(2.0, 0.0), at(g, 0.0)], bw * 1.2, WHITE);
}

/// A heater shield, r across half its width, its point down.
fn heater(c: &mut Canvas, x: f32, y: f32, r: f32, col: [u8; 4]) {
    poly(
        c,
        &[
            (x - r, y - r * 0.9),
            (x + r, y - r * 0.9),
            (x + r, y + 0.1 * r),
            (x + 0.55 * r, y + 0.75 * r),
            (x, y + 1.1 * r),
            (x - 0.55 * r, y + 0.75 * r),
            (x - r, y + 0.1 * r),
        ],
        col,
    );
}

/// A feather hanging from (x, y), `len` long.
fn feather(body: &mut Canvas, tip: &mut Canvas, x: f32, y: f32, len: f32, half: f32) {
    oval(body, (x, y + len * 0.5), (0.0, 1.0), len * 0.5, half, WHITE);
    oval(tip, (x, y + len * 0.84), (0.0, 1.0), len * 0.17, half * 0.96, WHITE);
}

/// The class bars' fixed art. Every one runs the vine's winding path down
/// the gems and holds the spellbook in an emblem below them.
///
/// - shields (warrior): a steel rod bound in leather, small heater shields
///   in the accent color, the book on a round shield over crossed swords.
/// - beads (monk): prayer beads on a red cord, tassels, the book on a
///   bronze medallion in a ring of beads.
/// - lyre (bard): three gold strings, musical notes floating up (animated),
///   the book on a gold lyre's strings.
/// - daggers (rogue): a studded leather strap with daggers hung off it in
///   drifting shadow (animated), the book on a gold coin.
/// - feathers (shaman): a rawhide cord with turquoise beads, hanging
///   feathers with spirit lights over them (animated), the book in a hoop
///   with feathers.
/// - illusion (enchanter): a twisting ribbon in the two theme colors
///   (animated), small crystals, the book in a crystal ball.
/// - fangs (beastlord): a leather cord strung with fangs, paw prints, the
///   book on a big paw.
/// - axes (berserker): an iron chain, axe heads, the book on an iron boss
///   over crossed great axes.
fn class_art(shape: &str, geo: &Geom, colors: (C3, C3)) -> RgbaImage {
    let gf = geo.gf();
    let path = geo.path();
    let mapped: Vec<(f32, f32)> = path.iter().map(|&p| geo.m(p)).collect();
    let (main, accent) = (lift(colors.0), lift(colors.1));
    let acc = enamel(accent);
    let s = gf * 0.42;
    let anchors = geo.anchors();
    let (bx, by) = geo.book_c;
    let mut img = RgbaImage::new(geo.w as u32, geo.h as u32);
    let mask = |f: &dyn Fn(&mut Canvas)| geo.mask(|c| f(c));
    match shape {
        "shields" => {
            put(&mut img, geo, &mask(&|c| line(c, &mapped, (gf * 0.09).max(2.6), WHITE)), &H::metal("steel"));
            let wrap = mask(&|c| {
                for (p, u) in along(&path, gf * 0.2, gf * 0.1) {
                    let (p, u) = (geo.m(p), geo.dir(u));
                    let (n, w) = ((-u.1, u.0), gf * 0.075);
                    line(
                        c,
                        &[(p.0 - n.0 * w - u.0 * w * 0.6, p.1 - n.1 * w - u.1 * w * 0.6), (p.0 + n.0 * w + u.0 * w * 0.6, p.1 + n.1 * w + u.1 * w * 0.6)],
                        (gf * 0.06).max(1.8),
                        WHITE,
                    );
                }
            });
            put(&mut img, geo, &wrap, &H::metal_from((120, 74, 40)));
            let r = s * 0.42;
            let rims = mask(&|c| {
                for &(st, a) in &anchors {
                    line(c, &[st, a], (gf * 0.04).max(1.3), WHITE);
                    heater(c, a.0, a.1, r, WHITE);
                }
            });
            put(&mut img, geo, &rims, &H::metal("steel"));
            let fields = mask(&|c| {
                for &(_, a) in &anchors {
                    heater(c, a.0, a.1 + r * 0.04, r * 0.7, WHITE);
                }
            });
            put(&mut img, geo, &fields, &acc);
            // crossed swords behind a round shield
            let mut cs = [
                Canvas::new(geo.w as u32 * K, geo.h as u32 * K, 1),
                Canvas::new(geo.w as u32 * K, geo.h as u32 * K, 1),
                Canvas::new(geo.w as u32 * K, geo.h as u32 * K, 1),
            ];
            for c in cs.iter_mut() {
                c.rect([0.0, 0.0, (geo.w as u32 * K) as f32 - 1.0, (geo.h as u32 * K) as f32 - 1.0], Some(BLACK), None, 1.0);
            }
            {
                let [bl, gu, gr] = &mut cs;
                for sx in [-1.0f32, 1.0] {
                    sword(bl, gu, gr, (bx - sx * 27.0, by + 25.0), (bx + sx * 28.0, by - 30.0), 2.8);
                }
            }
            let m = |c: &Canvas| c.to_rgba().pixels().map(|p| p[0] as f32 / 255.0).collect::<Vec<f32>>();
            put(&mut img, geo, &m(&cs[0]), &H::metal("steel"));
            put(&mut img, geo, &m(&cs[2]), &H::metal_from((90, 56, 32)));
            put(&mut img, geo, &m(&cs[1]), &H::metal("gold"));
            put(&mut img, geo, &mask(&|c| ell(c, bx, by, 20.0, 20.0, WHITE)), &H::metal("steel"));
            put(&mut img, geo, &mask(&|c| ell(c, bx, by, 16.5, 16.5, WHITE)), &acc);
            let rivets = mask(&|c| {
                for i in 0..8 {
                    let a = i as f32 * PI / 4.0 + PI / 8.0;
                    ell(c, bx + 18.3 * a.cos(), by + 18.3 * a.sin(), 1.3, 1.3, WHITE);
                }
            });
            put(&mut img, geo, &rivets, &H::metal("gold"));
        }
        "beads" => {
            put(&mut img, geo, &mask(&|c| line(c, &mapped, (gf * 0.035).max(1.2), WHITE)), &H::metal_from((150, 40, 30)));
            let beads = along(&path, gf * 0.19, gf * 0.095);
            let wood = mask(&|c| {
                for (i, &(p, _)) in beads.iter().enumerate() {
                    if i % 6 != 5 {
                        let q = geo.m(p);
                        ell(c, q.0, q.1, gf * 0.08, gf * 0.08, WHITE);
                    }
                }
            });
            put(&mut img, geo, &wood, &H::metal_from((150, 100, 60)));
            let big = mask(&|c| {
                for (i, &(p, _)) in beads.iter().enumerate() {
                    if i % 6 == 5 {
                        let q = geo.m(p);
                        ell(c, q.0, q.1, gf * 0.1, gf * 0.1, WHITE);
                    }
                }
            });
            put(&mut img, geo, &big, &acc);
            let tassels = mask(&|c| {
                for &(st, a) in &anchors {
                    line(c, &[st, a], (gf * 0.03).max(1.0), WHITE);
                    poly(c, &[(a.0 - 0.05 * s, a.1), (a.0 + 0.05 * s, a.1), (a.0 + 0.2 * s, a.1 + 0.72 * s), (a.0 - 0.2 * s, a.1 + 0.72 * s)], WHITE);
                }
            });
            put(&mut img, geo, &tassels, &H::metal_from((170, 46, 34)));
            put(&mut img, geo, &mask(&|c| anchors.iter().for_each(|&(_, a)| ell(c, a.0, a.1, 0.12 * s, 0.12 * s, WHITE))), &acc);
            let ring = |accented: bool| {
                mask(&|c| {
                    for i in 0..12 {
                        if (i % 3 == 0) == accented {
                            let a = i as f32 * PI / 6.0;
                            ell(c, bx + 24.0 * a.cos(), by + 24.0 * a.sin(), 3.4, 3.4, WHITE);
                        }
                    }
                })
            };
            put(&mut img, geo, &ring(false), &H::metal_from((150, 100, 60)));
            put(&mut img, geo, &ring(true), &acc);
            let med = mask(&|c| {
                ell(c, bx, by, 17.0, 17.0, WHITE);
                ell(c, bx, by, 14.6, 14.6, BLACK);
                ell(c, bx, by, 13.2, 13.2, WHITE);
            });
            put(&mut img, geo, &med, &H::metal("bronze"));
        }
        "lyre" => {
            let strings = mask(&|c| {
                for off in [-0.065, 0.0, 0.065] {
                    line(c, &beside(geo, &path, gf * off), 1.1, WHITE);
                }
            });
            put(&mut img, geo, &strings, &H::metal("gold"));
            let pegs = mask(&|c| {
                for (p, _) in along(&path, gf * 0.5, gf * 0.25) {
                    let q = geo.m(p);
                    ell(c, q.0, q.1, gf * 0.05, gf * 0.05, WHITE);
                }
            });
            put(&mut img, geo, &pegs, &H::metal("brass"));
            let frame = mask(&|c| {
                for sx in [-1.0f32, 1.0] {
                    let arm: Vec<(f32, f32)> = (0..=24)
                        .map(|i| {
                            let t = i as f32 / 24.0;
                            // out and up from the base, in toward the top, then a curl out
                            let x = 9.0 + 13.0 * (PI * t * 0.9).sin() - 4.0 * t + 7.0 * (t - 0.8).max(0.0) / 0.2;
                            (bx + sx * x, by + 20.0 - 51.0 * t)
                        })
                        .collect();
                    line(c, &arm, 4.4, WHITE);
                }
                line(c, &[(bx - 16.0, by - 23.0), (bx + 16.0, by - 23.0)], 3.4, WHITE);
                ell(c, bx, by + 21.0, 12.0, 4.0, WHITE);
            });
            let strs = mask(&|c| {
                for k in -2..=2 {
                    let x = bx + k as f32 * 4.5;
                    line(c, &[(x, by - 23.0), (x, by + 19.0)], 1.0, WHITE);
                }
            });
            put(&mut img, geo, &strs, &H::metal("silver"));
            put(&mut img, geo, &frame, &H::metal("gold"));
        }
        "daggers" => {
            put(&mut img, geo, &mask(&|c| line(c, &mapped, (gf * 0.08).max(2.2), WHITE)), &H::metal_from((70, 56, 50)));
            let studs = mask(&|c| {
                for (p, _) in along(&path, gf * 0.28, gf * 0.14) {
                    let q = geo.m(p);
                    ell(c, q.0, q.1, gf * 0.04, gf * 0.04, WHITE);
                }
            });
            put(&mut img, geo, &studs, &H::metal("steel"));
            let parts = |which: u8| {
                mask(&|c| {
                    for &(st, a) in &anchors {
                        let d = norm((a.0 - st.0, a.1 - st.1));
                        let n = (-d.1, d.0);
                        let at = |k: f32, w: f32| (st.0 + d.0 * gf * k + n.0 * w, st.1 + d.1 * gf * k + n.1 * w);
                        let bw = gf * 0.045;
                        match which {
                            0 => poly(c, &[at(0.24, -bw), at(0.5, -bw * 0.6), at(0.6, 0.0), at(0.5, bw * 0.6), at(0.24, bw)], WHITE),
                            1 => line(c, &[at(0.08, 0.0), at(0.23, 0.0)], bw * 1.5, WHITE),
                            _ => {
                                line(c, &[at(0.23, -gf * 0.1), at(0.23, gf * 0.1)], bw, WHITE);
                                let e = at(0.07, 0.0);
                                ell(c, e.0, e.1, bw * 1.1, bw * 1.1, WHITE);
                            }
                        }
                    }
                })
            };
            put(&mut img, geo, &parts(1), &H::metal_from((50, 40, 36)));
            put(&mut img, geo, &parts(0), &H::metal("steel"));
            put(&mut img, geo, &parts(2), &H::metal("darkiron"));
            let coin = mask(&|c| {
                ell(c, bx, by, 19.0, 19.0, WHITE);
                ell(c, bx, by, 15.6, 15.6, BLACK);
                ell(c, bx, by, 14.6, 14.6, WHITE);
                for i in 0..28 {
                    let a = i as f32 * PI / 14.0;
                    ell(c, bx + 18.6 * a.cos(), by + 18.6 * a.sin(), 0.8, 0.8, BLACK);
                }
            });
            put(&mut img, geo, &coin, &H::metal("gold"));
        }
        "feathers" => {
            put(&mut img, geo, &mask(&|c| line(c, &mapped, (gf * 0.055).max(1.6), WHITE)), &H::metal_from((160, 124, 84)));
            let tq = mask(&|c| {
                for (p, _) in along(&path, gf * 0.45, gf * 0.2) {
                    let q = geo.m(p);
                    ell(c, q.0, q.1, gf * 0.06, gf * 0.06, WHITE);
                }
            });
            put(&mut img, geo, &tq, &H::metal_from((40, 160, 160)));
            let feathers = |list: &[(f32, f32, f32, f32)]| {
                let (mut body, mut tip) = (Canvas::new(geo.w as u32 * K, geo.h as u32 * K, 1), Canvas::new(geo.w as u32 * K, geo.h as u32 * K, 1));
                for c in [&mut body, &mut tip] {
                    c.rect([0.0, 0.0, (geo.w as u32 * K) as f32 - 1.0, (geo.h as u32 * K) as f32 - 1.0], Some(BLACK), None, 1.0);
                }
                for &(x, y, len, half) in list {
                    feather(&mut body, &mut tip, x, y, len, half);
                }
                let m = |c: &Canvas| c.to_rgba().pixels().map(|p| p[0] as f32 / 255.0).collect::<Vec<f32>>();
                (m(&body), m(&tip))
            };
            let hoop_f = [(bx - 10.0, by + 17.0, 21.0, 3.6), (bx, by + 19.0, 23.0, 3.8), (bx + 10.0, by + 17.0, 21.0, 3.6)];
            let along_f: Vec<(f32, f32, f32, f32)> = anchors.iter().map(|&(_, a)| (a.0, a.1, s * 1.05, s * 0.17)).chain(hoop_f).collect();
            put(&mut img, geo, &mask(&|c| anchors.iter().for_each(|&(st, a)| line(c, &[st, a], (gf * 0.03).max(1.0), WHITE))), &H::metal_from((160, 124, 84)));
            let (body, tip) = feathers(&along_f);
            put(&mut img, geo, &body, &H::metal_from((222, 212, 192)));
            put(&mut img, geo, &tip, &H::metal_from((74, 52, 40)));
            put(&mut img, geo, &mask(&|c| anchors.iter().for_each(|&(_, a)| ell(c, a.0, a.1, 0.1 * s, 0.1 * s, WHITE))), &acc);
            let hoop = mask(&|c| {
                ell(c, bx, by, 20.0, 20.0, WHITE);
                ell(c, bx, by, 16.6, 16.6, BLACK);
                for i in 0..4 {
                    let a = i as f32 * PI / 4.0;
                    line(c, &[(bx + 16.8 * a.cos(), by + 16.8 * a.sin()), (bx - 16.8 * a.cos(), by - 16.8 * a.sin())], 0.8, WHITE);
                }
            });
            put(&mut img, geo, &hoop, &H::metal_from((140, 100, 60)));
        }
        "illusion" => {
            // small crystals, glinting
            let mut c = Canvas::new(geo.w as u32, geo.h as u32, K);
            for &(_, a) in &anchors {
                let (x, y) = (a.0, a.1);
                let (top, r, bot, l) = ((x, y - 0.5 * s), (x + 0.22 * s, y - 0.06 * s), (x, y + 0.4 * s), (x - 0.22 * s, y - 0.06 * s));
                poly(&mut c, &[top, r, bot, l], rgba(mix(accent, [0.0; 3], 0.55), 1.0));
                poly(&mut c, &[top, (x, y - 0.06 * s), bot, l], rgba(mix(accent, [255.0; 3], 0.45), 1.0));
                poly(&mut c, &[top, r, (x, y - 0.06 * s)], rgba(accent, 1.0));
            }
            ops::over(&mut img, &glow(&c.finish(), gf * 0.06, 0.9, Some(accent)));
            // the crystal ball on a bronze stand
            let stand = mask(&|c| {
                poly(c, &[(bx - 12.0, by + 25.0), (bx + 12.0, by + 25.0), (bx + 8.0, by + 17.0), (bx - 8.0, by + 17.0)], WHITE);
                ell(c, bx, by + 25.0, 13.0, 2.5, WHITE);
            });
            put(&mut img, geo, &stand, &H::metal("bronze"));
            let mut c = Canvas::new(geo.w as u32, geo.h as u32, K);
            ell(&mut c, bx, by, 20.0, 20.0, rgba(mix(main, [0.0; 3], 0.75), 0.94));
            for i in 0..5 {
                let r = 18.0 - i as f32 * 3.2;
                ell(&mut c, bx, by + 2.0, r, r, rgba(mix(main, accent, i as f32 / 4.0), 0.18));
            }
            let swirl: Vec<(f32, f32)> = (0..=80)
                .map(|i| {
                    let t = i as f32 / 80.0;
                    let (a, r) = (t * 3.2 * PI, 3.0 + 13.5 * t);
                    (bx + r * a.cos(), by + r * a.sin())
                })
                .collect();
            line(&mut c, &swirl, 1.6, rgba(mix(accent, [255.0; 3], 0.4), 0.85));
            ell(&mut c, bx - 7.5, by - 9.0, 5.5, 3.6, [255, 255, 255, 120]);
            let ball = c.finish();
            ops::over(&mut img, &soft(&ball, gf * 0.12, 0.7, Some(accent)));
            ops::over(&mut img, &ball);
            let mut c = Canvas::new(geo.w as u32, geo.h as u32, K);
            c.ellipse([(bx - 20.0) * KF, (by - 20.0) * KF, (bx + 20.0) * KF, (by + 20.0) * KF], None, Some(rgba(mix(accent, [255.0; 3], 0.5), 0.8)), 1.3 * KF);
            ops::over(&mut img, &c.finish());
        }
        "fangs" => {
            put(&mut img, geo, &mask(&|c| line(c, &mapped, (gf * 0.05).max(1.5), WHITE)), &H::metal_from((110, 72, 44)));
            let teeth = mask(&|c| {
                for (i, (p, u)) in along(&path, gf * 0.3, gf * 0.15).into_iter().enumerate() {
                    let (p, u) = (geo.m(p), geo.dir(u));
                    let side = if i % 2 == 0 { 1.0 } else { -1.0 };
                    let n = (-u.1 * side, u.0 * side);
                    let at = |a: f32, b: f32| (p.0 + u.0 * gf * a + n.0 * gf * b, p.1 + u.1 * gf * a + n.1 * gf * b);
                    poly(c, &[at(-0.055, 0.02), at(0.055, 0.02), at(0.05, 0.14), at(0.035, 0.25), at(-0.025, 0.15)], WHITE);
                }
            });
            put(&mut img, geo, &teeth, &H::metal("bone"));
            let paw = |c: &mut Canvas, x: f32, y: f32, k: f32| {
                ell(c, x, y + 0.35 * k, 0.75 * k, 0.62 * k, WHITE);
                for (dx, dy) in [(-0.9, -0.3), (-0.32, -0.72), (0.32, -0.72), (0.9, -0.3)] {
                    ell(c, x + dx * k, y + dy * k, 0.28 * k, 0.3 * k, WHITE);
                }
            };
            let paws = mask(&|c| {
                for &(_, a) in &anchors {
                    paw(c, a.0, a.1, 0.24 * s);
                }
            });
            put(&mut img, geo, &paws, &acc);
            let big = mask(&|c| {
                ell(c, bx, by + 1.0, 17.0, 15.0, WHITE);
                for (dx, dy) in [(-21.0, -14.0), (-8.0, -23.0), (8.0, -23.0), (21.0, -14.0)] {
                    ell(c, bx + dx, by + dy, 6.5, 7.0, WHITE);
                }
            });
            put(&mut img, geo, &big, &acc);
        }
        _ => {
            // axes: an iron chain of links, alternately face on and edge on
            let chain = mask(&|c| {
                for (i, (p, u)) in along(&path, gf * 0.16, gf * 0.08).into_iter().enumerate() {
                    let (p, u) = (geo.m(p), geo.dir(u));
                    if i % 2 == 0 {
                        oval(c, p, u, gf * 0.11, gf * 0.07, WHITE);
                        oval(c, p, u, gf * 0.065, gf * 0.03, BLACK);
                    } else {
                        oval(c, p, u, gf * 0.11, gf * 0.028, WHITE);
                    }
                }
            });
            put(&mut img, geo, &chain, &H::metal("darkiron"));
            let head = |c: &mut Canvas, e: (f32, f32), d: (f32, f32), k: f32| {
                let n = (-d.1, d.0);
                let at = |a: f32, b: f32| (e.0 + d.0 * a * k + n.0 * b * k, e.1 + d.1 * a * k + n.1 * b * k);
                poly(c, &[at(-0.12, 0.2), at(0.55, 0.72), at(0.7, 0.0), at(0.55, -0.72), at(-0.12, -0.2)], WHITE);
            };
            put(&mut img, geo, &mask(&|c| anchors.iter().for_each(|&(st, a)| line(c, &[st, a], (gf * 0.045).max(1.4), WHITE))), &H::metal_from((110, 70, 40)));
            let heads = mask(&|c| {
                for &(st, a) in &anchors {
                    head(c, a, norm((a.0 - st.0, a.1 - st.1)), s * 0.5);
                }
            });
            put(&mut img, geo, &heads, &H::metal("steel"));
            // crossed great axes behind an iron boss
            let ends: Vec<((f32, f32), (f32, f32))> = [-1.0f32, 1.0].iter().map(|&sx| ((bx - sx * 26.0, by + 26.0), (bx + sx * 22.0, by - 24.0))).collect();
            put(&mut img, geo, &mask(&|c| ends.iter().for_each(|&(a, b)| line(c, &[a, b], 3.6, WHITE))), &H::metal_from((110, 70, 40)));
            let big = mask(&|c| {
                for &(a, b) in &ends {
                    let u = norm((b.0 - a.0, b.1 - a.1));
                    // the blade faces out to the side its end is on
                    let n = if -u.1 * (b.0 - bx) > 0.0 { (-u.1, u.0) } else { (u.1, -u.0) };
                    let e = (b.0 - u.0 * 4.0, b.1 - u.1 * 4.0);
                    head(c, e, n, 19.0);
                }
            });
            put(&mut img, geo, &big, &H::metal("steel"));
            put(&mut img, geo, &mask(&|c| ell(c, bx, by, 15.0, 15.0, WHITE)), &H::metal("darkiron"));
            put(&mut img, geo, &mask(&|c| ell(c, bx, by, 11.5, 11.5, WHITE)), &acc);
        }
    }
    img
}

/// One frame of a musical note floating up and fading in and out.
fn note(w: u32, h: u32, f: usize, col: C3) -> RgbaImage {
    let mut c = Canvas::new(w, h, K);
    let ph = f as f32 / FX_FRAMES as f32;
    let a = (PI * ph).sin();
    let (wf, hf) = (w as f32, h as f32);
    let y = hf - 4.0 - ph * hf * 0.3;
    let x = wf * 0.36 + 1.2 * (ph * 2.0 * PI).sin();
    let draw = |c: &mut Canvas, col: [u8; 4], grow: f32| {
        oval(c, (x, y), (0.94, -0.34), 2.6 + grow, 1.9 + grow, col);
        line(c, &[(x + 2.2, y - 0.6), (x + 2.2, y - hf * 0.5)], 1.1 + grow * 2.0, col);
        line(c, &[(x + 2.2, y - hf * 0.5), (x + 5.2, y - hf * 0.38), (x + 5.4, y - hf * 0.26)], 1.1 + grow * 2.0, col);
    };
    draw(&mut c, [20, 10, 20, (a * 200.0) as u8], 0.7);
    draw(&mut c, rgba(col, a), 0.0);
    c.finish()
}

/// One frame of drifting shadow: dark puffs rising and spreading as they fade.
fn smoke(w: u32, h: u32, f: usize) -> RgbaImage {
    let mut c = Canvas::new(w, h, K);
    let (wf, hf) = (w as f32, h as f32);
    for i in 0..3 {
        let ph = (f as f32 / FX_FRAMES as f32 + i as f32 / 3.0).fract();
        let y = hf * (0.82 - 0.55 * ph);
        let x = wf / 2.0 + (ph * 2.0 * PI + i as f32).sin() * wf * 0.14;
        let r = wf * (0.14 + 0.16 * ph);
        ell(&mut c, x, y, r, r * 0.85, [60, 48, 82, ((PI * ph).sin() * 150.0) as u8]);
    }
    soft(&c.finish(), 1.4, 1.0, None)
}

/// One frame of the illusion ribbon: two strands in the theme's colors
/// twisting round the path, flowing down it.
fn illusion(geo: &Geom, f: usize, main: C3, accent: C3) -> RgbaImage {
    let gf = geo.gf();
    let pts = along(&geo.path(), 1.0, 0.0);
    let (amp, wave) = (gf * 0.13, gf * 1.6);
    let flow = f as f32 / STEM_FRAMES as f32 * 2.0 * PI;
    let mut c = Canvas::new(geo.w as u32, geo.h as u32, K);
    let width = (gf * 0.06).max(1.8);
    for front in [false, true] {
        for (k, col) in [main, accent].iter().enumerate() {
            let colr = rgba(*col, 1.0);
            let mut run: Vec<(f32, f32)> = vec![];
            for (j, &(p, u)) in pts.iter().enumerate() {
                let t = j as f32 / wave * 2.0 * PI - flow + k as f32 * PI;
                let o = amp * t.sin();
                let q = geo.m((p.0 - u.1 * o, p.1 + u.0 * o));
                if (t.cos() > 0.0) == front {
                    run.push(q);
                } else {
                    if run.len() > 1 {
                        line(&mut c, &run, width, colr);
                    }
                    run.clear();
                }
            }
            if run.len() > 1 {
                line(&mut c, &run, width, colr);
            }
        }
    }
    glow(&c.finish(), gf * 0.08, 1.2, None)
}
