//! Ornate window frames, ported from the Mythos skin's ornate.py: a thick
//! frame of two metal rails with a recessed channel of the window material
//! between them, a decoration set in the channel (rivets, chain, scrollwork,
//! runes, vines, beads, gems) and an ornament on each corner.
//!
//! The game builds a frame from 12 pieces: four corners that never change
//! size and middle pieces it stretches to fit. Corners here are L-shaped
//! (`corner` px along each side) and every edge pattern repeats a whole
//! number of times in one corner arm, so the per-window middle pieces (whole
//! tiles, see features::ornate) carry on from the corners without a seam.
//!
//! Everything is built as height / color / metal maps in one canonical
//! orientation (the top edge, the top-left corner), turned into place and
//! only then lit from the top left, so every side is shaded correctly.

use crate::img::canvas::Canvas;
use crate::img::ops;
use crate::paint::heraldry::{self as H, Metal, Trim, C3};
use image::RgbaImage;

const K: usize = 4;
/// Every corner arm and edge tile is this many design units long.
const UNITS: f32 = 48.0;
const WHITE: [u8; 4] = [255, 255, 255, 255];

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Size {
    Thick,
    Medium,
    Slim,
}

impl Size {
    /// Frame thickness.
    pub fn t(self) -> u32 {
        match self {
            Size::Thick => 22,
            Size::Medium => 13,
            Size::Slim => 7,
        }
    }
    /// The thin rim above a title bar.
    pub fn tt(self) -> u32 {
        if self == Size::Thick {
            3
        } else {
            2
        }
    }
    /// Corner arm length = one edge tile.
    pub fn corner(self) -> u32 {
        match self {
            Size::Thick => 88,
            Size::Medium => 52,
            Size::Slim => 28,
        }
    }
    pub fn tag(self) -> &'static str {
        match self {
            Size::Thick => "F",
            Size::Medium => "M",
            Size::Slim => "S",
        }
    }
    /// px per design unit (edge decorations are designed on a 12 unit band).
    fn s(self) -> f32 {
        self.t() as f32 / 12.0
    }
}

/// The decorations set in the channel.
pub const DECOS: [&str; 7] = ["rivets", "chain", "scroll", "runes", "vines", "beads", "gems"];
/// Corner ornaments.
pub const CORNERS: [&str; 4] = ["boss", "star", "diamond", "knot"];

/// The decoration and corner ornament for a Fantasy class (the Mythos recipes).
pub fn class_style(class: &str) -> (&'static str, &'static str) {
    match class {
        "warrior" => ("rivets", "boss"),
        "cleric" => ("scroll", "star"),
        "paladin" => ("gems", "star"),
        "ranger" => ("vines", "knot"),
        "shadowknight" => ("chain", "diamond"),
        "druid" => ("vines", "knot"),
        "monk" => ("beads", "boss"),
        "bard" => ("scroll", "diamond"),
        "rogue" => ("rivets", "diamond"),
        "shaman" => ("beads", "knot"),
        "necromancer" => ("runes", "diamond"),
        "wizard" => ("runes", "star"),
        "magician" => ("runes", "boss"),
        "enchanter" => ("gems", "star"),
        "beastlord" => ("beads", "knot"),
        "berserker" => ("chain", "boss"),
        _ => ("scroll", "boss"),
    }
}

/// What the frame is made of.
pub struct Style {
    pub metal: Metal,
    /// The channel material (an average of the window texture).
    pub material: C3,
    /// Gem / glow color (the accent).
    pub gem: C3,
    pub deco: String,
    pub corner: String,
}

impl Style {
    pub fn new(t: &Trim, deco: &str, corner: &str) -> Style {
        let (w, h) = t.tile.dimensions();
        let (mut sum, mut n) = ([0f64; 3], 0f64);
        for y in (0..h).step_by(4) {
            for x in (0..w).step_by(4) {
                let p = t.tile.get_pixel(x, y);
                for c in 0..3 {
                    sum[c] += p[c] as f64;
                }
                n += 1.0;
            }
        }
        let mut material = [0f32; 3];
        for c in 0..3 {
            material[c] = (sum[c] / n.max(1.0)) as f32;
        }
        // keep the channel readable: not black, not bright
        let lum = 0.3 * material[0] + 0.59 * material[1] + 0.11 * material[2];
        let k = if lum < 40.0 {
            40.0 / lum.max(1.0)
        } else if lum > 120.0 {
            120.0 / lum
        } else {
            1.0
        };
        let material = material.map(|v| (v * k).min(255.0));
        Style { metal: t.metal, material, gem: t.gem, deco: deco.into(), corner: corner.into() }
    }
}

