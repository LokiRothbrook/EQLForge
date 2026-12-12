//! Lokisoft EQL Forge — desktop shell. All real work happens in the engine;
//! these commands are thin wrappers the React UI calls.

#[cfg(target_os = "linux")]
mod desktop_id;

use base64::Engine as _;
use eqlforge_engine::{features, install, recipe, settings, Recipe};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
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
    tauri::async_runtime::spawn_blocking(move || install::inspect(&path)).await.unwrap()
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
fn starting_look(mut recipe: Recipe, kind: String, preset: Option<String>, texture: Option<String>) -> Recipe {
    let p = preset.and_then(|id| recipe::palette_presets().into_iter().find(|p| p.id == id));
    recipe.starting_look(&kind, p.as_ref());
    if let Some(t) = texture {
        recipe.background.texture = t;
    }
    recipe
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TextureTile {
    id: String,
    label: String,
    desc: String,
    detail_name: String,
    has_detail2: bool,
    natural: bool,
    /// Fantasy color sets that look best on this texture.
    best: Vec<String>,
    thumb: String,
}

/// Picture tiles for the fantasy textures, in the recipe's colors.
#[tauri::command]
async fn fantasy_tiles(recipe: Recipe) -> Vec<TextureTile> {
    tauri::async_runtime::spawn_blocking(move || {
        use eqlforge_engine::paint::fantasy as Fz;
        use rayon::prelude::*;
        Fz::TEXTURES
            .par_iter()
            .map(|t| {
                let mut r = recipe.clone();
                r.background.texture = t.id.into();
                if recipe.background.texture != t.id {
                    r.background.colors = None;
                    r.background.color_mode = String::new();
                    r.background.detail_amount = None;
                }
                let rgb = Fz::paint(t.id, &r.texture_colors(), 256, 7);
                let img = Fz::background(&rgb, 256, 0, recipe.background.brightness.clamp(0.3, 2.0));
                let small = image::imageops::resize(&img, 132, 132, image::imageops::FilterType::Triangle);
                let mut out = std::io::Cursor::new(Vec::new());
                let _ = image::DynamicImage::ImageRgba8(small).write_to(&mut out, image::ImageFormat::Png);
                TextureTile { id: t.id.into(), label: t.label.into(), desc: t.desc.into(), detail_name: t.detail_name.into(), has_detail2: t.has_detail2, natural: t.natural, best: Fz::best_sets(t.id).iter().map(|c| format!("fantasy-{c}")).collect(), thumb: png_data_url(&out.into_inner()) }
            })
            .collect()
    })
    .await
    .unwrap_or_default()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TextureColorsOut {
    base: String,
    dark: String,
    detail: String,
    detail2: String,
    detail_amount: f32,
}

/// The colors the current fantasy texture is painted with (for the pickers).
#[tauri::command]
fn texture_colors(recipe: Recipe) -> TextureColorsOut {
    use eqlforge_engine::color::to_hex;
    let c = recipe.texture_colors();
    TextureColorsOut { base: to_hex(c.base), dark: to_hex(c.dark), detail: to_hex(c.detail), detail2: to_hex(c.detail2), detail_amount: c.detail_amount }
}

/// The casting, experience, AA and target of target bar colors when none is picked, for the swatches.
#[tauri::command]
fn bar_defaults(recipe: Recipe) -> Vec<String> {
    eqlforge_engine::features::tints::default_bar_colors(&recipe).into_iter().map(eqlforge_engine::color::to_hex).collect()
}

/// The four tones (dark to highlight) of each metal choice, for swatches.
#[tauri::command]
fn metal_tones(recipe: Recipe, choices: Vec<String>) -> Vec<Vec<String>> {
    use eqlforge_engine::color::to_hex;
    choices
        .iter()
        .map(|c| recipe.metal_tones(c).iter().map(|t| to_hex((t[0].round() as u8, t[1].round() as u8, t[2].round() as u8))).collect())
        .collect()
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
    if eqlforge_engine::skin::valid_skin_name(skin) { Ok(()) } else { Err("bad UI name".into()) }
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
}

#[tauri::command]
fn list_uis(app: tauri::AppHandle) -> Res<Vec<UiSummary>> {
    let root = uis_dir(&app)?;
    Ok(eqlforge_engine::library::list(&root)
        .into_iter()
        .map(|u| {
            let preview = eqlforge_engine::library::preview_path(&root, &u.id).ok().and_then(|p| std::fs::read(p).ok()).map(|b| png_data_url(&b));
            UiSummary { needs_build: u.needs_build(), id: u.id, name: u.recipe.name.clone(), created: u.created, modified: u.modified, built_at: u.built_at, preview, recipe: u.recipe, built: u.built }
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

/// Remove a saved UI; `remove_skin` also moves its built folder out of the
/// game's uifiles (into EQL Forge's removed-uis folder). Returns where it went.
#[tauri::command]
fn delete_ui(app: tauri::AppHandle, id: String, game: Option<PathBuf>, remove_skin: bool) -> Res<Option<String>> {
    let root = uis_dir(&app)?;
    let ui = eqlforge_engine::library::get(&root, &id).map_err(err)?;
    let mut moved = None;
    if remove_skin {
        if let Some(g) = game {
            if install::uifiles(&g).join(&ui.recipe.name).is_dir() {
                moved = Some(eqlforge_engine::library::remove_built_skin(&g, &ui.recipe.name).map_err(err)?.display().to_string());
            }
        }
    }
    eqlforge_engine::library::delete(&root, &id).map_err(err)?;
    Ok(moved)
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
    let png = tauri::async_runtime::spawn_blocking(move || eqlforge_engine::preview_png(&game, &recipe))
        .await
        .map_err(err)?
        .map_err(err)?;
    Ok(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png)))
}

/// Close-up preview for a Customize section ("icons", "slots", "art").
#[tauri::command]
async fn closeup(game: PathBuf, recipe: Recipe, kind: String) -> Res<String> {
    let png = tauri::async_runtime::spawn_blocking(move || eqlforge_engine::closeup_png(&game, &recipe, &kind))
        .await
        .map_err(err)?
        .map_err(err)?;
    Ok(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png)))
}

/// Liquid bar animation frames as PNG data URLs.
#[tauri::command]
async fn liquid_frames(recipe: Recipe) -> Vec<String> {
    tauri::async_runtime::spawn_blocking(move || {
        eqlforge_engine::liquid_frames(&recipe)
            .into_iter()
            .map(|png| format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png)))
            .collect()
    })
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
    let mut out: Vec<String> = std::fs::read_dir(install::uifiles(&game)).map(|rd| rd.flatten().filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().to_string()).collect()).unwrap_or_default();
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
    settings::config_files(&game)
        .into_iter()
        .filter_map(|p| p.strip_prefix(&game).ok().map(|r| r.to_string_lossy().replace('\\', "/")))
        .collect()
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
    use eqlforge_engine::features::cursors as C;
    let Some(all) = C::recipe_cursors(&recipe) else { return String::new() };
    let mut out = std::io::Cursor::new(Vec::new());
    let _ = image::DynamicImage::ImageRgba8(C::sheet_of(&all)).write_to(&mut out, image::ImageFormat::Png);
    format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(out.into_inner()))
}

