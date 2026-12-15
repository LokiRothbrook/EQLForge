//! Game settings: backups (snapshots), restore, and safe INI editing.
//!
//! Snapshots are full copies of the game's config files, kept in the app's
//! own data folder (never inside the game folder). A snapshot is taken
//! automatically before EQL Forge changes anything and before a restore,
//! so every change can be undone.

use crate::install::child_ci;
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Characters with UI files: "Name (server)".
pub fn characters(game: &Path) -> Vec<String> {
    let mut out = vec![];
    if let Ok(rd) = std::fs::read_dir(game) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            let low = n.to_ascii_lowercase();
            if low.starts_with("ui_") && low.ends_with(".ini") {
                let core = &n[3..n.len() - 4];
                if let Some((name, server)) = core.split_once('_') {
                    out.push(format!("{name} ({server})"));
                }
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

/// Config files we back up: every *.ini in the game folder (client options,
/// per-character UI layouts, hotkeys, launcher) plus the userdata folder.
pub fn config_files(game: &Path) -> Vec<PathBuf> {
    let mut out = vec![];
    if let Ok(rd) = std::fs::read_dir(game) {
        for e in rd.flatten() {
            let p = e.path();
            let n = e.file_name().to_string_lossy().to_ascii_lowercase();
            if p.is_file() && n.ends_with(".ini") && n != "uninstaller.ini" {
                out.push(p);
            }
        }
    }
    if let Some(ud) = child_ci(game, "userdata") {
        if let Ok(rd) = std::fs::read_dir(&ud) {
            for e in rd.flatten() {
                if e.path().is_file() && !e.file_name().to_string_lossy().ends_with(":crc") {
                    out.push(e.path());
                }
            }
        }
    }
    out.sort();
    out
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub id: String,
    pub label: String,
    pub created: String,
    pub game: PathBuf,
    /// Paths relative to the game folder.
    pub files: Vec<String>,
    pub bytes: u64,
    /// Made automatically (before a build, edit or restore).
    pub automatic: bool,
}

pub fn backup_root() -> PathBuf {
    dirs::data_dir().unwrap_or_else(std::env::temp_dir).join("EQLForge").join("backups")
}

fn game_key(game: &Path) -> String {
    use sha2::{Digest, Sha256};
    let p = game.canonicalize().unwrap_or(game.to_path_buf());
    hex::encode(&Sha256::digest(p.to_string_lossy().as_bytes())[..6])
}

fn snap_dir(game: &Path) -> PathBuf {
    backup_root().join(game_key(game))
}

pub fn create_snapshot(game: &Path, label: &str, automatic: bool) -> Result<Snapshot> {
    let files = config_files(game);
    if files.is_empty() {
        bail!("no settings files found in {}", game.display());
    }
    let now = chrono::Local::now();
    let id = now.format("%Y%m%d-%H%M%S%.3f").to_string();
    let dir = snap_dir(game).join(&id);
    std::fs::create_dir_all(&dir)?;
    let mut rels = vec![];
    let mut bytes = 0;
    for f in files {
        let rel = f.strip_prefix(game).unwrap().to_path_buf();
        let to = dir.join("files").join(&rel);
        std::fs::create_dir_all(to.parent().unwrap())?;
        bytes += std::fs::copy(&f, &to).with_context(|| format!("backing up {}", rel.display()))?;
        rels.push(rel.to_string_lossy().replace('\\', "/"));
    }
    let s = Snapshot {
        id,
        label: label.to_string(),
        created: now.format("%Y-%m-%d %H:%M:%S").to_string(),
        game: game.to_path_buf(),
        files: rels,
        bytes,
        automatic,
    };
    std::fs::write(dir.join("snapshot.json"), serde_json::to_string_pretty(&s)?)?;
    prune_automatic(game, keep_automatic())?;
    Ok(s)
}

/// How many automatic backups are kept when nothing was chosen.
pub const DEFAULT_KEEP_AUTOMATIC: usize = 30;

#[derive(Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct BackupPrefs {
    keep_automatic: Option<usize>,
}

fn prefs_path() -> PathBuf {
    backup_root().join("settings.json")
}

/// How many automatic backups to keep (0 = keep them all). Manual backups are never removed.
pub fn keep_automatic() -> usize {
    std::fs::read_to_string(prefs_path())
        .ok()
        .and_then(|t| serde_json::from_str::<BackupPrefs>(&t).ok())
        .and_then(|p| p.keep_automatic)
        .unwrap_or(DEFAULT_KEEP_AUTOMATIC)
}

/// Save the limit and apply it to `game`'s backups now; returns how many were removed.
pub fn set_keep_automatic(game: Option<&Path>, keep: usize) -> Result<usize> {
    std::fs::create_dir_all(backup_root())?;
    std::fs::write(prefs_path(), serde_json::to_string_pretty(&BackupPrefs { keep_automatic: Some(keep) })?)?;
    match game {
        Some(g) => prune_automatic(g, keep),
        None => Ok(0),
    }
}

/// Keep at most `keep` automatic snapshots (0 = all; manual ones are never pruned).
/// Returns how many were removed.
fn prune_automatic(game: &Path, keep: usize) -> Result<usize> {
    if keep == 0 {
        return Ok(0);
    }
    let autos: Vec<Snapshot> = list_snapshots(game)?.into_iter().filter(|s| s.automatic).collect();
    let mut removed = 0;
    for s in autos.iter().skip(keep) {
        if std::fs::remove_dir_all(snap_dir(game).join(&s.id)).is_ok() {
            removed += 1;
        }
    }
    Ok(removed)
}

/// Newest first.
pub fn list_snapshots(game: &Path) -> Result<Vec<Snapshot>> {
    let dir = snap_dir(game);
    let mut out = vec![];
    if let Ok(rd) = std::fs::read_dir(&dir) {
        for e in rd.flatten() {
            if let Ok(t) = std::fs::read_to_string(e.path().join("snapshot.json")) {
                if let Ok(s) = serde_json::from_str::<Snapshot>(&t) {
                    out.push(s);
                }
            }
        }
    }
    out.sort_by(|a, b| b.id.cmp(&a.id));
    Ok(out)
}

/// Snapshot ids look like `20261207-153012.123`.
fn valid_snapshot_id(id: &str) -> bool {
    !id.is_empty() && !id.starts_with('.') && !id.contains("..") && id.chars().all(|c| c.is_ascii_digit() || c == '-' || c == '.')
}

/// A settings file EQL Forge backs up, given relative to the game folder.
fn known_config_file(game: &Path, rel: &str) -> bool {
    crate::skin::safe_rel(rel)
        && config_files(game)
            .iter()
            .any(|f| f.strip_prefix(game).map(|r| r.to_string_lossy().replace('\\', "/").eq_ignore_ascii_case(&rel.replace('\\', "/"))).unwrap_or(false))
}

pub fn delete_snapshot(game: &Path, id: &str) -> Result<()> {
    if !valid_snapshot_id(id) {
        bail!("bad snapshot id");
    }
    std::fs::remove_dir_all(snap_dir(game).join(id))?;
    Ok(())
}

/// Restore a snapshot (all files, or only `only`). Takes an automatic
/// snapshot of the current state first so the restore itself can be undone.
pub fn restore_snapshot(game: &Path, id: &str, only: Option<&[String]>) -> Result<usize> {
    if game_running() {
        bail!("Close EverQuest Legends first: the game rewrites its settings files when it exits.");
    }
    let snap = list_snapshots(game)?.into_iter().find(|s| s.id == id).context("snapshot not found")?;
    create_snapshot(game, &format!("Before restoring \"{}\"", snap.label), true)?;
    let base = snap_dir(game).join(id).join("files");
    let mut n = 0;
    for rel in &snap.files {
        if !crate::skin::safe_rel(rel) {
            continue;
        }
        if let Some(o) = only {
            if !o.contains(rel) {
                continue;
            }
        }
        let to = game.join(rel);
        if let Some(p) = to.parent() {
            std::fs::create_dir_all(p)?;
        }
        std::fs::copy(base.join(rel), &to)?;
        n += 1;
    }
    Ok(n)
}

/// Text of a file inside a snapshot (for showing differences).
pub fn snapshot_file(game: &Path, id: &str, rel: &str) -> Result<String> {
    if !valid_snapshot_id(id) || !crate::skin::safe_rel(rel) {
        bail!("bad path");
    }
    let p = snap_dir(game).join(id).join("files").join(rel);
    Ok(String::from_utf8_lossy(&std::fs::read(p)?).to_string())
}

// ------------------------------------------------------------------ INI ---

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct IniEntry {
    pub section: String,
    pub key: String,
    pub value: String,
}

/// Parse an INI into entries (order kept, comments skipped).
pub fn parse_ini(text: &str) -> Vec<IniEntry> {
    let mut out = vec![];
    let mut sec = String::new();
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with('[') && l.ends_with(']') {
            sec = l[1..l.len() - 1].to_string();
        } else if l.starts_with(';') || l.starts_with('#') || l.is_empty() {
            continue;
        } else if let Some((k, v)) = l.split_once('=') {
            out.push(IniEntry { section: sec.clone(), key: k.trim().to_string(), value: v.trim().to_string() });
        }
    }
    out
}

