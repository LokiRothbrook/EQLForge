//! Ui2DAnimation index: animation name -> its frames (texture rectangles).

use crate::skin::SkinFs;
use crate::xml::{cap, mask_comments, rx};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub tex: String,
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
    /// How long the frame shows, in ms (0 when the file doesn't say).
    pub ms: u32,
}

#[derive(Clone, Debug)]
pub struct Anim {
    pub file: String,
    pub frames: Vec<Frame>,
}

pub fn parse_text(file: &str, t: &[u8], out: &mut HashMap<String, Anim>) {
    let m = mask_comments(t);
    let anim = rx(r#"<Ui2DAnimation item\s*=\s*"([^"]+)"\s*>(.*?)</Ui2DAnimation>"#);
    let frame = rx(r"<Frames>(.*?)</Frames>");
    let tex = rx(r"<Texture>\s*(.*?)\s*</Texture>");
    let loc = rx(r"<Location>\s*<X>(-?\d+)</X>\s*<Y>(-?\d+)</Y>");
    let size = rx(r"<Size>\s*<CX>(\d+)</CX>\s*<CY>(\d+)</CY>");
    let dur = rx(r"<Duration>\s*(\d+)\s*</Duration>");
    for c in anim.captures_iter(&m) {
        let name = cap(&c, 1);
        let body = c.get(2).unwrap().as_bytes();
        let mut frames = vec![];
        for f in frame.captures_iter(body) {
            let b = f.get(1).unwrap().as_bytes();
            let t = tex.captures(b).map(|c| cap(&c, 1)).unwrap_or_default();
            let (x, y) = loc
                .captures(b)
                .map(|c| (cap(&c, 1).parse::<i64>().unwrap_or(0).max(0) as u32, cap(&c, 2).parse::<i64>().unwrap_or(0).max(0) as u32))
                .unwrap_or((0, 0));
            let (w, h) = size.captures(b).map(|c| (cap(&c, 1).parse().unwrap_or(0), cap(&c, 2).parse().unwrap_or(0))).unwrap_or((0, 0));
            let ms = dur.captures(b).and_then(|c| cap(&c, 1).parse().ok()).unwrap_or(0);
            frames.push(Frame { tex: t, x, y, w, h, ms });
        }
        out.insert(name, Anim { file: file.to_string(), frames });
    }
}

pub fn parse(fs: &mut SkinFs) -> HashMap<String, Anim> {
    let mut out = HashMap::new();
    for name in fs.xml_names() {
        if let Ok(x) = fs.xml(&name) {
            let (n, t) = (x.name.clone(), x.t.clone());
            parse_text(&n, &t, &mut out);
        }
    }
    out
}