/// Supersampled maps for one piece.
struct Maps {
    w: usize,
    h: usize,
    hgt: Vec<f32>,
    alb: Vec<C3>,
    met: Vec<f32>,
    emit: Vec<C3>,
    alpha: Vec<f32>,
}

impl Maps {
    fn new(w: u32, h: u32) -> Maps {
        let n = w as usize * K * h as usize * K;
        Maps { w: w as usize, h: h as usize, hgt: vec![0.0; n], alb: vec![[0.0; 3]; n], met: vec![0.0; n], emit: vec![[0.0; 3]; n], alpha: vec![0.0; n] }
    }
    fn bw(&self) -> usize {
        self.w * K
    }
    fn bh(&self) -> usize {
        self.h * K
    }

    /// The base band: an outer metal rail, a recessed channel of the material
    /// and an inner rail. `geo(x, y)` (1x px) gives (along, depth from the
    /// outer edge); depth < 0 is outside the piece.
    fn lay_band(&mut self, sz: Size, st: &Style, geo: &dyn Fn(f32, f32) -> (f32, f32)) {
        let t = sz.t() as f32;
        let s = sz.s();
        let l = sz.corner() as f32;
        let tau = std::f32::consts::TAU;
        let (bw, bh) = (self.bw(), self.bh());
        for y in 0..bh {
            for x in 0..bw {
                let i = y * bw + x;
                let (xs, ys) = ((x as f32 + 0.5) / K as f32, (y as f32 + 0.5) / K as f32);
                let (along, d) = geo(xs, ys);
                if d < 0.0 {
                    continue;
                }
                if d < 1.0 {
                    // a soft dark shadow in the outer pixel
                    self.alpha[i] = 0.45 * d;
                    continue;
                }
                let r = ((d - 1.0) / (t - 1.0)).clamp(0.0, 1.0);
                // grain that repeats every tile
                let u = along / l;
                let g = (0.5 + 0.22 * (tau * 5.0 * u + 2.1 * (tau * 2.0 * u).sin() + d * 0.9).sin() + 0.18 * (tau * 11.0 * u + d * 1.7).sin()).clamp(0.0, 1.0);
                let prof = H::interp(r, &[0.0, 0.06, 0.13, 0.20, 0.25, 0.75, 0.80, 0.87, 0.94, 1.0], &[0.15, 0.9, 1.0, 0.75, 0.05, 0.05, 0.7, 0.85, 0.5, 0.1]);
                let chan = r > 0.235 && r < 0.765;
                self.hgt[i] = (prof + if chan { 0.06 * g } else { 0.0 }) * 3.0 * s;
                self.alpha[i] = 1.0;
                if chan {
                    let lip = ((r - 0.235).min(0.765 - r) / 0.06).clamp(0.0, 1.0);
                    let k = (0.75 + 0.45 * g) * (0.55 + 0.45 * lip);
                    self.alb[i] = st.material.map(|c| c * k);
                    self.met[i] = 0.0;
                } else {
                    self.met[i] = 1.0;
                }
            }
        }
    }

    /// Lay a decoration (coverage m) on top: it sits `height` design units
    /// above the surface, domed by `relief`. albedo None = metal.
    #[allow(clippy::too_many_arguments)]
    fn put(&mut self, sz: Size, m: &[f32], height: f32, albedo: Option<C3>, metal: f32, emit: Option<C3>, relief: f32, blur: f32, wrap: bool) {
        let s = sz.s();
        let soft = ops::blur_plane(m, self.bw(), self.bh(), blur * K as f32 * s, wrap);
        let height = height * s;
        for i in 0..m.len() {
            let a = m[i];
            if a <= 0.0 {
                continue;
            }
            let top = self.hgt[i] + if a > 0.02 { height * (1.0 - relief) } else { 0.0 } + height * relief * soft[i];
            self.hgt[i] = self.hgt[i] * (1.0 - a) + self.hgt[i].max(top) * a;
            match albedo {
                None => {
                    self.met[i] = self.met[i] * (1.0 - a) + a;
                    self.alb[i] = self.alb[i].map(|c| c * (1.0 - a));
                }
                Some(c) => {
                    for (v, c) in self.alb[i].iter_mut().zip(c) {
                        *v = *v * (1.0 - a) + c * a;
                    }
                    self.met[i] = self.met[i] * (1.0 - a) + metal * a;
                }
            }
            if let Some(e) = emit {
                for (v, e) in self.emit[i].iter_mut().zip(e) {
                    *v = *v * (1.0 - a) + e * a;
                }
            }
            self.alpha[i] = self.alpha[i].max(a);
        }
    }

