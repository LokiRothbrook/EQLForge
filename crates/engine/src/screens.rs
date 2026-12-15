//! Draws a window straight from a build's UI files, the way the game lays it
//! out: sizes and anchors from the XML, the window's draw template, gauges,
//! labels, buttons, item slots and art. Where the game fills in live data
//! (name, level, health) a sample character's values are shown. The preview
//! panel uses this, so layout options show as they are built instead of
//! through a separate drawing of each window.

use crate::build::Builder;
use crate::img::ops::{self, Rgb};
use crate::preview::{at, dim, piece, stretch, text, text_width, window_built};
use crate::xml::{find, latin1, mask_comments, rx};
use image::RgbaImage;
use std::collections::{HashMap, HashSet};

type Rect = (i64, i64, i64, i64);

/// Every element of one XML file by item name: (element type, body).
struct Doc(HashMap<String, (String, String)>);

impl Doc {
    fn load(b: &mut Builder, file: &str) -> Doc {
        let mut out = HashMap::new();
        if let Ok(x) = b.fs.xml(file) {
            let m = mask_comments(&x.t);
            let open = rx(r#"<(\w+)\s+item\s*=\s*"([^"]+)"\s*>"#);
            let mut pos = 0;
            while let Some(c) = open.captures_at(&m, pos) {
                let g = c.get(0).unwrap();
                let kind = latin1(&c[1]);
                let Some(rel) = find(&m[g.end()..], format!("</{kind}>").as_bytes()) else { break };
                out.entry(latin1(&c[2])).or_insert((kind, latin1(&m[g.end()..g.end() + rel])));
                pos = g.end() + rel;
            }
        }
        Doc(out)
    }
}

/// The first `<tag>value</tag>` holding plain text.
fn leaf(body: &str, tag: &str) -> Option<String> {
    let (o, c) = (format!("<{tag}>"), format!("</{tag}>"));
    let mut from = 0;
    while let Some(i) = body[from..].find(&o) {
        let s = from + i + o.len();
        let e = s + body[s..].find(&c)?;
        if !body[s..e].contains('<') {
            return Some(body[s..e].trim().to_string());
        }
        from = s;
    }
    None
}

/// The inside of the first `<tag>...</tag>` block.
fn block<'a>(body: &'a str, tag: &str) -> Option<&'a str> {
    let (o, c) = (format!("<{tag}>"), format!("</{tag}>"));
    let s = body.find(&o)? + o.len();
    Some(&body[s..s + body[s..].find(&c)?])
}

fn blocks<'a>(body: &'a str, tag: &str) -> Vec<&'a str> {
    let (o, c) = (format!("<{tag}>"), format!("</{tag}>"));
    let mut out = vec![];
    let mut from = 0;
    while let Some(i) = body[from..].find(&o) {
        let s = from + i + o.len();
        let Some(e) = body[s..].find(&c) else { break };
        out.push(&body[s..s + e]);
        from = s + e;
    }
    out
}

/// `body` without its `<tag>` blocks (a screen's right-click menus carry
/// their own Text and Pieces).
fn strip(body: &str, tag: &str) -> String {
    let mut s = body.to_string();
    let (o, c) = (format!("<{tag}>"), format!("</{tag}>"));
    while let Some(i) = s.find(&o) {
        let Some(e) = s[i..].find(&c) else { break };
        s.replace_range(i..i + e + c.len(), "");
    }
    s
}

fn flag(body: &str, tag: &str, default: bool) -> bool {
    leaf(body, tag).map(|v| v.eq_ignore_ascii_case("true")).unwrap_or(default)
}

fn int(body: &str, tag: &str, default: i64) -> i64 {
    leaf(body, tag)
        .and_then(|v| {
            let n: String = v.chars().enumerate().take_while(|(i, c)| c.is_ascii_digit() || (*i == 0 && *c == '-')).map(|(_, c)| c).collect();
            n.parse().ok()
        })
        .unwrap_or(default)
}

fn pair(body: &str, tag: &str, a: &str, b: &str) -> Option<(i64, i64)> {
    let k = block(body, tag)?;
    Some((int(k, a, 0), int(k, b, 0)))
}

fn color(body: &str, tag: &str) -> Option<Rgb> {
    let k = block(body, tag)?;
    let c = |t: &str| int(k, t, 255).clamp(0, 255) as u8;
    Some((c("R"), c("G"), c("B")))
}

