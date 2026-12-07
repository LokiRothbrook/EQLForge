//! Finding and checking the player's EverQuest Legends install.

use anyhow::{bail, Result};
use serde::Serialize;
use std::path::{Path, PathBuf};

/// Case-insensitive child lookup (game folders under Wine keep Windows casing).
pub fn child_ci(dir: &Path, name: &str) -> Option<PathBuf> {
    let p = dir.join(name);
    if p.exists() {
        return Some(p);
    }
    std::fs::read_dir(dir).ok()?.flatten().map(|e| e.path()).find(|p| {
        p.file_name().map(|n| n.to_string_lossy().eq_ignore_ascii_case(name)).unwrap_or(false)
    })
}

pub fn uifiles(game: &Path) -> PathBuf {
    child_ci(game, "uifiles").unwrap_or_else(|| game.join("uifiles"))
}

pub fn find_skin(game: &Path, skin: &str) -> Result<PathBuf> {
    let ui = uifiles(game);
    match child_ci(&ui, skin) {
        Some(p) if p.is_dir() => Ok(p),
        _ => bail!("the game's '{skin}' skin was not found in {}", ui.display()),
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallInfo {
    pub path: PathBuf,
    pub ok: bool,
    /// What's wrong, in plain words, when `ok` is false.
    pub problem: Option<String>,
    pub has_default_modern: bool,
    pub has_eqgame: bool,
    /// Skins in uifiles/ (stock and custom).
    pub skins: Vec<String>,
    /// Skins EQL Forge built (have our recipe file).
    pub forged: Vec<String>,
    /// Characters with UI settings files (UI_<name>_<server>.ini).
    pub characters: Vec<String>,
    /// Fingerprint of default_modern (changes when a patch updates it).
    pub stock_fingerprint: Option<String>,
}

/// Check a folder the player picked (or we detected).
pub fn inspect(path: &Path) -> InstallInfo {
    let mut info = InstallInfo {
        path: path.to_path_buf(),
        ok: false,
        problem: None,
        has_default_modern: false,
        has_eqgame: child_ci(path, "eqgame.exe").is_some(),
        skins: vec![],
        forged: vec![],
        characters: vec![],
        stock_fingerprint: None,
    };
    if !path.is_dir() {
        info.problem = Some("That folder doesn't exist.".into());
        return info;
    }
    let ui = uifiles(path);
    if !ui.is_dir() {
        info.problem = Some(
            "No 'uifiles' folder here. Pick the EverQuest Legends folder itself (the one with eqgame.exe in it).".into(),
        );
        return info;
    }
    if let Ok(rd) = std::fs::read_dir(&ui) {
        for e in rd.flatten() {
            if e.path().is_dir() {
                let n = e.file_name().to_string_lossy().to_string();
                if n.starts_with('.') {
                    continue;
                }
                if e.path().join(crate::skin::MARKER).exists() {
                    info.forged.push(n.clone());
                }
                info.skins.push(n);
            }
        }
    }
    info.skins.sort_by_key(|s| s.to_ascii_lowercase());
    info.forged.sort_by_key(|s| s.to_ascii_lowercase());
    match child_ci(&ui, "default_modern") {
        Some(dm) if child_ci(&dm, "EQUI.xml").is_some() => {
            info.has_default_modern = true;
            info.stock_fingerprint = fingerprint(&dm).ok();
        }
        _ => {
            info.problem = Some("This install has no 'default_modern' skin, which EQL Forge builds from. Run the game's patcher and try again.".into());
            return info;
        }
    }
    info.characters = crate::settings::characters(path);
    info.ok = true;
    info
}

/// Hash of every default_modern file's name, size and the XML contents.
/// Cheap enough to run at startup; changes whenever a patch touches the UI.
pub fn fingerprint(dir: &Path) -> Result<String> {
    use sha2::{Digest, Sha256};
    let mut names: Vec<PathBuf> = std::fs::read_dir(dir)?.flatten().map(|e| e.path()).collect();
    names.sort();
    let mut h = Sha256::new();
    for p in names {
        let n = p.file_name().unwrap().to_string_lossy().to_string();
        if n.ends_with(":crc") {
            continue;
        }
        let len = p.metadata().map(|m| m.len()).unwrap_or(0);
        h.update(n.as_bytes());
        h.update(len.to_le_bytes());
        if n.to_ascii_lowercase().ends_with(".xml") {
            if let Ok(d) = std::fs::read(&p) {
                h.update(&d);
            }
        }
    }
    Ok(hex::encode(&h.finalize()[..12]))
}

/// True when a name or path looks like it belongs to Legends (and not another EverQuest).
fn legendish(s: &str) -> bool {
    s.to_ascii_lowercase().contains("legend")
}

/// Walks up from a file or folder to the game folder (the one holding eqgame.exe and uifiles).
fn game_root(p: &Path) -> Option<PathBuf> {
    let mut cur = if p.is_dir() { Some(p) } else { p.parent() };
    for _ in 0..5 {
        let d = cur?;
        if child_ci(d, "eqgame.exe").is_some() && child_ci(d, "uifiles").is_some() {
            return Some(d.to_path_buf());
        }
        cur = d.parent();
    }
    None
}

fn unquote(v: &str) -> String {
    let v = v.trim();
    let v = v.strip_prefix('"').and_then(|x| x.strip_suffix('"')).unwrap_or(v);
    let v = v.strip_prefix('\'').and_then(|x| x.strip_suffix('\'')).unwrap_or(v);
    v.to_string()
}

/// What a Lutris game record says about where the game lives.
#[derive(Debug, Default, PartialEq)]
pub struct LutrisGame {
    pub name: String,
    pub slug: String,
    pub exe: Option<String>,
    pub prefix: Option<String>,
    pub working_dir: Option<String>,
}

/// Reads the few keys we need from a Lutris game .yml (top-level `name`, `game_slug`, and `exe`,
/// `prefix`, `working_dir` inside the `game:` block) without a YAML library.
pub fn parse_lutris(text: &str) -> LutrisGame {
    let mut g = LutrisGame::default();
    let mut in_game = false;
    for line in text.lines() {
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        let indented = line.starts_with(' ') || line.starts_with('\t');
        let Some((k, v)) = line.trim().split_once(':') else { continue };
        let v = unquote(v);
        if !indented {
            in_game = k == "game";
            match k {
                "name" => g.name = v,
                "game_slug" => g.slug = v,
                _ => {}
            }
        } else if in_game && !v.is_empty() {
            match k {
                "exe" => g.exe = Some(v),
                "prefix" => g.prefix = Some(v),
                "working_dir" => g.working_dir = Some(v),
                _ => {}
            }
        }
    }
    g
}

/// One Uninstall registry entry: value names (lowercase) to values.
type RegEntry = std::collections::HashMap<String, String>;

/// Uninstall entries from a Wine registry file (user.reg / system.reg).
pub fn parse_wine_reg(text: &str) -> Vec<RegEntry> {
    let mut out = vec![];
    let mut cur: Option<RegEntry> = None;
    for line in text.lines() {
        if line.starts_with('[') {
            out.extend(cur.take());
            if line.to_ascii_lowercase().contains("\\\\uninstall\\\\") {
                cur = Some(RegEntry::new());
            }
        } else if let Some(e) = cur.as_mut() {
            let Some(rest) = line.strip_prefix('"') else { continue };
            let Some((name, val)) = rest.split_once("\"=") else { continue };
            let Some(val) = val.strip_prefix('"').and_then(|v| v.strip_suffix('"')) else { continue };
            e.insert(name.to_ascii_lowercase(), val.replace("\\\\", "\u{0}").replace("\\\"", "\"").replace('\u{0}', "\\"));
        }
    }
    out.extend(cur);
    out
}

/// Uninstall entries from `reg query <key> /s` output (Windows).
pub fn parse_reg_query(text: &str) -> Vec<RegEntry> {
    let mut out = vec![];
    let mut cur: Option<RegEntry> = None;
    for line in text.lines() {
        if line.starts_with("HKEY_") {
            out.extend(cur.take());
            cur = Some(RegEntry::new());
        } else if let Some(e) = cur.as_mut() {
            let t = line.trim();
            let Some(i) = t.find("    REG_") else { continue };
            let name = t[..i].trim();
            let rest = t[i + 4..].trim_start();
            let val = rest.split_once(char::is_whitespace).map(|(_, v)| v.trim()).unwrap_or("");
            e.insert(name.to_ascii_lowercase(), val.to_string());
        }
    }
    out.extend(cur);
    out
}

/// The folder part of a registry path value: drops quotes, arguments, an icon index, and the
/// file name when the value points at a file.
fn win_folder(v: &str, is_file: bool) -> Option<String> {
    let mut s = v.trim();
    if let Some(r) = s.strip_prefix('"') {
        s = r.split('"').next().unwrap_or(r);
    }
    if let Some(i) = s.rfind(',') {
        if s[i + 1..].trim().parse::<i32>().is_ok() {
            s = &s[..i];
        }
    }
    let low = s.to_ascii_lowercase();
    if let Some(i) = low.find(".exe") {
        s = &s[..i + 4];
    }
    if is_file {
        s = &s[..s.rfind('\\')?];
    }
    let s = s.trim_end_matches('\\');
    (s.len() >= 3 && s.as_bytes()[1] == b':').then(|| s.to_string())
}

/// Windows folders the Legends uninstall entries point at (the Daybreak installer writes
/// `DGC-EverQuest Legends` with DisplayIcon and UninstallString, sometimes InstallLocation).
pub fn eql_folders(entries: &[RegEntry]) -> Vec<String> {
    let mut out = vec![];
    for e in entries {
        let name = e.get("displayname").map(|n| n.to_ascii_lowercase()).unwrap_or_default();
        if !(name.contains("everquest") && name.contains("legend")) {
            continue;
        }
        let found = e
            .get("installlocation")
            .and_then(|v| win_folder(v, false))
            .or_else(|| e.get("displayicon").and_then(|v| win_folder(v, true)))
            .or_else(|| e.get("uninstallstring").and_then(|v| win_folder(v, true)));
        if let Some(f) = found {
            if !out.contains(&f) {
                out.push(f);
            }
        }
    }
    out
}

/// A Windows path inside a Wine prefix, matching each part without regard to case.
fn wine_path(prefix: &Path, win: &str) -> Option<PathBuf> {
    let drive = win.get(..1)?.to_ascii_lowercase();
    let mut p = if drive == "c" { prefix.join("drive_c") } else { prefix.join("dosdevices").join(format!("{drive}:")) };
    for part in win.get(2..)?.split('\\').filter(|x| !x.is_empty()) {
        p = child_ci(&p, part)?;
    }
    Some(p)
}

/// Strings in a JSON file: Wine prefixes (`winePrefix`) and absolute paths that mention Legends.
fn json_paths(v: &serde_json::Value, key: &str, prefixes: &mut Vec<PathBuf>, paths: &mut Vec<PathBuf>) {
    match v {
        serde_json::Value::Object(m) => m.iter().for_each(|(k, x)| json_paths(x, k, prefixes, paths)),
        serde_json::Value::Array(a) => a.iter().for_each(|x| json_paths(x, key, prefixes, paths)),
        serde_json::Value::String(s) if s.starts_with('/') => {
            if key.eq_ignore_ascii_case("winePrefix") {
                prefixes.push(PathBuf::from(s));
            } else if legendish(s) {
                paths.push(PathBuf::from(s));
            }
        }
        _ => {}
    }
}

fn files_in(dir: &Path, ext: &str) -> Vec<PathBuf> {
    std::fs::read_dir(dir)
        .map(|rd| rd.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case(ext))).collect())
        .unwrap_or_default()
}

