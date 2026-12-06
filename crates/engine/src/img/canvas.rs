//! Supersampled vector drawing (replaces PIL ImageDraw at k x scale + BOX
//! downsample). Coordinates follow PIL conventions: rectangles are inclusive
//! pixel boxes, line/polygon points are pixel indices.

use super::ops::{self, Rgb};
use image::{GrayImage, RgbaImage};
use tiny_skia::{FillRule, LineCap, LineJoin, Paint, Path, PathBuilder, Pixmap, Stroke, Transform};

pub struct Canvas {
    pub pm: Pixmap,
    pub k: u32,
}

const KAPPA: f32 = 0.552_284_8;

pub fn rrect_path(x0: f32, y0: f32, x1: f32, y1: f32, r: f32) -> Option<Path> {
    let r = r.min((x1 - x0) / 2.0).min((y1 - y0) / 2.0).max(0.0);
    let mut pb = PathBuilder::new();
    if r <= 0.0 {
        pb.push_rect(tiny_skia::Rect::from_ltrb(x0, y0, x1, y1)?);
        return pb.finish();
    }
    let c = r * KAPPA;
    pb.move_to(x0 + r, y0);
    pb.line_to(x1 - r, y0);
    pb.cubic_to(x1 - r + c, y0, x1, y0 + r - c, x1, y0 + r);
    pb.line_to(x1, y1 - r);
    pb.cubic_to(x1, y1 - r + c, x1 - r + c, y1, x1 - r, y1);
    pb.line_to(x0 + r, y1);
    pb.cubic_to(x0 + r - c, y1, x0, y1 - r + c, x0, y1 - r);
    pb.line_to(x0, y0 + r);
    pb.cubic_to(x0, y0 + r - c, x0 + r - c, y0, x0 + r, y0);
    pb.close();
    pb.finish()
}

fn paint(c: [u8; 4]) -> Paint<'static> {
    let mut p = Paint::default();
    p.set_color_rgba8(c[0], c[1], c[2], c[3]);
    p.anti_alias = true;
    p
}

impl Canvas {
    /// Canvas for a final image of w x h at supersampling factor k.
    pub fn new(w: u32, h: u32, k: u32) -> Self {
        Canvas { pm: Pixmap::new((w * k).max(1), (h * k).max(1)).unwrap(), k }
    }

    pub fn width(&self) -> u32 {
        self.pm.width()
    }

    pub fn height(&self) -> u32 {
        self.pm.height()
    }

    /// Rounded rectangle on the inclusive pixel box [x0,y0,x1,y1]; the outline
    /// is drawn inside the box, `width` pixels wide (PIL semantics).
    #[allow(clippy::too_many_arguments)]
    pub fn rrect(&mut self, b: [f32; 4], r: f32, fill: Option<[u8; 4]>, outline: Option<[u8; 4]>, width: f32) {
        let (x0, y0, x1, y1) = (b[0], b[1], b[2] + 1.0, b[3] + 1.0);
        if let Some(f) = fill {
            if let Some(p) = rrect_path(x0, y0, x1, y1, r) {
                self.pm.fill_path(&p, &paint(f), FillRule::Winding, Transform::identity(), None);
            }
        }
        if let Some(o) = outline {
            let w = width.max(1.0);
            let mut pb = PathBuilder::new();
            push_rrect(&mut pb, x0, y0, x1, y1, r);
            if x1 - x0 > 2.0 * w && y1 - y0 > 2.0 * w {
                push_rrect(&mut pb, x0 + w, y0 + w, x1 - w, y1 - w, (r - w).max(0.0));
            }
            if let Some(p) = pb.finish() {
                self.pm.fill_path(&p, &paint(o), FillRule::EvenOdd, Transform::identity(), None);
            }
        }
    }

    pub fn rect(&mut self, b: [f32; 4], fill: Option<[u8; 4]>, outline: Option<[u8; 4]>, width: f32) {
        self.rrect(b, 0.0, fill, outline, width)
    }

