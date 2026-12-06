//! Palette pass over every R/G/B color in the skin's XML (text colors,
//! tints), skipping the color-coded bag items. Port of `theme.apply_xml`.

use crate::build::Builder;
use crate::xml::{cap, rx, to_latin1};
use regex::Regex;

pub fn apply_palette_xml(b: &mut Builder) {
    let remap = b.remap.clone();
    if !remap.is_identity() {
        let open = rx(r#"<(\w+)\s+item\s*=\s*"([^"]+)"\s*>"#);
        let color = rx(r"(<R>\s*)(\d+)(\s*</R>\s*<G>\s*)(\d+)(\s*</G>\s*<B>\s*)(\d+)(\s*</B>)");
        let exclude = Regex::new(r"(?i)^(NN|EF)_.*(Lbl|Bag\d)").unwrap();
        let mut n = 0;
        for name in b.fs.xml_names() {
            let Ok(x) = b.fs.xml(&name) else { continue };
            let t = x.t.clone();
            let mut out: Vec<u8> = Vec::with_capacity(t.len());
            let mut pos = 0;
            let mut changed = false;
            while let Some(c) = open.captures_at(&t, pos) {
                let m = c.get(0).unwrap();
                let tag = cap(&c, 1);
                let item = cap(&c, 2);
                let close = format!("</{tag}>");
                let Some(rel) = crate::xml::find(&t[m.end()..], close.as_bytes()) else {
                    out.extend_from_slice(&t[pos..m.end()]);
                    pos = m.end();
                    continue;
                };
                let end = m.end() + rel + close.len();
                out.extend_from_slice(&t[pos..m.start()]);
                let block = &t[m.start()..end];
                if exclude.is_match(&item) {
                    out.extend_from_slice(block);
                } else {
                    let nb = color.replace_all(block, |cc: &regex::bytes::Captures| {
                        let p = |i| cap(cc, i).parse::<u32>().unwrap_or(0).min(255) as u8;
                        let old = (p(2), p(4), p(6));
                        let new = remap.remap_rgb(old, true);
                        if new != old {
                            n += 1;
                        }
                        to_latin1(&format!("{}{}{}{}{}{}{}", cap(cc, 1), new.0, cap(cc, 3), new.1, cap(cc, 5), new.2, cap(cc, 7)))
                    });
                    if nb.as_ref() != block {
                        changed = true;
                    }
                    out.extend_from_slice(&nb);
                }
                pos = end;
            }
            out.extend_from_slice(&t[pos..]);
            if changed {
                x.t = out;
                x.dirty = true;
            }
        }
        b.say(format!("palette: {n} XML colors re-themed"));
    }
    let k = super::tints::user_gauge_colors(b, false);
    if k > 0 {
        b.say(format!("{k} gauge colors set from your picks"));
    }
}
