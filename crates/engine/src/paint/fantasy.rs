//! Fantasy window textures from Heraldry / Reliquary / Mythos (art.py),
//! one per material. Every color is an input, so one texture covers what
//! used to be several class versions (veined stone = Shadow Knight red,
//! Necromancer green, Magician orange...). Seamless tiles from height maps
//! lit like the originals.

use crate::img::canvas::Canvas;
use crate::img::ops::Rgb;
use rand::{Rng, SeedableRng};
use rustfft::{num_complex::Complex32, FftPlanner};
use std::f32::consts::{PI, TAU};

/// Colors a texture is painted with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TexColors {
    pub base: Rgb,
    pub dark: Rgb,
    /// Veins, lines, moss, sheen, paint, highlights... (per texture)
    pub detail: Rgb,
    /// Second paint color (painted hide only).
    pub detail2: Rgb,
    /// How strongly the detail shows (0..2, 1 = original).
    pub detail_amount: f32,
}

pub struct Texture {
    pub id: &'static str,
    pub label: &'static str,
    pub desc: &'static str,
    /// What the detail color is called in the app.
    pub detail_name: &'static str,
    pub has_detail2: bool,
    /// Detail defaults to a lighter shade of the surface (not the accent).
    pub detail_is_lighter: bool,
    /// Natural material: starts in its own colors, and when following your
    /// colors the surface stays natural (blue fur or purple bark looks fake)
    /// while the details follow, held to colors that suit them.
    pub natural: bool,
    /// The original class colors (thumbnails, and the Fantasy presets).
    pub original: TexColors,
}

const fn tc(base: Rgb, dark: Rgb, detail: Rgb) -> TexColors {
    TexColors { base, dark, detail, detail2: (150, 54, 30), detail_amount: 1.0 }
}

pub const TEXTURES: [Texture; 10] = [
    Texture {
        id: "leather",
        label: "Worn leather",
        desc: "Pebbled leather with creases and scuffs",
        detail_name: "Scuffs",
        has_detail2: false,
        natural: false,
        detail_is_lighter: true,
        original: tc((72, 40, 28), (26, 13, 9), (110, 66, 44)),
    },
    Texture {
        id: "marble",
        label: "Veined marble",
        desc: "Polished marble with metal veins",
        detail_name: "Veins",
        has_detail2: false,
        natural: false,
        detail_is_lighter: false,
        original: tc((46, 50, 64), (18, 20, 28), (214, 176, 92)),
    },
    Texture {
        id: "plate",
        label: "Hammered plate",
        desc: "Riveted armor plates, with optional rust",
        detail_name: "Rust / cloth",
        has_detail2: false,
        natural: false,
        detail_is_lighter: false,
        original: TexColors { base: (62, 68, 80), dark: (22, 25, 32), detail: (120, 54, 24), detail2: (0, 0, 0), detail_amount: 0.0 },
    },
    Texture {
        id: "stone",
        label: "Cracked stone",
        desc: "Dark stone with glowing cracks",
        detail_name: "Glowing cracks",
        has_detail2: false,
        natural: false,
        detail_is_lighter: false,
        original: tc((26, 22, 26), (6, 5, 7), (220, 24, 30)),
    },
    Texture {
        id: "bark",
        label: "Mossy bark",
        desc: "Furrowed bark with moss in the grooves",
        detail_name: "Moss",
        has_detail2: false,
        natural: true,
        detail_is_lighter: false,
        original: tc((58, 44, 30), (18, 13, 8), (70, 104, 40)),
    },
    Texture {
        id: "wood",
        label: "Lacquered wood",
        desc: "Glossy planks",
        detail_name: "Highlights",
        has_detail2: false,
        natural: false,
        detail_is_lighter: true,
        original: tc((84, 26, 20), (26, 8, 6), (130, 50, 34)),
    },
    Texture {
        id: "damask",
        label: "Damask cloth",
        desc: "Woven cloth with a lily pattern",
        detail_name: "Pattern",
        has_detail2: false,
        natural: false,
        detail_is_lighter: false,
        original: tc((74, 18, 34), (26, 5, 12), (150, 60, 84)),
    },
    Texture {
        id: "hide",
        label: "Painted hide",
        desc: "Hide with worn tribal paint",
        detail_name: "Paint",
        has_detail2: true,
        natural: true,
        detail_is_lighter: false,
        original: TexColors { base: (86, 62, 40), dark: (32, 22, 14), detail: (40, 150, 150), detail2: (150, 54, 30), detail_amount: 1.0 },
    },
    Texture {
        id: "starchart",
        label: "Star chart",
        desc: "Night sky with arcane circles and constellations",
        detail_name: "Lines",
        has_detail2: false,
        natural: false,
        detail_is_lighter: false,
        original: tc((16, 24, 56), (4, 6, 18), (150, 190, 255)),
    },
    Texture {
        id: "fur",
        label: "Striped fur",
        desc: "Flowing fur with soft stripes",
        detail_name: "Light fur",
        has_detail2: false,
        natural: true,
        detail_is_lighter: true,
        original: tc((76, 52, 30), (22, 14, 8), (140, 104, 62)),
    },
];

pub fn texture(id: &str) -> Option<&'static Texture> {
    TEXTURES.iter().find(|t| t.id == id)
}

// ------------------------------------------------------------- fields

type F = Vec<f32>;

fn fftfreq(i: usize, n: usize) -> f32 {
    let k = if i < n.div_ceil(2) { i as i64 } else { i as i64 - n as i64 };
    k as f32 / n as f32
}

fn fft2(buf: &mut [Complex32], n: usize, inverse: bool) {
    let mut planner = FftPlanner::<f32>::new();
    let fft = if inverse { planner.plan_fft_inverse(n) } else { planner.plan_fft_forward(n) };
    for row in buf.chunks_mut(n) {
        fft.process(row);
    }
    let mut col = vec![Complex32::new(0.0, 0.0); n];
    for x in 0..n {
        for y in 0..n {
            col[y] = buf[y * n + x];
        }
        fft.process(&mut col);
        for y in 0..n {
            buf[y * n + x] = col[y];
        }
    }
}