    /// 'T' transpose, 'H' flip left-right, 'V' flip top-bottom.
    fn transform(&mut self, op: char) {
        let (bw, bh) = (self.bw(), self.bh());
        fn tr<T: Copy>(v: &[T], bw: usize, bh: usize, op: char) -> Vec<T> {
            let mut out = Vec::with_capacity(v.len());
            match op {
                'T' => {
                    for y in 0..bw {
                        for x in 0..bh {
                            out.push(v[x * bw + y]);
                        }
                    }
                }
                'H' => {
                    for y in 0..bh {
                        for x in 0..bw {
                            out.push(v[y * bw + (bw - 1 - x)]);
                        }
                    }
                }
                _ => {
                    for y in 0..bh {
                        for x in 0..bw {
                            out.push(v[(bh - 1 - y) * bw + x]);
                        }
                    }
                }
            }
            out
        }
        self.hgt = tr(&self.hgt, bw, bh, op);
        self.alb = tr(&self.alb, bw, bh, op);
        self.met = tr(&self.met, bw, bh, op);
        self.emit = tr(&self.emit, bw, bh, op);
        self.alpha = tr(&self.alpha, bw, bh, op);
        if op == 'T' {
            std::mem::swap(&mut self.w, &mut self.h);
        }
    }

    /// Light and color -> RGBA. wrap: Some(true) the piece repeats along x,
    /// Some(false) along y (seamless lighting across the repeat).
    fn render(&self, metal: &Metal, wrap: Option<bool>) -> RgbaImage {
        let (bw, bh) = (self.bw(), self.bh());
        let (l, hv) = H::light();
        let kf = K as f32;
        let at = |x: usize, y: usize| self.hgt[y * bw + x] * kf;
        let grad = |x: usize, y: usize, horiz: bool| -> f32 {
            let (n, p, wrapped) = if horiz { (bw, x, wrap == Some(true)) } else { (bh, y, wrap == Some(false)) };
            let get = |q: usize| if horiz { at(q, y) } else { at(x, q) };
            if n < 2 {
                return 0.0;
            }
            if wrapped {
                return (get((p + 1) % n) - get((p + n - 1) % n)) * 0.5;
            }
            if p == 0 {
                get(1) - get(0)
            } else if p == n - 1 {
                get(p) - get(p - 1)
            } else {
                (get(p + 1) - get(p - 1)) * 0.5
            }
        };
        let mut out = vec![[0f32; 4]; bw * bh];
        for y in 0..bh {
            for x in 0..bw {
                let i = y * bw + x;
                if self.alpha[i] <= 0.0 {
                    continue;
                }
                let (gx, gy) = (grad(x, y, true), grad(x, y, false));
                let inv = 1.0 / (gx * gx + gy * gy + 1.0).sqrt();
                let (nx, ny, nz) = (-gx * inv, -gy * inv, inv);
                let diff = (nx * l[0] + ny * l[1] + nz * l[2]).max(0.0) / l[2];
                let spec = (nx * hv[0] + ny * hv[1] + nz * hv[2]).clamp(0.0, 1.0);
                let m = H::metal_rgb(diff, spec, metal);
                let lit = 0.32 + 0.68 * diff.clamp(0.0, 1.5);
                let sp = 70.0 * spec.powi(18);
                let k = self.met[i];
                let mut c = [0f32; 4];
                for ch in 0..3 {
                    let non = self.alb[i][ch] * lit + sp;
                    c[ch] = m[ch] * k + non * (1.0 - k) + self.emit[i][ch];
                }
                c[3] = self.alpha[i].clamp(0.0, 1.0) * 255.0;
                out[i] = c;
            }
        }
        H::down(&out, bw, bh, K)
    }
}

/// Maps design units to canvas pixels.
type Design<'a> = &'a dyn Fn(f32, f32) -> (f32, f32);

/// A mask drawn in design units on a w x h (1x) piece: `f(canvas, P)` with
/// P mapping design units to canvas px. `wrap` draws it three times (shifted
/// by the piece length) for seamless strips.
fn mask(w: usize, h: usize, sz: Size, wrap: bool, f: &dyn Fn(&mut Canvas, Design)) -> Vec<f32> {
    let s = sz.s() * K as f32;
    let lu = w as f32 / sz.s();
    H::mask_of((w * K) as u32, (h * K) as u32, |c| {
        let offs: &[f32] = if wrap { &[-lu, 0.0, lu] } else { &[0.0] };
        for &o in offs {
            let p = move |x: f32, y: f32| ((x + o) * s, y * s);
            f(c, &p);
        }
    })
}

fn ell(c: &mut Canvas, p: &dyn Fn(f32, f32) -> (f32, f32), cx: f32, cy: f32, rx: f32, ry: f32) {
    let (a, b) = (p(cx - rx, cy - ry), p(cx + rx, cy + ry));
    c.ellipse([a.0, a.1, b.0, b.1], Some(WHITE), None, 1.0);
}