/// `<tag>` leaves listing other elements, without any `Type:` prefix.
fn list(body: &str, tag: &str) -> Vec<String> {
    let (o, c) = (format!("<{tag}>"), format!("</{tag}>"));
    let mut out = vec![];
    let mut from = 0;
    while let Some(i) = body[from..].find(&o) {
        let s = from + i + o.len();
        let Some(e) = body[s..].find(&c) else { break };
        let v = body[s..s + e].trim();
        let v = v.rsplit(':').next().unwrap_or("").trim();
        if !v.is_empty() {
            out.push(v.to_string());
        }
        from = s + e;
    }
    out
}

/// Pixel size for the game's font numbers.
fn font_px(f: i64) -> f32 {
    match f {
        0 | 1 => 10.0,
        2 => 11.0,
        3 => 12.0,
        4 => 13.0,
        5 => 15.0,
        6 => 18.0,
        _ => 11.0,
    }
}

fn tinted(img: &RgbaImage, c: Rgb) -> RgbaImage {
    let mut r = img.clone();
    for p in r.pixels_mut() {
        p[0] = (p[0] as u32 * c.0 as u32 / 255) as u8;
        p[1] = (p[1] as u32 * c.1 as u32 / 255) as u8;
        p[2] = (p[2] as u32 * c.2 as u32 / 255) as u8;
    }
    r
}

const GROUP: [&str; 6] = ["Xaelin", "Brannoc", "Elowen", "Grimtusk", "Ysolde", "Kerrin"];
const TARGET: &str = "a restless griffin";
pub const PET: &str = "Gobaner";
/// The pet window's command buttons, two rows of four.
pub const PET_BUTTONS: [&str; 8] = ["Attack", "QAttack", "Hold", "GHold", "Back", "Sit", "Taunt", "Leave"];
/// Labels the game fills in by name rather than by data type.
const NAMED: [(&str, &str); 2] = [("PetCellName", PET), ("PetCellPct", "80%")];

/// What the game shows in a label of data type `eq`: `Some(text)`, `Some("")`
/// for data that's usually empty (stances, aggro), `None` when unknown (the
/// label's own text is shown).
fn label_sample(eq: i64, class: &str) -> Option<String> {
    let s = match eq {
        1 | 68 => GROUP[0],
        2 | 1051 | 1003 => "60",
        3 | 1050 | 1002 => class,
        4 => "Innoruuk",
        5..=11 => ["185", "210", "162", "175", "140", "248", "120"][(eq - 5) as usize],
        12..=16 | 136 => "150",
        17 | 338 => "8450",
        18 | 339 => "9200",
        19 => "92",
        21 => "85",
        22 => "1420",
        23 => "1250",
        24 => "143",
        25 => "215",
        26 => "37",
        27 => "62",
        29 => "47",
        70 => "8450/9200",
        120 => "90",
        124 | 340 => "4210",
        125 | 341 => "6380",
        126 | 342 => "3320",
        127 | 343 => "3900",
        128 => "4210/6380",
        129 => "3320/3900",
        134 => "Spear of Disease",
        1000 => "Warrior",
        1001 => "62",
        1007 => "80",
        1008 => "Lightning Bolt",
        1009 | 1013 => "66",
        1020 => "Greater Faydark",
        1021 => "-1250",
        1022 => "320",
        1023 => "4",
        1024 => "9:42 PM",
        1025 => "6:00 AM",
        1401..=1411 => return Some(format!("{}", (gauge_fill(eq - 400) * 100.0).round())),
        // the stats panel's rows
        71 => "12",
        211 => "40%",
        212 => "48",
        213 => "62",
        214 => "104",
        215 => "10",
        217 => "8",
        218 => "25",
        224 => "30",
        225 => "120",
        226 => "150",
        238..=244 => ["185", "210", "175", "162", "140", "248", "120"][(eq - 238) as usize],
        245..=250 => ["60", "75", "90", "80", "70", "55"][(eq - 245) as usize],
        401 => "40",
        402 => "95",
        403 => "120",
        416 => "25",
        137 | 304 | 306 | 308 | 1015 | 1017 | 1026 | 1027 | 1301..=1311 => "",
        _ => return None,
    };
    Some(s.to_string())
}

fn gauge_fill(eq: i64) -> f32 {
    match eq {
        1 => 0.92,
        2 => 0.66,
        3 => 0.85,
        4 => 0.37,
        5 => 0.62,
        6 => 0.47,
        7 => 0.45,
        16 | 1301..=1311 => 0.8,
        25 | 303 | 304 => 0.0,
        27 => 0.9,
        183 => 0.5,
        184 => 0.3,
        185 => 0.6,
        186 => 0.8,
        187 => 0.35,
        188 => 0.66,
        1001..=1011 => [0.92, 0.64, 0.38, 1.0, 0.81, 0.55][(eq as usize - 1001) % 6],
        1101..=1111 => [0.66, 0.9, 0.5, 0.75, 0.3, 0.85][(eq as usize - 1101) % 6],
        1201..=1211 => [0.85, 0.7, 0.95, 0.6, 0.8, 0.9][(eq as usize - 1201) % 6],
        _ => 0.7,
    }
}

