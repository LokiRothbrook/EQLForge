//! Lokisoft EQL Forge — desktop shell. All real work happens in the engine;
//! these commands are thin wrappers the React UI calls.

#[cfg(target_os = "linux")]
mod desktop_id;

use eqlforge_engine::studio::{self, png_data_url};
use eqlforge_engine::{features, install, recipe, settings, Recipe};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use tauri::{Emitter, Manager};

type Res<T> = Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    format!("{e:#}")
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct AppConfig {
    game_path: Option<PathBuf>,
    /// Last recipe being edited (restored on start).
    recipe: Option<Recipe>,
    /// Player saw the welcome guide.
    welcomed: bool,
    /// The recipe as last opened / built / saved (to spot unsaved edits).
    baseline: Option<Recipe>,
    /// Saved UI being edited (None = a new one not saved yet).
    editing_id: Option<String>,
    /// The old single recipe was moved into My UIs.
    migrated: bool,
}

fn config_path(app: &tauri::AppHandle) -> Res<PathBuf> {
    let dir = app.path().app_config_dir().map_err(err)?;
    std::fs::create_dir_all(&dir).map_err(err)?;
    Ok(dir.join("config.json"))
}

#[tauri::command]
fn get_config(app: tauri::AppHandle) -> Res<AppConfig> {
    let p = config_path(&app)?;
    Ok(std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default())
}