fn ring(c: &mut Canvas, p: &dyn Fn(f32, f32) -> (f32, f32), cx: f32, cy: f32, rx: f32, ry: f32, w: f32) {
    let (a, b) = (p(cx - rx, cy - ry), p(cx + rx, cy + ry));
    let px = p(w, 0.0).0 - p(0.0, 0.0).0;
    c.ellipse([a.0, a.1, b.0, b.1], None, Some(WHITE), px);
}

fn poly(c: &mut Canvas, p: &dyn Fn(f32, f32) -> (f32, f32), pts: &[(f32, f32)]) {
    let v: Vec<(f32, f32)> = pts.iter().map(|&(x, y)| p(x, y)).collect();
    c.polygon(&v, Some(WHITE), None, 1.0);
}

fn line(c: &mut Canvas, p: &dyn Fn(f32, f32) -> (f32, f32), pts: &[(f32, f32)], w: f32) {
    let v: Vec<(f32, f32)> = pts.iter().map(|&(x, y)| p(x, y)).collect();
    let px = p(w, 0.0).0 - p(0.0, 0.0).0;
    c.line(&v, WHITE, px, true);
}

/// The channel's center line, in design units from the outer edge.
fn cy(sz: Size) -> f32 {
    (1.0 + 0.5 * (sz.t() as f32 - 1.0)) / sz.s()
}