/// The name a gauge of data type `eq` shows (player, target, pet, group).
fn gauge_name(eq: i64) -> Option<&'static str> {
    match eq {
        1 | 27 => Some(GROUP[0]),
        6 => Some(TARGET),
        16 | 1301..=1311 => Some(PET),
        1001..=1011 => Some(GROUP[1 + (eq as usize - 1001) % 5]),
        _ => None,
    }
}

struct Ctx {
    doc: Doc,
    tpl: Doc,
    hidden: HashSet<String>,
    pages: HashMap<String, String>,
    class: String,
    /// The sample character has a pet out (the player window shows none).
    pet: bool,
    /// Bars drawn so far: (gauge, box).
    seen: std::cell::RefCell<Vec<(String, Rect)>>,
}

impl Ctx {
    fn find(&self, name: &str) -> Option<(String, String)> {
        self.doc.0.get(name).or_else(|| self.tpl.0.get(name)).cloned()
    }

    /// Where an element goes inside its parent's box.
    fn rect(&self, kind: &str, body: &str, p: Rect) -> Rect {
        place(kind, body, p)
    }
}

/// Where an element goes inside its parent's box (anchor flags the XML leaves
/// out count as true, the way the game reads them).
fn place(kind: &str, body: &str, p: Rect) -> Rect {
    let (pw, ph) = (p.2 - p.0, p.3 - p.1);
    let auto = flag(body, "AutoStretch", false);
    let hor = auto || flag(body, "AutoStretchHorizontal", false);
    let ver = auto || flag(body, "AutoStretchVertical", false);
    let loc = pair(body, "Location", "X", "Y").unwrap_or((0, 0));
    // an animation without a size shows at its own size; one sized 0 x 0 is hidden
    let size = pair(body, "Size", "CX", "CY").unwrap_or(if kind == "StaticAnimation" { (1, 1) } else { (0, 0) });
    let side = |off: &str, to: &str, full: i64| {
        let o = int(body, off, 0);
        if flag(body, to, true) {
            o
        } else {
            full - o
        }
    };
    let (x0, x1) =
        if hor { (side("LeftAnchorOffset", "LeftAnchorToLeft", pw), side("RightAnchorOffset", "RightAnchorToLeft", pw)) } else { (loc.0, loc.0 + size.0) };
    let (y0, y1) =
        if ver { (side("TopAnchorOffset", "TopAnchorToTop", ph), side("BottomAnchorOffset", "BottomAnchorToTop", ph)) } else { (loc.1, loc.1 + size.1) };
    (p.0 + x0, p.1 + y0, p.0 + x1, p.1 + y1)
}

impl Ctx {
    fn children(&self, b: &mut Builder, body: &str, dst: &mut RgbaImage, client: Rect) {
        for p in list(body, "Pieces") {
            if let Some((k, cb)) = self.find(&p) {
                let r = self.rect(&k, &cb, client);
                self.element(b, &p, dst, r);
            }
        }
    }

    fn element(&self, b: &mut Builder, name: &str, dst: &mut RgbaImage, r: Rect) {
        if self.hidden.contains(name) {
            return;
        }
        let Some((kind, body)) = self.find(name) else { return };
        let (w, h) = (r.2 - r.0, r.3 - r.1);
        if w <= 0 || h <= 0 {
            return;
        }
        match kind.as_str() {
            "Screen" | "Page" => self.screen(b, &body, dst, r),
            "TabBox" => self.tabs(b, name, &body, dst, r),
            "Label" => self.label(name, &body, dst, r),
            "Gauge" => {
                self.seen.borrow_mut().push((body.clone(), r));
                // the bar and its name are cut to the gauge's own box (skins
                // hide a name with a far-off text offset)
                let mut im = RgbaImage::new(w as u32, h as u32);
                self.gauge(b, &body, &mut im, (0, 0, w, h));
                self.gauge_text(&body, &mut im, (0, 0, w, h));
                ops::over_at(dst, &im, r.0, r.1);
            }
            "Button" => self.button(b, &body, dst, r),
            "InvSlot" => {
                if let Some(bg) = leaf(&body, "Background") {
                    stretch(dst, &piece(b, &bg, 0), r.0, r.1, r.2, r.3);
                }
            }
            "StaticAnimation" => {
                let Some(a) = leaf(&body, "Animation") else { return };
                let img = piece(b, &a, 0);
                if w <= 1 && h <= 1 {
                    at(dst, &img, r.0, r.1);
                } else {
                    stretch(dst, &img, r.0, r.1, r.2, r.3);
                }
            }
            "TileLayoutBox" | "HorizontalLayoutBox" | "VerticalLayoutBox" => self.flow(b, &kind, &body, dst, r),
            _ => {}
        }
    }

