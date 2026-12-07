//! The player's saved UIs ("My UIs"): one JSON file per UI in the app's
//! data folder, with the recipe as saved and the recipe as last built, so the
//! app can tell "saved but not built yet".

use crate::recipe::Recipe;
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedUi {
    pub id: String,
    pub recipe: Recipe,
    pub created: String,
    pub modified: String,
    /// The recipe as it was last built into the game folder.
    #[serde(default)]
    pub built: Option<Recipe>,
    #[serde(default)]
    pub built_at: Option<String>,
    /// Fingerprint of the game's UI files at the last build (see `patches`).
    /// None for UIs built before EQL Forge recorded it.
    #[serde(default)]
    pub built_game_ui: Option<String>,
}

impl SavedUi {
    /// Saved changes that aren't in the game folder yet.
    pub fn needs_build(&self) -> bool {
        self.built.as_ref() != Some(&self.recipe)
    }
}

fn now() -> String {
    chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string()
}

fn path(root: &Path, id: &str) -> Result<PathBuf> {
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        bail!("bad UI id");
    }
    Ok(root.join(format!("{id}.json")))
}

pub fn preview_path(root: &Path, id: &str) -> Result<PathBuf> {
    Ok(path(root, id)?.with_extension("png"))
}

/// Every saved UI, most recently changed first.
pub fn list(root: &Path) -> Vec<SavedUi> {
    let mut v: Vec<SavedUi> = std::fs::read_dir(root)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .filter_map(|e| serde_json::from_str(&std::fs::read_to_string(e.path()).ok()?).ok())
        .collect();
    v.sort_by(|a, b| b.modified.cmp(&a.modified));
    v
}

pub fn get(root: &Path, id: &str) -> Result<SavedUi> {
    let t = std::fs::read_to_string(path(root, id)?).context("that UI isn't saved any more")?;
    Ok(serde_json::from_str(&t)?)
}

/// Problems with saving `recipe` under `id` (None = a new UI): the name must
/// be unique among the saved UIs.
pub fn name_problem(root: &Path, id: Option<&str>, recipe: &Recipe) -> Option<String> {
    list(root)
        .iter()
        .find(|u| Some(u.id.as_str()) != id && u.recipe.name.eq_ignore_ascii_case(&recipe.name))
        .map(|_| format!("You already have a UI called {}. Pick another name on the Starting look page.", recipe.name))
}

/// Save a UI (new when `id` is None). `built` marks this recipe as the one
/// now in the game folder; `game_ui` is the fingerprint of the game files it
/// was built from.
pub fn save(root: &Path, id: Option<&str>, recipe: &Recipe, built: bool, game_ui: Option<String>) -> Result<SavedUi> {
    std::fs::create_dir_all(root)?;
    if let Some(p) = name_problem(root, id, recipe) {
        bail!(p);
    }
    let t = now();
    let mut ui = match id {
        Some(id) => get(root, id)?,
        None => {
            let id = format!("{}-{:04x}", chrono::Local::now().format("%Y%m%d%H%M%S"), rand::random::<u16>());
            SavedUi { id, recipe: recipe.clone(), created: t.clone(), modified: t.clone(), built: None, built_at: None, built_game_ui: None }
        }
    };
    ui.recipe = recipe.clone();
    ui.modified = t.clone();
    if built {
        ui.built = Some(recipe.clone());
        ui.built_at = Some(t);
        ui.built_game_ui = game_ui;
    }
    write(root, &ui)?;
    Ok(ui)
}

fn write(root: &Path, ui: &SavedUi) -> Result<()> {
    let p = path(root, &ui.id)?;
    let tmp = p.with_extension("json.tmp");
    std::fs::write(&tmp, serde_json::to_string_pretty(&ui)?)?;
    std::fs::rename(&tmp, &p)?;
    Ok(())
}

/// UIs built from older game files than the ones in `game` now: a patch has
/// changed the UI since, so they should be rebuilt. UIs built before EQL Forge
/// recorded fingerprints are taken as up to date and get today's fingerprint.
pub fn outdated(root: &Path, game: &Path) -> Vec<String> {
    let mut now: std::collections::HashMap<String, Option<String>> = Default::default();
    let mut out = vec![];
    for mut ui in list(root) {
        if ui.built.is_none() {
            continue;
        }
        let base = ui.recipe.base.clone();
        let cur = now.entry(base.clone()).or_insert_with(|| crate::patches::game_fingerprint(game, &base).ok()).clone();
        let Some(cur) = cur else { continue };
        match &ui.built_game_ui {
            Some(fp) if *fp != cur => out.push(ui.id.clone()),
            Some(_) => {}
            None => {
                ui.built_game_ui = Some(cur);
                let _ = write(root, &ui);
            }
        }
    }
    out
}