#[tauri::command]
fn set_config(app: tauri::AppHandle, config: AppConfig) -> Res<()> {
    std::fs::write(config_path(&app)?, serde_json::to_string_pretty(&config).map_err(err)?).map_err(err)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct AppInfo {
    version: String,
    implemented: Vec<&'static str>,
    backup_folder: PathBuf,
    /// Whether this copy can update itself: installers on Windows and macOS and the AppImage
    /// on Linux can; .deb and .rpm installs belong to the system package manager.
    self_update: bool,
}

#[tauri::command]
fn app_info(app: tauri::AppHandle) -> AppInfo {
    AppInfo {
        version: app.package_info().version.to_string(),
        implemented: features::implemented(),
        backup_folder: settings::backup_root(),
        self_update: cfg!(any(target_os = "windows", target_os = "macos")) || std::env::var_os("APPIMAGE").is_some(),
    }
}

#[tauri::command]
async fn detect_installs() -> Vec<install::InstallInfo> {
    tauri::async_runtime::spawn_blocking(install::detect).await.unwrap_or_default()
}

#[tauri::command]
async fn inspect_install(path: PathBuf) -> install::InstallInfo {
    let p = path.clone();
    tauri::async_runtime::spawn_blocking(move || install::inspect(&p)).await.unwrap_or_else(|e| install::InstallInfo {
        path,
        ok: false,
        problem: Some(format!("EQL Forge couldn't check that folder ({e}). Try picking it again.")),
        has_default_modern: false,
        has_eqgame: false,
        skins: vec![],
        forged: vec![],
        characters: vec![],
    })
}

#[tauri::command]
fn palette_presets() -> Vec<recipe::PalettePreset> {
    recipe::palette_presets()
}

/// Ready-made looks for My UIs (Add a prebuilt theme).
#[tauri::command]
fn theme_packs() -> Vec<recipe::ThemePack> {
    recipe::theme_packs()
}

#[tauri::command]
fn theme_recipe(id: String) -> Res<Recipe> {
    recipe::theme_recipe(&id).ok_or_else(|| "unknown theme".to_string())
}

#[tauri::command]
fn default_recipe() -> Recipe {
    Recipe::default()
}

/// Apply a starting look from step 2 ("default", "classic", "neon").
#[tauri::command]
fn starting_look(recipe: Recipe, kind: String, preset: Option<String>, texture: Option<String>) -> Recipe {
    studio::starting_look(recipe, &kind, preset.as_deref(), texture)
}

/// Picture tiles for the fantasy textures, in the recipe's colors.
#[tauri::command]
async fn fantasy_tiles(recipe: Recipe) -> Vec<studio::TextureTile> {
    tauri::async_runtime::spawn_blocking(move || studio::fantasy_tiles(&recipe)).await.unwrap_or_default()
}

/// The colors the current fantasy texture is painted with (for the pickers).
#[tauri::command]
fn texture_colors(recipe: Recipe) -> studio::TextureColorsOut {
    studio::texture_colors(&recipe)
}

/// The casting, experience, AA and target of target bar colors when none is picked, for the swatches.
#[tauri::command]
fn bar_defaults(recipe: Recipe) -> Vec<String> {
    studio::bar_defaults(&recipe)
}

/// The four tones (dark to highlight) of each metal choice, for swatches.
#[tauri::command]
fn metal_tones(recipe: Recipe, choices: Vec<String>) -> Vec<Vec<String>> {
    studio::metal_tones(&recipe, &choices)
}

#[tauri::command]
fn validate_recipe(recipe: Recipe) -> Vec<String> {
    recipe.validate()
}

fn library(app: &tauri::AppHandle) -> Res<PathBuf> {
    Ok(app.path().app_data_dir().map_err(err)?.join("images"))
}

/// The recipe stored inside a skin EQL Forge built (its images are copied
/// into the app's image library).
#[tauri::command]
fn load_forged_recipe(app: tauri::AppHandle, game: PathBuf, skin: String) -> Res<Recipe> {
    check_skin(&skin)?;
    Recipe::from_skin_folder(&install::uifiles(&game).join(&skin), &library(&app)?).map_err(err)
}

/// Open a UI folder from anywhere (e.g. one someone shared).
#[tauri::command]
fn open_skin_folder(app: tauri::AppHandle, path: PathBuf) -> Res<Recipe> {
    Recipe::from_skin_folder(&path, &library(&app)?).map_err(err)
}

// ------------------------------------------------------------ My UIs

/// A UI folder name from the page: letters, digits and _ only, so it can't
/// reach outside the game's uifiles folder.
fn check_skin(skin: &str) -> Res<()> {
    if eqlforge_engine::skin::valid_skin_name(skin) {
        Ok(())
    } else {
        Err("bad UI name".into())
    }
}

fn uis_dir(app: &tauri::AppHandle) -> Res<PathBuf> {
    Ok(app.path().app_data_dir().map_err(err)?.join("uis"))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct UiSummary {
    id: String,
    name: String,
    created: String,
    modified: String,
    built_at: Option<String>,
    needs_build: bool,
    preview: Option<String>,
    recipe: Recipe,
    built: Option<Recipe>,
    /// The name of its folder in the game (differs from `name` while a rename is waiting).
    folder: String,
    hidden: bool,
    /// Added from the game folder: built by another copy of EQL Forge, so rebuild it.
    built_elsewhere: bool,
}

#[tauri::command]
fn list_uis(app: tauri::AppHandle) -> Res<Vec<UiSummary>> {
    let root = uis_dir(&app)?;
    Ok(eqlforge_engine::library::list(&root)
        .into_iter()
        .map(|u| {
            let preview = eqlforge_engine::library::preview_path(&root, &u.id).ok().and_then(|p| std::fs::read(p).ok()).map(|b| png_data_url(&b));
            UiSummary {
                needs_build: u.needs_build(),
                folder: u.folder_name().to_string(),
                hidden: u.hidden,
                built_elsewhere: u.built_elsewhere(),
                id: u.id,
                name: u.recipe.name.clone(),
                created: u.created,
                modified: u.modified,
                built_at: u.built_at,
                preview,
                recipe: u.recipe,
                built: u.built,
            }
        })
        .collect())
}

/// Save a UI (new when `id` is None); `built` = this recipe was just built.
/// A preview picture for My UIs is drawn in the background when the game
/// folder is known.
#[tauri::command]
async fn save_ui(app: tauri::AppHandle, game: Option<PathBuf>, id: Option<String>, recipe: Recipe, built: bool) -> Res<eqlforge_engine::library::SavedUi> {
    let root = uis_dir(&app)?;
    // remember which game files it was built from, to tell when a patch changes them
    let game_ui = if built { game.as_deref().and_then(|g| eqlforge_engine::patches::game_fingerprint(g, &recipe.base).ok()) } else { None };
    let ui = eqlforge_engine::library::save(&root, id.as_deref(), &recipe, built, game_ui).map_err(err)?;
    if let Some(game) = game {
        let (root, id) = (root.clone(), ui.id.clone());
        std::thread::spawn(move || {
            if let (Ok(png), Ok(p)) = (eqlforge_engine::preview_png(&game, &recipe), eqlforge_engine::library::preview_path(&root, &id)) {
                let _ = std::fs::write(p, png);
            }
        });
    }
    Ok(ui)
}

/// Saved UIs built from older game files than the game has now (a patch
/// changed the UI since): their ids.
#[tauri::command]
async fn outdated_uis(app: tauri::AppHandle, game: PathBuf) -> Res<Vec<String>> {
    let root = uis_dir(&app)?;
    tauri::async_runtime::spawn_blocking(move || eqlforge_engine::library::outdated(&root, &game)).await.map_err(err)
}

#[tauri::command]
fn ui_name_problem(app: tauri::AppHandle, id: Option<String>, recipe: Recipe) -> Res<Option<String>> {
    Ok(eqlforge_engine::library::name_problem(&uis_dir(&app)?, id.as_deref(), &recipe))
}

/// Delete a saved UI: into the Trash with its built folder from the game,
/// or gone for good when the Trash is set to delete right away (then None).
#[tauri::command]
async fn delete_ui(app: tauri::AppHandle, id: String, game: Option<PathBuf>) -> Res<Option<eqlforge_engine::trash::TrashItem>> {
    let root = uis_dir(&app)?;
    blocking(move || eqlforge_engine::trash::delete_ui(&root, &id, game.as_deref()).map_err(err)).await
}

/// Run file work off the main thread, so the window keeps drawing while a
/// big UI folder is moved or deleted.
async fn blocking<T: Send + 'static>(f: impl FnOnce() -> Res<T> + Send + 'static) -> Res<T> {
    tauri::async_runtime::spawn_blocking(f).await.map_err(err)?
}

#[tauri::command]
fn set_ui_hidden(app: tauri::AppHandle, id: String, hidden: bool) -> Res<()> {
    eqlforge_engine::library::set_hidden(&uis_dir(&app)?, &id, hidden).map(|_| ()).map_err(err)
}

/// A saved UI was renamed: rename its built folder in the game to match and
/// point `files` (characters' UI settings files) at the new name.
#[tauri::command]
fn rename_built_ui(app: tauri::AppHandle, game: PathBuf, id: String, files: Vec<String>) -> Res<()> {
    let root = uis_dir(&app)?;
    let ui = eqlforge_engine::library::get(&root, &id).map_err(err)?;
    let (old, new) = (ui.folder_name().to_string(), ui.recipe.name.clone());
    if old == new {
        return Ok(());
    }
    if !files.is_empty() && settings::game_running() {
        return Err(format!(
            "EverQuest Legends is running. Close the game first: it saves its settings when it exits, which would switch your characters back to {old}."
        ));
    }
    let in_game = install::uifiles(&game).join(&old).join(eqlforge_engine::skin::MARKER).is_file();
    if in_game {
        eqlforge_engine::library::rename_built_skin(&game, &old, &new).map_err(err)?;
    }
    eqlforge_engine::library::built_renamed(&root, &id).map_err(err)?;
    if in_game && !files.is_empty() {
        settings::switch_skin(&game, &files, &new).map_err(err)?;
    }
    Ok(())
}

/// The old folder stays in the game as a UI of its own; this saved UI
/// counts as not built under its new name.
#[tauri::command]
fn keep_old_folder(app: tauri::AppHandle, id: String) -> Res<()> {
    eqlforge_engine::library::forget_built(&uis_dir(&app)?, &id).map(|_| ()).map_err(err)
}

/// EQL Forge folders in the game, each with any problem in its recipe.
#[tauri::command]
async fn found_uis(game: PathBuf) -> Vec<eqlforge_engine::library::FoundUi> {
    tauri::async_runtime::spawn_blocking(move || eqlforge_engine::library::found_uis(&game)).await.unwrap_or_default()
}

/// Add a UI from the game folder to My UIs, as it is (it shows as needing a rebuild).
#[tauri::command]
fn adopt_found_ui(app: tauri::AppHandle, game: PathBuf, skin: String, name: String) -> Res<eqlforge_engine::library::SavedUi> {
    adopt_found(&app, &game, &skin, &name, false)
}

fn adopt_found(app: &tauri::AppHandle, game: &Path, skin: &str, name: &str, hidden: bool) -> Res<eqlforge_engine::library::SavedUi> {
    check_skin(skin)?;
    let mut r = Recipe::from_skin_folder(&install::uifiles(game).join(skin), &library(app)?).map_err(err)?;
    r.name = name.to_string();
    let root = uis_dir(app)?;
    let mut ui = eqlforge_engine::library::adopt(&root, &r).map_err(err)?;
    if hidden {
        ui = eqlforge_engine::library::set_hidden(&root, &ui.id, true).map_err(err)?;
    }
    let (root2, id, game) = (root.clone(), ui.id.clone(), game.to_path_buf());
    std::thread::spawn(move || {
        if let (Ok(png), Ok(p)) = (eqlforge_engine::preview_png(&game, &r), eqlforge_engine::library::preview_path(&root2, &id)) {
            let _ = std::fs::write(p, png);
        }
    });
    Ok(ui)
}

/// Hide UIs found in the game folder: they join My UIs as hidden UIs (left
/// out of Rebuild all and the patch notice), so every hidden UI is in one
/// place. Damaged ones can't join, so they're only hidden in the found list.
/// Returns how many joined My UIs.
#[tauri::command]
fn hide_found_uis(app: tauri::AppHandle, game: PathBuf, names: Vec<String>) -> Res<usize> {
    hide_found(&app, &game, &names)
}

fn hide_found(app: &tauri::AppHandle, game: &Path, names: &[String]) -> Res<usize> {
    static ONE_AT_A_TIME: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = ONE_AT_A_TIME.lock().unwrap_or_else(|e| e.into_inner());
    let root = uis_dir(app)?;
    let mine: Vec<String> =
        eqlforge_engine::library::list(&root).iter().flat_map(|u| [u.recipe.name.to_ascii_lowercase(), u.folder_name().to_ascii_lowercase()]).collect();
    let (mut joined, mut damaged) = (Vec::new(), Vec::new());
    for n in names {
        if mine.contains(&n.to_ascii_lowercase()) {
            continue;
        }
        match adopt_found(app, game, n, n, true) {
            Ok(_) => joined.push(n.clone()),
            Err(_) => damaged.push(n.clone()),
        }
    }
    mark_found(app.clone(), joined.clone(), Some(false))?;
    mark_found(app.clone(), damaged, Some(true))?;
    Ok(joined.len())
}

/// UIs hidden from the found list by version 1.3.x before hidden found UIs
/// joined My UIs: add them to My UIs as hidden UIs. Returns how many.
#[tauri::command]
async fn adopt_hidden_found(app: tauri::AppHandle, game: PathBuf) -> Res<usize> {
    tauri::async_runtime::spawn_blocking(move || {
        let st = found_state(app.clone())?;
        let names: Vec<String> = eqlforge_engine::library::found_uis(&game)
            .into_iter()
            .filter(|f| f.problem.is_none() && st.hidden.contains(&f.name.to_ascii_lowercase()))
            .map(|f| f.name)
            .collect();
        if names.is_empty() {
            return Ok(0);
        }
        hide_found(&app, &game, &names)
    })
    .await
    .map_err(err)?
}

/// Found UIs the app already told the player about (`seen`) or that they
/// hid (`hidden`), by folder name in lower case.
#[derive(Debug, Default, Clone, Serialize, Deserialize)]
#[serde(default)]
struct FoundState {
    seen: Vec<String>,
    hidden: Vec<String>,
}

fn found_state_path(app: &tauri::AppHandle) -> Res<PathBuf> {
    Ok(app.path().app_data_dir().map_err(err)?.join("found-uis.json"))
}

#[tauri::command]
fn found_state(app: tauri::AppHandle) -> Res<FoundState> {
    Ok(std::fs::read_to_string(found_state_path(&app)?).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default())
}

/// Mark found UIs as seen, and hide or show them (`hidden`: None leaves that alone).
#[tauri::command]
fn mark_found(app: tauri::AppHandle, names: Vec<String>, hidden: Option<bool>) -> Res<FoundState> {
    let mut st = found_state(app.clone())?;
    for n in names.iter().map(|n| n.to_ascii_lowercase()) {
        if !st.seen.contains(&n) {
            st.seen.push(n.clone());
        }
        match hidden {
            Some(true) if !st.hidden.contains(&n) => st.hidden.push(n),
            Some(false) => st.hidden.retain(|h| *h != n),
            _ => {}
        }
    }
    let p = found_state_path(&app)?;
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d).map_err(err)?;
    }
    std::fs::write(p, serde_json::to_string_pretty(&st).map_err(err)?).map_err(err)?;
    Ok(st)
}