    fn screen(&self, b: &mut Builder, body: &str, dst: &mut RgbaImage, r: Rect) {
        let body = strip(body, "Menus");
        let (w, h) = ((r.2 - r.0) as u32, (r.3 - r.1) as u32);
        let (mut win, client) = match leaf(&body, "DrawTemplate") {
            Some(t) => {
                let title = leaf(&body, "Text").unwrap_or_default();
                // a transparent window shows its border but no background
                let fill = !flag(&body, "Style_Transparent", false);
                window_built(b, &t, w, h, (flag(&body, "Style_Titlebar", false), &title), flag(&body, "Style_Border", false), fill)
            }
            None => (RgbaImage::new(w, h), (0, 0, w as i64, h as i64)),
        };
        self.children(b, &body, &mut win, client);
        ops::over_at(dst, &win, r.0, r.1);
    }

    fn tabs(&self, b: &mut Builder, name: &str, body: &str, dst: &mut RgbaImage, r: Rect) {
        let pages = list(body, "Pages");
        let Some(first) = pages.first() else { return };
        let open = self.pages.get(name).filter(|p| pages.contains(p)).unwrap_or(first).clone();
        let th = 20;
        let mut x = r.0 + 2;
        for p in &pages {
            let Some((_, pb)) = self.find(p) else { continue };
            let Some(t) = leaf(&pb, "TabText") else { continue };
            let tw = text_width(&t, 11.0, false) as i64 + 14;
            let on = *p == open;
            let bg = if on { (58, 56, 66) } else { (30, 29, 35) };
            for yy in (r.1 + 2).max(0)..(r.1 + th).min(dst.height() as i64) {
                for xx in x.max(0)..(x + tw).min(dst.width() as i64) {
                    let edge = yy == r.1 + 2 || xx == x || xx == x + tw - 1;
                    let c = if edge { (96, 92, 104) } else { bg };
                    dst.put_pixel(xx as u32, yy as u32, image::Rgba([c.0, c.1, c.2, 255]));
                }
            }
            let tc = if on { color(&pb, "TabTextActiveColor").unwrap_or((255, 255, 0)) } else { (200, 196, 188) };
            text(dst, &t, (x + 7) as f32, (r.1 + 5) as f32, 11.0, tc, false);
            x += tw + 2;
        }
        self.element(b, &open, dst, (r.0, r.1 + th, r.2, r.3));
    }

    fn label(&self, name: &str, body: &str, dst: &mut RgbaImage, r: Rect) {
        let eq = leaf(body, "EQType").and_then(|v| v.parse::<i64>().ok());
        let by_name = NAMED.iter().find(|(n, _)| name.ends_with(n)).map(|(_, t)| t.to_string());
        let t = match by_name.or_else(|| eq.and_then(|e| label_sample(e, &self.class))) {
            Some(s) => s,
            None => leaf(body, "Text").unwrap_or_default(),
        };
        let t = t.replace("&amp;", "&").replace("&lt;", "<").replace("&gt;", ">");
        if t.trim().is_empty() {
            return;
        }
        let px = font_px(int(body, "Font", 2));
        let col = color(body, "TextColor").unwrap_or((255, 255, 255));
        let (w, h) = (r.2 - r.0, r.3 - r.1);
        let mut tmp = RgbaImage::new(w as u32, h as u32);
        let tw = text_width(&t, px, false);
        let x = if flag(body, "AlignCenter", false) {
            (w as f32 - tw) / 2.0
        } else if flag(body, "AlignRight", false) {
            w as f32 - tw - 1.0
        } else {
            0.0
        };
        let y = if flag(body, "AlignVCenter", false) { (h as f32 - px * 1.25) / 2.0 } else { 0.0 };
        if flag(body, "FontShadow", false) {
            text(&mut tmp, &t, x + 1.0, y + 1.0, px, (0, 0, 0), false);
        }
        text(&mut tmp, &t, x, y, px, col, false);
        ops::over_at(dst, &tmp, r.0, r.1);
    }