/// Set keys in INI text, keeping every other line exactly as it was.
/// Missing keys are added at the end of their section (section created if needed).
pub fn set_ini_values(text: &str, changes: &[IniEntry]) -> String {
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut lines: Vec<String> = text.lines().map(|s| s.to_string()).collect();
    for ch in changes {
        let mut sec = String::new();
        let mut done = false;
        let mut sec_end: Option<usize> = None;
        for (i, line) in lines.iter_mut().enumerate() {
            let l = line.trim().to_string();
            if l.starts_with('[') && l.ends_with(']') {
                if sec.eq_ignore_ascii_case(&ch.section) && sec_end.is_none() {
                    sec_end = Some(i);
                }
                sec = l[1..l.len() - 1].to_string();
                continue;
            }
            if sec.eq_ignore_ascii_case(&ch.section) {
                if let Some((k, _)) = l.split_once('=') {
                    if k.trim().eq_ignore_ascii_case(&ch.key) {
                        *line = format!("{}={}", k.trim(), ch.value);
                        done = true;
                        break;
                    }
                }
            }
        }
        if done {
            continue;
        }
        if sec.eq_ignore_ascii_case(&ch.section) && sec_end.is_none() {
            sec_end = Some(lines.len());
        }
        match sec_end {
            Some(mut at) => {
                while at > 0 && lines[at - 1].trim().is_empty() {
                    at -= 1;
                }
                lines.insert(at, format!("{}={}", ch.key, ch.value));
            }
            None => {
                lines.push(format!("[{}]", ch.section));
                lines.push(format!("{}={}", ch.key, ch.value));
            }
        }
    }
    let mut s = lines.join(nl);
    if text.ends_with('\n') {
        s.push_str(nl);
    }
    s
}