/// What the launchers on this machine record: (game files or folders, Wine prefixes).
fn launcher_records(home: &Path) -> (Vec<PathBuf>, Vec<PathBuf>) {
    let (mut paths, mut prefixes) = (vec![], vec![]);
    // Lutris: one .yml per installed game
    for dir in [home.join(".local/share/lutris/games"), home.join(".config/lutris/games"), home.join(".var/app/net.lutris.Lutris/data/lutris/games")] {
        for f in files_in(&dir, "yml") {
            let Ok(text) = std::fs::read_to_string(&f) else { continue };
            let g = parse_lutris(&text);
            let prefix = g.prefix.as_ref().map(PathBuf::from);
            if let Some(p) = &prefix {
                prefixes.push(p.clone());
            }
            let is_eql = legendish(&g.name) || legendish(&g.slug) || g.exe.as_deref().is_some_and(legendish) || g.working_dir.as_deref().is_some_and(legendish);
            if !is_eql {
                continue;
            }
            for v in [&g.exe, &g.working_dir].into_iter().flatten() {
                let p = PathBuf::from(v);
                paths.push(match (&prefix, p.is_absolute()) {
                    (Some(pre), false) => pre.join(p),
                    _ => p,
                });
            }
        }
    }
    // Bottles: each bottle is a prefix; programs added to it are listed in bottle.yml
    for root in [home.join(".var/app/com.usebottles.bottles/data/bottles/bottles"), home.join(".local/share/bottles/bottles")] {
        let Ok(rd) = std::fs::read_dir(&root) else { continue };
        for b in rd.flatten().map(|e| e.path()) {
            if let Ok(text) = std::fs::read_to_string(b.join("bottle.yml")) {
                for line in text.lines() {
                    let t = line.trim().trim_start_matches("- ");
                    if let Some(v) = t.strip_prefix("path:") {
                        let v = unquote(v);
                        if v.starts_with('/') && legendish(&v) {
                            paths.push(PathBuf::from(v));
                        }
                    }
                }
            }
            prefixes.push(b);
        }
    }
    // Heroic: added games and per-game settings (which hold the Wine prefix)
    for cfg in [home.join(".config/heroic"), home.join(".var/app/com.heroicgameslauncher.hgl/config/heroic")] {
        let mut files = files_in(&cfg.join("GamesConfig"), "json");
        files.push(cfg.join("sideload_apps/library.json"));
        for f in files {
            if let Some(v) = std::fs::read_to_string(&f).ok().and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok()) {
                json_paths(&v, "", &mut prefixes, &mut paths);
            }
        }
    }
    (paths, prefixes)
}

