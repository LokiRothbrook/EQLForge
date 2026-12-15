//! Comment-aware, formatting-preserving editing of EQUI XML files.
//!
//! The game's XML is Latin-1 and hand formatted; we never re-serialize it.
//! Every edit is a splice into the original bytes, so diffs against the stock
//! files stay minimal and anything we don't touch stays byte-identical.
//! (Port of `XFile` from the NeonNorrath / Mythos pipelines.)

use once_cell::sync::Lazy;
use regex::bytes::{Captures, Regex};
use std::collections::HashMap;
use std::sync::Mutex;

static CACHE: Lazy<Mutex<HashMap<String, Regex>>> = Lazy::new(|| Mutex::new(HashMap::new()));

/// Compile (and cache) a byte regex with `.` matching any byte and ASCII classes.
pub fn rx(pat: &str) -> Regex {
    let mut c = CACHE.lock().unwrap();
    if let Some(r) = c.get(pat) {
        return r.clone();
    }
    let r = Regex::new(&format!("(?s-u){pat}")).unwrap_or_else(|e| panic!("bad regex {pat}: {e}"));
    c.insert(pat.to_string(), r.clone());
    r
}

pub fn esc(s: &str) -> String {
    regex::escape(s)
}

/// Latin-1 bytes -> String (every byte is one char).
pub fn latin1(b: &[u8]) -> String {
    b.iter().map(|&c| c as char).collect()
}

/// String -> Latin-1 bytes (chars above U+00FF become '?').
pub fn to_latin1(s: &str) -> Vec<u8> {
    s.chars().map(|c| if (c as u32) < 256 { c as u8 } else { b'?' }).collect()
}

/// Replace every `<!-- ... -->` with spaces of the same length.
pub fn mask_comments(t: &[u8]) -> Vec<u8> {
    let mut out = t.to_vec();
    for m in rx(r"<!--.*?-->").find_iter(t) {
        for b in &mut out[m.start()..m.end()] {
            *b = b' ';
        }
    }
    out
}

#[derive(Clone, Debug)]
pub struct XFile {
    pub name: String,
    pub t: Vec<u8>,
    pub nl: &'static str,
    pub dirty: bool,
    /// How many times the text was changed (lets a build tell which options
    /// actually changed something).
    pub edits: u32,
}

impl XFile {
    pub fn new(name: &str, data: Vec<u8>) -> Self {
        let nl = if data.windows(2).any(|w| w == b"\r\n") { "\r\n" } else { "\n" };
        XFile { name: name.to_string(), t: data, nl, dirty: false, edits: 0 }
    }

    pub fn text(&self) -> String {
        latin1(&self.t)
    }

    pub fn contains(&self, s: &str) -> bool {
        let n = s.as_bytes();
        self.t.windows(n.len()).any(|w| w == n)
    }

    pub fn masked(&self) -> Vec<u8> {
        mask_comments(&self.t)
    }