/// Change settings in a game INI file safely: refuses while the game runs,
/// snapshots first, then writes.
pub fn edit_ini(game: &Path, rel: &str, changes: &[IniEntry]) -> Result<Snapshot> {
    if game_running() {
        bail!("Close EverQuest Legends first: the game rewrites its settings files when it exits, which would undo these changes.");
    }
    if !rel.to_ascii_lowercase().ends_with(".ini") || !known_config_file(game, rel) {
        bail!("only the game's own .ini settings files can be edited");
    }
    let p = game.join(rel);
    let raw = std::fs::read(&p).with_context(|| format!("reading {rel}"))?;
    let text: String = raw.iter().map(|&c| c as char).collect();
    let snap = create_snapshot(game, &format!("Before editing {rel}"), true)?;
    let new = set_ini_values(&text, changes);
    std::fs::write(&p, crate::xml::to_latin1(&new))?;
    Ok(snap)
}

/// Remove keys from the given sections, keeping every other line as it was.
pub fn remove_ini_keys(text: &str, sections: &[String], keys: &[&str]) -> (String, usize) {
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut sec = String::new();
    let mut removed = 0;
    let mut out: Vec<&str> = vec![];
    for line in text.lines() {
        let l = line.trim();
        if l.starts_with('[') && l.ends_with(']') {
            sec = l[1..l.len() - 1].to_string();
        } else if sections.iter().any(|s| s.eq_ignore_ascii_case(&sec)) {
            if let Some((k, _)) = l.split_once('=') {
                if keys.iter().any(|x| x.eq_ignore_ascii_case(k.trim())) {
                    removed += 1;
                    continue;
                }
            }
        }
        out.push(line);
    }
    let mut s = out.join(nl);
    if text.ends_with('\n') {
        s.push_str(nl);
    }
    (s, removed)
}