// ------------------------------------------------------------ Trash

#[tauri::command]
async fn trash_list() -> Res<Vec<eqlforge_engine::trash::TrashItem>> {
    blocking(|| Ok(eqlforge_engine::trash::list())).await
}

#[tauri::command]
async fn trash_restore(app: tauri::AppHandle, id: String, game: Option<PathBuf>) -> Res<String> {
    let (root, images) = (uis_dir(&app)?, library(&app)?);
    blocking(move || eqlforge_engine::trash::restore(&root, &images, &id, game.as_deref()).map(|u| u.recipe.name).map_err(err)).await
}

#[tauri::command]
async fn trash_delete(id: String) -> Res<()> {
    blocking(move || eqlforge_engine::trash::delete_forever(&id).map_err(err)).await
}

#[tauri::command]
async fn trash_empty() -> Res<usize> {
    blocking(|| eqlforge_engine::trash::empty().map_err(err)).await
}

/// Older removed UIs move in, and items past the keep time go. Returns how many went.
#[tauri::command]
async fn trash_cleanup() -> usize {
    tauri::async_runtime::spawn_blocking(eqlforge_engine::trash::cleanup).await.unwrap_or(0)
}

/// Days deleted UIs stay in the Trash: null = until emptied, 0 = no Trash.
#[tauri::command]
fn trash_keep_days() -> Option<u32> {
    eqlforge_engine::trash::keep_days()
}