pub fn delete(root: &Path, id: &str) -> Result<()> {
    let p = path(root, id)?;
    if p.exists() {
        std::fs::remove_file(&p)?;
    }
    let _ = std::fs::remove_file(preview_path(root, id)?);
    Ok(())
}

fn copy_dir(src: &Path, dst: &Path) -> Result<()> {
    std::fs::create_dir_all(dst)?;
    for e in std::fs::read_dir(src)? {
        let e = e?;
        let to = dst.join(e.file_name());
        if e.file_type()?.is_dir() {
            copy_dir(&e.path(), &to)?;
        } else {
            std::fs::copy(e.path(), &to)?;
        }
    }
    Ok(())
}

/// Take a UI EQL Forge built out of the game's uifiles folder. It is moved
/// into the backup folder (not deleted), so it can be put back by hand.
/// Refuses folders EQL Forge didn't make.
pub fn remove_built_skin(game: &Path, name: &str) -> Result<PathBuf> {
    if name.is_empty() || name.contains(['/', '\\']) || name.starts_with('.') {
        bail!("bad UI name");
    }
    let dir = crate::install::uifiles(game).join(name);
    if !dir.is_dir() {
        bail!("{name} isn't in the game folder");
    }
    if !dir.join(crate::skin::MARKER).exists() {
        bail!("{name} wasn't made by EQL Forge, so it was left alone");
    }
    let dest_root = crate::settings::backup_root().parent().map(|p| p.join("removed-uis")).unwrap_or_else(|| std::env::temp_dir().join("EQLForge-removed-uis"));
    std::fs::create_dir_all(&dest_root)?;
    let dest = dest_root.join(format!("{name}-{}", chrono::Local::now().format("%Y%m%d-%H%M%S")));
    if std::fs::rename(&dir, &dest).is_err() {
        // a different drive: copy, then remove the original
        copy_dir(&dir, &dest)?;
        std::fs::remove_dir_all(&dir)?;
    }
    Ok(dest)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_list_build_delete() {
        let root = std::env::temp_dir().join(format!("eqlf-lib-test-{}", rand::random::<u32>()));
        let mut r = Recipe { name: "One".into(), ..Recipe::default() };
        let a = save(&root, None, &r, false, None).unwrap();
        assert!(a.needs_build());
        r.name = "Two".into();
        let b = save(&root, None, &r, true, None).unwrap();
        assert!(!b.needs_build());
        assert_eq!(list(&root).len(), 2);
        // names are unique
        r.name = "one".into();
        assert!(save(&root, Some(&b.id), &r, false, None).is_err());
        r.name = "Two".into();
        r.hud_layouts = !r.hud_layouts;
        assert!(save(&root, Some(&b.id), &r, false, None).unwrap().needs_build());
        delete(&root, &a.id).unwrap();
        assert_eq!(list(&root).len(), 1);
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn outdated_after_a_patch() {
        let tmp = std::env::temp_dir().join(format!("eqlf-patch-test-{}", rand::random::<u32>()));
        let (root, game) = (tmp.join("uis"), tmp.join("game"));
        let stock = game.join("uifiles").join("default_modern");
        std::fs::create_dir_all(&stock).unwrap();
        std::fs::write(stock.join("EQUI_PetInfoWindow.xml"), "<old/>").unwrap();
        let fp = crate::patches::game_fingerprint(&game, "default_modern").unwrap();
        let r = Recipe { name: "Mine".into(), ..Recipe::default() };
        let mine = save(&root, None, &r, true, Some(fp)).unwrap();
        // built before fingerprints were recorded: taken as up to date
        let old = save(&root, None, &Recipe { name: "Older".into(), ..Recipe::default() }, true, None).unwrap();
        // never built: nothing to rebuild
        save(&root, None, &Recipe { name: "Draft".into(), ..Recipe::default() }, false, None).unwrap();
        assert!(outdated(&root, &game).is_empty());
        assert!(get(&root, &old.id).unwrap().built_game_ui.is_some(), "older UI adopted today's files");
        // the game is patched: the pet window changes
        std::fs::write(stock.join("EQUI_PetInfoWindow.xml"), "<new/>").unwrap();
        let mut out = outdated(&root, &game);
        out.sort();
        let mut want = vec![mine.id.clone(), old.id.clone()];
        want.sort();
        assert_eq!(out, want);
        // rebuilding one brings it up to date
        let fp2 = crate::patches::game_fingerprint(&game, "default_modern").unwrap();
        save(&root, Some(&mine.id), &r, true, Some(fp2)).unwrap();
        assert_eq!(outdated(&root, &game), vec![old.id]);
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
