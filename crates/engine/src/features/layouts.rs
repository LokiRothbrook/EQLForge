//! Designed HUD layouts in default<res>.ini (used with `/loadskin Name 0`).
//! Every window is written as its top-left corner in screen % (XRef=left,
//! YRef=top: the form the client reads unambiguously) plus its real size
//! from the skin's XML. Port of extras.py `hud_plan` / `write_layouts`.

use crate::build::Builder;
use crate::xml::{cap, latin1, mask_comments, rx};
use anyhow::Result;
use std::collections::HashMap;

type Plan = Vec<(String, (&'static str, &'static str, i64, i64, Option<i64>, Option<i64>, Option<i64>))>;

const RES: [(&str, i64, i64); 4] =
    [("default720.ini", 1280, 720), ("default1080.ini", 1920, 1080), ("default1440.ini", 2560, 1440), ("default4k.ini", 3840, 2160)];
const PET_W: i64 = 280;

fn bank_window_width(n: i64) -> i64 {
    6 * 2 + (n - 1) * 41 + 36 + 4 + 12
}

fn hud_plan(sw: i64, sh: i64, inv_w: i64, bank_w: Option<i64>, bigbank_w: i64, player: (i64, i64)) -> Plan {
    let (hb_w, hb_h) = (525, 52);
    // the player window's real size (EQL Forge layouts can be wider or taller)
    let (pw, ph) = player;
    let gap = 8;
    let mut p: Plan = vec![];
    let mut add = |k: String, v| p.push((k, v));
    add("HotButtonWnd".into(), ("center", "bottom", 0, gap, Some(hb_w), Some(hb_h), Some(1)));
    add("HotButtonWnd2".into(), ("center", "bottom", 0, gap + hb_h + 4, Some(hb_w), Some(hb_h), Some(1)));
    let st_h = 53;
    let st_y = gap + 2 * hb_h + 4 + 6;
    for v in ["", "_1", "_2"] {
        add(format!("StanceWnd{v}"), ("center", "bottom", 0, st_y, Some(hb_w), Some(st_h), None));
    }
    let bar_top = st_y + st_h + 6;
    for v in std::iter::once(String::new()).chain((1..7).map(|i| format!("_{i}"))) {
        add(format!("PlayerWindow{v}"), ("center", "bottom", -(pw / 2 + 14), bar_top, None, None, None));
        add(format!("TargetWindow{v}"), ("center", "bottom", 336 / 2 + 14, bar_top, None, None, None));
    }
    for v in ["", "_1"] {
        add(format!("CastingWindow{v}"), ("center", "bottom", 0, bar_top + ph + 12, None, None, None));
        add(format!("TargetOfTargetWindow{v}"), ("center", "bottom", 336 + 140, bar_top + 40, None, None, None));
    }
    add("MainChat".into(), ("left", "bottom", 0, 0, Some(540), Some(250), None));
    add("CastSpellWnd".into(), ("left", "center", 0, -40, Some(52), Some(624), Some(1)));
    for v in ["_1", "_2", "_3"] {
        add(format!("CastSpellWnd{v}"), ("left", "center", 0, -40, Some(52), Some(624), None));
    }
    let g_y = (sh as f64 * 0.16) as i64;
    add("GroupWindow".into(), ("left", "top", 60, g_y, None, None, Some(1)));
    add("ExtendedTargetWnd".into(), ("left", "top", 60, g_y + 270, None, None, None));
    for v in ["", "_1", "_2", "_3"] {
        add(format!("PetInfoWindow{v}"), ("left", "top", 236, g_y, Some(PET_W), None, None));
    }
    add("CompassWindow".into(), ("center", "top", 0, 6, None, None, Some(1)));
    for v in std::iter::once(String::new()).chain((1..9).map(|i| format!("_{i}"))) {
        add(format!("MapViewWnd{v}"), ("right", "top", 8, 70, Some(380), Some(380), None));
    }
    let inv_x = -((sw as f64 * 0.17) as i64);
    for v in ["", "_1", "_2"] {
        add(format!("InventoryWindow{v}"), ("center", "center", inv_x, -20, None, None, None));
    }
    let inv_right = sw / 2 + inv_x + inv_w / 2;
    for i in 0..12 {
        let cx = inv_right + 14 + 48 + (i % 6) * 100;
        let cy = sh / 2 - 230 + 97 + (i / 6) * 202;
        add(format!("BagInv{}", i + 1), ("center", "center", cx - sw / 2, cy - sh / 2, Some(96), Some(194), None));
    }
    let bank_left = sw / 2 - (sw as f64 * 0.24) as i64 - bigbank_w / 2;
    let bank_w = bank_w.unwrap_or_else(|| bank_window_width(16));
    add("BigBankWnd".into(), ("center", "center", -((sw as f64 * 0.24) as i64), -((sh as f64 * 0.12) as i64), None, None, None));
    add("BankWnd".into(), ("center", "center", bank_left + bank_w / 2 - sw / 2, -((sh as f64 * 0.12) as i64), None, None, None));
    let bank_right = bank_left + bank_w;
    for i in 0..24 {
        let cx = bank_right + 14 + 48 + (i % 6) * 100;
        let cy = 60 + 97 + (i / 6) * 202;
        add(format!("BagBank{}", i + 1), ("center", "center", cx - sw / 2, cy - sh / 2, Some(96), Some(194), None));
    }
    p
}