    fn gauge(&self, b: &mut Builder, body: &str, dst: &mut RgbaImage, r: Rect) {
        let eq = int(body, "EQType", 0);
        let t = match block(body, "GaugeDrawTemplate") {
            Some(t) => t.to_string(),
            None => match leaf(body, "GaugeDrawTemplate").and_then(|n| self.find(&n)) {
                Some((_, tb)) => tb,
                None => return,
            },
        };
        let get = |b: &mut Builder, k: &str| leaf(&t, k).and_then(|n| piece(b, &n, 0));
        let (bg, fill, lines, lfill) = (get(b, "Background"), get(b, "Fill"), get(b, "Lines"), get(b, "LinesFill"));
        let (cl, cr) = (get(b, "EndCapLeft"), get(b, "EndCapRight"));
        let gy = r.1 + int(body, "GaugeOffsetY", 0);
        let w = r.2 - r.0;
        let fw = if eq == 16 && !self.pet { 0 } else { (w as f32 * gauge_fill(eq)) as i64 };
        stretch(dst, &bg, r.0, gy, r.2, gy + dim(&bg).1);
        if let Some(f) = &fill {
            if fw > 0 {
                let img = tinted(f, color(body, "FillTint").unwrap_or((255, 255, 255)));
                stretch(dst, &Some(img), r.0, gy, r.0 + fw, gy + f.height() as i64);
            }
        }
        stretch(dst, &lines, r.0, gy, r.2, gy + dim(&lines).1);
        if flag(body, "DrawLinesFill", false) {
            if let Some(l) = &lfill {
                let img = tinted(l, color(body, "LinesFillTint").unwrap_or((255, 255, 255)));
                stretch(dst, &Some(img), r.0, gy, r.0 + fw, gy + l.height() as i64);
            }
        }
        at(dst, &cl, r.0, gy);
        at(dst, &cr, r.2 - dim(&cr).0, gy);
    }

    fn gauge_text(&self, body: &str, dst: &mut RgbaImage, r: Rect) {
        let eq = int(body, "EQType", 0);
        if let Some(n) = gauge_name(eq).filter(|_| eq != 16 || self.pet) {
            let (x, y) = ((r.0 + int(body, "TextOffsetX", 0)) as f32, (r.1 + int(body, "TextOffsetY", 0)) as f32);
            let px = font_px(int(body, "Font", 2));
            text(dst, n, x + 1.0, y + 1.0, px, (0, 0, 0), false);
            text(dst, n, x, y, px, color(body, "TextColor").unwrap_or((240, 240, 240)), false);
        }
    }

    fn button(&self, b: &mut Builder, body: &str, dst: &mut RgbaImage, r: Rect) {
        let tpl = match block(body, "ButtonDrawTemplate") {
            Some(t) => Some(t.to_string()),
            None => leaf(body, "Template").or_else(|| leaf(body, "ButtonDrawTemplate")).and_then(|n| self.find(&n)).map(|(_, tb)| tb),
        };
        if let Some(t) = &tpl {
            if let Some(n) = leaf(t, "Normal") {
                stretch(dst, &piece(b, &n, 0), r.0, r.1, r.2, r.3);
            }
            if let Some(d) = leaf(t, "NormalDecal") {
                let off = pair(body, "DecalOffset", "X", "Y").unwrap_or((0, 0));
                let ds = pair(body, "DecalSize", "CX", "CY").unwrap_or((r.2 - r.0, r.3 - r.1));
                stretch(dst, &piece(b, &d, 0), r.0 + off.0, r.1 + off.1, r.0 + off.0 + ds.0, r.1 + off.1 + ds.1);
            }
        }
        if let Some(t) = leaf(body, "Text").filter(|t| !t.is_empty()) {
            let px = font_px(int(body, "Font", 2));
            let tw = text_width(&t, px, false);
            let (x, y) = (r.0 as f32 + ((r.2 - r.0) as f32 - tw) / 2.0, r.1 as f32 + ((r.3 - r.1) as f32 - px * 1.25) / 2.0);
            text(dst, &t, x + 1.0, y + 1.0, px, (0, 0, 0), false);
            text(dst, &t, x, y, px, color(body, "TextColor").unwrap_or((236, 232, 224)), false);
        }
    }