#[tauri::command]
async fn set_trash_keep_days(days: Option<u32>) -> Res<usize> {
    blocking(move || {
        eqlforge_engine::trash::set_keep_days(days).map_err(err)?;
        Ok(eqlforge_engine::trash::cleanup())
    })
    .await
}

/// The items a keep time would delete now (to ask before shortening it).
#[tauri::command]
async fn trash_expired(days: Option<u32>) -> Res<Vec<eqlforge_engine::trash::TrashItem>> {
    blocking(move || Ok(eqlforge_engine::trash::expired(days))).await
}

/// Copy a picked image into the app's library; returns the library path.
#[tauri::command]
fn import_image(app: tauri::AppHandle, path: PathBuf) -> Res<String> {
    recipe::import_image(&path, &library(&app)?).map(|p| p.to_string_lossy().to_string()).map_err(err)
}

#[tauri::command]
fn missing_images(recipe: Recipe) -> Vec<String> {
    recipe.missing_images()
}

fn presets_path(app: &tauri::AppHandle) -> Res<PathBuf> {
    Ok(config_path(app)?.with_file_name("presets.json"))
}

fn read_presets(app: &tauri::AppHandle) -> Vec<recipe::PalettePreset> {
    presets_path(app).ok().and_then(|p| std::fs::read_to_string(p).ok()).and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

/// The player's own saved color presets.
#[tauri::command]
fn list_my_presets(app: tauri::AppHandle) -> Vec<recipe::PalettePreset> {
    read_presets(&app)
}

#[tauri::command]
fn save_my_preset(app: tauri::AppHandle, name: String, main: String, accent: String, light_background: bool) -> Res<recipe::PalettePreset> {
    let name = name.trim().to_string();
    if name.is_empty() {
        return Err("Give your preset a name.".into());
    }
    let mut list = read_presets(&app);
    let id = format!("mine-{}", name.to_ascii_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect::<String>());
    let p = recipe::PalettePreset::custom(&id, &name, &main, &accent, light_background);
    list.retain(|x| x.id != id);
    list.push(p.clone());
    std::fs::write(presets_path(&app)?, serde_json::to_string_pretty(&list).map_err(err)?).map_err(err)?;
    Ok(p)
}

#[tauri::command]
fn delete_my_preset(app: tauri::AppHandle, id: String) -> Res<()> {
    let mut list = read_presets(&app);
    list.retain(|x| x.id != id);
    std::fs::write(presets_path(&app)?, serde_json::to_string_pretty(&list).map_err(err)?).map_err(err)
}

#[tauri::command]
fn import_recipe(path: PathBuf) -> Res<Recipe> {
    Recipe::from_json(&std::fs::read_to_string(&path).map_err(err)?).map_err(err)
}

#[tauri::command]
fn export_recipe(path: PathBuf, recipe: Recipe) -> Res<()> {
    std::fs::write(path, recipe.to_json()).map_err(err)
}

/// Preview scene as a PNG data URL.
#[tauri::command]
async fn preview(game: PathBuf, recipe: Recipe) -> Res<String> {
    let png = tauri::async_runtime::spawn_blocking(move || eqlforge_engine::preview_png(&game, &recipe)).await.map_err(err)?.map_err(err)?;
    Ok(png_data_url(&png))
}

/// Close-up preview for a Customize section ("icons", "slots", "art").
#[tauri::command]
async fn closeup(game: PathBuf, recipe: Recipe, kind: String) -> Res<String> {
    let png = tauri::async_runtime::spawn_blocking(move || eqlforge_engine::closeup_png(&game, &recipe, &kind)).await.map_err(err)?.map_err(err)?;
    Ok(png_data_url(&png))
}

/// Liquid bar animation frames as PNG data URLs.
#[tauri::command]
async fn liquid_frames(recipe: Recipe) -> Vec<String> {
    tauri::async_runtime::spawn_blocking(move || eqlforge_engine::liquid_frames(&recipe).into_iter().map(|png| png_data_url(&png)).collect())
        .await
        .unwrap_or_default()
}

#[derive(Clone, Serialize)]
struct Progress {
    fraction: f32,
    message: String,
}

#[tauri::command]
async fn build_skin(app: tauri::AppHandle, game: PathBuf, recipe: Recipe) -> Res<eqlforge_engine::BuildReport> {
    tauri::async_runtime::spawn_blocking(move || {
        // settings snapshot first, so anything that follows can be undone
        let _ = settings::create_snapshot(&game, &format!("Before building {}", recipe.name), true);
        let mut cb = |f: f32, m: &str| {
            let _ = app.emit("build-progress", Progress { fraction: f, message: m.to_string() });
        };
        eqlforge_engine::build(&game, &recipe, None, &mut cb)
    })
    .await
    .map_err(err)?
    .map_err(err)
}

#[derive(Serialize)]
struct UiFile {
    label: String,
    file: String,
}

/// The per-character UI settings files in the game folder.
#[tauri::command]
fn ui_files(game: PathBuf) -> Vec<UiFile> {
    settings::ui_files(&game).into_iter().map(|(label, file)| UiFile { label, file }).collect()
}

/// The characters whose UI file uses this UI.
#[tauri::command]
fn skin_users(game: PathBuf, skin: String) -> Vec<UiFile> {
    settings::skin_users(&game, &skin).into_iter().map(|(label, file)| UiFile { label, file }).collect()
}

/// Switch characters to another UI (snapshot first; refuses while the game runs).
#[tauri::command]
fn switch_skin(game: PathBuf, files: Vec<String>, to: String) -> Res<usize> {
    settings::switch_skin(&game, &files, &to).map_err(err)
}

/// Every UI folder in the game's uifiles.
#[tauri::command]
fn game_skins(game: PathBuf) -> Vec<String> {
    let mut out: Vec<String> = std::fs::read_dir(install::uifiles(&game))
        .map(|rd| rd.flatten().filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().to_string()).collect())
        .unwrap_or_default();
    out.sort_by_key(|s| s.to_ascii_lowercase());
    out
}