#[derive(Serialize)]
struct RingInfo {
    id: String,
    label: String,
}

#[tauri::command]
fn ring_list() -> Vec<RingInfo> {
    let mut v = vec![RingInfo { id: "stock".into(), label: "Game's own".into() }, RingInfo { id: "plasma".into(), label: "Neon plasma (con colored)".into() }, RingInfo { id: "halo".into(), label: "Halo (con-colored disc, beaded rim)".into() }];
    for (k, l, _, _) in eqlforge_engine::features::ring::CLASS_RINGS {
        v.push(RingInfo { id: format!("class:{k}"), label: l.into() });
    }
    v
}

/// On-the-ground look of a ring (tinted yellow like a "difficult" con).
#[tauri::command]
async fn ring_preview(style: String) -> Option<String> {
    tauri::async_runtime::spawn_blocking(move || {
        use eqlforge_engine::features::ring as R;
        if style == "halo" {
            let img = R::ring_preview_in(&R::halo_frame(), 160, (255, 214, 40), R::DISC);
            let mut out = std::io::Cursor::new(Vec::new());
            image::DynamicImage::ImageRgba8(img).write_to(&mut out, image::ImageFormat::Png).ok()?;
            return Some(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(out.into_inner())));
        }
        let tex = if let Some(k) = style.strip_prefix("class:") {
            R::class_ring_frames(k, Some(1)).into_iter().next()?
        } else if style == "plasma" {
            R::plasma_frame(0, 1)
        } else {
            return None;
        };
        let img = R::ring_preview(&tex, 160, (255, 214, 40));
        let mut out = std::io::Cursor::new(Vec::new());
        image::DynamicImage::ImageRgba8(img).write_to(&mut out, image::ImageFormat::Png).ok()?;
        Some(format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(out.into_inner())))
    })
    .await
    .ok()
    .flatten()
}

