//! Deleted UIs wait in the Trash (in EQL Forge's data folder) for a while
//! before they're gone for good, so a delete can be undone. Each item holds
//! the saved UI from My UIs and, when it was in the game, its built folder.

use crate::library::{self, SavedUi};
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TrashItem {
    pub id: String,
    /// The UI's name when it was deleted.
    pub name: String,
    /// "YYYY-MM-DD HH:MM:SS"
    pub deleted: String,
    pub deleted_unix: i64,
    /// It was in My UIs (it comes back there).
    pub saved_ui: bool,
    /// Its folder from the game's uifiles, when that was moved here too.
    pub folder: Option<String>,
    /// Size on disk (filled in by `list`).
    #[serde(default, skip_deserializing)]
    pub bytes: u64,
}

/// How long deleted UIs stay. None = until the player empties the Trash,
/// Some(0) = deleted right away, no Trash.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Settings {
    keep_days: Option<u32>,
}

pub const DEFAULT_KEEP_DAYS: u32 = 30;

pub fn root() -> PathBuf {
    crate::settings::backup_root().parent().map(|p| p.join("trash")).unwrap_or_else(|| std::env::temp_dir().join("EQLForge-trash"))
}

/// Where older versions moved UIs taken out of the game (moved into the Trash by `cleanup`).
fn removed_uis_dir() -> Option<PathBuf> {
    crate::settings::backup_root().parent().map(|p| p.join("removed-uis"))
}

fn settings_path(root: &Path) -> PathBuf {
    root.join("settings.json")
}

pub fn keep_days_in(root: &Path) -> Option<u32> {
    std::fs::read_to_string(settings_path(root))
        .ok()
        .and_then(|t| serde_json::from_str::<Settings>(&t).ok())
        .map(|s| s.keep_days)
        .unwrap_or(Some(DEFAULT_KEEP_DAYS))
}

pub fn set_keep_days_in(root: &Path, keep_days: Option<u32>) -> Result<()> {
    std::fs::create_dir_all(root)?;
    std::fs::write(settings_path(root), serde_json::to_string_pretty(&Settings { keep_days })?)?;
    Ok(())
}

fn item_dir(root: &Path, id: &str) -> Result<PathBuf> {
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        bail!("bad Trash item");
    }
    Ok(root.join(id))
}

fn new_id() -> String {
    format!("{}-{:04x}", chrono::Local::now().format("%Y%m%d%H%M%S"), rand::random::<u16>())
}

fn read_item(dir: &Path) -> Result<TrashItem> {
    Ok(serde_json::from_str(&std::fs::read_to_string(dir.join("item.json"))?)?)
}

fn dir_size(p: &Path) -> u64 {
    std::fs::read_dir(p)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| match e.file_type() {
            Ok(t) if t.is_dir() => dir_size(&e.path()),
            Ok(_) => e.metadata().map(|m| m.len()).unwrap_or(0),
            Err(_) => 0,
        })
        .sum()
}

/// Move a folder, copying when it's on another drive.
fn move_dir(from: &Path, to: &Path) -> Result<()> {
    if let Some(p) = to.parent() {
        std::fs::create_dir_all(p)?;
    }
    if std::fs::rename(from, to).is_err() {
        library::copy_dir(from, to)?;
        std::fs::remove_dir_all(from)?;
    }
    Ok(())
}

/// The folder of a built UI in the game, when EQL Forge made it.
fn built_folder(game: &Path, name: &str) -> Option<PathBuf> {
    if !crate::skin::valid_skin_name(name) {
        return None;
    }
    let dir = crate::install::uifiles(game).join(name);
    dir.join(crate::skin::MARKER).is_file().then_some(dir)
}

