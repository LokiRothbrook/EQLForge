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
    /// None for UIs built before EQL Forge recorded it; `BUILT_ELSEWHERE`
    /// for UIs added from the game folder, which were built who knows when.
    #[serde(default)]
    pub built_game_ui: Option<String>,
    /// Hidden from My UIs: kept, but not shown or rebuilt by Rebuild all.
    #[serde(default)]
    pub hidden: bool,
}

/// `built_game_ui` of a UI added from the game folder (built by another
/// copy of EQL Forge, maybe from older game files): it counts as outdated.
pub const BUILT_ELSEWHERE: &str = "elsewhere";

impl SavedUi {
    /// Saved changes that aren't in the game folder yet.
    pub fn needs_build(&self) -> bool {
        self.built.as_ref() != Some(&self.recipe)
    }

    /// The name of its folder in the game (the name it was last built under).
    pub fn folder_name(&self) -> &str {
        self.built.as_ref().map(|b| b.name.as_str()).unwrap_or(&self.recipe.name)
    }

    pub fn built_elsewhere(&self) -> bool {
        self.built_game_ui.as_deref() == Some(BUILT_ELSEWHERE)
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
            SavedUi { id, recipe: recipe.clone(), created: t.clone(), modified: t.clone(), built: None, built_at: None, built_game_ui: None, hidden: false }
        }
    };
    ui.recipe = recipe.clone();
    // which version wrote a file only matters for files from someone else
    ui.recipe.made_with = None;
    ui.modified = t.clone();
    if built {
        ui.built = Some(ui.recipe.clone());
        ui.built_at = Some(t);
        ui.built_game_ui = game_ui;
    }
    write(root, &ui)?;
    Ok(ui)
}

/// Hide or show a saved UI in My UIs.
pub fn set_hidden(root: &Path, id: &str, hidden: bool) -> Result<SavedUi> {
    let mut ui = get(root, id)?;
    ui.hidden = hidden;
    write(root, &ui)?;
    Ok(ui)
}

/// Its game folder was renamed to the saved name: the build it has is the
/// same build, under the new name.
pub fn built_renamed(root: &Path, id: &str) -> Result<SavedUi> {
    let mut ui = get(root, id)?;
    if let Some(b) = ui.built.as_mut() {
        b.name = ui.recipe.name.clone();
    }
    write(root, &ui)?;
    Ok(ui)
}

/// The player kept the old folder as a UI of its own: this saved UI isn't
/// built under its new name yet.
pub fn forget_built(root: &Path, id: &str) -> Result<SavedUi> {
    let mut ui = get(root, id)?;
    ui.built = None;
    ui.built_at = None;
    ui.built_game_ui = None;
    write(root, &ui)?;
    Ok(ui)
}

/// Add a UI that is already in the game folder (built by any copy of EQL
/// Forge). It counts as built, but as built from unknown game files, so it
/// shows as needing a rebuild until it's rebuilt here.
pub fn adopt(root: &Path, recipe: &Recipe) -> Result<SavedUi> {
    let ui = save(root, None, recipe, true, Some(BUILT_ELSEWHERE.into()))?;
    Ok(ui)
}