/// Steam's compatdata folders in every Steam library (each child holds a Proton prefix in `pfx`).
fn steam_compatdata(home: &Path) -> Vec<PathBuf> {
    let mut libs = vec![home.join(".steam/steam"), home.join(".local/share/Steam"), home.join(".var/app/com.valvesoftware.Steam/data/Steam")];
    for root in libs.clone() {
        if let Ok(text) = std::fs::read_to_string(root.join("steamapps/libraryfolders.vdf")) {
            for line in text.lines() {
                let parts: Vec<&str> = line.split('"').collect();
                if parts.len() >= 4 && parts[1].eq_ignore_ascii_case("path") {
                    libs.push(PathBuf::from(parts[3]));
                }
            }
        }
    }
    libs.into_iter().map(|l| l.join("steamapps/compatdata")).collect()
}

/// Legends folders inside one Wine prefix: what its own registry says the installer wrote, then
/// folders named like the game near the top of drive_c.
fn search_prefix(pfx: &Path, out: &mut Vec<PathBuf>) {
    let Some(c) = child_ci(pfx, "drive_c") else { return };
    if let Ok(text) = std::fs::read_to_string(pfx.join("user.reg")) {
        if legendish(&text) {
            out.extend(eql_folders(&parse_wine_reg(&text)).iter().filter_map(|w| wine_path(pfx, w)));
        }
    }
    let mut roots = vec![c.clone()];
    for sub in ["users/Public/Daybreak Game Company/Installed Games", "Daybreak Game Company/Installed Games"] {
        roots.push(c.join(sub));
    }
    if let Ok(rd) = std::fs::read_dir(&c) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_ascii_lowercase();
            if e.path().is_dir() && !["windows", "users", "programdata"].contains(&n.as_str()) {
                roots.push(e.path());
            }
        }
    }
    for r in roots {
        let Ok(rd) = std::fs::read_dir(&r) else { continue };
        for e in rd.flatten() {
            if legendish(&e.file_name().to_string_lossy()) && e.path().is_dir() {
                out.push(e.path());
            }
        }
    }
}