/// Forget saved player/target/pet window sizes and pick the skin's first
/// layout, for the chosen characters (snapshot first; refuses while the game runs).
#[tauri::command]
fn reset_window_layouts(game: PathBuf, skin: String, files: Vec<String>) -> Res<usize> {
    settings::reset_window_layouts(&game, &skin, &files).map_err(err)
}

#[tauri::command]
fn list_snapshots(game: PathBuf) -> Res<Vec<settings::Snapshot>> {
    settings::list_snapshots(&game).map_err(err)
}

#[tauri::command]
fn backup_limit() -> usize {
    settings::keep_automatic()
}

#[tauri::command]
fn set_backup_limit(game: Option<PathBuf>, keep: usize) -> Res<usize> {
    settings::set_keep_automatic(game.as_deref(), keep).map_err(err)
}

#[tauri::command]
fn create_snapshot(game: PathBuf, label: String) -> Res<settings::Snapshot> {
    settings::create_snapshot(&game, &label, false).map_err(err)
}

#[tauri::command]
fn restore_snapshot(game: PathBuf, id: String, only: Option<Vec<String>>) -> Res<usize> {
    settings::restore_snapshot(&game, &id, only.as_deref()).map_err(err)
}

#[tauri::command]
fn delete_snapshot(game: PathBuf, id: String) -> Res<()> {
    settings::delete_snapshot(&game, &id).map_err(err)
}