/// Lay the decoration along a canonical top strip from x0 to x1 (design
/// units; the pattern's phase is the same everywhere, so pieces line up).
fn decorate(mp: &mut Maps, sz: Size, st: &Style, x0: f32, x1: f32, wrap: bool) {
    let c = cy(sz);
    let tau = std::f32::consts::TAU;
    let (w, h) = (mp.w, mp.h);
    let in_span = move |x: f32| x >= x0 - 4.0 && x <= x1 + 4.0;
    let every = move |step: f32, off: f32| -> Vec<f32> {
        let mut v = vec![];
        let mut x = off;
        while x <= UNITS * 2.0 + 8.0 {
            if in_span(x) {
                v.push(x);
            }
            x += step;
        }
        v
    };
    let slim = sz == Size::Slim;
    match st.deco.as_str() {
        "rivets" => {
            let m = mask(w, h, sz, wrap, &|cv, p| {
                for x in every(8.0, 4.0) {
                    ell(cv, p, x, c, 1.7, 1.7);
                }
            });
            mp.put(sz, &m, 1.6, None, 1.0, None, 1.0, 0.6, wrap);
        }
        "chain" => {
            let links = mask(w, h, sz, wrap, &|cv, p| {
                for (i, x) in every(8.0, 0.0).into_iter().enumerate() {
                    if (x / 8.0).round() as i64 % 2 == 0 {
                        ring(cv, p, x, c, 4.6, 2.5, 1.1);
                    } else if !slim {
                        ell(cv, p, x, c, 4.4, 0.75);
                    }
                    let _ = i;
                }
            });
            mp.put(sz, &links, 1.4, None, 1.0, None, 0.8, 0.5, wrap);
        }
        "scroll" => {
            let m = mask(w, h, sz, wrap, &|cv, p| {
                let mut pts = vec![];
                let mut x = x0 - 6.0;
                while x <= x1 + 6.0 {
                    pts.push((x, c + 1.7 * (tau * x / 24.0).cos()));
                    x += 0.5;
                }
                line(cv, p, &pts, 0.9);
                if !slim {
                    // curls at the crests, leaves between
                    for x in every(24.0, 0.0) {
                        ring(cv, p, x, c - 0.2, 1.4, 1.4, 0.7);
                        ring(cv, p, x + 12.0, c + 0.2, 1.4, 1.4, 0.7);
                    }
                    for x in every(12.0, 6.0) {
                        let up = ((x - 6.0) / 12.0).round() as i64 % 2 == 0;
                        let dy = if up { -1.6 } else { 1.6 };
                        poly(cv, p, &[(x - 1.8, c), (x, c + dy * 1.2), (x + 1.8, c), (x, c + dy * 0.2)]);
                    }
                }
            });
            mp.put(sz, &m, 1.1, None, 1.0, None, 0.9, 0.4, wrap);
        }
        "runes" => {
            // glowing marks cut into the channel, studs between them
            let glyphs: [&[(f32, f32)]; 4] = [
                &[(-1.2, -2.0), (-1.2, 2.0), (1.2, 0.0), (-1.2, -0.6)],
                &[(0.0, -2.0), (0.0, 2.0), (-1.4, -0.8), (1.4, 0.8)],
                &[(-1.3, 2.0), (0.0, -2.0), (1.3, 2.0), (-0.8, 0.5), (0.8, 0.5)],
                &[(-1.3, -2.0), (1.3, -2.0), (0.0, 0.0), (1.3, 2.0), (-1.3, 2.0)],
            ];
            let m = mask(w, h, sz, wrap, &|cv, p| {
                for x in every(12.0, 6.0) {
                    let g = glyphs[((x / 12.0).floor() as usize) % 4];
                    let pts: Vec<(f32, f32)> = g.iter().map(|(dx, dy)| (x + dx, c + dy * if slim { 0.8 } else { 1.0 })).collect();
                    line(cv, p, &pts, 0.65);
                }
            });
            let e = st.gem.map(|v| v * 0.75);
            mp.put(sz, &m, -0.3, Some(st.gem.map(|v| v * 0.55)), 0.0, Some(e), 0.0, 0.3, wrap);
            let studs = mask(w, h, sz, wrap, &|cv, p| {
                for x in every(12.0, 0.0) {
                    ell(cv, p, x, c, 1.0, 1.0);
                }
            });
            mp.put(sz, &studs, 1.2, None, 1.0, None, 1.0, 0.5, wrap);
        }
        "vines" => {
            let leaf = [64.0, 120.0, 44.0];
            let stem = mask(w, h, sz, wrap, &|cv, p| {
                let mut pts = vec![];
                let mut x = x0 - 6.0;
                while x <= x1 + 6.0 {
                    pts.push((x, c + 1.2 * (tau * x / 12.0).cos()));
                    x += 0.5;
                }
                line(cv, p, &pts, 0.8);
            });
            mp.put(sz, &stem, 1.0, Some([92.0, 70.0, 40.0]), 0.0, None, 1.0, 0.4, wrap);
            let leaves = mask(w, h, sz, wrap, &|cv, p| {
                for x in every(6.0, 3.0) {
                    let up = ((x - 3.0) / 6.0).round() as i64 % 2 == 0;
                    let dy = if up { -1.0 } else { 1.0 };
                    poly(cv, p, &[(x - 1.9, c + dy * 0.4), (x - 0.3, c + dy * 2.6), (x + 1.9, c + dy * 2.2), (x + 0.6, c + dy * 0.2)]);
                }
            });
            mp.put(sz, &leaves, 1.3, Some(leaf), 0.0, None, 1.0, 0.5, wrap);
        }
        "beads" => {
            let big = mask(w, h, sz, wrap, &|cv, p| {
                for x in every(8.0, 4.0) {
                    ell(cv, p, x, c, 2.2, 2.2);
                }
            });
            mp.put(sz, &big, 2.0, Some(st.gem.map(|v| v * 0.8)), 0.15, None, 1.0, 0.7, wrap);
            let small = mask(w, h, sz, wrap, &|cv, p| {
                for x in every(8.0, 0.0) {
                    ell(cv, p, x, c, 1.0, 1.5);
                }
            });
            mp.put(sz, &small, 1.2, None, 1.0, None, 1.0, 0.5, wrap);
        }
        _ => {
            // "gems": a set gem every 16 units, rivets between
            let gems = mask(w, h, sz, wrap, &|cv, p| {
                for x in every(16.0, 8.0) {
                    ell(cv, p, x, c, 2.4, 2.4);
                }
            });
            mp.put(sz, &gems, 2.0, Some(st.gem), 0.0, Some(st.gem.map(|v| v * 0.25)), 1.0, 0.8, wrap);
            let rivets = mask(w, h, sz, wrap, &|cv, p| {
                for x in every(16.0, 0.0) {
                    ell(cv, p, x, c, 1.1, 1.1);
                }
            });
            mp.put(sz, &rivets, 1.2, None, 1.0, None, 1.0, 0.5, wrap);
        }
    }
}

/// One repeating edge tile (corner px long) for a side of the window.
pub fn edge_strip(sz: Size, st: &Style, side: &str) -> RgbaImage {
    let (l, t) = (sz.corner(), sz.t());
    let mut mp = Maps::new(l, t);
    mp.lay_band(sz, st, &|x, y| (x, y));
    decorate(&mut mp, sz, st, 0.0, UNITS, true);
    let horiz = place(&mut mp, side);
    mp.render(&st.metal, Some(horiz))
}

/// Turn a canonical top piece to `side`; true if the piece runs across.
fn place(mp: &mut Maps, side: &str) -> bool {
    match side {
        "Bottom" => {
            mp.transform('V');
            true
        }
        "Left" => {
            mp.transform('T');
            false
        }
        "Right" => {
            mp.transform('T');
            mp.transform('H');
            false
        }
        _ => true,
    }
}