    fn flow(&self, b: &mut Builder, kind: &str, body: &str, dst: &mut RgbaImage, r: Rect) {
        let (sp, sp2) = (int(body, "Spacing", 0), int(body, "SecondarySpacing", 0));
        let across = kind == "HorizontalLayoutBox" || (kind == "TileLayoutBox" && flag(body, "HorizontalFirst", true));
        let wrap = kind == "TileLayoutBox";
        // drawn in the box's own image: what doesn't fit is cut off (scrolled out of view in game)
        let (w, h) = (r.2 - r.0, r.3 - r.1);
        let scroll = flag(body, "Style_VScroll", false);
        let mut im = RgbaImage::new(w as u32, h as u32);
        let (mut x, mut y, mut line) = (0, 0, 0);
        // a buff box holds one template button that the game repeats for
        // each buff: show a few sample buffs (other templates stay hidden)
        let mut items = vec![];
        for p in list(body, "Pieces") {
            let Some((k, cb)) = self.find(&p) else { continue };
            if k == "Button" && p.ends_with("_Template") {
                if p.contains("Buff") {
                    for i in 0..SAMPLE_BUFFS.len() {
                        items.push((p.clone(), k.clone(), cb.clone(), Some(i)));
                    }
                }
                continue;
            }
            items.push((p, k, cb, None));
        }
        for (p, k, cb, buff) in items {
            let c = self.rect(&k, &cb, (0, 0, w, h));
            let (cw, ch) = (c.2 - c.0, c.3 - c.1);
            if across {
                if wrap && x + cw > w && x > 0 {
                    (x, y, line) = (0, y + line + sp2, 0);
                }
                self.flow_item(b, &p, &cb, buff, &mut im, (x, y, x + cw, y + ch));
                x += cw + sp;
                line = line.max(ch);
            } else {
                if wrap && y + ch > h && y > 0 {
                    (x, y, line) = (x + line + sp2, 0, 0);
                }
                self.flow_item(b, &p, &cb, buff, &mut im, (x, y, x + cw, y + ch));
                y += ch + sp;
                line = line.max(cw);
            }
        }
        let overflow = if across { y + line > h } else { x + line > w };
        if scroll && overflow {
            vscroll(b, &mut im);
        }
        ops::over_at(dst, &im, r.0, r.1);
    }
}

impl Ctx {
    /// One piece of a layout box; `buff`: a sample buff drawn with the buff template `body`.
    fn flow_item(&self, b: &mut Builder, name: &str, body: &str, buff: Option<usize>, dst: &mut RgbaImage, r: Rect) {
        let Some(i) = buff else { return self.element(b, name, dst, r) };
        self.button(b, body, dst, r);
        let off = pair(body, "DecalOffset", "X", "Y").unwrap_or((0, 0));
        let size = pair(body, "DecalSize", "CX", "CY").unwrap_or((r.2 - r.0, r.3 - r.1));
        if let Some(icon) = spell_icon(b, SAMPLE_BUFFS[i]) {
            stretch(dst, &Some(icon), r.0 + off.0, r.1 + off.1, r.0 + off.0 + size.0, r.1 + off.1 + size.1);
        }
    }
}

/// Spell icons shown as sample buffs (cells of the game's spell icon sheets).
const SAMPLE_BUFFS: [usize; 6] = [3, 10, 17, 25, 31, 44];

/// Spell icon `n` from the game's own icon sheets (A_SpellIcons: 36 icons of
/// 40 x 40 per sheet).
fn spell_icon(b: &mut Builder, n: usize) -> Option<RgbaImage> {
    let t = b.fs.texture(&format!("Spells{:02}.tga", n / 36 + 1))?;
    let (x, y) = ((n % 36 % 6) as u32 * 40, (n % 36 / 6) as u32 * 40);
    (x + 40 <= t.img.width() && y + 40 <= t.img.height()).then(|| ops::crop(&t.img, x, y, 40, 40))
}

/// The game's vertical scrollbar along the right edge of `im`.
fn vscroll(b: &mut Builder, im: &mut RgbaImage) {
    let (w, h) = (im.width() as i64, im.height() as i64);
    let up = piece(b, "A_VSBUpNormal", 0);
    let dn = piece(b, "A_VSBDownNormal", 0);
    let sw = dim(&up).0.max(12);
    let x = w - sw;
    if let Some(g) = b.fs.texture("scrollbar_gutter.tga").map(|t| t.img.clone()) {
        stretch(im, &Some(g), x, 0, w, h);
    }
    at(im, &up, x, 0);
    at(im, &dn, x, h - dim(&dn).1);
    let (t, m, bt) = (piece(b, "A_VSBThumbTop", 0), piece(b, "A_VSBThumbMiddle", 0), piece(b, "A_VSBThumbBottom", 0));
    let ty = dim(&up).1 + 2;
    let th = ((h - dim(&up).1 - dim(&dn).1) / 3).max(8);
    at(im, &t, x, ty);
    stretch(im, &m, x, ty + dim(&t).1, x + dim(&m).0.max(sw), ty + th - dim(&bt).1);
    at(im, &bt, x, ty + th - dim(&bt).1);
}