#[tauri::command]
fn snapshot_file(game: PathBuf, id: String, rel: String) -> Res<String> {
    settings::snapshot_file(&game, &id, &rel).map_err(err)
}

#[tauri::command]
fn config_files(game: PathBuf) -> Vec<String> {
    settings::config_files(&game).into_iter().filter_map(|p| p.strip_prefix(&game).ok().map(|r| r.to_string_lossy().replace('\\', "/"))).collect()
}

#[tauri::command]
fn read_ini(game: PathBuf, rel: String) -> Res<Vec<settings::IniEntry>> {
    settings::read_ini(&game, &rel).map_err(err)
}

#[tauri::command]
fn edit_ini(game: PathBuf, rel: String, changes: Vec<settings::IniEntry>) -> Res<settings::Snapshot> {
    settings::edit_ini(&game, &rel, &changes).map_err(err)
}

#[tauri::command]
fn game_running() -> bool {
    settings::game_running()
}

/// How the game in this folder can be started ("Lutris", "Steam", "LaunchPad"), if it can.
#[tauri::command]
async fn game_launcher(game: String) -> Option<String> {
    eqlforge_engine::launch::find(std::path::Path::new(&game)).map(|l| l.name().to_string())
}

#[tauri::command]
async fn launch_game(game: String) -> Result<(), String> {
    eqlforge_engine::launch::launch(std::path::Path::new(&game)).map_err(|e| e.to_string())
}