/// A corner: an L-shaped piece (corner x corner px) with the ornament where
/// the arms meet. `which`: TopLeft, TopRight, BottomLeft, BottomRight.
pub fn corner_piece(sz: Size, st: &Style, which: &str) -> RgbaImage {
    let (c, t) = (sz.corner(), sz.t() as f32);
    let mut mp = Maps::new(c, c);
    mp.lay_band(sz, st, &|x, y| if x < t || y < t { (x.max(y), x.min(y)) } else { (0.0, -1.0) });
    // the decoration along the top arm, mirrored onto the left arm
    let tu = t / sz.s();
    decorate(&mut mp, sz, st, tu + 2.0, UNITS, false);
    // keep the decoration on the top arm only (right of the diagonal), then mirror it
    let n = mp.bw();
    let mut top = Maps { w: mp.w, h: mp.h, hgt: mp.hgt.clone(), alb: mp.alb.clone(), met: mp.met.clone(), emit: mp.emit.clone(), alpha: mp.alpha.clone() };
    top.transform('T');
    for y in 0..n {
        for x in 0..n {
            if x < y {
                let i = y * n + x;
                mp.hgt[i] = top.hgt[i];
                mp.alb[i] = top.alb[i];
                mp.met[i] = top.met[i];
                mp.emit[i] = top.emit[i];
                mp.alpha[i] = top.alpha[i];
            }
        }
    }
    let gem_at = ornament(&mut mp, sz, st);
    match which {
        "TopRight" => mp.transform('H'),
        "BottomLeft" => mp.transform('V'),
        "BottomRight" => {
            mp.transform('H');
            mp.transform('V');
        }
        _ => {}
    }
    let mut img = mp.render(&st.metal, None);
    if let Some((gx, gy, gs)) = gem_at {
        let (gx, gy) = match which {
            "TopRight" => (c as f32 - gx, gy),
            "BottomLeft" => (gx, c as f32 - gy),
            "BottomRight" => (c as f32 - gx, c as f32 - gy),
            _ => (gx, gy),
        };
        let g = H::gem(gs, st.gem, 1.0, &st.metal, false);
        ops::over_at(&mut img, &g, (gx - gs as f32 / 2.0).round() as i64, (gy - gs as f32 / 2.0).round() as i64);
    }
    img
}

/// The corner ornament on the canonical top-left corner. Returns where a
/// gem goes (center x, y and size, 1x px), painted on after lighting.
fn ornament(mp: &mut Maps, sz: Size, st: &Style) -> Option<(f32, f32, u32)> {
    let t = sz.t() as f32 / sz.s(); // band width in design units (12)
    let (w, h) = (mp.w, mp.h);
    let c = t / 2.0;
    if sz == Size::Slim {
        let m = mask(w, h, sz, false, &|cv, p| ell(cv, p, c, c, 2.6, 2.6));
        mp.put(sz, &m, 2.0, None, 1.0, None, 1.0, 0.6, false);
        return None;
    }
    let gs = ((sz.t() as f32) * 0.36).round().max(4.0) as u32;
    match st.corner.as_str() {
        "star" => {
            let m = mask(w, h, sz, false, &|cv, p| {
                let mut pts = vec![];
                for i in 0..16 {
                    let a = i as f32 * std::f32::consts::PI / 8.0 - std::f32::consts::FRAC_PI_4;
                    let r = if i % 2 == 0 { 5.8 } else { 2.7 };
                    pts.push((c + r * a.cos(), c + r * a.sin()));
                }
                poly(cv, p, &pts);
            });
            mp.put(sz, &m, 2.6, None, 1.0, None, 0.7, 0.5, false);
        }
        "diamond" => {
            let m = mask(w, h, sz, false, &|cv, p| {
                poly(cv, p, &[(c, c - 5.6), (c + 5.6, c), (c, c + 5.6), (c - 5.6, c)]);
                // small spurs along the arms
                poly(cv, p, &[(c + 4.6, c - 1.3), (c + 10.0, c), (c + 4.6, c + 1.3)]);
                poly(cv, p, &[(c - 1.3, c + 4.6), (c, c + 10.0), (c + 1.3, c + 4.6)]);
            });
            mp.put(sz, &m, 2.4, None, 1.0, None, 0.75, 0.5, false);
        }
        "knot" => {
            let m = mask(w, h, sz, false, &|cv, p| {
                for (dx, dy) in [(-1.9, -1.9), (1.9, -1.9), (-1.9, 1.9), (1.9, 1.9)] {
                    ring(cv, p, c + dx, c + dy, 2.9, 2.9, 1.0);
                }
                ring(cv, p, c, c, 5.4, 5.4, 0.9);
            });
            mp.put(sz, &m, 1.8, None, 1.0, None, 0.8, 0.4, false);
        }
        _ => {
            // "boss": a domed round plate with a rim
            let m = mask(w, h, sz, false, &|cv, p| ell(cv, p, c, c, 5.6, 5.6));
            mp.put(sz, &m, 2.4, None, 1.0, None, 1.0, 1.0, false);
            let r = mask(w, h, sz, false, &|cv, p| ring(cv, p, c, c, 5.6, 5.6, 0.9));
            mp.put(sz, &r, 0.8, None, 1.0, None, 1.0, 0.3, false);
        }
    }
    let px = c * sz.s();
    Some((px, px, gs))
}