/// The sample character's class: the class theme's class, else Shadow Knight.
fn sample_class(b: &Builder) -> String {
    const NAMES: [(&str, &str); 16] = [
        ("warrior", "Warrior"),
        ("cleric", "Cleric"),
        ("paladin", "Paladin"),
        ("ranger", "Ranger"),
        ("shadowknight", "Shadow Knight"),
        ("druid", "Druid"),
        ("monk", "Monk"),
        ("bard", "Bard"),
        ("rogue", "Rogue"),
        ("shaman", "Shaman"),
        ("necromancer", "Necromancer"),
        ("wizard", "Wizard"),
        ("magician", "Magician"),
        ("enchanter", "Enchanter"),
        ("beastlord", "Beastlord"),
        ("berserker", "Berserker"),
    ];
    let id = b.recipe.palette.preset.strip_prefix("fantasy-").unwrap_or("");
    NAMES.iter().find(|n| n.0 == id).map(|n| n.1).unwrap_or("Shadow Knight").to_string()
}

/// One bar of a window: its data type and gauge, at its size in the window.
pub struct Bar {
    pub eq: i64,
    body: String,
    pub w: u32,
    pub h: u32,
}

impl Bar {
    /// The same bar drawn `w` wide.
    pub fn widened(self, w: u32) -> Bar {
        Bar { w, ..self }
    }
}

/// A UI file read once (with the templates), to draw from it several times.
pub struct Sheet(Ctx);

impl Sheet {
    /// `pages` picks the page shown in a tab box (tab box item, page item); otherwise the first.
    pub fn load(b: &mut Builder, file: &str, pages: &[(&str, &str)]) -> Sheet {
        let doc = Doc::load(b, file);
        let tpl = Doc::load(b, "EQUI_Templates.xml");
        // pieces a right-click menu turns off by default
        let mut hidden = HashSet::new();
        for (_, bd) in doc.0.values() {
            for m in blocks(bd, "Menus") {
                if !flag(m, "Default", true) {
                    hidden.extend(list(m, "Pieces"));
                }
            }
        }
        // shown only with a group invite waiting (Invite and Disband sit under them)
        hidden.extend(["GW_FollowButton".to_string(), "GW_DeclineButton".to_string()]);
        // the sample group: five others, no roles given out, no pets
        for n in doc.0.keys() {
            let slot: i64 = n.trim_start_matches(|c: char| !c.is_ascii_digit()).parse().unwrap_or(0);
            if n.contains("GroupRole") || (n.starts_with("GW_") && (slot > 5 || n.contains("PetGauge"))) {
                hidden.insert(n.clone());
            }
        }
        let pages = pages.iter().map(|(a, p)| (a.to_string(), p.to_string())).collect();
        Sheet(Ctx { doc, tpl, hidden, pages, class: sample_class(b), pet: true, seen: Default::default() })
    }

    /// Draw the pet's bar empty and nameless (as with no pet out).
    pub fn without_pet(mut self) -> Sheet {
        self.0.pet = false;
        self
    }

    pub fn has(&self, item: &str) -> bool {
        self.0.doc.0.contains_key(item)
    }

    /// Top-level window `screen` at its own size.
    pub fn draw(&self, b: &mut Builder, screen: &str) -> Option<RgbaImage> {
        let (_, body) = self.0.doc.0.get(screen)?.clone();
        // the group window: the size the game gives it with a full group
        let (w, h) = pair(&body, "GroupSize5", "CX", "CY").or_else(|| pair(&body, "Size", "CX", "CY"))?;
        if w <= 0 || h <= 0 {
            return None;
        }
        let mut im = RgbaImage::new(w as u32, h as u32);
        self.0.element(b, screen, &mut im, (0, 0, w, h));
        Some(im)
    }

    /// The named bars window `screen` shows, one of each data type: health,
    /// mana and endurance first.
    pub fn bars(&self, b: &mut Builder, screen: &str) -> Vec<Bar> {
        const ORDER: [i64; 13] = [1, 2, 3, 7, 4, 5, 16, 8, 6, 186, 188, 187, 27];
        self.0.seen.borrow_mut().clear();
        self.draw(b, screen);
        let mut out: Vec<Bar> = vec![];
        for (body, r) in self.0.seen.take() {
            let eq = int(&body, "EQType", 0);
            let (w, h) = (r.2 - r.0, r.3 - r.1);
            if w > 0 && h > 0 && ORDER.contains(&eq) && !out.iter().any(|x| x.eq == eq) {
                out.push(Bar { eq, body, w: w as u32, h: h as u32 });
            }
        }
        out.sort_by_key(|x| ORDER.iter().position(|e| *e == x.eq));
        out
    }