/// Bag sizes from the player's /outputfile inventory files.
#[tauri::command]
fn find_outputfiles(game: PathBuf) -> Vec<eqlforge_engine::features::bags::OutputFile> {
    eqlforge_engine::features::bags::find_outputfiles(&game)
}

/// PNG data URL of the cursor set a recipe would build.
#[tauri::command]
fn cursor_preview(recipe: Recipe) -> String {
    studio::cursor_preview(&recipe)
}

#[tauri::command]
fn ring_list() -> Vec<studio::RingInfo> {
    studio::ring_list()
}

/// On-the-ground look of a ring (tinted yellow like a "difficult" con).
#[tauri::command]
async fn ring_preview(style: String) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || studio::ring_preview(&style)).await.ok().flatten()
}

/// Write a .eqlforge share file (recipe + your images + a preview picture).
#[tauri::command]
async fn export_share(game: Option<PathBuf>, recipe: Recipe, path: PathBuf) -> Res<()> {
    tauri::async_runtime::spawn_blocking(move || {
        let preview = game.as_ref().and_then(|g| eqlforge_engine::preview_png(g, &recipe).ok());
        eqlforge_engine::share::export_share(&recipe, preview.as_deref(), &path)
    })
    .await
    .map_err(err)?
    .map_err(err)
}

/// Share a UI straight from the list (without opening it).
#[tauri::command]
async fn export_share_skin(app: tauri::AppHandle, game: PathBuf, skin: String, path: PathBuf) -> Res<()> {
    check_skin(&skin)?;
    let lib = library(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let recipe = Recipe::from_skin_folder(&install::uifiles(&game).join(&skin), &lib)?;
        let preview = eqlforge_engine::preview_png(&game, &recipe).ok();
        eqlforge_engine::share::export_share(&recipe, preview.as_deref(), &path)
    })
    .await
    .map_err(err)?
    .map_err(err)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SharedFile {
    recipe: Recipe,
    preview: Option<String>,
    kind: String,
    path: String,
}

/// Read a .eqlforge file, UI zip, recipe .json or UI folder (doesn't apply it).
#[tauri::command]
async fn read_share(app: tauri::AppHandle, path: PathBuf) -> Res<SharedFile> {
    let lib = library(&app)?;
    tauri::async_runtime::spawn_blocking(move || {
        let i = eqlforge_engine::share::import_any(&path, &lib)?;
        Ok::<_, anyhow::Error>(SharedFile {
            recipe: i.recipe,
            preview: i.preview_png.as_deref().map(png_data_url),
            kind: i.kind.into(),
            path: path.to_string_lossy().to_string(),
        })
    })
    .await
    .map_err(err)?
    .map_err(err)
}

#[derive(Serialize)]
struct ZipReport {
    kept: usize,
    skipped: usize,
}

/// Build the recipe and zip it for players without EQL Forge.
#[tauri::command]
async fn export_ui_zip(app: tauri::AppHandle, game: PathBuf, recipe: Recipe, path: PathBuf) -> Res<ZipReport> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut cb = |f: f32, m: &str| {
            let _ = app.emit("export-progress", Progress { fraction: f, message: m.to_string() });
        };
        eqlforge_engine::share::export_ui_zip(&game, &recipe, &path, &mut cb).map(|(kept, skipped)| ZipReport { kept, skipped })
    })
    .await
    .map_err(err)?
    .map_err(err)
}

/// Zip a UI that's already built (from the list), as it is now.
#[tauri::command]
async fn zip_existing_ui(app: tauri::AppHandle, game: PathBuf, skin: String, path: PathBuf) -> Res<ZipReport> {
    check_skin(&skin)?;
    tauri::async_runtime::spawn_blocking(move || {
        let mut cb = |f: f32, m: &str| {
            let _ = app.emit("export-progress", Progress { fraction: f, message: m.to_string() });
        };
        let default = install::find_skin(&game, "default").ok();
        eqlforge_engine::share::zip_ui_folder(&install::uifiles(&game).join(&skin), default, &path, &mut cb).map(|(kept, skipped)| ZipReport { kept, skipped })
    })
    .await
    .map_err(err)?
    .map_err(err)
}