    pub fn ellipse(&mut self, b: [f32; 4], fill: Option<[u8; 4]>, outline: Option<[u8; 4]>, width: f32) {
        let (x0, y0, x1, y1) = (b[0], b[1], b[2] + 1.0, b[3] + 1.0);
        let oval = |x0: f32, y0: f32, x1: f32, y1: f32| {
            tiny_skia::Rect::from_ltrb(x0, y0, x1, y1).and_then(|r| PathBuilder::from_oval(r))
        };
        if let Some(f) = fill {
            if let Some(p) = oval(x0, y0, x1, y1) {
                self.pm.fill_path(&p, &paint(f), FillRule::Winding, Transform::identity(), None);
            }
        }
        if let Some(o) = outline {
            let w = width.max(1.0);
            let mut pb = PathBuilder::new();
            if let Some(r) = tiny_skia::Rect::from_ltrb(x0, y0, x1, y1) {
                pb.push_oval(r);
            }
            if let Some(r) = tiny_skia::Rect::from_ltrb(x0 + w, y0 + w, x1 - w, y1 - w) {
                pb.push_oval(r);
            }
            if let Some(p) = pb.finish() {
                self.pm.fill_path(&p, &paint(o), FillRule::EvenOdd, Transform::identity(), None);
            }
        }
    }

    /// Poly-line through pixel-index points.
    pub fn line(&mut self, pts: &[(f32, f32)], color: [u8; 4], width: f32, round: bool) {
        if pts.len() < 2 {
            return;
        }
        let mut pb = PathBuilder::new();
        pb.move_to(pts[0].0 + 0.5, pts[0].1 + 0.5);
        for p in &pts[1..] {
            pb.line_to(p.0 + 0.5, p.1 + 0.5);
        }
        let Some(path) = pb.finish() else { return };
        let st = Stroke {
            width: width.max(1.0),
            line_cap: if round { LineCap::Round } else { LineCap::Butt },
            line_join: if round { LineJoin::Round } else { LineJoin::Miter },
            ..Default::default()
        };
        self.pm.stroke_path(&path, &paint(color), &st, Transform::identity(), None);
    }

    pub fn polygon(&mut self, pts: &[(f32, f32)], fill: Option<[u8; 4]>, outline: Option<[u8; 4]>, width: f32) {
        if pts.len() < 3 {
            return;
        }
        let mut pb = PathBuilder::new();
        pb.move_to(pts[0].0 + 0.5, pts[0].1 + 0.5);
        for p in &pts[1..] {
            pb.line_to(p.0 + 0.5, p.1 + 0.5);
        }
        pb.close();
        let Some(path) = pb.finish() else { return };
        if let Some(f) = fill {
            self.pm.fill_path(&path, &paint(f), FillRule::Winding, Transform::identity(), None);
        }
        if let Some(o) = outline {
            let st = Stroke { width: width.max(1.0), line_join: LineJoin::Round, ..Default::default() };
            self.pm.stroke_path(&path, &paint(o), &st, Transform::identity(), None);
        }
    }

