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

/// Likely install locations on this machine (only the ones that exist).
pub fn detect() -> Vec<InstallInfo> {
    let mut cands: Vec<PathBuf> = vec![];
    let names = ["EverQuest-Legends", "EverQuest Legends", "EverQuestLegends"];
    let home = dirs::home_dir().unwrap_or_default();
    if cfg!(windows) {
        for drive in ["C:", "D:", "E:", "F:", "G:"] {
            for base in ["", "\\Games", "\\Program Files", "\\Program Files (x86)", "\\Users\\Public\\Daybreak Game Company\\Installed Games", "\\Daybreak Game Company\\Installed Games"] {
                for n in names {
                    cands.push(PathBuf::from(format!("{drive}{base}\\{n}")));
                }
            }
        }
    } else {
        // Wine prefixes: Lutris, Bottles, plain ~/.wine, Steam/Proton, Heroic
        let mut prefixes: Vec<PathBuf> = vec![home.join(".wine")];
        for root in [home.join("Games"), PathBuf::from("/mnt/games/Lutris"), home.join("Games/Lutris"), home.join(".var/app/com.usebottles.bottles/data/bottles/bottles"), home.join(".local/share/bottles/bottles"), home.join("Games/Heroic/Prefixes")] {
            if let Ok(rd) = std::fs::read_dir(&root) {
                for e in rd.flatten() {
                    prefixes.push(e.path());
                }
            }
        }
        for steam in [home.join(".steam/steam/steamapps/compatdata"), home.join(".local/share/Steam/steamapps/compatdata")] {
            if let Ok(rd) = std::fs::read_dir(&steam) {
                for e in rd.flatten() {
                    prefixes.push(e.path().join("pfx"));
                }
            }
        }
        for pfx in prefixes {
            let c = pfx.join("drive_c");
            for base in ["Games", "Program Files", "Program Files (x86)", "users/Public/Daybreak Game Company/Installed Games", "Daybreak Game Company/Installed Games"] {
                for n in names {
                    cands.push(c.join(base).join(n));
                }
            }
        }
    }
    let mut seen = std::collections::HashSet::new();
    cands
        .into_iter()
        .filter(|p| p.is_dir())
        .filter(|p| seen.insert(p.canonicalize().unwrap_or(p.clone())))
        .map(|p| inspect(&p))
        .filter(|i| i.has_default_modern)
        .collect()
}