/// The rail beside a title bar (t wide, `len` tall) with a small stud.
pub fn rail(sz: Size, st: &Style, len: u32, right: bool) -> RgbaImage {
    let t = sz.t();
    let mut mp = Maps::new(len, t);
    mp.lay_band(sz, st, &|x, y| (x, y));
    let lu = len as f32 / sz.s();
    let c = cy(sz);
    let (w, h) = (mp.w, mp.h);
    let m = mask(w, h, sz, false, &|cv, p| ell(cv, p, lu / 2.0, c, 2.2, 2.2));
    mp.put(sz, &m, 1.8, None, 1.0, None, 1.0, 0.6, false);
    place(&mut mp, if right { "Right" } else { "Left" });
    mp.render(&st.metal, None)
}

/// The thin metal rim above a title bar (w x h).
pub fn rim_strip(w: u32, h: u32, metal: &Metal) -> RgbaImage {
    let (bw, bh) = (w as usize * K, h as usize * K);
    let mut hgt = vec![0f32; bw * bh];
    for y in 0..bh {
        let ys = (y as f32 + 0.5) / bh as f32;
        let v = H::interp(ys, &[0.0, 0.3, 0.6, 1.0], &[0.2, 1.0, 0.8, 0.3]) * 1.5;
        for x in 0..bw {
            hgt[y * bw + x] = v;
        }
    }
    let mp = Maps {
        w: w as usize,
        h: h as usize,
        hgt,
        alb: vec![[0.0; 3]; bw * bh],
        met: vec![1.0; bw * bh],
        emit: vec![[0.0; 3]; bw * bh],
        alpha: vec![1.0; bw * bh],
    };
    mp.render(metal, Some(true))
}

/// A jeweled crest for the middle of a side (fixed-size windows): a metal
/// lozenge with a gem, `len` px along the side, transparent elsewhere.
pub fn crest(sz: Size, st: &Style, side: &str) -> RgbaImage {
    let t = sz.t();
    let len = (t as f32 * 3.2).round() as u32;
    let mut mp = Maps::new(len, t);
    let lu = len as f32 / sz.s();
    let c = cy(sz);
    let (w, h) = (mp.w, mp.h);
    let base = 0.05 * 3.0 * sz.s();
    mp.hgt.fill(base);
    let m = mask(w, h, sz, false, &|cv, p| {
        poly(
            cv,
            p,
            &[
                (1.0, c),
                (lu / 2.0 - 3.0, c - 4.2),
                (lu / 2.0, c - 5.2),
                (lu / 2.0 + 3.0, c - 4.2),
                (lu - 1.0, c),
                (lu / 2.0 + 3.0, c + 4.2),
                (lu / 2.0, c + 5.2),
                (lu / 2.0 - 3.0, c + 4.2),
            ],
        );
    });
    mp.put(sz, &m, 2.2, None, 1.0, None, 0.8, 0.6, false);
    let r = mask(w, h, sz, false, &|cv, p| ring(cv, p, lu / 2.0, c, 3.6, 3.6, 0.8));
    mp.put(sz, &r, 0.9, None, 1.0, None, 1.0, 0.3, false);
    place(&mut mp, side);
    let mut img = mp.render(&st.metal, None);
    let gs = ((t as f32) * 0.42).round().max(4.0) as u32;
    let (cxp, cyp) = (len as f32 / 2.0, c * sz.s());
    let (gx, gy) = match side {
        "Bottom" => (cxp, t as f32 - cyp),
        "Left" => (cyp, cxp),
        "Right" => (t as f32 - cyp, cxp),
        _ => (cxp, cyp),
    };
    let g = H::gem(gs, st.gem, 1.0, &st.metal, false);
    ops::over_at(&mut img, &g, (gx - gs as f32 / 2.0).round() as i64, (gy - gs as f32 / 2.0).round() as i64);
    img
}