/// Delete a saved UI: it goes into the Trash with its built folder from the
/// game (if it's there), or is deleted right away when the Trash is off.
/// Returns the Trash item (None when it was deleted for good).
pub fn delete_ui_in(root: &Path, uis: &Path, id: &str, game: Option<&Path>) -> Result<Option<TrashItem>> {
    let ui = library::get(uis, id)?;
    let folder = game.and_then(|g| built_folder(g, ui.folder_name()));
    if keep_days_in(root) == Some(0) {
        if let Some(f) = &folder {
            std::fs::remove_dir_all(f).with_context(|| format!("removing {} from the game (is the game using it?)", ui.folder_name()))?;
        }
        library::delete(uis, id)?;
        return Ok(None);
    }
    let now = chrono::Local::now();
    let item = TrashItem {
        id: new_id(),
        name: ui.recipe.name.clone(),
        deleted: now.format("%Y-%m-%d %H:%M:%S").to_string(),
        deleted_unix: now.timestamp(),
        saved_ui: true,
        folder: folder.as_ref().map(|_| ui.folder_name().to_string()),
        bytes: 0,
    };
    let dir = item_dir(root, &item.id)?;
    std::fs::create_dir_all(&dir)?;
    let stored = (|| -> Result<()> {
        std::fs::write(dir.join("ui.json"), serde_json::to_string_pretty(&ui)?)?;
        if let Ok(png) = std::fs::read(library::preview_path(uis, id)?) {
            std::fs::write(dir.join("ui.png"), png)?;
        }
        if let Some(f) = &folder {
            move_dir(f, &dir.join("folder")).with_context(|| format!("moving {} out of the game (is the game using it?)", ui.folder_name()))?;
        }
        std::fs::write(dir.join("item.json"), serde_json::to_string_pretty(&item)?)?;
        Ok(())
    })();
    if let Err(e) = stored {
        // put things back the way they were
        if let (Some(f), true) = (&folder, dir.join("folder").is_dir()) {
            let _ = move_dir(&dir.join("folder"), f);
        }
        let _ = std::fs::remove_dir_all(&dir);
        return Err(e);
    }
    library::delete(uis, id)?;
    Ok(Some(item))
}

/// Everything in the Trash, newest first.
pub fn list_in(root: &Path) -> Vec<TrashItem> {
    let mut v: Vec<TrashItem> = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| {
            let mut it = read_item(&e.path()).ok()?;
            it.bytes = dir_size(&e.path());
            Some(it)
        })
        .collect();
    v.sort_by_key(|it| std::cmp::Reverse(it.deleted_unix));
    v
}

/// "Name", "Name2", "Name3"... whichever isn't taken (same as the app's uniqueName).
pub fn unique_name(base: &str, taken: &[String]) -> String {
    let clean: String = base.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
    let clean = if clean.is_empty() { "MyUI".to_string() } else { clean };
    let low: Vec<String> = taken.iter().map(|t| t.to_ascii_lowercase()).collect();
    if !low.contains(&clean.to_ascii_lowercase()) {
        return clean;
    }
    let stem = clean.trim_end_matches(|c: char| c.is_ascii_digit()).to_string();
    (2..).map(|i| format!("{stem}{i}")).find(|n| !low.contains(&n.to_ascii_lowercase())).unwrap()
}

/// Put an item back: the saved UI into My UIs and its folder into the game.
/// When the name is taken by then, it comes back as Name2 (folder too).
/// `images` is the app's image library (for folders that were never in My UIs).
pub fn restore_in(root: &Path, uis: &Path, images: &Path, id: &str, game: Option<&Path>) -> Result<SavedUi> {
    let dir = item_dir(root, id)?;
    let item = read_item(&dir).context("that UI isn't in the Trash any more")?;
    let has_folder = item.folder.is_some() && dir.join("folder").is_dir();
    if has_folder && game.is_none() {
        bail!("Pick your game folder first: {} goes back into it.", item.name);
    }
    let mut taken: Vec<String> = library::list(uis).into_iter().map(|u| u.recipe.name).collect();
    if let Some(g) = game {
        taken.extend(crate::disk::list(&crate::install::uifiles(g)).unwrap_or_default().into_iter().map(|(n, _)| n));
    }
    taken.extend(["default", "default_modern", "default_light", "default_old"].map(String::from));
    let name = unique_name(&item.name, &taken);
    let mut ui: Option<SavedUi> =
        if dir.join("ui.json").is_file() { Some(serde_json::from_str(&std::fs::read_to_string(dir.join("ui.json"))?)?) } else { None };
    if has_folder {
        let dest = crate::install::uifiles(game.unwrap()).join(&name);
        move_dir(&dir.join("folder"), &dest)?;
        if item.folder.as_deref() != Some(name.as_str()) {
            library::retarget_folder(&dest, &name)?;
        }
        if ui.is_none() {
            // a folder only (from an older EQL Forge): add it like a UI found in the game
            let mut r = crate::recipe::Recipe::from_skin_folder(&dest, images)?;
            r.name = name.clone();
            ui = Some(library::adopt(uis, &r)?);
        }
    }
    let Some(mut ui) = ui else { bail!("There's nothing to restore in this Trash item.") };
    ui.recipe.name = name.clone();
    if let Some(b) = ui.built.as_mut() {
        b.name = name.clone();
    }
    std::fs::create_dir_all(uis)?;
    library::write_ui(uis, &ui)?;
    if let Ok(png) = std::fs::read(dir.join("ui.png")) {
        let _ = std::fs::write(library::preview_path(uis, &ui.id)?, png);
    }
    std::fs::remove_dir_all(&dir)?;
    Ok(ui)
}

