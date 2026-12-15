//! Ornate window borders (the Mythos frames): thick (22 px) on normal
//! windows, medium (13 px) on group / extended target windows and windows a
//! bit small for the thick one, slim (7 px) on small windows (hotbars, the
//! spell bar, compass...).
//!
//! The game STRETCHES the middle piece of each side to fit the window, which
//! would smear the decoration. So every window gets its own copy of its draw
//! template whose middle pieces are cut to its exact length from whole tiles,
//! and every window grows by exactly the extra frame thickness so its
//! contents keep their room. Fixed-size windows get a jeweled crest in the
//! middle of each long side.

use crate::build::Builder;
use crate::features::heraldry::trim;
use crate::paint::ornate::{self as O, Size, Style};
use crate::xml::{cap, rx};
use anyhow::Result;
use image::RgbaImage;
use std::collections::HashMap;

/// A window frame's pieces: template slot ("Top", "LeftBottom"...) -> animation name.
type FrameParts = HashMap<&'static str, String>;

static LOC_RX: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r"<Location>\s*<X>(-?\d+)</X>\s*<Y>(-?\d+)</Y>").unwrap());

const PAGE: u32 = 1024;
const SLIM_MAX: i64 = 110;
const SLIM_WINDOWS: [&str; 4] = ["CompassWindow", "ActionsWindow", "CastingWindow", "TargetOfTargetWindow"];
const MEDIUM_WINDOWS: [&str; 2] = ["GroupWindow", "ExtendedTargetWnd"];
const BORDER_TAGS: [&str; 12] =
    ["TopLeft", "Top", "TopRight", "RightTop", "Right", "RightBottom", "BottomRight", "Bottom", "BottomLeft", "LeftTop", "Left", "LeftBottom"];

/// A draw template's frame: left, right, top, bottom widths and title height.
#[derive(Clone, Copy, Debug)]
struct Metrics {
    l: i64,
    r: i64,
    t: i64,
    b: i64,
    title: i64,
}