/// The per-character UI files ("Name (server)", file name).
pub fn ui_files(game: &Path) -> Vec<(String, String)> {
    let mut out = vec![];
    if let Ok(rd) = std::fs::read_dir(game) {
        for e in rd.flatten() {
            let n = e.file_name().to_string_lossy().to_string();
            let low = n.to_ascii_lowercase();
            if low.starts_with("ui_") && low.ends_with(".ini") {
                if let Some((name, server)) = n[3..n.len() - 4].split_once('_') {
                    out.push((format!("{name} ({server})"), n.clone()));
                }
            }
        }
    }
    out.sort();
    out
}

/// The characters whose UI file picks `skin` ([Main] UISkin), as
/// ("Name (server)", file name).
pub fn skin_users(game: &Path, skin: &str) -> Vec<(String, String)> {
    ui_files(game)
        .into_iter()
        .filter(|(_, f)| {
            let Ok(raw) = std::fs::read(game.join(f)) else { return false };
            let text: String = raw.iter().map(|&c| c as char).collect();
            parse_ini(&text)
                .iter()
                .any(|e| e.section.eq_ignore_ascii_case("Main") && e.key.eq_ignore_ascii_case("UISkin") && e.value.trim().eq_ignore_ascii_case(skin))
        })
        .collect()
}

/// Point the given characters' UI files at another UI ([Main] UISkin).
/// Refuses while the game runs; snapshots first. Returns how many changed.
pub fn switch_skin(game: &Path, files: &[String], to: &str) -> Result<usize> {
    if game_running() {
        bail!("Close EverQuest Legends first: the game rewrites its settings files when it exits, which would undo this change.");
    }
    if !crate::skin::valid_skin_name(to) || !crate::install::uifiles(game).join(to).is_dir() {
        bail!("That UI isn't in the game folder.");
    }
    let known: Vec<String> = ui_files(game).into_iter().map(|(_, f)| f).collect();
    let files: Vec<&String> = files.iter().filter(|f| known.contains(f)).collect();
    if files.is_empty() {
        return Ok(0);
    }
    create_snapshot(game, &format!("Before switching characters to {to}"), true)?;
    let pick = [IniEntry { section: "Main".into(), key: "UISkin".into(), value: to.to_string() }];
    let mut changed = 0;
    for f in files {
        let p = game.join(f);
        let raw = std::fs::read(&p).with_context(|| format!("reading {f}"))?;
        let text: String = raw.iter().map(|&c| c as char).collect();
        let t = set_ini_values(&text, &pick);
        if t != text {
            std::fs::write(&p, crate::xml::to_latin1(&t))?;
            changed += 1;
        }
    }
    Ok(changed)
}

/// The windows whose layouts EQL Forge replaces, with their layout count.
pub const LAYOUT_WINDOWS: [(&str, usize); 5] =
    [("PlayerWindow", 7), ("TargetWindow", 7), ("PetInfoWindow", 3), ("BuffWindow", 18), ("ShortDurationBuffWindow", 18)];

/// For the given UI files: forget the saved sizes of the player, target,
/// pet, buff and song windows (every layout), so they open at the size the skin gives them,
/// and pick the skin's first layout for each. Refuses while the game runs;
/// snapshots first. Returns how many files were changed.
pub fn reset_window_layouts(game: &Path, skin: &str, files: &[String]) -> Result<usize> {
    if game_running() {
        bail!("Close EverQuest Legends first: the game rewrites its settings files when it exits, which would undo these changes.");
    }
    if !crate::skin::valid_skin_name(skin) {
        bail!("bad UI name");
    }
    let known: Vec<String> = ui_files(game).into_iter().map(|(_, f)| f).collect();
    let files: Vec<&String> = files.iter().filter(|f| known.contains(f)).collect();
    if files.is_empty() {
        return Ok(0);
    }
    create_snapshot(game, &format!("Before resetting window sizes for {skin}"), true)?;
    let sections: Vec<String> =
        LAYOUT_WINDOWS.iter().flat_map(|(w, n)| (0..*n).map(move |i| if i == 0 { w.to_string() } else { format!("{w}_{i}") })).collect();
    let picks: Vec<IniEntry> = LAYOUT_WINDOWS.iter().map(|(w, _)| IniEntry { section: skin.to_string(), key: w.to_string(), value: "0".into() }).collect();
    let mut changed = 0;
    for f in files {
        let p = game.join(f);
        let raw = std::fs::read(&p).with_context(|| format!("reading {f}"))?;
        let text: String = raw.iter().map(|&c| c as char).collect();
        let (t, _) = remove_ini_keys(&text, &sections, &["Width", "Height"]);
        let t = set_ini_values(&t, &picks);
        if t != text {
            std::fs::write(&p, crate::xml::to_latin1(&t))?;
            changed += 1;
        }
    }
    Ok(changed)
}