fn png_data_url(png: &[u8]) -> String {
    format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png))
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
        Ok::<_, anyhow::Error>(SharedFile { recipe: i.recipe, preview: i.preview_png.as_deref().map(png_data_url), kind: i.kind.into(), path: path.to_string_lossy().to_string() })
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
    state.0.lock().unwrap().take()
}

struct StartupFile(std::sync::Mutex<Option<String>>);

fn eqlforge_arg(args: &[String]) -> Option<String> {
    args.iter().skip(1).find(|a| a.to_ascii_lowercase().ends_with(".eqlforge") || a.to_ascii_lowercase().ends_with(".zip")).cloned()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct BackgroundTile {
    id: String,
    label: String,
    desc: String,
    seed: u64,
    thumb: String,
}

/// Picture tiles for the background choices, in the recipe's colors.
#[tauri::command]
async fn background_tiles(recipe: Recipe) -> Vec<BackgroundTile> {
    tauri::async_runtime::spawn_blocking(move || {
        use eqlforge_engine::paint::neon as N;
        let remap = recipe.palette.remap();
        let bright = recipe.background.brightness.clamp(0.3, 2.0);
        let thumb = |mut img: image::RgbaImage| {
            remap.grey_background(&mut img);
            remap.remap_image(&mut img, |_, _| true);
            let small = image::imageops::resize(&img, 132, 132, image::imageops::FilterType::Triangle);
            let mut out = std::io::Cursor::new(Vec::new());
            let _ = image::DynamicImage::ImageRgba8(small).write_to(&mut out, image::ImageFormat::Png);
            png_data_url(&out.into_inner())
        };
        let mut v = vec![BackgroundTile { id: "plain".into(), label: "Plain".into(), desc: "A flat color that matches your palette".into(), seed: 0, thumb: thumb(N::paint_plain(0, bright)) }];
        let presets = N::nebula_presets();
        let imgs: Vec<image::RgbaImage> = {
            use rayon::prelude::*;
            presets.par_iter().map(|p| N::paint_background(1024, 0, p.seed, bright, &p.look)).collect()
        };
        for (p, img) in presets.iter().zip(imgs) {
            v.push(BackgroundTile { id: p.id.into(), label: p.label.into(), desc: p.desc.into(), seed: p.seed, thumb: thumb(img) });
        }
        v
    })
    .await
    .unwrap_or_default()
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
                            *st.0.lock().unwrap() = Some(f.clone());
                        }
                        let _ = _app.emit("open-file", f);
                    }
                }
            }
        });
}