/// Legends folders the Windows registry's Uninstall entries point at.
#[cfg(windows)]
fn windows_registry() -> Vec<PathBuf> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let keys = [
        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall",
        r"HKLM\Software\Microsoft\Windows\CurrentVersion\Uninstall",
        r"HKLM\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall",
    ];
    let mut out = vec![];
    for k in keys {
        if let Ok(o) = std::process::Command::new("reg").args(["query", k, "/s"]).creation_flags(CREATE_NO_WINDOW).output() {
            out.extend(eql_folders(&parse_reg_query(&String::from_utf8_lossy(&o.stdout))).into_iter().map(PathBuf::from));
        }
    }
    out
}

#[cfg(not(windows))]
fn windows_registry() -> Vec<PathBuf> {
    vec![]
}

/// Installs on this machine: first where the launchers and the game's installer recorded them,
/// then the usual folders as a fallback. Only folders with the game's default_modern UI are kept.
pub fn detect() -> Vec<InstallInfo> {
    let mut cands: Vec<PathBuf> = vec![];
    let names = ["EverQuest-Legends", "EverQuest Legends", "EverQuestLegends"];
    let home = dirs::home_dir().unwrap_or_default();
    if cfg!(windows) {
        cands.extend(windows_registry());
        for drive in ["C:", "D:", "E:", "F:", "G:"] {
            for base in ["", "\\Games", "\\Program Files", "\\Program Files (x86)", "\\Users\\Public\\Daybreak Game Company\\Installed Games", "\\Daybreak Game Company\\Installed Games"] {
                for n in names {
                    cands.push(PathBuf::from(format!("{drive}{base}\\{n}")));
                }
            }
        }
    } else {
        let (paths, mut prefixes) = launcher_records(&home);
        cands.extend(paths);
        // Fallback: plain ~/.wine, folders of prefixes in the usual places, Steam/Proton
        prefixes.push(home.join(".wine"));
        for root in [home.join("Games"), home.join("Games/Lutris"), home.join("Games/Heroic/Prefixes")] {
            if let Ok(rd) = std::fs::read_dir(&root) {
                prefixes.extend(rd.flatten().map(|e| e.path()));
            }
        }
        for compat in steam_compatdata(&home) {
            if let Ok(rd) = std::fs::read_dir(&compat) {
                prefixes.extend(rd.flatten().map(|e| e.path().join("pfx")));
            }
        }
        let mut seen_pfx = std::collections::HashSet::new();
        for pfx in prefixes {
            if seen_pfx.insert(pfx.canonicalize().unwrap_or(pfx.clone())) {
                search_prefix(&pfx, &mut cands);
            }
        }
    }
    let mut seen = std::collections::HashSet::new();
    cands
        .into_iter()
        .filter_map(|p| game_root(&p))
        .filter(|p| seen.insert(p.canonicalize().unwrap_or(p.clone())))
        .map(|p| inspect(&p))
        .filter(|i| i.has_default_modern)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lutris_record_read() {
        let g = parse_lutris("game:\n  exe: /mnt/x/drive_c/Games/EverQuest-Legends/LaunchPad.exe\n  prefix: '/mnt/x'\ngame_slug: everquest-legends\nname: Everquest Legends\nsystem:\n  exe: nope\n");
        assert_eq!(g.exe.as_deref(), Some("/mnt/x/drive_c/Games/EverQuest-Legends/LaunchPad.exe"));
        assert_eq!(g.prefix.as_deref(), Some("/mnt/x"));
        assert_eq!(g.slug, "everquest-legends");
        assert_eq!(g.name, "Everquest Legends");
        let q = parse_lutris("game:\n  exe: /home/u/Games/q/drive_c/Games/EverQuest/eqemupatcher.exe\nname: EverQuest Quarm\n");
        assert!(!legendish(&q.name) && !legendish(q.exe.as_deref().unwrap()));
    }

    #[test]
    fn wine_uninstall_entries() {
        let reg = "[Software\\\\Microsoft\\\\Windows\\\\CurrentVersion\\\\Uninstall\\\\d117] 1\n\"DisplayName\"=\"EQ Legends Companion 1.16.0\"\n\"InstallLocation\"=\"C:\\\\users\\\\x\\\\everquest-companion\"\n\n[Software\\\\Microsoft\\\\Windows\\\\CurrentVersion\\\\Uninstall\\\\DGC-EverQuest Legends (4)] 1\n\"DisplayIcon\"=\"C:\\\\Games\\\\EverQuest-Legends\\\\Everquest.ico\"\n\"DisplayName\"=\"EverQuest Legends (4)\"\n\"UninstallString\"=\"C:\\\\Games\\\\EverQuest-Legends\\\\Uninstaller.exe\"\n\n[Software\\\\Other] 1\n\"DisplayName\"=\"EverQuest Legends\"\n";
        let e = parse_wine_reg(reg);
        assert_eq!(e.len(), 2);
        assert_eq!(eql_folders(&e), vec!["C:\\Games\\EverQuest-Legends".to_string()]);
    }

    #[test]
    fn reg_query_entries() {
        let out = "\r\nHKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\DGC-EverQuest Legends\r\n    DisplayName    REG_SZ    EverQuest Legends\r\n    UninstallString    REG_SZ    \"D:\\My Games\\EQL\\Uninstaller.exe\" /S\r\n\r\nHKEY_CURRENT_USER\\Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\Steam\r\n    DisplayName    REG_SZ    Steam\r\n    InstallLocation    REG_SZ    C:\\Steam\r\n";
        let e = parse_reg_query(out);
        assert_eq!(e.len(), 2);
        assert_eq!(eql_folders(&e), vec!["D:\\My Games\\EQL".to_string()]);
        let icon = [RegEntry::from([("displayname".into(), "EverQuest Legends".into()), ("displayicon".into(), "\"C:\\Games\\EQ L\\eqgame.exe\",0".into())])];
        assert_eq!(eql_folders(&icon), vec!["C:\\Games\\EQ L".to_string()]);
    }
}