pub fn read_ini(game: &Path, rel: &str) -> Result<Vec<IniEntry>> {
    if !known_config_file(game, rel) {
        bail!("bad path");
    }
    let raw = std::fs::read(game.join(rel))?;
    let text: String = raw.iter().map(|&c| c as char).collect();
    Ok(parse_ini(&text))
}

/// Is eqgame.exe running (natively or under Wine/Proton)?
pub fn game_running() -> bool {
    #[cfg(target_os = "linux")]
    {
        if let Ok(rd) = std::fs::read_dir("/proc") {
            for e in rd.flatten() {
                let n = e.file_name();
                if !n.to_string_lossy().chars().all(|c| c.is_ascii_digit()) {
                    continue;
                }
                if let Ok(c) = std::fs::read(e.path().join("cmdline")) {
                    let s = String::from_utf8_lossy(&c).to_ascii_lowercase();
                    if s.contains("eqgame.exe") {
                        return true;
                    }
                }
            }
        }
        false
    }
    #[cfg(windows)]
    {
        // Read the process list directly: running `tasklist` flashed a console window.
        use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
        use windows_sys::Win32::System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
        };
        // SAFETY: the snapshot handle is checked and closed, and the entry is a plain struct
        // whose size field is set as the API requires.
        unsafe {
            let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
            if snap == INVALID_HANDLE_VALUE || snap.is_null() {
                return false;
            }
            let mut e: PROCESSENTRY32W = std::mem::zeroed();
            e.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
            let mut found = false;
            let mut ok = Process32FirstW(snap, &mut e) != 0;
            while ok {
                let len = e.szExeFile.iter().position(|&c| c == 0).unwrap_or(e.szExeFile.len());
                if String::from_utf16_lossy(&e.szExeFile[..len]).eq_ignore_ascii_case("eqgame.exe") {
                    found = true;
                    break;
                }
                ok = Process32NextW(snap, &mut e) != 0;
            }
            CloseHandle(snap);
            found
        }
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("pgrep").args(["-if", "eqgame.exe"]).output().map(|o| o.status.success()).unwrap_or(false)
    }
    #[cfg(target_arch = "wasm32")]
    false
}

#[cfg(test)]
mod tests {
    #[test]
    fn snapshot_ids() {
        assert!(super::valid_snapshot_id("20261207-153012.123"));
        for bad in ["", ".", "..", "../x", "a/b", "C:", "x\\y"] {
            assert!(!super::valid_snapshot_id(bad), "{bad}");
        }
    }

    #[test]
    fn window_sizes_forgotten() {
        let t = "[PlayerWindow]\r\nXPos=1%\r\nWidth=400\r\nHeight=300\r\n[PlayerWindow_3]\r\nWidth=5\r\n[CompassWindow]\r\nWidth=190\r\n";
        let secs: Vec<String> = vec!["PlayerWindow".into(), "PlayerWindow_3".into()];
        let (o, n) = super::remove_ini_keys(t, &secs, &["Width", "Height"]);
        assert_eq!(n, 3);
        assert_eq!(o, "[PlayerWindow]\r\nXPos=1%\r\n[PlayerWindow_3]\r\n[CompassWindow]\r\nWidth=190\r\n");
    }

    use super::*;

    #[test]
    fn ini_edit_keeps_formatting() {
        let t = "[Defaults]\r\nSound=1\r\n; note\r\nUIScale=0\r\n\r\n[Other]\r\nA=1\r\n";
        let n = set_ini_values(
            t,
            &[
                IniEntry { section: "Defaults".into(), key: "uiscale".into(), value: "2".into() },
                IniEntry { section: "Defaults".into(), key: "New".into(), value: "x".into() },
                IniEntry { section: "Fresh".into(), key: "K".into(), value: "v".into() },
            ],
        );
        assert_eq!(n, "[Defaults]\r\nSound=1\r\n; note\r\nUIScale=2\r\nNew=x\r\n\r\n[Other]\r\nA=1\r\n[Fresh]\r\nK=v\r\n");
        let e = parse_ini(&n);
        assert!(e.contains(&IniEntry { section: "Other".into(), key: "A".into(), value: "1".into() }));
    }
}