    /// One bar at its size (without its name).
    pub fn bar(&self, b: &mut Builder, bar: &Bar) -> RgbaImage {
        let mut im = RgbaImage::new(bar.w, bar.h);
        self.0.gauge(b, &bar.body, &mut im, (0, 0, bar.w as i64, bar.h as i64));
        im
    }

    /// Button `item` with its art and the text `label`; `size` defaults to the file's.
    pub fn button(&self, b: &mut Builder, item: &str, label: &str, size: Option<(u32, u32)>) -> Option<RgbaImage> {
        let (_, body) = self.0.find(item)?;
        let (w, h) = size.or_else(|| pair(&body, "Size", "CX", "CY").map(|(w, h)| (w.max(1) as u32, h.max(1) as u32)))?;
        let body = match (body.find("<Text>"), body.find("</Text>")) {
            (Some(s), Some(e)) if e > s => format!("{}<Text>{label}</Text>{}", &body[..s], &body[e + 7..]),
            _ => format!("{body}<Text>{label}</Text>"),
        };
        let mut im = RgbaImage::new(w, h);
        self.0.button(b, &body, &mut im, (0, 0, w as i64, h as i64));
        Some(im)
    }

    /// The draw template of window `screen`, and whether it has a title bar.
    pub fn window_look(&self, screen: &str) -> Option<(String, bool, String)> {
        let (_, body) = self.0.doc.0.get(screen)?;
        let body = strip(body, "Menus");
        Some((leaf(&body, "DrawTemplate")?, flag(&body, "Style_Titlebar", false), leaf(&body, "Text").unwrap_or_default()))
    }
}

/// Draw top-level window `screen` of `file` at its own size. `pages` picks the
/// page shown in a tab box (tab box item, page item); otherwise the first.
pub fn draw(b: &mut Builder, file: &str, screen: &str, pages: &[(&str, &str)]) -> Option<RgbaImage> {
    Sheet::load(b, file, pages).draw(b, screen)
}

/// Whether `file` defines element `item`.
pub fn has(b: &mut Builder, file: &str, item: &str) -> bool {
    Doc::load(b, file).0.contains_key(item)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_leaves_and_skips_menus() {
        let body = "<Text>Player</Text><Menus><Text>Show timer</Text><Pieces>Timer</Pieces><Default>false</Default></Menus><Pieces>Screen:Sub</Pieces><Font>61;</Font>";
        let top = strip(body, "Menus");
        assert_eq!(leaf(&top, "Text").as_deref(), Some("Player"));
        assert_eq!(list(&top, "Pieces"), vec!["Sub".to_string()]);
        assert_eq!(int(body, "Font", 0), 61);
        let m = blocks(body, "Menus");
        assert!(!flag(m[0], "Default", true));
        assert_eq!(list(m[0], "Pieces"), vec!["Timer".to_string()]);
    }

    #[test]
    fn anchors_like_the_game() {
        let parent = (10, 20, 310, 120);
        // missing anchor flags count as true: offsets from the top and left
        let g = "<AutoStretch>true</AutoStretch><TopAnchorOffset>18</TopAnchorOffset><BottomAnchorOffset>38</BottomAnchorOffset><LeftAnchorOffset>115</LeftAnchorOffset><RightAnchorOffset>4</RightAnchorOffset><RightAnchorToLeft>false</RightAnchorToLeft>";
        assert_eq!(place("Gauge", g, parent), (125, 38, 306, 58));
        // without AutoStretch: Location and Size
        let l = "<Location><X>5</X><Y>6</Y></Location><Size><CX>40</CX><CY>12</CY></Size>";
        assert_eq!(place("Label", l, parent), (15, 26, 55, 38));
        // stretched across only
        let t = "<AutoStretchHorizontal>true</AutoStretchHorizontal><LeftAnchorOffset>2</LeftAnchorOffset><RightAnchorOffset>2</RightAnchorOffset><RightAnchorToLeft>false</RightAnchorToLeft><Location><X>0</X><Y>50</Y></Location><Size><CX>0</CX><CY>40</CY></Size>";
        assert_eq!(place("TileLayoutBox", t, parent), (12, 70, 308, 110));
        // an animation sized 0 x 0 is hidden (the big clock's compass strip);
        // one without a size shows at its own size
        let z = place("StaticAnimation", "<Location><X>3</X><Y>4</Y></Location><Size><CX>0</CX><CY>0</CY></Size>", parent);
        assert_eq!((z.2 - z.0, z.3 - z.1), (0, 0));
        let own = place("StaticAnimation", "<Location><X>3</X><Y>4</Y></Location>", parent);
        assert_eq!((own.2 - own.0, own.3 - own.1), (1, 1));
    }
}