/// Delete one item for good.
pub fn delete_forever_in(root: &Path, id: &str) -> Result<()> {
    let dir = item_dir(root, id)?;
    if dir.is_dir() {
        std::fs::remove_dir_all(&dir)?;
    }
    Ok(())
}

/// Empty the Trash. Returns how many items went.
pub fn empty_in(root: &Path) -> Result<usize> {
    let items = list_in(root);
    for it in &items {
        delete_forever_in(root, &it.id)?;
    }
    Ok(items.len())
}

/// Items older than `keep_days` allows (all of them for Some(0), none for None).
pub fn expired_in(root: &Path, keep_days: Option<u32>) -> Vec<TrashItem> {
    let Some(days) = keep_days else { return vec![] };
    let cutoff = chrono::Local::now().timestamp() - i64::from(days) * 86_400;
    list_in(root).into_iter().filter(|it| days == 0 || it.deleted_unix <= cutoff).collect()
}

/// Move folders older versions left in removed-uis into the Trash (their time
/// in the Trash starts now). Returns how many moved.
fn adopt_removed_uis(root: &Path, removed: &Path) -> usize {
    let mut n = 0;
    for (name, is_file) in crate::disk::list(removed).unwrap_or_default() {
        let from = removed.join(&name);
        if is_file || !from.join(crate::skin::MARKER).is_file() {
            continue;
        }
        // "Name-20261208-142316": the UI's name, then when it was removed
        let ui_name = std::fs::read_to_string(from.join(crate::skin::MARKER))
            .ok()
            .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
            .and_then(|v| v.get("name").and_then(|n| n.as_str()).map(String::from))
            .filter(|n| crate::skin::valid_skin_name(n))
            .unwrap_or_else(|| name.split('-').next().unwrap_or(&name).to_string());
        let now = chrono::Local::now();
        let item = TrashItem {
            id: new_id(),
            name: ui_name.clone(),
            deleted: now.format("%Y-%m-%d %H:%M:%S").to_string(),
            deleted_unix: now.timestamp(),
            saved_ui: false,
            folder: Some(ui_name),
            bytes: 0,
        };
        let Ok(dir) = item_dir(root, &item.id) else { continue };
        if move_dir(&from, &dir.join("folder")).is_ok()
            && std::fs::write(dir.join("item.json"), serde_json::to_string_pretty(&item).unwrap_or_default()).is_ok()
        {
            n += 1;
        }
    }
    if crate::disk::list(removed).map(|v| v.is_empty()).unwrap_or(false) {
        let _ = std::fs::remove_dir(removed);
    }
    n
}

/// Run when the app starts and when the Trash opens: older removed UIs move
/// in, and items past the keep time are deleted. Returns how many were deleted.
pub fn cleanup_in(root: &Path, removed: Option<&Path>) -> usize {
    if let Some(r) = removed {
        if r.is_dir() {
            adopt_removed_uis(root, r);
        }
    }
    let gone = expired_in(root, keep_days_in(root));
    gone.iter().filter(|it| delete_forever_in(root, &it.id).is_ok()).count()
}

