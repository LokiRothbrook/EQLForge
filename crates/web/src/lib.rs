//! EQL Forge in the browser.
//!
//! Runs in a web worker. The page hands over the list of files the player
//! picked; they are read one at a time through `eqlfReadFile`, only when the
//! engine needs them, and never leave the player's computer. Commands have the
//! same names and shapes as the desktop app's (src-tauri/src/lib.rs), so the
//! pages don't care which one they talk to.

use eqlforge_engine::{disk, features, install, recipe, share, studio, Recipe};
use js_sys::Uint8Array;
use serde::de::DeserializeOwned;
use serde::Deserialize;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use wasm_bindgen::prelude::*;

/// Where the player's game and added images are mounted.
const GAME: &str = "/game";
const IMAGES: &str = "/images";

#[wasm_bindgen]
extern "C" {
    /// One of the player's files, or nothing if it can't be read.
    #[wasm_bindgen(js_namespace = globalThis, js_name = eqlfReadFile)]
    fn host_read(path: &str) -> Option<Uint8Array>;
    #[wasm_bindgen(js_namespace = globalThis, js_name = eqlfProgress)]
    fn host_progress(fraction: f32, message: &str);
    #[wasm_bindgen(js_namespace = console, js_name = error)]
    fn console_error(message: &str);
}

type Res<T> = Result<T, String>;

fn err<E: std::fmt::Display>(e: E) -> String {
    format!("{e:#}")
}

fn read_host(path: &str) -> Option<Vec<u8>> {
    host_read(path).map(|a| a.to_vec())
}

#[wasm_bindgen(start)]
pub fn start() {
    std::panic::set_hook(Box::new(|i| console_error(&format!("EQL Forge engine: {i}"))));
}

/// Use these files (paths like `/game/uifiles/default_modern/EQUI.xml`).
#[wasm_bindgen]
pub fn mount(paths: Vec<String>) {
    disk::mount(paths, read_host);
}

/// Names and shapes of the desktop app's commands.
#[wasm_bindgen]
pub fn call(cmd: &str, args: &str) -> Result<String, JsValue> {
    run(cmd, args).map(|v| v.to_string()).map_err(|e| JsValue::from_str(&e))
}

#[derive(Deserialize)]
struct R {
    recipe: Recipe,
}

fn run(cmd: &str, args: &str) -> Res<Value> {
    let args: Value = serde_json::from_str(args).map_err(err)?;
    fn get<T: DeserializeOwned>(args: &Value) -> Res<T> {
        serde_json::from_value(args.clone()).map_err(err)
    }
    fn arg<T: DeserializeOwned>(args: &Value, name: &str) -> Res<T> {
        serde_json::from_value(args.get(name).cloned().unwrap_or(Value::Null)).map_err(err)
    }
    fn out<T: serde::Serialize>(v: T) -> Res<Value> {
        serde_json::to_value(v).map_err(err)
    }
    let recipe = || get::<R>(&args).map(|r| r.recipe);
    match cmd {
        "app_info" => Ok(json!({ "version": env!("CARGO_PKG_VERSION"), "implemented": features::implemented(), "backupFolder": "", "selfUpdate": false })),
        "inspect_install" => out(install::inspect(Path::new(GAME))),
        "palette_presets" => out(recipe::palette_presets()),
        "custom_preset" => {
            let (id, name, main, accent): (String, String, String, String) =
                (arg(&args, "id")?, arg(&args, "name")?, arg(&args, "main")?, arg(&args, "accent")?);
            out(recipe::PalettePreset::custom(&id, &name, &main, &accent, arg(&args, "lightBackground")?))
        }
        "theme_packs" => out(recipe::theme_packs()),
        "theme_recipe" => out(recipe::theme_recipe(&arg::<String>(&args, "id")?).ok_or("unknown theme")?),
        "default_recipe" => out(Recipe::default()),
        "starting_look" => {
            let preset: Option<String> = arg(&args, "preset")?;
            out(studio::starting_look(recipe()?, &arg::<String>(&args, "kind")?, preset.as_deref(), arg(&args, "texture")?))
        }
        "fantasy_tiles" => out(studio::fantasy_tiles(&recipe()?)),
        "background_tiles" => out(studio::background_tiles(&recipe()?)),
        "texture_colors" => out(studio::texture_colors(&recipe()?)),
        "bar_defaults" => out(studio::bar_defaults(&recipe()?)),
        "metal_tones" => out(studio::metal_tones(&recipe()?, &arg::<Vec<String>>(&args, "choices")?)),
        "cursor_preview" => out(studio::cursor_preview(&recipe()?)),
        "ring_list" => out(studio::ring_list()),
        "ring_preview" => out(studio::ring_preview(&arg::<String>(&args, "style")?)),
        "validate_recipe" => out(recipe()?.validate()),
        "missing_images" => out(recipe()?.missing_images()),
        "preview" => eqlforge_engine::preview_png(Path::new(GAME), &recipe()?).map(|p| studio::png_data_url(&p).into()).map_err(err),
        "closeup" => {
            eqlforge_engine::closeup_png(Path::new(GAME), &recipe()?, &arg::<String>(&args, "kind")?).map(|p| studio::png_data_url(&p).into()).map_err(err)
        }
        _ => Err(format!("{cmd} isn't available in the browser")),
    }
}