fn norm(v: &mut [f32]) {
    let (mn, mx) = v.iter().fold((f32::MAX, f32::MIN), |(a, b), &x| (a.min(x), b.max(x)));
    let d = (mx - mn).max(1e-9);
    v.iter_mut().for_each(|x| *x = (*x - mn) / d);
}

/// Random-phase field with amplitude amp(f) (seamless, 0..1).
fn field(n: usize, seed: u64, aniso: (f32, f32), amp: impl Fn(f32) -> f32) -> F {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed.wrapping_mul(0x2545F4914F6CDD1D) ^ 0x9E37);
    let mut buf = vec![Complex32::new(0.0, 0.0); n * n];
    for y in 0..n {
        let fy = fftfreq(y, n) * aniso.1;
        for x in 0..n {
            let fx = fftfreq(x, n) * aniso.0;
            let f = (fx * fx + fy * fy).sqrt();
            let a = if x == 0 && y == 0 { 0.0 } else { amp(f) };
            let ph: f32 = rng.gen_range(0.0..TAU);
            buf[y * n + x] = Complex32::from_polar(a, ph);
        }
    }
    fft2(&mut buf, n, true);
    let mut out: F = buf.iter().map(|c| c.re).collect();
    norm(&mut out);
    out
}

/// Fractal noise (beta 1 = rough .. 2.5 = soft blobs).
fn noise(n: usize, beta: f32, seed: u64, aniso: (f32, f32)) -> F {
    field(n, seed, aniso, |f| f.powf(-beta))
}

/// Noise made of features about `size` px across.
fn band(n: usize, size: f32, seed: u64, width: f32, aniso: (f32, f32)) -> F {
    field(n, seed, aniso, |f| (-((f * size).ln()).powi(2) / (2.0 * width * width)).exp())
}

fn ridged(v: &F) -> F {
    v.iter().map(|x| 1.0 - (2.0 * x - 1.0).abs()).collect()
}