/// A .eqlforge file the app was started with (double-click), if any.
#[tauri::command]
fn startup_file(state: tauri::State<'_, StartupFile>) -> Option<String> {
    state.0.lock().unwrap_or_else(|e| e.into_inner()).take()
}

struct StartupFile(std::sync::Mutex<Option<String>>);

fn eqlforge_arg(args: &[String]) -> Option<String> {
    args.iter().skip(1).find(|a| a.to_ascii_lowercase().ends_with(".eqlforge") || a.to_ascii_lowercase().ends_with(".zip")).cloned()
}

/// Picture tiles for the background choices, in the recipe's colors.
#[tauri::command]
async fn background_tiles(recipe: Recipe) -> Vec<studio::BackgroundTile> {
    tauri::async_runtime::spawn_blocking(move || studio::background_tiles(&recipe)).await.unwrap_or_default()
}

#[tauri::command]
fn analyze_image(path: PathBuf) -> Res<eqlforge_engine::features::materials::ImageReport> {
    eqlforge_engine::features::materials::analyze_file(&path).map_err(err)
}

pub fn run() {
    // WebKitGTK's DMA-BUF renderer shows a blank window on many NVIDIA /
    // rolling-release setups; the fallback costs nothing for this app.
    #[cfg(target_os = "linux")]
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }
    #[cfg(target_os = "linux")]
    desktop_id::set();
    let args: Vec<String> = std::env::args().collect();
    tauri::Builder::default()
        // a second launch (double-clicking a .eqlforge file while the app is
        // open) hands its file to the running window instead
        .plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
            if let Some(f) = eqlforge_arg(&argv) {
                let _ = app.emit("open-file", f);
            }
        }))
        .manage(StartupFile(std::sync::Mutex::new(eqlforge_arg(&args))))
        .setup(|app| {
            // sharp icon for the taskbar / Alt-Tab on Windows and X11 (KDE and
            // GNOME on Wayland use the installed .desktop entry's icon instead,
            // see desktop_id)
            if let Some(w) = app.get_webview_window("main") {
                if let Ok(icon) = tauri::image::Image::from_bytes(include_bytes!("../icons/icon.png")) {
                    let _ = w.set_icon(icon);
                }
            }
            Ok(())
        })
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_clipboard_manager::init())
        .invoke_handler(tauri::generate_handler![
            get_config,
            list_uis,
            save_ui,
            outdated_uis,
            ui_name_problem,
            delete_ui,
            set_config,
            app_info,
            detect_installs,
            inspect_install,
            palette_presets,
            default_recipe,
            validate_recipe,
            theme_packs,
            theme_recipe,
            starting_look,
            fantasy_tiles,
            texture_colors,
            metal_tones,
            bar_defaults,
            ui_files,
            reset_window_layouts,
            load_forged_recipe,
            set_ui_hidden,
            rename_built_ui,
            keep_old_folder,
            found_uis,
            adopt_found_ui,
            hide_found_uis,
            adopt_hidden_found,
            found_state,
            mark_found,
            trash_list,
            trash_restore,
            trash_delete,
            trash_empty,
            trash_cleanup,
            trash_keep_days,
            set_trash_keep_days,
            trash_expired,
            open_skin_folder,
            import_image,
            missing_images,
            list_my_presets,
            save_my_preset,
            delete_my_preset,
            import_recipe,
            export_recipe,
            preview,
            closeup,
            liquid_frames,
            build_skin,
            list_snapshots,
            backup_limit,
            set_backup_limit,
            create_snapshot,
            restore_snapshot,
            delete_snapshot,
            snapshot_file,
            config_files,
            read_ini,
            edit_ini,
            game_running,
            game_launcher,
            launch_game,
            skin_users,
            switch_skin,
            game_skins,
            analyze_image,
            find_outputfiles,
            export_share,
            export_share_skin,
            read_share,
            export_ui_zip,
            zip_existing_ui,
            startup_file,
            background_tiles,
            cursor_preview,
            ring_list,
            ring_preview,
        ])
        .build(tauri::generate_context!())
        .expect("error while starting EQL Forge")
        .run(|_app, _event| {
            // macOS hands double-clicked files over as an event
            #[cfg(target_os = "macos")]
            if let tauri::RunEvent::Opened { urls } = &_event {
                for u in urls {
                    if let Ok(p) = u.to_file_path() {
                        let f = p.to_string_lossy().to_string();
                        if let Some(st) = _app.try_state::<StartupFile>() {
                            *st.0.lock().unwrap_or_else(|e| e.into_inner()) = Some(f.clone());
                        }
                        let _ = _app.emit("open-file", f);
                    }
                }
            }
        });
}