/// A spell gem in a metal claw setting (the Mythos spell gems), size x size.
/// The spell's icon sits in the middle, so the gem is a faceted colored
/// frame around it, held by four claws. `filled` false: the empty setting
/// (no spell memorized), a dark well.
pub fn jewel(size: u32, color: C3, filled: bool, metal: &Metal) -> RgbaImage {
    let mut mp = Maps::new(size, size);
    let (bw, bh) = (mp.bw(), mp.bh());
    let sf = size as f32;
    let c = sf / 2.0;
    let (half, r, rim) = (sf * 0.47, sf * 0.15, sf * 0.085);
    // where the icon's edge falls (icon_for: 0.56 of the gem)
    let inner = sf * 0.275;
    let outer = half - rim;
    for y in 0..bh {
        for x in 0..bw {
            let i = y * bw + x;
            let (xs, ys) = ((x as f32 + 0.5) / K as f32 - c, (y as f32 + 0.5) / K as f32 - c);
            let (qx, qy) = (xs.abs() - (half - r), ys.abs() - (half - r));
            let e = -(qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - r);
            if e <= 0.0 {
                continue;
            }
            mp.alpha[i] = 1.0;
            if e < rim {
                mp.hgt[i] = (std::f32::consts::PI * e / rim).sin() * sf * 0.05 + 0.3;
                mp.met[i] = 1.0;
                continue;
            }
            let d = xs.abs().max(ys.abs());
            if filled && d > inner - 0.5 {
                // the gem frame: a bevel rising from the icon to a ridge,
                // then down to the rim; the square distance keeps each
                // side a flat facet
                let t = ((d - inner) / (outer - inner)).clamp(0.0, 1.0);
                let hh = if t < 0.6 { t / 0.6 } else { 1.0 - (t - 0.6) / 0.4 * 0.55 };
                mp.hgt[i] = hh * sf * 0.09 + 0.1;
                mp.met[i] = 0.0;
                let k = 0.7 + 0.3 * hh;
                mp.alb[i] = color.map(|v| v * k);
                mp.emit[i] = color.map(|v| v * 0.22);
            } else {
                mp.hgt[i] = 0.0;
                mp.met[i] = 0.0;
                mp.alb[i] = [14.0, 10.0, 16.0];
            }
        }
    }
    // four claws over the frame's corners
    let claw = sf * 0.065;
    let off = (inner + outer) / 2.0;
    for y in 0..bh {
        for x in 0..bw {
            let i = y * bw + x;
            let (xs, ys) = ((x as f32 + 0.5) / K as f32 - c, (y as f32 + 0.5) / K as f32 - c);
            for (dx, dy) in [(-off, -off), (off, -off), (-off, off), (off, off)] {
                let rr = (xs - dx).hypot(ys - dy) / claw;
                if rr < 1.0 {
                    let hh = (1.0 - rr * rr).sqrt() * claw * 1.4 + sf * 0.06;
                    mp.hgt[i] = mp.hgt[i].max(hh);
                    mp.met[i] = 1.0;
                    mp.emit[i] = [0.0; 3];
                    mp.alpha[i] = 1.0;
                }
            }
        }
    }
    mp.render(metal, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// EQLF_SHEET=/path.png cargo test ornate_sheet -- --ignored: every
    /// decoration and corner, thick / medium / slim.
    #[test]
    #[ignore]
    fn ornate_sheet() {
        let Ok(path) = std::env::var("EQLF_SHEET") else { return };
        let mut tile = RgbaImage::new(64, 64);
        for p in tile.pixels_mut() {
            *p = image::Rgba([110, 60, 40, 255]);
        }
        let t = Trim { metal: H::metal("steel"), gem: [220.0, 40.0, 40.0], tile };
        let mut sheet = RgbaImage::from_pixel(1400, 140 * DECOS.len() as u32, image::Rgba([58, 74, 60, 255]));
        for (i, d) in DECOS.iter().enumerate() {
            let st = Style::new(&t, d, CORNERS[i % CORNERS.len()]);
            let mut x = 10i64;
            for sz in [Size::Thick, Size::Medium, Size::Slim] {
                let c = corner_piece(sz, &st, "TopLeft");
                let e = edge_strip(sz, &st, "Top");
                let y = 10 + 140 * i as i64;
                ops::over_at(&mut sheet, &c, x, y);
                for k in 0..3 {
                    ops::over_at(&mut sheet, &e, x + c.width() as i64 + k * e.width() as i64, y);
                }
                let l = edge_strip(sz, &st, "Left");
                ops::over_at(&mut sheet, &l, x, y + c.height() as i64);
                if sz != Size::Slim {
                    let cr = crest(sz, &st, "Top");
                    ops::over_at(&mut sheet, &cr, x + c.width() as i64 + e.width() as i64, y);
                }
                x += c.width() as i64 + 3 * e.width() as i64 + 20;
            }
        }
        sheet.save(path).unwrap();
    }
}