    /// Body range (between the open and close tag) of the element `item`
    /// (optionally restricted to element type `tag`), ignoring commented copies.
    pub fn span(&self, item: &str, tag: Option<&str>) -> Option<(usize, usize)> {
        let m = self.masked();
        let tg = tag.map(esc).unwrap_or_else(|| r"\w+".into());
        let open = rx(&format!(r#"<({tg})\s+item\s*=\s*"{}"\s*>"#, esc(item)));
        let c = open.captures(&m)?;
        let name = latin1(&c[1]);
        let start = c.get(0).unwrap().end();
        let close = format!("</{name}>");
        let rel = find(&m[start..], close.as_bytes())?;
        Some((start, start + rel))
    }

    pub fn has(&self, item: &str) -> bool {
        self.span(item, None).is_some()
    }

    pub fn body(&self, item: &str) -> Option<String> {
        self.span(item, None).map(|(s, e)| latin1(&self.t[s..e]))
    }

    pub fn put_body(&mut self, item: &str, body: &str) -> bool {
        let Some((s, e)) = self.span(item, None) else { return false };
        self.splice(s, e, &to_latin1(body));
        true
    }

    pub fn splice(&mut self, s: usize, e: usize, with: &[u8]) {
        self.t.splice(s..e, with.iter().copied());
        self.touch();
    }

    /// Mark the text changed (after writing `t` directly).
    pub fn touch(&mut self) {
        self.dirty = true;
        self.edits += 1;
    }

    /// Set a simple `<tag>value</tag>` leaf inside `item` (appended if absent).
    /// Leaves inside comments are left alone (the game's files keep old
    /// settings commented out, e.g. the inventory's size limits).
    pub fn set(&mut self, item: &str, tag: &str, value: impl std::fmt::Display) -> bool {
        self.set_field(item, tag, value)
    }

    pub fn remove(&mut self, item: &str, tag: &str) {
        let Some(b) = self.body(item) else { return };
        let r = rx(&format!(r"[ \t]*<{t}>.*?</{t}>[ \t]*(\r?\n)?", t = esc(tag)));
        let bb = to_latin1(&b);
        let nb = r.replace_all(&bb, &b""[..]);
        if nb.as_ref() != bb.as_slice() {
            let s = latin1(&nb);
            self.put_body(item, &s);
        }
    }

    fn compound(&mut self, item: &str, tag: &str, a: &str, b_: &str, va: i64, vb: i64) {
        let nl = self.nl;
        let new = format!("<{tag}>{nl}\t\t\t<{a}>{va}</{a}>{nl}\t\t\t<{b_}>{vb}</{b_}>{nl}\t\t</{tag}>");
        let Some((s, e)) = self.span(item, None) else { return };
        // match on the comment-masked text so commented-out copies stay as they are
        let r = rx(&format!(r"(?s)<{t}>.*?</{t}>", t = esc(tag)));
        let m = self.masked()[s..e].to_vec();
        if let Some(f) = r.find(&m) {
            self.splice(s + f.start(), s + f.end(), new.as_bytes());
        } else {
            let body = self.body(item).unwrap_or_default();
            self.put_body(item, &format!("{}{nl}\t\t{new}{nl}\t", body.trim_end()));
        }
    }

    pub fn set_loc(&mut self, item: &str, x: i64, y: i64) {
        self.compound(item, "Location", "X", "Y", x, y)
    }

    pub fn set_size(&mut self, item: &str, w: i64, h: i64) {
        self.compound(item, "Size", "CX", "CY", w, h)
    }

    /// An item's own `<Location>` (comments skipped).
    pub fn get_loc(&self, item: &str) -> Option<(i64, i64)> {
        let (s, e) = self.span(item, None)?;
        let c = rx(r"<Location>\s*<X>\s*(-?\d+)\s*</X>\s*<Y>\s*(-?\d+)\s*</Y>").captures(&self.masked()[s..e]).map(|c| (latin1(&c[1]), latin1(&c[2])))?;
        Some((c.0.parse().ok()?, c.1.parse().ok()?))
    }

    /// An item's own `<Size>` (comments skipped).
    pub fn get_size(&self, item: &str) -> Option<(i64, i64)> {
        let (s, e) = self.span(item, None)?;
        let c = rx(r"<Size>\s*<CX>\s*(-?\d+)\s*</CX>\s*<CY>\s*(-?\d+)\s*</CY>").captures(&self.masked()[s..e]).map(|c| (latin1(&c[1]), latin1(&c[2])))?;
        Some((c.0.parse().ok()?, c.1.parse().ok()?))
    }

    #[allow(clippy::too_many_arguments)]
    pub fn anchors(
        &mut self,
        item: &str,
        top: i64,
        bottom: i64,
        left: i64,
        right: i64,
        top_to_top: bool,
        bottom_to_top: bool,
        left_to_left: bool,
        right_to_left: bool,
    ) {
        self.set(item, "AutoStretch", "true");
        self.set(item, "TopAnchorToTop", top_to_top);
        self.set(item, "BottomAnchorToTop", bottom_to_top);
        self.set(item, "LeftAnchorToLeft", left_to_left);
        self.set(item, "RightAnchorToLeft", right_to_left);
        self.set(item, "TopAnchorOffset", top);
        self.set(item, "BottomAnchorOffset", bottom);
        self.set(item, "LeftAnchorOffset", left);
        self.set(item, "RightAnchorOffset", right);
    }

    /// Insert `snippet` at the start of the line holding element `item`.
    pub fn insert_before_item(&mut self, item: &str, snippet: &str) -> bool {
        let m = self.masked();
        let r = rx(&format!(r#"<\w+\s+item\s*=\s*"{}"\s*>"#, esc(item)));
        let Some(f) = r.find(&m) else { return false };
        let ls = self.t[..f.start()].iter().rposition(|&c| c == b'\n').map(|i| i + 1).unwrap_or(0);
        self.splice(ls, ls, &to_latin1(snippet));
        true
    }

    pub fn add_piece(&mut self, screen: &str, piece: &str) {
        if let Some(b) = self.body(screen) {
            let nb = format!("{}{nl}\t\t<Pieces>{piece}</Pieces>{nl}\t", b.trim_end(), nl = self.nl);
            self.put_body(screen, &nb);
        }
    }

    /// Set a leaf (or `Parent/Leaf`) inside `item`, ignoring commented copies.
    /// A missing plain leaf is appended; a missing `Parent/Leaf` returns false.
    pub fn set_field(&mut self, item: &str, path: &str, value: impl std::fmt::Display) -> bool {
        let Some((s, e)) = self.span(item, None) else { return false };
        let masked = self.masked()[s..e].to_vec();
        let leaf_name = path.rsplit('/').next().unwrap();
        let (a, z) = if let Some((parent, tag)) = path.split_once('/') {
            let pr = rx(&format!(r"<{p}>.*?</{p}>", p = esc(parent)));
            let Some(pm) = pr.find(&masked) else { return false };
            let lr = rx(&format!(r"<{t}>[^<]*</{t}>", t = esc(tag)));
            let Some(m) = lr.find(&masked[pm.start()..pm.end()]) else { return false };
            (s + pm.start() + m.start(), s + pm.start() + m.end())
        } else {
            let lr = rx(&format!(r"<{t}>[^<]*</{t}>", t = esc(path)));
            match lr.find(&masked) {
                Some(m) => (s + m.start(), s + m.end()),
                None => {
                    let b = self.body(item).unwrap();
                    let nb = format!("{}{nl}\t\t<{path}>{value}</{path}>{nl}\t", b.trim_end(), nl = self.nl);
                    return self.put_body(item, &nb);
                }
            }
        };
        self.splice(a, z, format!("<{leaf_name}>{value}</{leaf_name}>").as_bytes());
        true
    }

    /// Read a plain leaf value inside `item` (first match, comments ignored).
    pub fn get(&self, item: &str, tag: &str) -> Option<String> {
        let (s, e) = self.span(item, None)?;
        let m = self.masked();
        let r = rx(&format!(r"<{t}>\s*([^<]*?)\s*</{t}>", t = esc(tag)));
        r.captures(&m[s..e]).map(|c| latin1(&c[1]))
    }

    /// A true/false field of `item`; anchor flags count as true when a piece doesn't say.
    pub fn flag(&self, item: &str, tag: &str) -> bool {
        self.get(item, tag).map(|v| v.eq_ignore_ascii_case("true")).unwrap_or(true)
    }

    /// A number field of `item`, or `default` when it's missing or not a number.
    pub fn int(&self, item: &str, tag: &str, default: i64) -> i64 {
        self.get(item, tag).and_then(|v| v.parse().ok()).unwrap_or(default)
    }

    /// The elements listed as `<Pieces>` of element `item`, in order, without
    /// any `Screen:` prefix.
    pub fn pieces(&self, item: &str) -> Vec<String> {
        let body = self.body(item).unwrap_or_default();
        rx(r"<Pieces>\s*([^<]*?)\s*</Pieces>")
            .captures_iter(body.as_bytes())
            .map(|c| cap(&c, 1))
            .map(|p| p.rsplit(':').next().unwrap_or("").to_string())
            .filter(|p| !p.is_empty())
            .collect()
    }

    /// Whole-file regex replace with a closure; marks dirty when anything changed.
    pub fn replace_all<F>(&mut self, pat: &str, mut f: F) -> usize
    where
        F: FnMut(&Captures) -> Option<String>,
    {
        let r = rx(pat);
        let mut n = 0;
        let out = r.replace_all(&self.t, |c: &Captures| match f(c) {
            Some(s) => {
                n += 1;
                to_latin1(&s)
            }
            None => c[0].to_vec(),
        });
        if n > 0 {
            let o = out.into_owned();
            if o != self.t {
                self.t = o;
                self.touch();
            }
        }
        n
    }
}

pub fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || hay.len() < needle.len() {
        return None;
    }
    hay.windows(needle.len()).position(|w| w == needle)
}

/// Capture group `i` as String.
pub fn cap(c: &Captures, i: usize) -> String {
    c.get(i).map(|m| latin1(m.as_bytes())).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DOC: &str = "<XML>\r\n<!-- <Label item=\"A\"><X>9</X></Label> -->\r\n\t<Label item=\"A\">\r\n\t\t<X>1</X>\r\n\t</Label>\r\n</XML>";

    #[test]
    fn span_ignores_comments() {
        let x = XFile::new("t.xml", DOC.as_bytes().to_vec());
        assert_eq!(x.get("A", "X").as_deref(), Some("1"));
    }

    #[test]
    fn set_and_append() {
        let mut x = XFile::new("t.xml", DOC.as_bytes().to_vec());
        x.set("A", "X", 5);
        x.set("A", "Y", 7);
        assert_eq!(x.get("A", "X").as_deref(), Some("5"));
        assert_eq!(x.get("A", "Y").as_deref(), Some("7"));
        assert!(x.text().contains("<!-- <Label item=\"A\"><X>9</X></Label> -->"));
        assert_eq!(x.nl, "\r\n");
    }

    #[test]
    fn latin1_roundtrip() {
        let b: Vec<u8> = (0u8..=255).collect();
        assert_eq!(to_latin1(&latin1(&b)), b);
    }
}