/// {(file lower, screen item): (w, h)} for every top-level Screen.
fn window_sizes(files: &[(String, Vec<u8>)]) -> HashMap<(String, String), (i64, i64)> {
    let mut out = HashMap::new();
    let open = rx(r#"<Screen\s+item\s*=\s*"([^"]+)"\s*>"#);
    let size = rx(r"<Size>\s*<CX>(\d+)</CX>\s*<CY>(\d+)</CY>");
    for (f, t) in files {
        let m = mask_comments(t);
        let mut pos = 0;
        while let Some(c) = open.captures_at(&m, pos) {
            let g = c.get(0).unwrap();
            let Some(rel) = crate::xml::find(&m[g.end()..], b"</Screen>") else { break };
            let body = &m[g.end()..g.end() + rel];
            if let Some(s) = size.captures(body) {
                if crate::xml::find(body, b"<RelativePosition>true").is_none() {
                    out.insert((f.to_ascii_lowercase(), cap(&c, 1)), (cap(&s, 1).parse().unwrap_or(0), cap(&s, 2).parse().unwrap_or(0)));
                }
            }
            pos = g.end() + rel + 9;
        }
    }
    out
}

fn section_size(sizes: &HashMap<(String, String), (i64, i64)>, sec: &str) -> Option<(i64, i64)> {
    if let Some((base, num)) = sec.split_once('_') {
        if num.chars().all(|c| c.is_ascii_digit()) {
            if let Some(r) = sizes.get(&(format!("equi_{base}{num}.xml").to_ascii_lowercase(), base.to_string())) {
                return Some(*r);
            }
        }
    }
    if let Some(r) = sizes.get(&(format!("equi_{sec}.xml").to_ascii_lowercase(), sec.to_string())) {
        return Some(*r);
    }
    let hits: Vec<_> = sizes.iter().filter(|((_, it), _)| it == sec).map(|(_, v)| *v).collect();
    if hits.len() == 1 {
        Some(hits[0])
    } else {
        None
    }
}

/// Each planned window's top-left corner and size on a `sw` x `sh` screen:
/// (section, left, top, width, height, Show).
fn placements(ours: &HashMap<(String, String), (i64, i64)>, sw: i64, sh: i64) -> Vec<(String, f64, f64, i64, i64, Option<i64>)> {
    let sz = |sec: &str| section_size(ours, sec).map(|s| s.0);
    let plan = hud_plan(
        sw,
        sh,
        sz("InventoryWindow").unwrap_or(632),
        sz("BankWnd"),
        sz("BigBankWnd").unwrap_or(1007),
        section_size(ours, "PlayerWindow").unwrap_or((336, 193)),
    );
    let mut out = vec![];
    for (sec, (xr, yr, x, y, w, h, show)) in plan {
        let real = section_size(ours, &sec);
        let w = w.or(real.map(|r| r.0));
        let h = h.or(real.map(|r| r.1));
        let (Some(w), Some(h)) = (w, h) else { continue };
        if w == 0 || h == 0 {
            continue;
        }
        let left = match xr {
            "left" => x as f64,
            "right" => (sw - x - w) as f64,
            _ => sw as f64 / 2.0 + x as f64 - w as f64 / 2.0,
        };
        let top = match yr {
            "top" => y as f64,
            "bottom" => (sh - y - h) as f64,
            _ => sh as f64 / 2.0 + y as f64 - h as f64 / 2.0,
        };
        let left = left.clamp(0.0, (sw - w).max(0) as f64);
        let top = top.clamp(0.0, (sh - h).max(0) as f64);
        out.push((sec, left, top, w, h, show));
    }
    out
}

fn xml_files(b: &mut Builder) -> Vec<(String, Vec<u8>)> {
    let names: Vec<String> = b.fs.xml_names().into_iter().filter(|n| n.starts_with("EQUI_")).collect();
    names.into_iter().filter_map(|n| b.fs.xml(&n).ok().map(|x| (n.clone(), x.t.clone()))).collect()
}

/// Where the designed layout puts each window on a `sw` x `sh` screen, for
/// the preview: (section, x, y, width, height, open by default).
pub fn preview_boxes(b: &mut Builder, sw: i64, sh: i64) -> Vec<(String, i64, i64, i64, i64, bool)> {
    let ours = window_sizes(&xml_files(b));
    placements(&ours, sw, sh).into_iter().map(|(s, x, y, w, h, show)| (s, x as i64, y as i64, w, h, show == Some(1))).collect()
}

pub fn write_layouts(b: &mut Builder) -> Result<()> {
    let names: Vec<String> = b.fs.xml_names().into_iter().filter(|n| n.starts_with("EQUI_")).collect();
    let mut ours_files = vec![];
    let mut stock_files = vec![];
    for n in &names {
        if let Ok(x) = b.fs.xml(n) {
            ours_files.push((n.clone(), x.t.clone()));
        }
        if b.fs.files.contains_key(&n.to_ascii_lowercase()) {
            if let Ok(raw) = crate::disk::read(&b.fs.src.join(b.fs.real_name(n).unwrap())) {
                stock_files.push((n.clone(), raw));
            }
        }
    }
    let ours = window_sizes(&ours_files);
    let stock = window_sizes(&stock_files);
    let skin_name = b.recipe.name.clone();
    let mut written = 0;
    for (fname, sw, sh) in RES {
        let Some(real) = b.fs.real_name(fname) else { continue };
        let raw = b.fs.read_raw(&real)?;
        let t = latin1(&raw);
        let nl = if t.contains("\r\n") { "\r\n" } else { "\n" };
        let mut lines: Vec<String> = t.split(nl).map(|s| s.to_string()).collect();
        let index = |lines: &Vec<String>| {
            let mut s: Vec<(String, usize, usize)> = vec![];
            for (i, l) in lines.iter().enumerate() {
                let tr = l.trim();
                if tr.starts_with('[') && tr.ends_with(']') {
                    s.push((tr[1..tr.len() - 1].to_string(), i, i));
                } else if let Some(last) = s.last_mut() {
                    last.2 = i;
                }
            }
            s
        };
        let setkv = |lines: &mut Vec<String>, sec: &str, key: &str, val: String| {
            let secs = index(lines);
            match secs.iter().find(|s| s.0 == sec) {
                Some((_, s, e)) => {
                    for line in &mut lines[s + 1..=*e] {
                        if line.split('=').next() == Some(key) {
                            *line = format!("{key}={val}");
                            return;
                        }
                    }
                    lines.insert(e + 1, format!("{key}={val}"));
                }
                None => {
                    lines.push(format!("[{sec}]"));
                    lines.push(format!("{key}={val}"));
                }
            }
        };
        setkv(&mut lines, "Main", "UISkin", skin_name.clone());
        let mut placed = std::collections::HashSet::new();
        for (sec, left, top, w, h, show) in placements(&ours, sw, sh) {
            setkv(&mut lines, &sec, "XRef", "left".into());
            setkv(&mut lines, &sec, "YRef", "top".into());
            setkv(&mut lines, &sec, "XPos", format!("{:.6}%", left / sw as f64 * 100.0));
            setkv(&mut lines, &sec, "YPos", format!("{:.6}%", top / sh as f64 * 100.0));
            setkv(&mut lines, &sec, "Width", w.to_string());
            setkv(&mut lines, &sec, "Height", h.to_string());
            if let Some(s) = show {
                setkv(&mut lines, &sec, "Show", s.to_string());
            }
            placed.insert(sec);
        }
        // windows the skin re-sized but doesn't place: use the new size too
        let all: Vec<String> = index(&lines).into_iter().map(|s| s.0).collect();
        for sec in all {
            if placed.contains(&sec) {
                continue;
            }
            let has_width = {
                let s = index(&lines);
                let (_, a, e) = s.iter().find(|x| x.0 == sec).cloned().unwrap();
                (a + 1..=e).any(|j| lines[j].starts_with("Width="))
            };
            if !has_width {
                continue;
            }
            if let (Some(r), Some(o)) = (section_size(&ours, &sec), section_size(&stock, &sec)) {
                if r != o {
                    setkv(&mut lines, &sec, "Width", r.0.to_string());
                    setkv(&mut lines, &sec, "Height", r.1.to_string());
                }
            }
        }
        b.fs.add_file(&real, crate::xml::to_latin1(&lines.join(nl)));
        written += 1;
    }
    b.say(format!("designed HUD layouts for {written} resolutions"));
    Ok(())
}