pub(crate) fn write_ui(root: &Path, ui: &SavedUi) -> Result<()> {
    write(root, ui)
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
/// UIs added from the game folder count too; hidden UIs never do.
pub fn outdated(root: &Path, game: &Path) -> Vec<String> {
    let mut now: std::collections::HashMap<String, Option<String>> = Default::default();
    let mut out = vec![];
    for mut ui in list(root) {
        if ui.built.is_none() || ui.hidden {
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

pub(crate) fn copy_dir(src: &Path, dst: &Path) -> Result<()> {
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

/// A UI folder in the game that EQL Forge made, as found when looking
/// through uifiles: whether it can be added to My UIs.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FoundUi {
    pub name: String,
    /// Why it can't be added (its recipe is damaged), in plain words.
    pub problem: Option<String>,
    /// The EQL Forge version that built it, when it says.
    pub made_with: Option<String>,
}

/// Check the recipe inside each EQL Forge folder in the game's uifiles.
pub fn found_uis(game: &Path) -> Vec<FoundUi> {
    let ui = crate::install::uifiles(game);
    let mut v: Vec<FoundUi> = crate::disk::list(&ui)
        .unwrap_or_default()
        .into_iter()
        .filter(|(n, is_file)| !*is_file && !n.starts_with('.') && ui.join(n).join(crate::skin::MARKER).is_file())
        .map(|(name, _)| {
            let read = std::fs::read_to_string(ui.join(&name).join(crate::skin::MARKER)).map_err(anyhow::Error::from).and_then(|t| Recipe::from_json(&t));
            match read {
                Ok(r) => {
                    let core = r.validate_core().into_iter().filter(|p| !p.starts_with("The skin name")).collect::<Vec<_>>();
                    FoundUi { problem: (!core.is_empty()).then(|| core.join(" ")), made_with: r.made_with, name }
                }
                Err(e) => FoundUi { problem: Some(e.to_string()), made_with: None, name },
            }
        })
        .collect();
    v.sort_by_key(|f| f.name.to_ascii_lowercase());
    v
}

/// Point a built UI folder at a new name: the `name` in its recipe and the
/// `UISkin=` lines of its layout files that name the UI itself (copies of the
/// game's own layouts name default_modern and stay). Nothing else in a built
/// UI holds its name, so the folder ends up the same as a fresh build under `new`.
pub fn retarget_folder(dir: &Path, new: &str) -> Result<()> {
    if !crate::skin::valid_skin_name(new) {
        bail!("bad UI name");
    }
    let marker = dir.join(crate::skin::MARKER);
    let t = std::fs::read_to_string(&marker).context("this folder has no EQL Forge recipe")?;
    // the top-level "name" (two spaces in: the recipe is written pretty)
    let name_rx = regex::Regex::new(r#"(?m)^  "name": "([^"]*)""#).unwrap();
    let Some(old) = name_rx.captures(&t).map(|c| c[1].to_string()) else { bail!("this folder's recipe has no name") };
    std::fs::write(&marker, name_rx.replace(&t, format!(r#"  "name": "{new}""#).as_str()).as_bytes())?;
    let skin_rx = regex::bytes::Regex::new(&format!(r"(?mi)^(UISkin=){}([ \t]*\r?)$", regex::escape(&old))).unwrap();
    for e in std::fs::read_dir(dir)? {
        let p = e?.path();
        if p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("ini")) {
            let raw = std::fs::read(&p)?;
            let out = skin_rx.replace_all(&raw, |c: &regex::bytes::Captures| [&c[1], new.as_bytes(), &c[2]].concat());
            if out[..] != raw[..] {
                std::fs::write(&p, &out[..])?;
            }
        }
    }
    Ok(())
}

/// Rename a UI EQL Forge built in the game's uifiles folder from `old` to
/// `new` (see `retarget_folder`). Refuses folders EQL Forge didn't make and
/// names already taken by another folder.
pub fn rename_built_skin(game: &Path, old: &str, new: &str) -> Result<()> {
    if !crate::skin::valid_skin_name(old) || !crate::skin::valid_skin_name(new) {
        bail!("bad UI name");
    }
    let ui = crate::install::uifiles(game);
    let from = ui.join(old);
    if !from.join(crate::skin::MARKER).is_file() {
        bail!("{old} isn't in the game folder, or wasn't made by EQL Forge");
    }
    let to = ui.join(new);
    let same_folder = old.eq_ignore_ascii_case(new);
    if !same_folder && crate::install::child_ci(&ui, new).is_some() {
        bail!("There's already a UI called {new} in the game folder. Pick another name.");
    }
    if old != new {
        if same_folder {
            // only the capitals change: go through another name (some file systems ignore case)
            let tmp = ui.join(format!(".{new}.eqlforge-rename"));
            std::fs::rename(&from, &tmp)?;
            std::fs::rename(&tmp, &to)?;
        } else {
            std::fs::rename(&from, &to).with_context(|| format!("renaming {old} to {new} (is the game using its files?)"))?;
        }
    }
    retarget_folder(&to, new)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rename_a_built_folder() {
        let tmp = std::env::temp_dir().join(format!("eqlf-rename-test-{}", rand::random::<u32>()));
        let ui = tmp.join("uifiles");
        let old = ui.join("Old");
        std::fs::create_dir_all(&old).unwrap();
        let r = Recipe { name: "Old".into(), ..Recipe::default() };
        std::fs::write(old.join(crate::skin::MARKER), r.portable().0.to_json()).unwrap();
        std::fs::write(old.join("default1080.ini"), "[Main]\r\nUISkin=Old\r\n[Other]\r\nX=1\r\n").unwrap();
        // a copy of the game's own layout names the game's UI: left alone
        std::fs::write(old.join("default720.ini"), "[Main]\r\nUISkin=default_modern\r\n").unwrap();
        std::fs::write(old.join("EQUI.xml"), "<Old/>").unwrap();
        std::fs::create_dir_all(ui.join("Taken")).unwrap();
        assert!(rename_built_skin(&tmp, "Old", "taken").is_err(), "name in use");
        rename_built_skin(&tmp, "Old", "New").unwrap();
        let new = ui.join("New");
        assert!(!old.exists());
        let fresh = Recipe { name: "New".into(), ..Recipe::default() };
        assert_eq!(std::fs::read_to_string(new.join(crate::skin::MARKER)).unwrap(), fresh.portable().0.to_json());
        assert_eq!(std::fs::read_to_string(new.join("default1080.ini")).unwrap(), "[Main]\r\nUISkin=New\r\n[Other]\r\nX=1\r\n");
        assert_eq!(std::fs::read_to_string(new.join("EQUI.xml")).unwrap(), "<Old/>", "other files untouched");
        assert_eq!(std::fs::read_to_string(new.join("default720.ini")).unwrap(), "[Main]\r\nUISkin=default_modern\r\n");
        // only the capitals
        rename_built_skin(&tmp, "New", "NEW").unwrap();
        assert!(std::fs::read_dir(&ui).unwrap().flatten().any(|e| e.file_name() == "NEW"));
        assert!(rename_built_skin(&tmp, "Taken", "Mine").is_err(), "not made by EQL Forge");
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn found_uis_are_checked() {
        let tmp = std::env::temp_dir().join(format!("eqlf-found-test-{}", rand::random::<u32>()));
        let ui = crate::install::uifiles(&tmp);
        for (name, recipe) in [
            ("Good", Recipe { name: "Good".into(), ..Recipe::default() }.portable().0.to_json()),
            ("Newer", Recipe { name: "Newer".into(), made_with: Some("9.0.0".into()), ..Recipe::default() }.to_json()),
            ("Broken", r#"{"name": "Broken", "palette": {"#.to_string()),
            ("BadColor", r##"{"name": "BadColor", "palette": {"main": "#zzzzzz", "accent": "#ff0000"}}"##.to_string()),
        ] {
            std::fs::create_dir_all(ui.join(name)).unwrap();
            std::fs::write(ui.join(name).join(crate::skin::MARKER), recipe).unwrap();
        }
        std::fs::create_dir_all(ui.join("NotOurs")).unwrap();
        let f = found_uis(&tmp);
        let names: Vec<&str> = f.iter().map(|x| x.name.as_str()).collect();
        assert_eq!(names, ["BadColor", "Broken", "Good", "Newer"]);
        assert!(f[0].problem.as_deref().unwrap().contains("#zzzzzz"));
        assert!(f[1].problem.as_deref().unwrap().starts_with("This recipe is damaged"));
        assert_eq!((f[2].problem.is_none(), f[2].made_with.as_deref()), (true, Some(crate::recipe::APP_VERSION)));
        assert_eq!(f[3].made_with.as_deref(), Some("9.0.0"));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn hidden_and_adopted() {
        let tmp = std::env::temp_dir().join(format!("eqlf-hide-test-{}", rand::random::<u32>()));
        let (root, game) = (tmp.join("uis"), tmp.join("game"));
        let stock = game.join("uifiles").join("default_modern");
        std::fs::create_dir_all(&stock).unwrap();
        std::fs::write(stock.join("EQUI.xml"), "<x/>").unwrap();
        let fp = crate::patches::game_fingerprint(&game, "default_modern").unwrap();
        let mine = save(&root, None, &Recipe { name: "Mine".into(), ..Recipe::default() }, true, Some(fp)).unwrap();
        let found = adopt(&root, &Recipe { name: "Found".into(), made_with: Some("9.9.9".into()), ..Recipe::default() }).unwrap();
        assert!(found.built_elsewhere() && !found.needs_build());
        assert_eq!(found.recipe.made_with, None, "saved UIs don't keep madeWith");
        assert_eq!(outdated(&root, &game), vec![found.id.clone()], "added from the game folder: rebuild");
        set_hidden(&root, &found.id, true).unwrap();
        assert!(outdated(&root, &game).is_empty(), "hidden UIs are left alone");
        assert!(get(&root, &found.id).unwrap().hidden);
        // renamed: the build follows the name
        let r2 = Recipe { name: "Renamed".into(), ..Recipe::default() };
        let m = save(&root, Some(&mine.id), &r2, false, None).unwrap();
        assert_eq!(m.folder_name(), "Mine");
        assert_eq!(built_renamed(&root, &mine.id).unwrap().folder_name(), "Renamed");
        assert!(!get(&root, &mine.id).unwrap().needs_build());
        assert!(forget_built(&root, &mine.id).unwrap().built.is_none());
        let _ = std::fs::remove_dir_all(&tmp);
    }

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