    /// PIL `arc`: bbox inclusive, angles in degrees, 0 = 3 o'clock, clockwise.
    pub fn arc(&mut self, b: [f32; 4], start: f32, end: f32, color: [u8; 4], width: f32) {
        let (cx, cy) = ((b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0);
        let (rx, ry) = ((b[2] - b[0]) / 2.0, (b[3] - b[1]) / 2.0);
        let n = 48;
        let pts: Vec<(f32, f32)> = (0..=n)
            .map(|i| {
                let a = (start + (end - start) * i as f32 / n as f32).to_radians();
                (cx + rx * a.cos(), cy + ry * a.sin())
            })
            .collect();
        self.line(&pts, color, width, true);
    }

    pub fn fill_path(&mut self, path: &Path, color: [u8; 4]) {
        self.pm.fill_path(path, &paint(color), FillRule::Winding, Transform::identity(), None);
    }

    /// Straight-alpha copy of the full-resolution canvas.
    pub fn to_rgba(&self) -> RgbaImage {
        let (w, h) = (self.pm.width(), self.pm.height());
        let mut img = RgbaImage::new(w, h);
        for (i, p) in self.pm.pixels().iter().enumerate() {
            let c = p.demultiply();
            img.as_mut()[i * 4..i * 4 + 4].copy_from_slice(&[c.red(), c.green(), c.blue(), c.alpha()]);
        }
        img
    }

    pub fn alpha(&self) -> GrayImage {
        let (w, h) = (self.pm.width(), self.pm.height());
        GrayImage::from_fn(w, h, |x, y| image::Luma([self.pm.pixels()[(y * w + x) as usize].alpha()]))
    }

    /// Replace the canvas content with a straight-alpha image of the same size.
    pub fn set_rgba(&mut self, img: &RgbaImage) {
        let w = self.pm.width();
        let px = self.pm.pixels_mut();
        for (x, y, p) in img.enumerate_pixels() {
            px[(y * w + x) as usize] =
                tiny_skia::ColorU8::from_rgba(p[0], p[1], p[2], p[3]).premultiply();
        }
    }

    /// Alpha-composite a straight-alpha image over the canvas.
    pub fn composite(&mut self, img: &RgbaImage) {
        let mut cur = self.to_rgba();
        ops::over(&mut cur, img);
        self.set_rgba(&cur);
    }

    /// Downsample to the final size (BOX filter, premultiplied).
    pub fn finish(&self) -> RgbaImage {
        let (w, h) = (self.pm.width() as usize, self.pm.height() as usize);
        let mut pm = Vec::with_capacity(w * h * 4);
        for p in self.pm.pixels() {
            pm.extend_from_slice(&[
                p.red() as f32 / 255.0,
                p.green() as f32 / 255.0,
                p.blue() as f32 / 255.0,
                p.alpha() as f32 / 255.0,
            ]);
        }
        ops::box_down_premul(&pm, w, h, self.k as usize)
    }
}

fn push_rrect(pb: &mut PathBuilder, x0: f32, y0: f32, x1: f32, y1: f32, r: f32) {
    let r = r.min((x1 - x0) / 2.0).min((y1 - y0) / 2.0).max(0.0);
    let c = r * KAPPA;
    pb.move_to(x0 + r, y0);
    pb.line_to(x1 - r, y0);
    if r > 0.0 {
        pb.cubic_to(x1 - r + c, y0, x1, y0 + r - c, x1, y0 + r);
    }
    pb.line_to(x1, y1 - r);
    if r > 0.0 {
        pb.cubic_to(x1, y1 - r + c, x1 - r + c, y1, x1 - r, y1);
    }
    pb.line_to(x0 + r, y1);
    if r > 0.0 {
        pb.cubic_to(x0 + r - c, y1, x0, y1 - r + c, x0, y1 - r);
    }
    pb.line_to(x0, y0 + r);
    if r > 0.0 {
        pb.cubic_to(x0, y0 + r - c, x0 + r - c, y0, x0 + r, y0);
    }
    pb.close();
}

/// Mask (coverage) of a rounded rectangle at canvas resolution.
pub fn rrect_mask(w: u32, h: u32, b: [f32; 4], r: f32) -> GrayImage {
    let mut c = Canvas::new(w, h, 1);
    c.rrect(b, r, Some([255, 255, 255, 255]), None, 1.0);
    c.alpha()
}

pub fn rrect_ring_mask(w: u32, h: u32, b: [f32; 4], r: f32, width: f32) -> GrayImage {
    let mut c = Canvas::new(w, h, 1);
    c.rrect(b, r, None, Some([255, 255, 255, 255]), width);
    c.alpha()
}

pub fn col(c: Rgb) -> [u8; 4] {
    [c.0, c.1, c.2, 255]
}

pub fn cola(c: Rgb, a: u8) -> [u8; 4] {
    [c.0, c.1, c.2, a]
}