fn sm(e0: f32, e1: f32, x: f32) -> f32 {
    let t = ((x - e0) / (e1 - e0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Gaussian blur that wraps (seamless).
fn blur_wrap(a: &F, n: usize, sigma: f32) -> F {
    let mut buf: Vec<Complex32> = a.iter().map(|&v| Complex32::new(v, 0.0)).collect();
    fft2(&mut buf, n, false);
    for y in 0..n {
        let fy = fftfreq(y, n);
        for x in 0..n {
            let fx = fftfreq(x, n);
            let g = (-2.0 * (PI * sigma).powi(2) * (fx * fx + fy * fy)).exp();
            buf[y * n + x] *= g;
        }
    }
    fft2(&mut buf, n, true);
    let k = (n * n) as f32;
    buf.iter().map(|c| c.re / k).collect()
}

/// Sample a (wrapping) at x+dx, y+dy, bilinear.
fn warp(a: &F, n: usize, dx: &F, dy: &F, kx: f32, ky: f32) -> F {
    let mut out = vec![0f32; n * n];
    for y in 0..n {
        for x in 0..n {
            let i = y * n + x;
            let fxp = x as f32 + dx[i] * kx;
            let fyp = y as f32 + dy[i] * ky;
            let (x0, y0) = (fxp.floor(), fyp.floor());
            let (tx, ty) = (fxp - x0, fyp - y0);
            let wrapi = |v: f32| (v as i64).rem_euclid(n as i64) as usize;
            let (x0i, y0i) = (wrapi(x0), wrapi(y0));
            let (x1i, y1i) = ((x0i + 1) % n, (y0i + 1) % n);
            out[i] = a[y0i * n + x0i] * (1.0 - tx) * (1.0 - ty)
                + a[y0i * n + x1i] * tx * (1.0 - ty)
                + a[y1i * n + x0i] * (1.0 - tx) * ty
                + a[y1i * n + x1i] * tx * ty;
        }
    }
    out
}

/// Soft dome (amp > 0) or dent (amp < 0), wrapping.
fn splat(h: &mut F, n: usize, x: f32, y: f32, r: f32, amp: f32, power: f32) {
    let rr = (r * 2.2) as i64 + 1;
    for dy in -rr..=rr {
        for dx in -rr..=rr {
            let d = ((dx * dx + dy * dy) as f32).sqrt() / r;
            let g = amp * (1.0 - d * d).max(0.0).powf(power);
            if g == 0.0 {
                continue;
            }
            let yy = (y as i64 + dy).rem_euclid(n as i64) as usize;
            let xx = (x as i64 + dx).rem_euclid(n as i64) as usize;
            h[yy * n + xx] += g;
        }
    }
}

/// Lambert + specular from a height map (diff is 1.0 on flat ground).
fn shade(h: &F, n: usize, strength: f32) -> (F, F) {
    let l = {
        let v = [-0.55f32, -0.68, 0.72];
        let m = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        [v[0] / m, v[1] / m, v[2] / m]
    };
    let hv = {
        let v = [l[0], l[1], l[2] + 1.0];
        let m = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        [v[0] / m, v[1] / m, v[2] / m]
    };
    let mut diff = vec![0f32; n * n];
    let mut spec = vec![0f32; n * n];
    for y in 0..n {
        for x in 0..n {
            let gx = (h[y * n + (x + 1) % n] - h[y * n + (x + n - 1) % n]) * 0.5 * strength;
            let gy = (h[((y + 1) % n) * n + x] - h[((y + n - 1) % n) * n + x]) * 0.5 * strength;
            let inv = 1.0 / (gx * gx + gy * gy + 1.0).sqrt();
            let (nx, ny, nz) = (-gx * inv, -gy * inv, inv);
            diff[y * n + x] = (nx * l[0] + ny * l[1] + nz * l[2]).max(0.0) / l[2];
            spec[y * n + x] = (nx * hv[0] + ny * hv[1] + nz * hv[2]).clamp(0.0, 1.0);
        }
    }
    (diff, spec)
}

type C3 = [f32; 3];

fn c3(c: Rgb) -> C3 {
    [c.0 as f32, c.1 as f32, c.2 as f32]
}

fn mixc(a: C3, b: C3, t: f32) -> C3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn scale(c: C3, f: f32) -> C3 {
    [(c[0] * f).clamp(0.0, 255.0), (c[1] * f).clamp(0.0, 255.0), (c[2] * f).clamp(0.0, 255.0)]
}

fn add(c: C3, v: f32) -> C3 {
    [c[0] + v, c[1] + v, c[2] + v]
}

/// Grayscale coverage drawn with a canvas at supersample `k` (black = 0).
fn draw_gray(n: usize, k: u32, f: impl FnOnce(&mut Canvas, f32)) -> F {
    let mut c = Canvas::new(n as u32 * k, n as u32 * k, 1);
    let w = c.width() as f32;
    c.rect([0.0, 0.0, w - 1.0, w - 1.0], Some([0, 0, 0, 255]), None, 1.0);
    f(&mut c, k as f32);
    let big = c.to_rgba();
    let small = image::imageops::resize(&big, n as u32, n as u32, image::imageops::FilterType::Lanczos3);
    small.pixels().map(|p| p[0] as f32 / 255.0).collect()
}

fn g(v: u8) -> [u8; 4] {
    [v, v, v, 255]
}

// ------------------------------------------------------------ materials

fn leather(n: usize, p: &TexColors, seed: u64) -> Vec<C3> {
    let big = noise(n, 2.3, seed, (1.0, 1.0));
    let pebble = band(n, 7.0, seed + 1, 0.45, (1.0, 1.0));
    let fine = band(n, 2.6, seed + 2, 0.45, (1.0, 1.0));
    let cr1 = ridged(&band(n, 44.0, seed + 3, 0.6, (1.0, 1.0)));
    let cr2 = ridged(&band(n, 28.0, seed + 4, 0.6, (1.0, 1.7)));
    let scuff = noise(n, 1.9, seed + 5, (1.0, 1.0));
    let hgt: F = (0..n * n).map(|i| 0.45 * pebble[i] + 0.12 * fine[i] - 0.45 * cr1[i].powi(6) - 0.30 * cr2[i].powi(6)).collect();
    let (diff, spec) = shade(&hgt, n, 5.0);
    (0..n * n)
        .map(|i| {
            let mut a = mixc(c3(p.dark), c3(p.base), sm(0.15, 0.85, big[i]));
            a = mixc(a, c3(p.detail), sm(0.62, 0.92, scuff[i]) * 0.45 * p.detail_amount);
            a = scale(a, 1.0 - 0.30 * cr1[i].powi(8));
            add(scale(a, 0.62 + 0.38 * diff[i]), 26.0 * spec[i].powi(14))
        })
        .collect()
}

fn marble(n: usize, p: &TexColors, seed: u64) -> Vec<C3> {
    let cloud = noise(n, 2.1, seed, (1.0, 1.0));
    let turb = noise(n, 1.7, seed + 1, (1.0, 1.0));
    let t2 = noise(n, 1.9, seed + 2, (1.0, 1.0));
    let fine = band(n, 5.0, seed + 3, 0.55, (1.0, 1.0));
    let v1: F = (0..n * n).map(|i| 1.0 - (2.0 * ((5.0 * cloud[i] + 1.6 * turb[i]) % 1.0) - 1.0).abs()).collect();
    let v2: F = (0..n * n).map(|i| 1.0 - (2.0 * ((5.0 * t2[i] + 0.9 * turb[i]) % 1.0) - 1.0).abs()).collect();
    let vein: F = v1.iter().map(|&v| sm(0.968, 0.997, v) * 0.85 * p.detail_amount.min(1.2)).collect();
    let hgt: F = (0..n * n).map(|i| -0.4 * vein[i] + fine[i] * 0.06).collect();
    let (diff, spec) = shade(&hgt, n, 4.0);
    let gold = c3(p.detail);
    (0..n * n)
        .map(|i| {
            let mut a = mixc(c3(p.dark), c3(p.base), sm(0.1, 0.9, cloud[i] * 0.6 + turb[i] * 0.4));
            a = mixc(a, scale(c3(p.base), 1.45), sm(0.86, 0.99, v2[i]) * 0.35);
            let halo = sm(0.88, 0.99, v1[i]) * 0.25 * p.detail_amount;
            let mut rgb = scale(a, 0.85 + 0.15 * diff[i]);
            let gv = scale(gold, 0.75 + 0.5 * spec[i].powi(8));
            rgb = mixc(rgb, gv, vein[i]);
            rgb = [rgb[0] + gold[0] * halo * 0.25, rgb[1] + gold[1] * halo * 0.25, rgb[2] + gold[2] * halo * 0.25];
            add(rgb, 40.0 * spec[i].powi(30))
        })
        .collect()
}

fn plate(n: usize, p: &TexColors, seed: u64) -> Vec<C3> {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let brushed = band(n, 3.0, seed + 1, 0.6, (14.0, 1.0));
    let tone = noise(n, 2.2, seed + 2, (1.0, 1.0));
    let mut hgt: F = brushed.iter().map(|b| 0.08 * b).collect();
    let k = (n as f32 / 1024.0).powi(2);
    for _ in 0..(900.0 * k) as usize {
        let (x, y, r, a) = (rng.gen_range(0.0..n as f32), rng.gen_range(0.0..n as f32), rng.gen_range(8.0..22.0), -rng.gen_range(0.04..0.12));
        splat(&mut hgt, n, x, y, r, a, 2.0);
    }
    let (ph, pw) = (n / 4, n / 4);
    let plate_tone: Vec<f32> = (0..16).map(|_| rng.gen_range(-0.12..0.12)).collect();
    let mut bevel = vec![0f32; n * n];
    let mut pt = vec![0f32; n * n];
    for y in 0..n {
        let row = y / ph;
        for x in 0..n {
            let xo = (x + (row % 2) * (pw / 2)) % pw;
            let yo = y % ph;
            let edge = xo.min(pw - 1 - xo).min(yo.min(ph - 1 - yo)) as f32;
            let bv = (edge / 6.0).clamp(0.0, 1.0);
            bevel[y * n + x] = bv;
            hgt[y * n + x] += 0.9 * bv.powf(0.7);
            pt[y * n + x] = plate_tone[(row % 4) * 4 + ((x + (row % 2) * (pw / 2)) / pw) % 4];
        }
    }
    for r in 0..4 {
        for c in 0..4 {
            let x0 = c as f32 * pw as f32 - (r % 2) as f32 * (pw / 2) as f32;
            let y0 = r as f32 * ph as f32;
            let mut t = 10;
            while t < pw {
                splat(&mut hgt, n, x0 + t as f32, y0 + 12.0, 3.5, 0.55, 1.2);
                splat(&mut hgt, n, x0 + t as f32, y0 + ph as f32 - 12.0, 3.5, 0.55, 1.2);
                t += 28;
            }
        }
    }
    let (diff, mut spec) = shade(&hgt, n, 9.0);
    let rustn = noise(n, 1.8, seed + 7, (1.0, 1.0));
    let rust3 = band(n, 3.0, seed + 8, 0.55, (1.0, 1.0));
    let rust4 = band(n, 4.0, seed + 9, 0.55, (1.0, 1.0));
    (0..n * n)
        .map(|i| {
            let mut a = mixc(c3(p.dark), c3(p.base), 0.55 + 0.45 * tone[i]);
            a = scale(a, 1.0 + pt[i]);
            if p.detail_amount > 0.0 {
                let mut rust = sm(0.52, 0.80, rustn[i]) * (0.6 + 0.4 * rust3[i]);
                rust = (rust + sm(0.5, 1.0, 1.0 - bevel[i]) * 0.5).clamp(0.0, 1.0) * p.detail_amount.min(1.5);
                let rc = mixc(scale(c3(p.detail), 0.55), c3(p.detail), rust4[i]);
                a = mixc(a, rc, (rust * 0.85).min(1.0));
                spec[i] *= 1.0 - (rust * 0.8).min(1.0);
            }
            let grime = sm(0.4, 1.0, 1.0 - bevel[i]);
            let rgb = scale(a, (0.55 + 0.45 * diff[i]) * (1.0 - 0.35 * grime));
            add(rgb, 70.0 * spec[i].powi(18) * (0.5 + 0.5 * brushed[i]))
        })
        .collect()
}

fn stone(n: usize, p: &TexColors, seed: u64) -> Vec<C3> {
    let base = noise(n, 2.0, seed, (1.0, 1.0));
    let grain = band(n, 9.0, seed + 1, 0.5, (1.0, 1.0));
    let fine = band(n, 2.5, seed + 2, 0.5, (1.0, 1.0));
    let c1 = ridged(&band(n, 150.0, seed + 3, 0.65, (1.0, 1.0)));
    let c2 = ridged(&band(n, 60.0, seed + 4, 0.6, (1.0, 1.0)));
    let c2m = noise(n, 2.0, seed + 5, (1.0, 1.0));
    let speckn = band(n, 2.2, seed + 6, 0.55, (1.0, 1.0));
    let pulsen = noise(n, 2.2, seed + 7, (1.0, 1.0));
    let crack: F = c1.iter().map(|&v| sm(0.972, 0.997, v)).collect();
    let crack2: F = (0..n * n).map(|i| sm(0.978, 0.998, c2[i]) * sm(0.5, 0.75, c2m[i])).collect();
    let hgt: F = (0..n * n).map(|i| 0.35 * base[i] + 0.18 * grain[i] + 0.05 * fine[i] - 0.5 * crack[i] - 0.3 * crack2[i]).collect();
    let (diff, spec) = shade(&hgt, n, 6.0);
    let lines: F = (0..n * n).map(|i| (crack[i] + crack2[i] * 0.7).clamp(0.0, 1.0)).collect();
    let mut halo = blur_wrap(&lines, n, 3.5);
    let hm = halo.iter().cloned().fold(1e-6f32, f32::max);
    halo.iter_mut().for_each(|v| *v /= hm);
    let vein = c3(p.detail);
    let amt = p.detail_amount;
    (0..n * n)
        .map(|i| {
            let mut a = mixc(c3(p.dark), c3(p.base), sm(0.1, 0.9, base[i] * 0.7 + grain[i] * 0.3));
            a = scale(a, 1.0 + sm(0.82, 0.95, speckn[i]) * 0.35);
            let rgb = add(scale(a, 0.6 + 0.4 * diff[i]), 22.0 * spec[i].powi(20));
            let pulse = (0.15 + 0.55 * sm(0.35, 0.85, pulsen[i])) * amt;
            let core = lines[i].powf(1.5);
            let k1 = 1.0 - (0.7 * core * pulse).min(1.0);
            let k2 = (0.75 * core + 0.30 * halo[i]) * pulse;
            [rgb[0] * k1 + vein[0] * k2, rgb[1] * k1 + vein[1] * k2, rgb[2] * k1 + vein[2] * k2]
        })
        .collect()
}

fn bark(n: usize, p: &TexColors, seed: u64) -> Vec<C3> {
    let f1 = band(n, 46.0, seed, 0.55, (1.0, 7.0));
    let f2 = band(n, 16.0, seed + 1, 0.55, (1.0, 5.0));
    let wob: F = noise(n, 2.2, seed + 2, (1.0, 1.0)).iter().map(|v| (v - 0.5) * 60.0).collect();
    let zero = vec![0f32; n * n];
    let f1 = warp(&f1, n, &wob, &zero, 1.0, 0.0);
    let f2 = warp(&f2, n, &wob, &zero, 0.7, 0.0);
    let furrow: F = ridged(&f1).iter().map(|v| v * v).collect();
    let fine = band(n, 3.0, seed + 3, 0.55, (1.0, 1.0));
    let hgt: F = (0..n * n).map(|i| 0.7 * furrow[i] + 0.25 * f2[i] + 0.06 * fine[i]).collect();
    let (diff, _) = shade(&hgt, n, 7.0);
    let mossn = noise(n, 2.0, seed + 4, (1.0, 1.0));
    let fuzz = band(n, 2.2, seed + 5, 0.55, (1.0, 1.0));
    (0..n * n)
        .map(|i| {
            let mut a = mixc(c3(p.dark), c3(p.base), (0.2 + 0.9 * furrow[i]).clamp(0.0, 1.0));
            let moss = sm(0.55, 0.78, mossn[i]) * (1.0 - sm(0.0, 0.6, furrow[i]));
            let mc = mixc(scale(c3(p.detail), 0.5), c3(p.detail), fuzz[i]);
            a = mixc(a, mc, (moss * 0.5 * p.detail_amount).min(1.0));
            scale(a, 0.5 + 0.5 * diff[i])
        })
        .collect()
}

fn wood(n: usize, p: &TexColors, seed: u64) -> Vec<C3> {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let ph = n / 16;
    let grain = band(n, 6.0, seed + 1, 0.6, (20.0, 1.0));
    let turb: F = noise(n, 2.2, seed + 2, (4.0, 1.0)).iter().map(|v| (v - 0.5) * 40.0).collect();
    let roff: Vec<f32> = (0..16).map(|_| rng.gen_range(0.0..1.0)).collect();
    let tone: Vec<f32> = (0..16).map(|_| rng.gen_range(0.82..1.12)).collect();
    let joint: Vec<i64> = (0..16).map(|_| rng.gen_range(0..n as i64)).collect();
    let sheenn = noise(n, 2.4, seed + 3, (1.0, 1.0));
    let mut rings = vec![0f32; n * n];
    let mut seam = vec![0f32; n * n];
    for y in 0..n {
        let plank = (y / ph).min(15);
        let yo = (y % ph) as f32;
        for x in 0..n {
            let i = y * n + x;
            let rv = ((y as f32 + turb[i]) / 9.0 + roff[plank]).rem_euclid(1.0);
            rings[i] = 1.0 - (2.0 * rv - 1.0).abs();
            let mut s = (-(yo / 1.2).powi(2)).exp() + (-((yo - ph as f32 + 1.0) / 1.2).powi(2)).exp();
            let dx = ((x as i64 - joint[plank] + n as i64 / 2).rem_euclid(n as i64) - n as i64 / 2) as f32;
            s += (-(dx / 1.2).powi(2)).exp();
            seam[i] = s.clamp(0.0, 1.0);
        }
    }
    let hgt: F = (0..n * n).map(|i| 0.15 * grain[i] + 0.1 * rings[i] - 0.9 * seam[i]).collect();
    let (diff, spec) = shade(&hgt, n, 4.0);
    (0..n * n)
        .map(|i| {
            let plank = ((i / n) / ph).min(15);
            let mut a = mixc(c3(p.dark), c3(p.base), (0.45 + 0.4 * grain[i] + 0.25 * rings[i].powi(3)).clamp(0.0, 1.0));
            a = scale(a, tone[plank]);
            a = mixc(a, c3(p.detail), sm(0.75, 1.0, rings[i]) * 0.25 * p.detail_amount);
            let rgb = scale(a, (0.65 + 0.35 * diff[i]) * (1.0 - 0.6 * seam[i]));
            let sh = sm(0.55, 0.95, sheenn[i]).powi(2) * p.detail_amount;
            let d = c3(p.detail);
            [
                rgb[0] + d[0] * 0.35 * sh + 50.0 * spec[i].powi(40),
                rgb[1] + d[1] * 0.35 * sh + 50.0 * spec[i].powi(40),
                rgb[2] + d[2] * 0.35 * sh + 50.0 * spec[i].powi(40),
            ]
        })
        .collect()
}

fn damask_motif(s: usize) -> F {
    let k = 2.0;
    let big = draw_gray(s, 2, |c, _| {
        let ss = s as f32 * k;
        let w = (ss * 0.012).max(2.0).floor();
        for (cx, cy) in [(0.0, 0.0), (ss, 0.0), (0.0, ss), (ss, ss)] {
            c.ellipse([cx - ss * 0.56, cy - ss * 0.56, cx + ss * 0.56, cy + ss * 0.56], None, Some(g(150)), w);
        }
        let cc = ss / 2.0;
        let mut petal = |ang: f32, l: f32, wd: f32| {
            let pts: Vec<(f32, f32, f32)> = (0..24)
                .map(|j| {
                    let t = j as f32 / 23.0;
                    (t, l * t, wd * (PI * t).sin().max(0.0).powf(0.8))
                })
                .collect();
            let mut poly: Vec<(f32, f32)> = pts.iter().map(|(_, r, w_)| (cc + r * ang.cos() - w_ * ang.sin(), cc + r * ang.sin() + w_ * ang.cos())).collect();
            poly.extend(pts.iter().rev().map(|(_, r, w_)| (cc + r * ang.cos() + w_ * ang.sin(), cc + r * ang.sin() - w_ * ang.cos())));
            c.polygon(&poly, Some(g(230)), None, 1.0);
        };
        petal(-PI / 2.0, ss * 0.30, ss * 0.075);
        petal(-PI / 2.0 - 0.75, ss * 0.24, ss * 0.06);
        petal(-PI / 2.0 + 0.75, ss * 0.24, ss * 0.06);
        petal(PI / 2.0, ss * 0.16, ss * 0.05);
        c.ellipse([cc - ss * 0.05, cc - ss * 0.05, cc + ss * 0.05, cc + ss * 0.05], Some(g(255)), None, 1.0);
        for sx in [-1.0f32, 1.0] {
            let (a0, a1) = if sx < 0.0 { (200.0, 340.0) } else { (-20.0, 160.0) };
            c.arc([cc + sx * ss * 0.10 - ss * 0.12, cc + ss * 0.02, cc + sx * ss * 0.10 + ss * 0.12, cc + ss * 0.26], a0, a1, g(200), w * 2.0);
        }
        for (x, y) in [(cc, 0.0), (cc, ss), (0.0, cc), (ss, cc)] {
            let r = ss * 0.035;
            c.polygon(&[(x, y - r), (x + r, y), (x, y + r), (x - r, y)], Some(g(210)), None, 1.0);
        }
    });
    // soften like the original's blur
    blur_wrap(&big, s, 0.8)
}

fn damask(n: usize, p: &TexColors, seed: u64) -> Vec<C3> {
    let s = n / 8;
    let tile = damask_motif(s);
    let crush = noise(n, 2.0, seed, (1.0, 1.0));
    let fine = band(n, 2.0, seed + 1, 0.55, (1.0, 1.0));
    let mut motif = vec![0f32; n * n];
    let mut weave = vec![0f32; n * n];
    for y in 0..n {
        for x in 0..n {
            motif[y * n + x] = tile[(y % s) * s + x % s];
            weave[y * n + x] = ((TAU * x as f32 / 4.0).sin() * (TAU * y as f32 / 4.0).sin()) * 0.5 + 0.5;
        }
    }
    let hgt: F = (0..n * n).map(|i| 0.6 * motif[i] + 0.05 * weave[i] + 0.04 * fine[i]).collect();
    let (diff, spec) = shade(&hgt, n, 3.0);
    (0..n * n)
        .map(|i| {
            let mut a = mixc(c3(p.dark), c3(p.base), (0.35 + 0.65 * crush[i]).clamp(0.0, 1.0));
            a = scale(a, 0.92 + 0.08 * weave[i]);
            a = mixc(a, c3(p.detail), (motif[i] * (0.14 + 0.12 * crush[i]) * p.detail_amount * 1.6).min(1.0));
            add(scale(a, 0.75 + 0.25 * diff[i]), 30.0 * spec[i].powi(16) * motif[i])
        })
        .collect()
}

fn hide(n: usize, p: &TexColors, seed: u64) -> Vec<C3> {
    let light = scale(c3(p.base), 1.3);
    let lp = TexColors { detail: (light[0] as u8, light[1] as u8, light[2] as u8), detail_amount: 1.0, ..*p };
    let mut rgb = leather(n, &lp, seed);
    let spots = band(n, 30.0, seed + 9, 0.55, (1.0, 1.0));
    for (i, c) in rgb.iter_mut().enumerate() {
        *c = scale(*c, 1.0 - sm(0.7, 0.85, spots[i]) * 0.25);
    }
    // painted bands: zigzags, dots and lines (red channel = paint 2, green = paint)
    let draw_paint = |which: usize| {
        draw_gray(n, 2, |c, k| {
            for b in 0..4usize {
                if b % 2 != which {
                    continue;
                }
                let y0 = (b * n / 4 + n / 8) as f32 * k;
                let (amp, per) = (18.0 * k, 48.0 * k);
                let nn = n as f32 * k;
                let mut pts = vec![];
                let mut x = 0.0;
                while x <= nn + per {
                    let seg = (x / per).floor() as i64;
                    let t = (x % per) / per;
                    let yv = if seg % 2 == 0 { y0 - amp * (t * 2.0 - 1.0) } else { y0 + amp * (1.0 - t * 2.0) };
                    pts.push((x, yv));
                    x += per / 2.0;
                }
                c.line(&pts, g(255), 6.0 * k, false);
                let mut dx = per / 2.0;
                while dx < nn {
                    for yy in [y0 - 36.0 * k, y0 + 36.0 * k] {
                        c.ellipse([dx - 5.0 * k, yy - 5.0 * k, dx + 5.0 * k, yy + 5.0 * k], Some(g(255)), None, 1.0);
                    }
                    dx += per;
                }
                c.line(&[(0.0, y0 - 52.0 * k), (nn, y0 - 52.0 * k)], g(255), 3.0 * k, false);
                c.line(&[(0.0, y0 + 52.0 * k), (nn, y0 + 52.0 * k)], g(255), 3.0 * k, false);
            }
        })
    };
    let paint2 = draw_paint(0);
    let paint1 = draw_paint(1);
    let wearn = noise(n, 1.6, seed + 10, (1.0, 1.0));
    let wear3 = band(n, 3.0, seed + 11, 0.55, (1.0, 1.0));
    for (i, c) in rgb.iter_mut().enumerate() {
        let wear = sm(0.25, 0.65, wearn[i]) * (0.6 + 0.4 * wear3[i]);
        for (pm, col) in [(paint2[i], c3(p.detail2)), (paint1[i], c3(p.detail))] {
            let a = (pm * wear * 0.75 * p.detail_amount).min(1.0);
            let paint = [col[0] * (c[0] / 120.0 + 0.3), col[1] * (c[1] / 120.0 + 0.3), col[2] * (c[2] / 120.0 + 0.3)];
            *c = mixc(*c, paint, a);
        }
    }
    rgb
}

fn starchart(n: usize, p: &TexColors, seed: u64) -> Vec<C3> {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed);
    let neb = noise(n, 2.1, seed, (1.0, 1.0));
    let neb2 = noise(n, 1.8, seed + 1, (1.0, 1.0));
    let b3 = band(n, 3.0, seed + 2, 0.55, (1.0, 1.0));
    let line = c3(p.detail);
    let mut rgb: Vec<C3> = (0..n * n)
        .map(|i| {
            let a = mixc(c3(p.dark), c3(p.base), sm(0.1, 0.95, neb[i]));
            let t = sm(0.6, 0.95, neb2[i]) * 0.10;
            scale([a[0] + line[0] * t, a[1] + line[1] * t, a[2] + line[2] * t], 0.92 + 0.08 * b3[i])
        })
        .collect();
    let circles: Vec<(f32, f32, f32, Vec<u8>)> = (0..3)
        .map(|_| (rng.gen_range(0.0..n as f32), rng.gen_range(0.0..n as f32), rng.gen_range(130.0..210.0), (0..24).map(|_| rng.gen_range(0..6u8)).collect()))
        .collect();
    let cons: Vec<Vec<(f32, f32)>> = (0..9)
        .map(|_| {
            let (cx, cy) = (rng.gen_range(0.0..n as f32), rng.gen_range(0.0..n as f32));
            let m = rng.gen_range(4..7);
            (0..m).map(|_| (cx + rng.gen_range(-90.0..90.0), cy + rng.gen_range(-70.0..70.0))).collect()
        })
        .collect();
    let lines = draw_gray(n, 2, |c, k| {
        let nn = n as f32;
        for (cx, cy, r, glyphs) in &circles {
            for ox in [-nn, 0.0, nn] {
                for oy in [-nn, 0.0, nn] {
                    let (x, y) = ((cx + ox) * k, (cy + oy) * k);
                    let rr = r * k;
                    for (rad, wd) in [(rr, 2.0), (rr * 0.86, 1.0), (rr * 0.5, 1.0)] {
                        c.ellipse([x - rad, y - rad, x + rad, y + rad], None, Some(g(110)), wd * k);
                    }
                    for (j, kind) in glyphs.iter().enumerate() {
                        let a = j as f32 * PI / 12.0;
                        let rm = rr * 0.93;
                        let (gx, gy) = (x + rm * a.cos(), y + rm * a.sin());
                        let gg = 4.0 * k;
                        match kind {
                            0 => c.line(&[(gx - gg, gy), (gx + gg, gy)], g(150), k, false),
                            1 => c.ellipse([gx - gg * 0.6, gy - gg * 0.6, gx + gg * 0.6, gy + gg * 0.6], None, Some(g(150)), k),
                            2 => c.polygon(&[(gx, gy - gg), (gx + gg, gy + gg), (gx - gg, gy + gg)], None, Some(g(150)), 1.0),
                            3 => {
                                c.line(&[(gx - gg, gy - gg), (gx + gg, gy + gg)], g(150), k, false);
                                c.line(&[(gx - gg, gy + gg), (gx + gg, gy - gg)], g(150), k, false);
                            }
                            _ => c.line(&[(gx, gy - gg), (gx, gy + gg)], g(150), k, false),
                        }
                    }
                    let pts: Vec<(f32, f32)> = (0..5)
                        .map(|q| {
                            let a = -PI / 2.0 + q as f32 * (4.0 * PI / 5.0) * 1.0;
                            (x + rr * 0.5 * a.cos(), y + rr * 0.5 * a.sin())
                        })
                        .collect();
                    for q in 0..5 {
                        c.line(&[pts[q], pts[(q + 1) % 5]], g(90), k, false);
                    }
                }
            }
        }
        for ps in &cons {
            for ox in [-nn, 0.0, nn] {
                for oy in [-nn, 0.0, nn] {
                    let q: Vec<(f32, f32)> = ps.iter().map(|(x, y)| ((x + ox) * k, (y + oy) * k)).collect();
                    c.line(&q, g(70), k, false);
                }
            }
        }
    });
    let amt = p.detail_amount;
    for (i, c) in rgb.iter_mut().enumerate() {
        let t = lines[i] * 0.42 * amt;
        *c = [c[0] + line[0] * t, c[1] + line[1] * t, c[2] + line[2] * t];
    }
    let mut stars = vec![0f32; n * n];
    let k = (n as f32 / 1024.0).powi(2);
    for _ in 0..(900.0 * k) as usize {
        let (x, y, r, a) = (rng.gen_range(0.0..n as f32), rng.gen_range(0.0..n as f32), rng.gen_range(0.8..1.6), rng.gen_range(0.2..0.7));
        splat(&mut stars, n, x, y, r, a, 1.5);
    }
    for _ in 0..((40.0 * k) as usize).max(2) {
        let (x, y) = (rng.gen_range(0.0..n as f32), rng.gen_range(0.0..n as f32));
        splat(&mut stars, n, x, y, 2.2, 1.0, 1.5);
        splat(&mut stars, n, x, y, 7.0, 0.12, 2.0);
    }
    for (i, c) in rgb.iter_mut().enumerate() {
        let s = stars[i].clamp(0.0, 1.2);
        *c = [c[0] + 220.0 * s, c[1] + 230.0 * s, c[2] + 255.0 * s];
    }
    rgb
}

fn fur(n: usize, p: &TexColors, seed: u64) -> Vec<C3> {
    let fx: F = noise(n, 2.4, seed, (1.0, 1.0)).iter().map(|v| (v - 0.5) * 90.0).collect();
    let fy: F = noise(n, 2.4, seed + 1, (1.0, 1.0)).iter().map(|v| (v - 0.5) * 30.0).collect();
    let s1 = warp(&band(n, 4.0, seed + 2, 0.5, (1.0, 9.0)), n, &fx, &fy, 1.0, 1.0);
    let s2 = warp(&band(n, 12.0, seed + 3, 0.5, (1.0, 6.0)), n, &fx, &fy, 0.8, 1.0);
    let zero = vec![0f32; n * n];
    let stripes = warp(&band(n, 120.0, seed + 4, 0.5, (3.0, 1.0)), n, &fx, &zero, 1.0, 0.0);
    let hgt: F = (0..n * n).map(|i| 0.7 * s1[i] + 0.4 * s2[i]).collect();
    let (diff, spec) = shade(&hgt, n, 6.0);
    (0..n * n)
        .map(|i| {
            let hair = (0.6 * s1[i] + 0.5 * s2[i] - 0.05).clamp(0.0, 1.0);
            let mut a = mixc(c3(p.dark), c3(p.base), sm(0.2, 0.8, hair));
            a = mixc(a, c3(p.detail), sm(0.75, 1.0, hair) * 0.6 * p.detail_amount);
            a = scale(a, 1.0 - 0.45 * sm(0.58, 0.72, stripes[i]));
            add(scale(a, 0.55 + 0.45 * diff[i]), 18.0 * spec[i].powi(10))
        })
        .collect()
}

/// Paint texture `id` as an n x n RGB field.
pub fn paint(id: &str, colors: &TexColors, n: usize, seed: u64) -> Vec<C3> {
    match id {
        "leather" => leather(n, colors, seed),
        "marble" => marble(n, colors, seed),
        "plate" => plate(n, colors, seed),
        "stone" => stone(n, colors, seed),
        "bark" => bark(n, colors, seed),
        "wood" => wood(n, colors, seed),
        "damask" => damask(n, colors, seed),
        "hide" => hide(n, colors, seed),
        "starchart" => starchart(n, colors, seed),
        _ => fur(n, colors, seed),
    }
}

/// Window background variants at a readable brightness (main / mid / dark):
/// white text stays easy to read. `brightness` scales on top.
pub fn background(rgb: &[C3], n: usize, variant: u8, brightness: f32) -> image::RgbaImage {
    let target = [46.0, 38.0, 28.0][variant as usize];
    let mean =
        rgb.iter().map(|c| 0.2126 * c[0].clamp(0.0, 255.0) + 0.7152 * c[1].clamp(0.0, 255.0) + 0.0722 * c[2].clamp(0.0, 255.0)).sum::<f32>() / rgb.len() as f32;
    let f = (target / mean.max(1.0)).clamp(0.45, 1.8) * brightness;
    image::RgbaImage::from_fn(n as u32, n as u32, |x, y| {
        let c = rgb[y as usize * n + x as usize];
        let u = |v: f32| (v * f + 0.5).clamp(0.0, 255.0) as u8;
        image::Rgba([u(c[0]), u(c[1]), u(c[2]), 255])
    })
}

/// Texture colors that follow a palette: the surface from the main color
/// (kept dark enough for text), details from the accent (or a lighter
/// shade of the surface for leather, wood and fur).
/// The classes whose Heraldry / Mythos theme used this texture: the color
/// sets that look best on it.
pub fn best_sets(tex_id: &str) -> Vec<&'static str> {
    const ALL: [&str; 16] = [
        "warrior",
        "cleric",
        "paladin",
        "ranger",
        "shadowknight",
        "druid",
        "monk",
        "bard",
        "rogue",
        "shaman",
        "necromancer",
        "wizard",
        "magician",
        "enchanter",
        "beastlord",
        "berserker",
    ];
    ALL.into_iter().filter(|c| crate::recipe::class_texture(&format!("fantasy-{c}")) == Some(tex_id)).collect()
}

/// `c` with its hue held inside `hues` (degrees, None = any) and its
/// saturation and brightness held inside the given ranges.
fn tame(c: Rgb, hues: Option<(f32, f32)>, sat: (f32, f32), val: (f32, f32)) -> Rgb {
    use crate::color::{hsv, rgb_from_hsv};
    let (mut h, s, v) = hsv(c.0 as f32 / 255.0, c.1 as f32 / 255.0, c.2 as f32 / 255.0);
    if let Some((lo, hi)) = hues {
        if h < lo || h > hi {
            // the nearer edge, going around the color wheel
            let d = |a: f32, b: f32| ((a - b).rem_euclid(360.0)).min((b - a).rem_euclid(360.0));
            h = if d(h, lo) <= d(h, hi) { lo } else { hi };
        }
    }
    // grays have no hue to keep: give them a little of the range's middle
    let s = if s < 0.05 && hues.is_some() { sat.0 } else { s.clamp(sat.0, sat.1) };
    let (r, g, b) = rgb_from_hsv(h, s, v.clamp(val.0, val.1));
    ((r * 255.0).round() as u8, (g * 255.0).round() as u8, (b * 255.0).round() as u8)
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    (m(a.0, b.0), m(a.1, b.1), m(a.2, b.2))
}

fn lum(c: Rgb) -> f32 {
    0.2126 * c.0 as f32 + 0.7152 * c.1 as f32 + 0.0722 * c.2 as f32
}

/// `c` scaled to the given luminance (0..255).
fn fit(c: Rgb, target: f32) -> Rgb {
    let k = target / lum(c).max(1.0);
    let f = |v: u8| (v as f32 * k).clamp(0.0, 255.0) as u8;
    (f(c.0), f(c.1), f(c.2))
}

/// The texture's own colors.
pub fn natural_colors(tex: &Texture) -> TexColors {
    tex.original
}

/// Colors that follow a palette, with each texture's own rules: most take
/// the main color for the surface and the accent for details; natural ones
/// keep their surface and get details held to colors that suit them (moss
/// stays a moss color, paint stays earthy, light fur stays fur).
pub fn colors_from_palette(tex: &Texture, main: Rgb, accent: Rgb) -> TexColors {
    let o = tex.original;
    match tex.id {
        "bark" => TexColors { detail: tame(accent, Some((70.0, 145.0)), (0.3, 0.62), (0.28, 0.45)), ..o },
        "hide" => TexColors { detail: tame(accent, None, (0.0, 0.7), (0.4, 0.62)), ..o },
        "fur" => TexColors { detail: mix(o.detail, fit(tame(accent, None, (0.0, 0.5), (0.0, 1.0)), lum(o.detail)), 0.3), ..o },
        _ => TexColors {
            base: fit(main, 52.0),
            dark: fit(main, 16.0),
            detail: if tex.detail_is_lighter { fit(main, 88.0) } else { accent },
            detail2: fit(accent, 70.0),
            detail_amount: if tex.id == "plate" { 0.0 } else { 1.0 },
        },
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn bright_accent_moss_stays_moss() {
        let bark = super::texture("bark").unwrap();
        let c = super::colors_from_palette(bark, (168, 85, 255), (255, 70, 214));
        let (h, s, v) = crate::color::hsv(c.detail.0 as f32 / 255.0, c.detail.1 as f32 / 255.0, c.detail.2 as f32 / 255.0);
        assert!((69.0..=146.0).contains(&h) && s <= 0.63 && v <= 0.46, "moss {:?}", c.detail);
        assert_eq!(c.base, bark.original.base);
        assert_eq!(super::best_sets("bark"), vec!["druid"]);
    }

    #[test]
    fn damask_petals_drawn() {
        let m = super::damask_motif(128);
        // the center column above the middle holds the big upward petal
        let up: f32 = (20..60).map(|y| m[y * 128 + 64]).sum::<f32>() / 40.0;
        assert!(up > 0.5, "petal coverage {up}");
    }
}