/// Painted pieces, packed into texture pages at the end.
struct Bank<'a> {
    st: &'a Style,
    tiles: HashMap<(Size, &'static str), RgbaImage>,
    crests: HashMap<(Size, &'static str), RgbaImage>,
    items: Vec<(String, RgbaImage)>,
    have: HashMap<String, ()>,
}

impl<'a> Bank<'a> {
    fn add(&mut self, name: String, img: impl FnOnce() -> RgbaImage) -> String {
        if !self.have.contains_key(&name) {
            self.have.insert(name.clone(), ());
            self.items.push((name.clone(), img()));
        }
        name
    }

    fn tile(&mut self, sz: Size, side: &'static str) -> RgbaImage {
        let st = self.st;
        self.tiles.entry((sz, side)).or_insert_with(|| O::edge_strip(sz, st, side)).clone()
    }

    /// A middle piece `len` px long: whole tiles, squeezed or stretched by
    /// at most half a tile, with a crest in the middle when asked.
    fn strip(&mut self, sz: Size, side: &'static str, len: i64, crest: bool) -> String {
        let len = len.clamp(1, PAGE as i64) as u32;
        let horiz = side == "Top" || side == "Bottom";
        let crest = crest && sz != Size::Slim && len >= if horiz { 150 } else { 110 };
        let name = format!("A_EFO{}{side}{len}{}", sz.tag(), if crest { "c" } else { "" });
        if self.have.contains_key(&name) {
            return name;
        }
        let tile = self.tile(sz, side);
        let tl = if horiz { tile.width() } else { tile.height() };
        let n = ((len as f32 / tl as f32).round() as u32).max(1);
        let (tw, th) = tile.dimensions();
        let mut arr = if horiz { RgbaImage::new(tw * n, th) } else { RgbaImage::new(tw, th * n) };
        for i in 0..n {
            let (x, y) = if horiz { (i * tw, 0) } else { (0, i * th) };
            crate::img::ops::blit(&mut arr, &tile, x as i64, y as i64);
        }
        let want = if horiz { (len, th) } else { (tw, len) };
        if arr.dimensions() != want {
            arr = image::imageops::resize(&arr, want.0, want.1, image::imageops::FilterType::CatmullRom);
        }
        if crest {
            let st = self.st;
            let c = self.crests.entry((sz, side)).or_insert_with(|| O::crest(sz, st, side)).clone();
            let (x, y) = if horiz { ((len as i64 - c.width() as i64) / 2, 0) } else { (0, (len as i64 - c.height() as i64) / 2) };
            crate::img::ops::over_at(&mut arr, &c, x, y);
        }
        self.add(name, || arr)
    }
    /// The corner pieces, rails and rims of one frame size.
    fn size_pieces(&mut self, sz: Size) {
        let tag = sz.tag();
        if self.have.contains_key(&format!("A_EFO{tag}Rim")) {
            return;
        }
        let st = self.st;
        let (t, tt, c) = (sz.t(), sz.tt(), sz.corner());
        for which in ["TopLeft", "TopRight", "BottomLeft", "BottomRight"] {
            let img = O::corner_piece(sz, st, which);
            let left = which.ends_with("Left");
            let top = which.starts_with("Top");
            let horiz = crate::img::ops::crop(&img, 0, if top { 0 } else { c - t }, c, t);
            let vert = crate::img::ops::crop(&img, if left { 0 } else { c - t }, if top { t } else { 0 }, t, c - t);
            self.add(format!("A_EFO{tag}{which}"), || horiz);
            let side = format!("{}{}", if left { "Left" } else { "Right" }, if top { "Top" } else { "Bottom" });
            self.add(format!("A_EFO{tag}{side}"), || vert);
        }
        let m = st.metal;
        self.add(format!("A_EFO{tag}Rim"), || O::rim_strip(16, tt, &m));
        self.add(format!("A_EFO{tag}RimCap"), || O::rim_strip(t, tt, &m));
    }

    /// The 12 frame pieces (animation names) for a w x h window.
    fn window_parts(&mut self, sz: Size, w: i64, h: i64, titled: bool, title_h: i64, crest: bool) -> FrameParts {
        self.size_pieces(sz);
        let (tt, c) = (sz.tt() as i64, sz.corner() as i64);
        let tag = sz.tag();
        let mut parts: FrameParts = HashMap::new();
        parts.insert("Bottom", self.strip(sz, "Bottom", w - 2 * c, crest));
        let side_len = h - if titled { tt + title_h + c } else { 2 * c };
        parts.insert("Left", self.strip(sz, "Left", side_len, crest));
        parts.insert("Right", self.strip(sz, "Right", side_len, crest));
        for p in ["BottomLeft", "BottomRight", "LeftBottom", "RightBottom"] {
            parts.insert(p, format!("A_EFO{tag}{p}"));
        }
        if titled {
            parts.insert("Top", format!("A_EFO{tag}Rim"));
            parts.insert("TopLeft", format!("A_EFO{tag}RimCap"));
            parts.insert("TopRight", format!("A_EFO{tag}RimCap"));
            let th = title_h.max(1) as u32;
            let st = self.st;
            parts.insert("LeftTop", self.add(format!("A_EFO{tag}RailL{th}"), || O::rail(sz, st, th, false)));
            parts.insert("RightTop", self.add(format!("A_EFO{tag}RailR{th}"), || O::rail(sz, st, th, true)));
        } else {
            parts.insert("Top", self.strip(sz, "Top", w - 2 * c, crest));
            for p in ["TopLeft", "TopRight", "LeftTop", "RightTop"] {
                parts.insert(p, format!("A_EFO{tag}{p}"));
            }
        }
        parts
    }
}

fn spec_for(item: &str, w: i64, h: i64, titled: bool, title_h: i64) -> Size {
    if MEDIUM_WINDOWS.contains(&item) {
        return Size::Medium;
    }
    if w.min(h) <= SLIM_MAX || SLIM_WINDOWS.contains(&item) {
        return Size::Slim;
    }
    // the corners need room; untitled windows get the medium frame at most
    let sizes: &[Size] = if titled { &[Size::Thick, Size::Medium] } else { &[Size::Medium] };
    for &sz in sizes {
        let (t, c) = (sz.t() as i64, sz.corner() as i64);
        let (gw, gh) = (w + 2 * (t - 5), h + 2 * (t - 5));
        let need_h = if titled { sz.tt() as i64 + title_h + c + 12 } else { 2 * c + 12 };
        if gw >= 2 * c + 12 && gh >= need_h {
            return sz;
        }
    }
    Size::Slim
}

/// A framed panel inside a see-through window.
struct Panel {
    file: String,
    /// the pet window's frame: no see-through edge, and the window was grown already
    pet: bool,
    top: String,
    item: String,
    tpl: String,
    w: i64,
    h: i64,
}

/// Size of a child anchored to all four sides of a `cw` x `ch` client area
/// (None if it isn't, or comes out empty).
fn stretched(x: &crate::xml::XFile, item: &str, cw: i64, ch: i64) -> Option<(i64, i64)> {
    if x.get(item, "AutoStretch").as_deref() != Some("true") {
        return None;
    }
    let flag = |tag: &str, d: bool| x.get(item, tag).map(|v| v == "true").unwrap_or(d);
    let off = |tag: &str| x.get(item, tag).and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
    // stretching with the window: left and top from the left/top, right and bottom from the right/bottom
    if !flag("LeftAnchorToLeft", true) || flag("RightAnchorToLeft", true) || !flag("TopAnchorToTop", true) || flag("BottomAnchorToTop", true) {
        return None;
    }
    let (w, h) = (cw - off("LeftAnchorOffset") - off("RightAnchorOffset"), ch - off("TopAnchorOffset") - off("BottomAnchorOffset"));
    (w > 20 && h > 20).then_some((w, h))
}

/// Room between a framed bars panel's border and what's inside it.
const PANEL_PAD: i64 = 3;

/// Metal and ornate borders: a little room inside the player and target
/// windows' bars panels, so the bars, names and the stats column's text and
/// weapon slots don't touch the frame. Everything in the panel moves in by
/// the padding. Our stats column is a piece of the window laid over the
/// panel's side, so it moves clear of the frame too, and the window grows by
/// just enough that nothing shrinks: the extra room goes on the stats' side
/// (split between both sides when they span the panel). The buff area, drag
/// boxes and the attack / con border pieces stay. The frame keeps a see-through
/// outer edge (see `PANEL_SEE_THROUGH`).
pub fn pad_panels(b: &mut Builder) -> Result<()> {
    let p = PANEL_PAD;
    let ornate = b.recipe.look.frames == "ornate";
    let see_through_tpl = if ornate { HashMap::new() } else { metal_see_through(b)? };
    let piece_re = regex::Regex::new(r"<Pieces>\s*(?:\w+:)?([^<\s]+)\s*</Pieces>").unwrap();
    let mut n = 0;
    for f in b.fs.xml_names() {
        let lf = f.to_ascii_lowercase();
        let (top, panel) = if lf.starts_with("equi_playerwindow") {
            ("PlayerWindow", "PlayerSubWindow")
        } else if lf.starts_with("equi_targetwindow") {
            ("TargetWindow", "TargetSubWindow")
        } else {
            continue;
        };
        let tpl = b.fs.xml(&f)?.get(panel, "DrawTemplate").unwrap_or_default();
        // the frame's thickness: left, right, top, bottom (with the see-through edge)
        let st = PANEL_SEE_THROUGH;
        let fr = if ornate { [Size::Slim.t() as i64 + st; 4] } else { frame_widths(b, &tpl).unwrap_or([5; 4]).map(|v| v + st) };
        let x = b.fs.xml(&f)?;
        let (Some(wb), Some(pb)) = (x.body(top), x.body(panel)) else { continue };
        let Some((w, h)) = x.get_size(top) else { continue };
        // only a panel tied to all four edges grows with the window
        if stretched(x, panel, 10_000, 10_000).is_none() {
            continue;
        }
        let kids = |body: &str| -> Vec<String> { piece_re.captures_iter(body).map(|c| c[1].to_string()).collect() };
        let (win, inner) = (kids(&wb), kids(&pb));
        // the pieces the game lists in both the window and the panel (the mana tick, the
        // attack timers...) sit on the panel's bars, so they move with them
        let moving: Vec<String> = inner.clone();
        let stats = win.iter().find(|k| k.starts_with("EF_PWStats") && x.get(k, "AutoStretch").as_deref() == Some("true")).cloned();

        // per axis: (near side, far side) as (offset tag, "measured from near" flag tag, frame)
        let axes = [
            (("LeftAnchorOffset", "LeftAnchorToLeft", fr[0]), ("RightAnchorOffset", "RightAnchorToLeft", fr[1])),
            (("TopAnchorOffset", "TopAnchorToTop", fr[2]), ("BottomAnchorOffset", "BottomAnchorToTop", fr[3])),
        ];
        let off = |x: &crate::xml::XFile, it: &str, tag: &str| x.get(it, tag).and_then(|v| v.parse::<i64>().ok()).unwrap_or(0);
        // a missing flag means "measured from the left / top" (the game's files only write the falses)
        let from_near = |x: &crate::xml::XFile, it: &str, tag: &str, _near: bool| x.get(it, tag).map(|v| v == "true").unwrap_or(true);
        // extra room per axis (near, far) and the stats' touched sides
        let mut extra = [(0i64, 0i64); 2];
        // stats spanning the panel on an axis: the window grows for them, the panel's
        // contents just stretch (no extra margin beside the bars)
        let mut spans = [false; 2];
        let mut set_stats: Vec<(&str, i64)> = vec![];
        if let Some(s) = &stats {
            for (a, (near, far)) in axes.iter().enumerate() {
                // a side touches when the stats are measured from the same edge as the panel and sit within its frame
                let touch = |side: &(&str, &str, i64), near_side: bool| {
                    let same = from_near(x, s, side.1, near_side) == from_near(x, panel, side.1, near_side);
                    let gap = off(x, s, side.0) - off(x, panel, side.0);
                    (same && gap < side.2 + p).then_some(gap)
                };
                let (tn, tf) = (touch(near, true), touch(far, false));
                spans[a] = tn.is_some() && tf.is_some();
                extra[a] = match (tn, tf) {
                    (Some(gn), None) => ((near.2 - gn).max(0), 0),
                    (None, Some(gf)) => (0, (far.2 - gf).max(0)),
                    (Some(gn), Some(gf)) => ((near.2 - gn).max(0), (far.2 - gf).max(0)),
                    _ => (0, 0),
                };
                if tn.is_some() {
                    set_stats.push((near.0, off(x, panel, near.0) + near.2 + p));
                }
                if tf.is_some() {
                    set_stats.push((far.0, off(x, panel, far.0) + far.2 + p));
                }
            }
        }
        // move: offsets measured from the near edge by p + the near extra, from the far edge by p + the far extra
        let shift = |x: &mut crate::xml::XFile, it: &str, is_stats: bool| {
            let extra: [(i64, i64); 2] = std::array::from_fn(|a| if spans[a] && !is_stats { (0, 0) } else { extra[a] });
            if x.get(it, "AutoStretch").as_deref() == Some("true") {
                for (a, (near, far)) in axes.iter().enumerate() {
                    for (side, near_side) in [(near, true), (far, false)] {
                        let measured_near = from_near(x, it, side.1, near_side);
                        let e = if measured_near { extra[a].0 } else { extra[a].1 };
                        let v = off(x, it, side.0);
                        x.set(it, side.0, v + p + e);
                    }
                }
            } else if let Some(body) = x.body(it) {
                if let Some(c) = LOC_RX.captures(&body) {
                    let (lx, ly): (i64, i64) = (c[1].parse().unwrap_or(0), c[2].parse().unwrap_or(0));
                    x.set_loc(it, lx + p + extra[0].0, ly + p + extra[1].0);
                }
            }
        };
        for k in &moving {
            shift(x, k, false);
        }
        if let Some(s) = &stats {
            shift(x, s, true);
            for (tag, v) in &set_stats {
                x.set(s, tag, v);
            }
        }
        let (dw, dh) = (2 * p + extra[0].0 + extra[0].1, 2 * p + extra[1].0 + extra[1].1);
        x.set_size(top, w + dw, h + dh);
        for (tag, d) in [("MinHSize", dw), ("MaxHSize", dw), ("MinVSize", dh), ("MaxVSize", dh)] {
            if let Some(v) = x.get(top, tag).and_then(|v| v.parse::<i64>().ok()) {
                if v > 0 {
                    x.set(top, tag, v + d);
                }
            }
        }
        if top == "PlayerWindow" {
            crate::features::player_layouts::bright_timers(x);
        }
        // metal: the panel's own copy of its frame, with the see-through edge (ornate makes its own)
        if let Some(nt) = see_through_tpl.get(&tpl) {
            x.set(panel, "DrawTemplate", nt);
            let m = PANEL_SEE_THROUGH;
            if let Some((w, h)) = x.get_size(top) {
                x.set_size(top, w + 2 * m, h + 2 * m);
            }
            for tag in ["MinHSize", "MaxHSize", "MinVSize", "MaxVSize"] {
                if let Some(v) = x.get(top, tag).and_then(|v| v.parse::<i64>().ok()) {
                    if v > 0 {
                        x.set(top, tag, v + 2 * m);
                    }
                }
            }
        }
        n += 1;
    }
    b.say(format!("bars panels: {p} px of room inside the frame, see-through {PANEL_SEE_THROUGH} px edge for the attack / con border ({n} layouts)"));
    Ok(())
}

/// The game draws the auto-attack and con borders (the A_AttackIndicatorAnim and
/// A_TargetBoxStaticAnim pieces) at window level, under the bars panel, in a
/// strip just inside the panel's edge; the game's own panel frame is see-through
/// there (its outer 3 of 5 px), which is what lets them show. Our metal and
/// ornate panel frames keep that strip clear: the painted frame sits inside it.
const PANEL_SEE_THROUGH: i64 = 3;

/// Extra room at the top and bottom inside the pet window's ornate frame
/// (the game's thin frame leaves about 4 px; the slim ornate frame is 7).
const PET_FRAME_ROOM: i64 = 4;

/// A frame piece with `m` see-through px added on its outer side(s).
fn see_through(img: &RgbaImage, tag: &str, m: u32) -> RgbaImage {
    let left = matches!(tag, "TopLeft" | "BottomLeft" | "Left" | "LeftTop" | "LeftBottom");
    let right = matches!(tag, "TopRight" | "BottomRight" | "Right" | "RightTop" | "RightBottom");
    let top = matches!(tag, "TopLeft" | "TopRight" | "Top");
    let bottom = matches!(tag, "BottomLeft" | "BottomRight" | "Bottom");
    let (w, h) = img.dimensions();
    let mut out = RgbaImage::new(w + m * (left as u32 + right as u32), h + m * (top as u32 + bottom as u32));
    crate::img::ops::blit(&mut out, img, if left { m as i64 } else { 0 }, if top { m as i64 } else { 0 });
    out
}

/// Metal borders: a copy of each player / target panel template whose frame
/// pieces have the see-through edge. Returns old template -> copy.
fn metal_see_through(b: &mut Builder) -> Result<HashMap<String, String>> {
    let m = PANEL_SEE_THROUGH as u32;
    let mut tpls: Vec<String> = vec![];
    for f in b.fs.xml_names() {
        let lf = f.to_ascii_lowercase();
        let panel = if lf.starts_with("equi_playerwindow") {
            "PlayerSubWindow"
        } else if lf.starts_with("equi_targetwindow") {
            "TargetSubWindow"
        } else {
            continue;
        };
        if let Some(t) = b.fs.xml(&f)?.get(panel, "DrawTemplate") {
            if !tpls.contains(&t) {
                tpls.push(t);
            }
        }
    }
    tpls.sort();
    // each template's 12 pieces, padded
    let mut pieces: Vec<(String, RgbaImage)> = vec![];
    let mut copies: Vec<(String, String, HashMap<&'static str, String>)> = vec![];
    let xt = b.fs.xml("EQUI_Templates.xml")?;
    let bodies: Vec<(String, Option<String>)> = tpls.iter().map(|t| (t.clone(), xt.body(t))).collect();
    for (tpl, body) in bodies {
        let Some(body) = body else { continue };
        let Some(border) = rx(r"(?s)<Border>(.*?)</Border>").captures(body.as_bytes()).map(|c| cap(&c, 1)) else { continue };
        let mut parts = HashMap::new();
        for tag in BORDER_TAGS {
            let Some(anim) = rx(&format!(r"<{tag}>\s*([^<\s]+)\s*</{tag}>")).captures(border.as_bytes()).map(|c| cap(&c, 1)) else { continue };
            let Some(fr) = b.rect(&anim) else { continue };
            let Some(t) = b.fs.texture(&fr.tex) else { continue };
            let (tw, th) = t.img.dimensions();
            if fr.w == 0 || fr.h == 0 || fr.x + fr.w > tw || fr.y + fr.h > th {
                continue;
            }
            let img = crate::img::ops::crop(&t.img, fr.x, fr.y, fr.w, fr.h);
            let name = format!("A_EFS{anim}");
            if !pieces.iter().any(|p| p.0 == name) {
                pieces.push((name.clone(), see_through(&img, tag, m)));
            }
            parts.insert(tag, name);
        }
        if parts.len() == BORDER_TAGS.len() {
            copies.push((format!("{tpl}_EFS"), tpl, parts));
        }
    }
    if copies.is_empty() {
        return Ok(HashMap::new());
    }
    // one row of pieces on a power-of-two page
    let pw: u32 = pieces.iter().map(|p| p.1.width() + 1).sum::<u32>().next_power_of_two().max(16);
    let ph: u32 = pieces.iter().map(|p| p.1.height()).max().unwrap_or(1).next_power_of_two().max(8);
    let mut page = RgbaImage::new(pw, ph);
    let mut at = vec![];
    let mut x = 0u32;
    for (name, img) in &pieces {
        crate::img::ops::blit(&mut page, img, x as i64, 0);
        at.push((name.clone(), x, img.width(), img.height()));
        x += img.width() + 1;
    }
    const TEX: &str = "eqlf_panelframe.tga";
    b.in_part("exact", |b| b.register_texture(TEX, page, false))?;
    for (name, x, w, h) in at {
        b.add_anim(&name, &[(TEX.into(), x, 0, w, h, 1000)])?;
    }
    let xt = b.fs.xml("EQUI_Templates.xml")?;
    let nl = xt.nl;
    let text = xt.text();
    let mut out = String::new();
    let mut map = HashMap::new();
    for (name, base, parts) in copies {
        let Some(c) = rx(&format!(r#"(?s)<WindowDrawTemplate\s+item\s*=\s*"{}"\s*>.*?</WindowDrawTemplate>"#, crate::xml::esc(&base))).find(text.as_bytes())
        else {
            continue;
        };
        let mut full = text[c.start()..c.end()].to_string();
        full = full.replacen(&format!("\"{base}\""), &format!("\"{name}\""), 1);
        // only inside <Border> (the scrollbar templates have Top / Left... tags too)
        let Some(bm) = rx(r"(?s)<Border>.*?</Border>").find(full.as_bytes()) else { continue };
        let mut border = full[bm.start()..bm.end()].to_string();
        for (tag, anim) in &parts {
            border = crate::xml::latin1(&rx(&format!(r"<{tag}>[^<]*</{tag}>")).replacen(border.as_bytes(), 1, format!("<{tag}>{anim}</{tag}>").as_bytes()));
        }
        full.replace_range(bm.start()..bm.end(), &border);
        out += &format!("\t{}{nl}", full.trim());
        map.insert(base, name);
    }
    let pos = xt.t.windows(6).rposition(|w| w == b"</XML>").unwrap_or(xt.t.len());
    xt.splice(pos, pos, out.as_bytes());
    Ok(map)
}

/// Thickness of a draw template's frame: left, right, top, bottom.
pub(crate) fn frame_widths(b: &mut Builder, tpl: &str) -> Option<[i64; 4]> {
    let xt = b.fs.xml("EQUI_Templates.xml").ok()?;
    let body = xt.body(tpl)?;
    let border = rx(r"(?s)<Border>(.*?)</Border>").captures(body.as_bytes()).map(|c| cap(&c, 1))?;
    let anim = |tag: &str| rx(&format!(r"<{tag}>\s*([^<\s]+)\s*</{tag}>")).captures(border.as_bytes()).map(|c| cap(&c, 1));
    let (l, r, t, bo) = (anim("Left")?, anim("Right")?, anim("Top")?, anim("Bottom")?);
    let wide = |b: &Builder, a: &str, horiz: bool| b.rect(a).map(|f| if horiz { f.w } else { f.h } as i64);
    Some([wide(b, &l, true)?, wide(b, &r, true)?, wide(b, &t, false)?, wide(b, &bo, false)?])
}

pub fn ornate_frames(b: &mut Builder) -> Result<()> {
    let tr = trim(b);
    let class = b.recipe.palette.preset.strip_prefix("fantasy-").unwrap_or("").to_string();
    let (cd, cc) = O::class_style(&class);
    let deco = Some(b.recipe.frames.ornate_deco.clone()).filter(|d| O::DECOS.contains(&d.as_str())).unwrap_or_else(|| cd.to_string());
    let corner = Some(b.recipe.frames.ornate_corner.clone()).filter(|d| O::CORNERS.contains(&d.as_str())).unwrap_or_else(|| cc.to_string());
    let st = Style::new(&tr, &deco, &corner);

    // every window draw template, with its frame size
    let xt = b.fs.xml("EQUI_Templates.xml")?;
    let masked = crate::xml::latin1(&xt.masked());
    let text = xt.text();
    let mut tpl_body: HashMap<String, String> = HashMap::new();
    let mut tpl_border: HashMap<String, HashMap<String, String>> = HashMap::new();
    for c in rx(r#"(?s)<WindowDrawTemplate\s+item\s*=\s*"([^"]+)"\s*>.*?</WindowDrawTemplate>"#).captures_iter(masked.as_bytes()) {
        let name = cap(&c, 1);
        let m = c.get(0).unwrap();
        let full = text[m.start()..m.end()].to_string();
        let mut parts = HashMap::new();
        if let Some(bd) = rx(r"(?s)<Border>(.*?)</Border>").captures(full.as_bytes()) {
            let bd = cap(&bd, 1);
            for tag in BORDER_TAGS {
                if let Some(v) = rx(&format!(r"<{tag}>\s*([^<\s]+)\s*</{tag}>")).captures(bd.as_bytes()) {
                    parts.insert(tag.to_string(), cap(&v, 1));
                }
            }
        }
        tpl_body.insert(name.clone(), full);
        tpl_border.insert(name, parts);
    }
    let size_of =
        |b: &Builder, anim: Option<&String>, wide: bool| -> i64 { anim.and_then(|a| b.rect(a)).map(|f| if wide { f.w } else { f.h } as i64).unwrap_or(0) };
    let mut metrics: HashMap<String, (Metrics, bool)> = HashMap::new();
    for (name, parts) in &tpl_border {
        let body = &tpl_body[name];
        let title_anim = rx(r"(?s)<Titlebar>.*?<Middle>\s*([^<\s]+)\s*</Middle>").captures(body.as_bytes()).map(|c| cap(&c, 1));
        let m = Metrics {
            l: size_of(b, parts.get("Left"), true),
            r: size_of(b, parts.get("Right"), true),
            t: size_of(b, parts.get("Top"), false),
            b: size_of(b, parts.get("Bottom"), false),
            title: size_of(b, title_anim.as_ref(), false),
        };
        // frames we replace: the game's rounded and square window frames
        // (not tooltips, and not the invisible "Trans" ones of the player,
        // target and pet windows, whose panels keep their own frame)
        let left = parts.get("Left").cloned().unwrap_or_default();
        let ok = (left.starts_with("A_RoundedFrame") || left.starts_with("A_BorderFrame"))
            && !left.contains("Trans")
            && !left.contains("Tooltip")
            && !name.contains("Tooltip");
        metrics.insert(name.clone(), (m, ok));
    }

    struct Win {
        file: String,
        item: String,
        tpl: String,
        border: bool,
        titled: bool,
        fixed: bool,
        w: i64,
        h: i64,
    }
    let screen = rx(r#"(?s)<Screen\s+item\s*=\s*"([^"]+)"\s*>(.*?)</Screen>"#);
    let tpl_re = rx(r"<DrawTemplate>\s*([^<\s]+)\s*</DrawTemplate>");
    let size_re = rx(r"<Size>\s*<CX>(\d+)</CX>\s*<CY>(\d+)</CY>");
    let mut wins = vec![];
    let mut files = b.fs.xml_names();
    files.sort();
    for f in files {
        if !f.to_ascii_lowercase().starts_with("equi_") {
            continue;
        }
        let x = b.fs.xml(&f)?;
        let m = crate::xml::latin1(&x.masked());
        for c in screen.captures_iter(m.as_bytes()) {
            let (item, body) = (cap(&c, 1), cap(&c, 2));
            if body.contains("<RelativePosition>true") {
                continue;
            }
            let (Some(tp), Some(sz)) = (tpl_re.captures(body.as_bytes()), size_re.captures(body.as_bytes())) else { continue };
            let tpl = cap(&tp, 1);
            if !metrics.get(&tpl).map(|m| m.1).unwrap_or(false) {
                continue;
            }
            let border = body.contains("<Style_Border>true");
            let titled = body.contains("<Style_Titlebar>true");
            if !border && !titled {
                continue; // frameless by design
            }
            if !border && super::buff_layouts::frameless(&b.recipe, &f) {
                continue; // the buff and song windows only get a frame when asked
            }
            wins.push(Win {
                file: f.clone(),
                item,
                tpl,
                border,
                titled,
                fixed: !body.contains("<Style_Sizable>true"),
                w: cap(&sz, 1).parse().unwrap_or(0),
                h: cap(&sz, 2).parse().unwrap_or(0),
            });
        }
    }

    // the player and target windows are see-through (invisible frame) around
    // a framed bars panel: the panel gets a slim ornate frame instead, and the
    // window grows by the extra thickness (the panel is anchored to its edges)
    let mut panels: Vec<Panel> = vec![];
    for f in b.fs.xml_names() {
        let lf = f.to_ascii_lowercase();
        let (top, panel) = if lf.starts_with("equi_playerwindow") {
            ("PlayerWindow", "PlayerSubWindow")
        } else if lf.starts_with("equi_targetwindow") {
            ("TargetWindow", "TargetSubWindow")
        } else {
            continue;
        };
        let x = b.fs.xml(&f)?;
        let (Some(ptpl), Some(wtpl), Some((ww, wh))) = (x.get(panel, "DrawTemplate"), x.get(top, "DrawTemplate"), x.get_size(top)) else { continue };
        if !metrics.get(&ptpl).map(|m| m.1).unwrap_or(false) || x.get(panel, "Style_Border").as_deref() != Some("true") {
            continue;
        }
        let Some((wm, _)) = metrics.get(&wtpl).copied() else { continue };
        let Some((pw, ph)) = stretched(x, panel, ww - wm.l - wm.r, wh - wm.t - wm.b) else { continue };
        panels.push(Panel { file: f.clone(), pet: false, top: top.into(), item: panel.into(), tpl: ptpl, w: pw, h: ph });
    }
    // the pet window: see-through too, its frame on the backing screen the game
    // sizes around the pet's bars and command buttons (no size of its own)
    for f in b.fs.xml_names() {
        if !f.to_ascii_lowercase().starts_with("equi_petinfowindow") {
            continue;
        }
        let (top, item) = ("PetInfoWindow", "PetInfoBacking");
        let x = b.fs.xml(&f)?;
        let (Some(ptpl), Some(wtpl), Some((ww, _))) = (x.get(item, "DrawTemplate"), x.get(top, "DrawTemplate"), x.get_size(top)) else { continue };
        if !metrics.get(&ptpl).map(|m| m.1).unwrap_or(false) || x.get(item, "Style_Border").as_deref() != Some("true") {
            continue;
        }
        let Some((wm, _)) = metrics.get(&wtpl).copied() else { continue };
        let t = Size::Slim.t() as i64;
        let Some(ph) = crate::features::player_layouts::pet_frame_room(x, t + 1, PET_FRAME_ROOM) else { continue };
        panels.push(Panel { file: f.clone(), pet: true, top: top.into(), item: item.into(), tpl: ptpl, w: ww - wm.l - wm.r, h: ph });
    }

    let mut bank = Bank { st: &st, tiles: HashMap::new(), crests: HashMap::new(), items: vec![], have: HashMap::new() };
    let mut templates: Vec<(String, String, FrameParts)> = vec![];
    let mut made: HashMap<String, ()> = HashMap::new();
    // (file, window, new template, width, height, width added, height added, no border)
    type WindowEdit = (String, String, String, i64, i64, i64, i64, bool);
    let mut edits: Vec<WindowEdit> = vec![];
    let mut counts = [0usize; 3];
    for wn in &wins {
        let (old, _) = metrics[&wn.tpl];
        let old = if wn.border { old } else { Metrics { l: 0, r: 0, t: 0, b: 0, title: old.title } };
        let title_h = if wn.titled { old.title.max(1) } else { 0 };
        let sz = spec_for(&wn.item, wn.w, wn.h, wn.titled, title_h);
        counts[sz as usize] += 1;
        let (t, tt) = (sz.t() as i64, sz.tt() as i64);
        let new_top = if wn.titled { tt } else { t };
        let dw = (t - old.l) + (t - old.r);
        let dh = (new_top - old.t) + (t - old.b);
        let (w, h) = (wn.w + dw, wn.h + dh);
        let crest = wn.fixed;
        let tag = sz.tag();
        let parts = bank.window_parts(sz, w, h, wn.titled, title_h, crest);
        let new_tpl = format!("{}_EFO{tag}{w}x{h}{}", wn.tpl, if crest { "c" } else { "" });
        if made.insert(new_tpl.clone(), ()).is_none() {
            templates.push((new_tpl.clone(), wn.tpl.clone(), parts));
        }
        edits.push((wn.file.clone(), wn.item.clone(), new_tpl, w, h, dw, dh, !wn.border));
    }

    let mut panel_edits: Vec<(String, String, String, String, i64, i64)> = vec![];
    for pn in &panels {
        let (old, _) = metrics[&pn.tpl];
        let sz = Size::Slim;
        let m = if pn.pet { 0 } else { PANEL_SEE_THROUGH };
        let t = sz.t() as i64 + m;
        let (dw, dh) = if pn.pet { (0, 0) } else { ((t - old.l) + (t - old.r), (t - old.t) + (t - old.b)) };
        let (w, h) = (pn.w + dw, pn.h + dh);
        counts[sz as usize] += 1;
        // the painted frame inside the see-through edge
        let mut parts = bank.window_parts(sz, w - 2 * m, h - 2 * m, false, 0, false);
        for (tag, name) in parts.iter_mut().filter(|_| m > 0) {
            let Some(img) = bank.items.iter().find(|i| &i.0 == name).map(|i| i.1.clone()) else { continue };
            *name = bank.add(format!("{name}s{m}"), || see_through(&img, tag, m as u32));
        }
        let new_tpl = format!("{}_EFO{}{w}x{h}{}", pn.tpl, sz.tag(), if pn.pet { "p" } else { "s" });
        if made.insert(new_tpl.clone(), ()).is_none() {
            templates.push((new_tpl.clone(), pn.tpl.clone(), parts));
        }
        panel_edits.push((pn.file.clone(), pn.top.clone(), pn.item.clone(), new_tpl, dw, dh));
    }

    // pack the pieces into texture pages (shelves, tallest first)
    let mut items = std::mem::take(&mut bank.items);
    // ties by name: pieces are added in hash map order, and the same input must pack the same way
    items.sort_by(|a, b| b.1.height().cmp(&a.1.height()).then(b.1.width().cmp(&a.1.width())).then(a.0.cmp(&b.0)));
    let mut pages: Vec<RgbaImage> = vec![];
    let mut placed: Vec<(String, usize, u32, u32, u32, u32)> = vec![];
    let (mut x, mut y, mut row) = (0u32, 0u32, 0u32);
    for (name, img) in &items {
        let (w, h) = img.dimensions();
        if pages.is_empty() || x + w > PAGE {
            x = 0;
            y += row + if pages.is_empty() { 0 } else { 1 };
            row = 0;
        }
        if pages.is_empty() || y + h > PAGE {
            pages.push(RgbaImage::new(PAGE, PAGE));
            x = 0;
            y = 0;
            row = 0;
        }
        let pg = pages.len() - 1;
        crate::img::ops::blit(&mut pages[pg], img, x as i64, y as i64);
        placed.push((name.clone(), pg, x, y, w, h));
        x += w + 1;
        row = row.max(h);
    }
    let names: Vec<String> = (0..pages.len()).map(|i| format!("eqlf_ornate{i}.tga")).collect();
    let n_pages = pages.len();
    b.in_part("exact", |b| -> Result<()> {
        for (i, pg) in pages.into_iter().enumerate() {
            b.register_texture(&names[i], pg, false)?;
        }
        Ok(())
    })?;
    for (name, pg, x, y, w, h) in &placed {
        b.add_anim(name, &[(names[*pg].clone(), *x, *y, *w, *h, 1000)])?;
    }

    // the per-window templates: copies of each window's own template with
    // the new frame pieces
    let xt = b.fs.xml("EQUI_Templates.xml")?;
    let nl = xt.nl;
    let mut out = String::new();
    for (name, base, parts) in &templates {
        let full = &tpl_body[base];
        let mut tt = rx(&format!(r#"item\s*=\s*"{}""#, crate::xml::esc(base))).replacen(full.as_bytes(), 1, format!("item=\"{name}\"").as_bytes()).into_owned();
        let border = rx(r"(?s)<Border>(.*?)</Border>");
        let new_border = |body: &str| {
            let mut s = body.to_string();
            for (tag, anim) in parts {
                let r = rx(&format!(r"<{tag}>[^<]*</{tag}>"));
                if r.is_match(s.as_bytes()) {
                    s = crate::xml::latin1(&r.replacen(s.as_bytes(), 1, format!("<{tag}>{anim}</{tag}>").as_bytes()));
                } else {
                    s = format!("{s}\t<{tag}>{anim}</{tag}>{nl}\t\t");
                }
            }
            s
        };
        if let Some(c) = border.captures(&tt) {
            let body = cap(&c, 1);
            let m = c.get(0).unwrap();
            let rep = format!("<Border>{}</Border>", new_border(&body));
            tt.splice(m.start()..m.end(), rep.into_bytes());
        } else {
            let pos = crate::xml::find(&tt, b"</WindowDrawTemplate>").unwrap_or(tt.len());
            let rep = format!("\t<Border>{nl}\t\t\t{}</Border>{nl}\t", new_border(""));
            tt.splice(pos..pos, rep.into_bytes());
        }
        out += &format!("\t{}{nl}", crate::xml::latin1(&tt).trim());
    }
    let pos = xt.t.windows(6).rposition(|w| w == b"</XML>").unwrap_or(xt.t.len());
    xt.splice(pos, pos, out.as_bytes());

    // point each window at its template and grow it by the extra thickness
    for (file, item, tpl, w, h, dw, dh, add_border) in &edits {
        let x = b.fs.xml(file)?;
        x.set(item, "DrawTemplate", tpl);
        if x.get(item, "LockedDrawTemplate").is_some() {
            x.set(item, "LockedDrawTemplate", tpl);
        }
        if *add_border {
            x.set(item, "Style_Border", "true");
        }
        x.set_size(item, *w, *h);
        super::group::bump_group_sizes(x, item, *dw, *dh);
        for (tag, d) in [("MinHSize", dw), ("MaxHSize", dw), ("MinVSize", dh), ("MaxVSize", dh)] {
            if let Some(v) = x.get(item, tag).and_then(|v| v.parse::<i64>().ok()) {
                if v > 0 && *d != 0 {
                    x.set(item, tag, v + d);
                }
            }
        }
    }
    for (file, top, item, tpl, dw, dh) in &panel_edits {
        let x = b.fs.xml(file)?;
        x.set(item, "DrawTemplate", tpl);
        if let Some((w, h)) = x.get_size(top) {
            x.set_size(top, w + dw, h + dh);
        }
        for (tag, d) in [("MinHSize", dw), ("MaxHSize", dw), ("MinVSize", dh), ("MaxVSize", dh)] {
            if let Some(v) = x.get(top, tag).and_then(|v| v.parse::<i64>().ok()) {
                if v > 0 && *d != 0 {
                    x.set(top, tag, v + d);
                }
            }
        }
    }
    b.say(format!(
        "ornate borders: {deco} with {corner} corners on {} windows ({} thick, {} medium, {} slim), {} window sizes, {} pieces on {n_pages} textures",
        edits.len() + panel_edits.len(),
        counts[0],
        counts[1],
        counts[2],
        templates.len(),
        placed.len()
    ));
    Ok(())
}

/// The ornate frame for a preview window (w x h): its 12 pieces by border
/// tag, painted at the frame size a window that size would get.
pub fn preview_pieces(b: &mut Builder, w: u32, h: u32, titled: bool, title_h: u32) -> HashMap<String, RgbaImage> {
    let tr = trim(b);
    let class = b.recipe.palette.preset.strip_prefix("fantasy-").unwrap_or("").to_string();
    let (cd, cc) = O::class_style(&class);
    let deco = Some(b.recipe.frames.ornate_deco.clone()).filter(|d| O::DECOS.contains(&d.as_str())).unwrap_or_else(|| cd.to_string());
    let corner = Some(b.recipe.frames.ornate_corner.clone()).filter(|d| O::CORNERS.contains(&d.as_str())).unwrap_or_else(|| cc.to_string());
    let st = Style::new(&tr, &deco, &corner);
    let mut bank = Bank { st: &st, tiles: HashMap::new(), crests: HashMap::new(), items: vec![], have: HashMap::new() };
    let sz = spec_for("", w as i64, h as i64, titled, title_h as i64);
    let parts = bank.window_parts(sz, w as i64, h as i64, titled, title_h as i64, true);
    let imgs: HashMap<String, RgbaImage> = bank.items.into_iter().collect();
    parts.into_iter().filter_map(|(k, v)| imgs.get(&v).map(|i| (k.to_string(), i.clone()))).collect()
}