// The app's Trash (the `_in` versions take the folder, for tests).
pub fn keep_days() -> Option<u32> {
    keep_days_in(&root())
}
pub fn set_keep_days(keep_days: Option<u32>) -> Result<()> {
    set_keep_days_in(&root(), keep_days)
}
pub fn delete_ui(uis: &Path, id: &str, game: Option<&Path>) -> Result<Option<TrashItem>> {
    delete_ui_in(&root(), uis, id, game)
}
pub fn list() -> Vec<TrashItem> {
    list_in(&root())
}
pub fn restore(uis: &Path, images: &Path, id: &str, game: Option<&Path>) -> Result<SavedUi> {
    restore_in(&root(), uis, images, id, game)
}
pub fn delete_forever(id: &str) -> Result<()> {
    delete_forever_in(&root(), id)
}
pub fn empty() -> Result<usize> {
    empty_in(&root())
}
pub fn expired(keep_days: Option<u32>) -> Vec<TrashItem> {
    expired_in(&root(), keep_days)
}
pub fn cleanup() -> usize {
    cleanup_in(&root(), removed_uis_dir().as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipe::Recipe;

    fn built(game: &Path, name: &str) {
        let d = crate::install::uifiles(game).join(name);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join(crate::skin::MARKER), Recipe { name: name.into(), ..Recipe::default() }.portable().0.to_json()).unwrap();
        std::fs::write(d.join("default1080.ini"), format!("[Main]\r\nUISkin={name}\r\n")).unwrap();
    }

    #[test]
    fn delete_restore_and_expire() {
        let tmp = std::env::temp_dir().join(format!("eqlf-trash-test-{}", rand::random::<u32>()));
        let (root, uis, game, images) = (tmp.join("trash"), tmp.join("uis"), tmp.join("game"), tmp.join("images"));
        built(&game, "Shiny");
        let r = Recipe { name: "Shiny".into(), ..Recipe::default() };
        let ui = library::save(&uis, None, &r, true, None).unwrap();
        // into the Trash, folder and all
        let it = delete_ui_in(&root, &uis, &ui.id, Some(&game)).unwrap().unwrap();
        assert_eq!(it.folder.as_deref(), Some("Shiny"));
        assert!(library::list(&uis).is_empty());
        assert!(!crate::install::uifiles(&game).join("Shiny").exists());
        assert_eq!(list_in(&root).len(), 1);
        assert!(list_in(&root)[0].bytes > 0);
        // a new Shiny meanwhile: the old one comes back as Shiny2, folder too
        library::save(&uis, None, &r, false, None).unwrap();
        let back = restore_in(&root, &uis, &images, &it.id, Some(&game)).unwrap();
        assert_eq!(back.recipe.name, "Shiny2");
        assert_eq!(back.folder_name(), "Shiny2");
        let ini = std::fs::read_to_string(crate::install::uifiles(&game).join("Shiny2").join("default1080.ini")).unwrap();
        assert!(ini.contains("UISkin=Shiny2"));
        assert!(list_in(&root).is_empty());
        // keep times
        let it2 = delete_ui_in(&root, &uis, &back.id, Some(&game)).unwrap().unwrap();
        assert!(expired_in(&root, Some(30)).is_empty());
        assert!(expired_in(&root, None).is_empty());
        assert_eq!(expired_in(&root, Some(0)).len(), 1);
        // deleted right away
        set_keep_days_in(&root, Some(0)).unwrap();
        assert_eq!(cleanup_in(&root, None), 1, "turning the Trash off empties it");
        let last = library::list(&uis).pop().unwrap();
        assert!(delete_ui_in(&root, &uis, &last.id, Some(&game)).unwrap().is_none());
        assert!(list_in(&root).is_empty() && library::list(&uis).is_empty());
        assert!(delete_forever_in(&root, &it2.id).is_ok(), "already gone is fine");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn older_removed_uis_move_in() {
        let tmp = std::env::temp_dir().join(format!("eqlf-trash-old-{}", rand::random::<u32>()));
        let (root, removed, uis, game, images) = (tmp.join("trash"), tmp.join("removed-uis"), tmp.join("uis"), tmp.join("game"), tmp.join("images"));
        built(&tmp.join("old"), "Gone");
        std::fs::create_dir_all(&removed).unwrap();
        std::fs::rename(crate::install::uifiles(&tmp.join("old")).join("Gone"), removed.join("Gone-20261208-142316")).unwrap();
        std::fs::create_dir_all(crate::install::uifiles(&game)).unwrap();
        assert_eq!(cleanup_in(&root, Some(&removed)), 0);
        assert!(!removed.exists());
        let items = list_in(&root);
        assert_eq!((items.len(), items[0].name.as_str(), items[0].saved_ui), (1, "Gone", false));
        let ui = restore_in(&root, &uis, &images, &items[0].id, Some(&game)).unwrap();
        assert_eq!(ui.recipe.name, "Gone");
        assert!(ui.built_elsewhere(), "comes back needing a rebuild");
        assert!(crate::install::uifiles(&game).join("Gone").join(crate::skin::MARKER).is_file());
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn unique_names() {
        let t = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(unique_name("Shiny", &t(&["other"])), "Shiny");
        assert_eq!(unique_name("Shiny", &t(&["shiny"])), "Shiny2");
        assert_eq!(unique_name("Shiny2", &t(&["shiny2", "Shiny3"])), "Shiny4");
        assert_eq!(unique_name("a b!", &t(&[])), "ab");
    }
}