/// A picked image: what to watch out for, and where it's kept (in memory).
#[wasm_bindgen]
pub fn import_image(name: &str, data: &[u8]) -> Result<String, JsValue> {
    let f = || -> anyhow::Result<Value> {
        let ext = Path::new(name).extension().and_then(|e| e.to_str()).unwrap_or("png");
        let path = recipe::import_image_bytes(data, ext, Path::new(IMAGES))?;
        let report = features::materials::analyze_file(&path)?;
        Ok(json!({ "path": path, "report": report }))
    };
    f().map(|v| v.to_string()).map_err(|e| JsValue::from_str(&err(e)))
}

/// A recipe, share file or UI zip someone picked. `image` is the background
/// image packed inside, if any, so the page can hand it to the other workers.
#[wasm_bindgen]
pub fn read_share(name: &str, data: &[u8]) -> Result<String, JsValue> {
    share::import_bytes(name, data, Path::new(IMAGES))
        .map(|i| json!({ "recipe": i.recipe, "preview": i.preview_png.as_deref().map(studio::png_data_url), "kind": i.kind, "path": name }).to_string())
        // only what's wrong in plain words, not the zip reader's details
        .map_err(|e| JsValue::from_str(&e.to_string()))
}

/// A file kept in memory (an added image), to copy it to another worker.
#[wasm_bindgen]
pub fn kept_file(path: &str) -> Option<Vec<u8>> {
    path.starts_with(IMAGES).then(|| disk::read(&PathBuf::from(path)).ok()).flatten()
}

/// Bag sizes from an `/outputfile inventory` file.
#[wasm_bindgen]
pub fn read_outputfile(name: &str, data: &[u8]) -> Result<String, JsValue> {
    features::bags::parse_outputfile(name, data).map(|o| json!(o).to_string()).map_err(|e| JsValue::from_str(&err(e)))
}

/// The recipe file (`.eqlforge`) to keep, share, or open in the app.
#[wasm_bindgen]
pub fn share_file(recipe: &str, preview: bool) -> Result<Vec<u8>, JsValue> {
    let f = || -> anyhow::Result<Vec<u8>> {
        let r = Recipe::from_json(recipe)?;
        let png = if preview { eqlforge_engine::preview_png(Path::new(GAME), &r).ok() } else { None };
        Ok(share::write_share(&r, png.as_deref(), std::io::Cursor::new(Vec::new()))?.into_inner())
    };
    f().map_err(|e| JsValue::from_str(&err(e)))
}

#[wasm_bindgen]
pub struct Built {
    zip: Vec<u8>,
    report: String,
}

#[wasm_bindgen]
impl Built {
    #[wasm_bindgen(getter)]
    pub fn report(&self) -> String {
        self.report.clone()
    }
    /// The zip, handed over (empty the second time).
    pub fn take_zip(&mut self) -> Uint8Array {
        Uint8Array::from(std::mem::take(&mut self.zip).as_slice())
    }
}

/// Build the UI into a zip ready to extract into the game's `uifiles`.
#[wasm_bindgen]
pub fn build(recipe: &str) -> Result<Built, JsValue> {
    let f = || -> anyhow::Result<Built> {
        let r = Recipe::from_json(recipe)?;
        let (z, report) = share::build_zip(Path::new(GAME), &r, std::io::Cursor::new(Vec::new()), &mut |f, m| host_progress(f, m))?;
        Ok(Built { zip: z.into_inner(), report: json!(report).to_string() })
    };
    f().map_err(|e| JsValue::from_str(&err(e)))
}
