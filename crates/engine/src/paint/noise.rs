//! Seamless noise and star helpers.

use crate::img::ops::Rgb;
use once_cell::sync::Lazy;
use rand::{Rng, SeedableRng};
use rustfft::{num_complex::Complex32, FftPlanner};
use std::collections::HashMap;
use std::sync::Mutex;

/// A cached noise field: (size, the bits of beta, seed).
type NoiseKey = (usize, u32, u64);
static NOISE_CACHE: Lazy<Mutex<HashMap<NoiseKey, std::sync::Arc<Vec<f32>>>>> = Lazy::new(|| Mutex::new(HashMap::new()));

/// Periodic 1/f^beta noise in 0..1 (n x n, tiles seamlessly). Cached.
pub fn periodic_noise(n: usize, beta: f32, seed: u64) -> std::sync::Arc<Vec<f32>> {
    let key = (n, beta.to_bits(), seed);
    if let Some(v) = NOISE_CACHE.lock().unwrap().get(&key) {
        return v.clone();
    }
    let v = std::sync::Arc::new(make_noise(n, beta, seed));
    NOISE_CACHE.lock().unwrap().insert(key, v.clone());
    v
}

fn fftfreq(i: usize, n: usize) -> f32 {
    let i = i as i64;
    let n2 = n as i64;
    let k = if i < (n2 + 1) / 2 { i } else { i - n2 };
    k as f32 / n as f32
}

fn make_noise(n: usize, beta: f32, seed: u64) -> Vec<f32> {
    let mut rng = rand_pcg::Pcg64::seed_from_u64(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xA5A5);
    let mut buf: Vec<Complex32> = vec![Complex32::new(0.0, 0.0); n * n];
    for y in 0..n {
        let fy = fftfreq(y, n);
        for x in 0..n {
            let fx = fftfreq(x, n);
            let f = (fx * fx + fy * fy).sqrt();
            let amp = if y == 0 && x == 0 { 0.0 } else { 1.0 / f.powf(beta) };
            let ph: f32 = rng.gen_range(0.0..std::f32::consts::TAU);
            buf[y * n + x] = Complex32::from_polar(amp, ph);
        }
    }
    let mut planner = FftPlanner::<f32>::new();
    let fft = planner.plan_fft_inverse(n);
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
    let re: Vec<f32> = buf.iter().map(|c| c.re).collect();
    let (mn, mx) = re.iter().fold((f32::MAX, f32::MIN), |(a, b), &v| (a.min(v), b.max(v)));
    re.iter().map(|v| (v - mn) / (mx - mn).max(1e-12)).collect()
}

/// Soft gaussian star, wrapping around the edges (seamless tile).
pub fn splat(img: &mut [[f32; 3]], n: usize, x: f32, y: f32, sigma: f32, rgb: Rgb, peak: f32) {
    let r = (sigma * 4.0).max(2.0) as i64;
    for dy in -r..=r {
        for dx in -r..=r {
            let g = (-((dy * dy + dx * dx) as f32) / (2.0 * sigma * sigma)).exp() * peak;
            let yy = (y as i64 + dy).rem_euclid(n as i64) as usize;
            let xx = (x as i64 + dx).rem_euclid(n as i64) as usize;
            let p = &mut img[yy * n + xx];
            p[0] += g * rgb.0 as f32;
            p[1] += g * rgb.1 as f32;
            p[2] += g * rgb.2 as f32;
        }
    }
}

pub fn glint(img: &mut [[f32; 3]], n: usize, x: f32, y: f32, length: i64, rgb: Rgb, peak: f32) {
    for d in 1..=length {
        let f = peak * (1.0 - d as f32 / (length + 1) as f32).powi(2);
        for (dx, dy) in [(d, 0), (-d, 0), (0, d), (0, -d)] {
            let yy = (y as i64 + dy).rem_euclid(n as i64) as usize;
            let xx = (x as i64 + dx).rem_euclid(n as i64) as usize;
            let p = &mut img[yy * n + xx];
            p[0] += rgb.0 as f32 * f;
            p[1] += rgb.1 as f32 * f;
            p[2] += rgb.2 as f32 * f;
        }
    }
}
