//! Sharing.
//!
//! * `.eqlforge` share files: a zip with the recipe, the player's own images
//!   and a preview picture. Small, and each player rebuilds from their own
//!   (patched) game files.
//! * Standalone UI zips: a built skin, ready to extract into `uifiles`
//!   without EQL Forge. Files identical to the game's `uifiles/default` are
//!   left out (the game falls back to those), and the recipe rides along so
//!   EQL Forge users can rebuild it on their own game.

use crate::disk;
use crate::recipe::{import_image_bytes, Recipe};
use crate::skin::MARKER;
use anyhow::{bail, Context, Result};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;

pub const EXT: &str = "eqlforge";
const SHARE_RECIPE: &str = "recipe.json";
const SHARE_PREVIEW: &str = "preview.png";
/// Largest recipe we read from a shared file (real ones are a few KB).
const MAX_RECIPE: u64 = 2 << 20;
/// Largest image or preview we read from a shared file.
const MAX_IMAGE: u64 = 64 << 20;

fn opts() -> SimpleFileOptions {
    SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated)
}

/// Write a `.eqlforge` share file.
pub fn export_share(recipe: &Recipe, preview_png: Option<&[u8]>, out: &Path) -> Result<()> {
    let missing = recipe.missing_images();
    if !missing.is_empty() {
        bail!("Your background image can't be found ({}). Fix it in Backgrounds first.", missing.join(", "));
    }
    let f = std::fs::File::create(out).with_context(|| format!("can't write {}", out.display()))?;
    write_share(recipe, preview_png, f).map(|_| ())
}

/// Write a share file anywhere (a file, or memory in the browser).
pub fn write_share<W: Write + std::io::Seek>(recipe: &Recipe, preview_png: Option<&[u8]>, out: W) -> Result<W> {
    let (portable, assets) = recipe.portable();
    let mut z = zip::ZipWriter::new(out);
    z.start_file(SHARE_RECIPE, opts())?;
    z.write_all(portable.to_json().as_bytes())?;
    for (rel, src) in assets {
        z.start_file(rel, opts())?;
        z.write_all(&disk::read(&src)?)?;
    }
    if let Some(png) = preview_png {
        z.start_file(SHARE_PREVIEW, opts())?;
        z.write_all(png)?;
    }
    z.start_file("README.txt", opts())?;
    z.write_all(
        format!(
            "EQL Forge recipe: {name}\r\n\r\nOpen this file with Lokisoft EQL Forge (double-click it, or use\r\n\"Open a shared recipe\" in step 2). EQL Forge builds the UI from your own\r\ngame files, so it works on your game version.\r\n\r\nThis file holds settings and the creator's own images only, no game files.\r\n",
            name = recipe.name
        )
        .as_bytes(),
    )?;
    Ok(z.finish()?)
}

/// What a shared file contained.
pub struct Imported {
    pub recipe: Recipe,
    pub preview_png: Option<Vec<u8>>,
    /// "share", "ui zip", "recipe file" or "ui folder"
    pub kind: &'static str,
}

/// Open a `.eqlforge` file, a standalone UI zip, a recipe `.json` or a UI
/// folder. Images are copied into the app's `library`.
pub fn import_any(path: &Path, library: &Path) -> Result<Imported> {
    if path.is_dir() {
        return Ok(Imported { recipe: Recipe::from_skin_folder(path, library)?, preview_png: None, kind: "ui folder" });
    }
    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if ext == "json" {
        if std::fs::metadata(path)?.len() > MAX_RECIPE {
            bail!("That file is too big to be an EQL Forge recipe.");
        }
        let t = std::fs::read_to_string(path)?;
        let mut recipe = Recipe::from_json(&t)?;
        recipe.keep_library_images(library);
        return Ok(Imported { recipe, preview_png: None, kind: "recipe file" });
    }
    let f = std::fs::File::open(path).with_context(|| format!("can't open {}", path.display()))?;
    import_zip(f, library)
}

/// The same for a file's name and contents (the browser has no paths).
pub fn import_bytes(name: &str, data: &[u8], library: &Path) -> Result<Imported> {
    if !name.to_ascii_lowercase().ends_with(".json") {
        return import_zip(std::io::Cursor::new(data), library);
    }
    if data.len() as u64 > MAX_RECIPE {
        bail!("That file is too big to be an EQL Forge recipe.");
    }
    let mut recipe = Recipe::from_json(&String::from_utf8_lossy(data))?;
    recipe.keep_library_images(library);
    Ok(Imported { recipe, preview_png: None, kind: "recipe file" })
}

fn import_zip<R: Read + std::io::Seek>(f: R, library: &Path) -> Result<Imported> {
    let mut z = zip::ZipArchive::new(f).context("This isn't an EQL Forge file or a zip.")?;
    let names: Vec<String> = (0..z.len()).filter_map(|i| z.by_index(i).ok().and_then(|e| e.name().ok().map(|n| n.replace('\\', "/")))).collect();
    // the recipe: recipe.json (share) or <Skin>/EQLForge_recipe.json (UI zip)
    let (recipe_name, base, kind) = if names.iter().any(|n| n == SHARE_RECIPE) {
        (SHARE_RECIPE.to_string(), String::new(), "share")
    } else if let Some(n) = names.iter().find(|n| n.rsplit('/').next() == Some(MARKER)) {
        let base = n[..n.len() - MARKER.len()].to_string();
        (n.clone(), base, "ui zip")
    } else {
        bail!("This zip has no EQL Forge recipe in it.");
    };
    // Read one entry, refusing anything bigger than `max` (a tiny zip can unpack to gigabytes).
    let read = |z: &mut zip::ZipArchive<R>, n: &str, max: u64| -> Result<Vec<u8>> {
        let e = z.by_name(n)?;
        if e.size() > max {
            bail!("{n} in this file is too big.");
        }
        let mut v = Vec::new();
        e.take(max + 1).read_to_end(&mut v)?;
        if v.len() as u64 > max {
            bail!("{n} in this file is too big.");
        }
        Ok(v)
    };
    let mut recipe = Recipe::from_json(&String::from_utf8_lossy(&read(&mut z, &recipe_name, MAX_RECIPE)?))?;
    // Only images packed inside the file are used; a path pointing anywhere
    // else on this computer is dropped (the player picks an image instead).
    if let Some(img) = recipe.background.image.clone() {
        let inner = format!("{base}{img}");
        if crate::skin::safe_rel(&img) && names.contains(&inner) {
            let data = read(&mut z, &inner, MAX_IMAGE)?;
            let ext = Path::new(&img).extension().and_then(|e| e.to_str()).unwrap_or("png");
            recipe.background.image = Some(import_image_bytes(&data, ext, library)?.to_string_lossy().to_string());
        }
    }
    recipe.keep_library_images(library);
    if kind == "ui zip" {
        let folder = base.trim_end_matches('/').rsplit('/').next().unwrap_or("").to_string();
        if crate::skin::valid_skin_name(&folder) {
            recipe.name = folder;
        }
    }
    let preview_png = if names.iter().any(|n| n == SHARE_PREVIEW) { read(&mut z, SHARE_PREVIEW, MAX_IMAGE).ok() } else { None };
    Ok(Imported { recipe, preview_png, kind })
}

fn same_as_default(default: &Option<PathBuf>, name: &str, data: &[u8]) -> bool {
    let Some(d) = default else { return false };
    let Some(p) = crate::install::child_ci(d, name) else { return false };
    match std::fs::metadata(&p) {
        Ok(m) if m.len() == data.len() as u64 => std::fs::read(&p).map(|v| v == data).unwrap_or(false),
        _ => false,
    }
}

/// Build a recipe straight into a zip, without writing the UI anywhere first
/// (the browser has no disk). Makes the same files as [`export_ui_zip`].
pub fn build_zip<W: Write + std::io::Seek>(game: &Path, recipe: &Recipe, out: W, progress: crate::build::Progress) -> Result<(W, crate::BuildReport)> {
    let problems = recipe.validate();
    if !problems.is_empty() {
        bail!(problems.join("\n"));
    }
    let stock = crate::install::find_skin(game, &recipe.base)?;
    let mut b = crate::Builder::new(&stock, recipe.clone())?;
    b.run(&mut |f, m| progress(f * 0.7, m))?;
    progress(0.7, "Packing files");
    let default = crate::install::find_skin(game, "default").ok();
    let mut theirs = std::collections::HashMap::new();
    if let Some(d) = &default {
        for (n, is_file) in disk::list(d)? {
            if is_file {
                theirs.insert(n.to_ascii_lowercase(), d.join(n));
            }
        }
    }
    let name = &recipe.name;
    let mut z = zip::ZipWriter::new(out);
    let plan = b.fs.plan_output();
    let n = plan.len().max(1) as f32;
    let mut files = 0;
    for (i, (file, data)) in plan.into_iter().enumerate() {
        if i % 25 == 0 {
            progress(0.7 + 0.3 * i as f32 / n, "Packing files");
        }
        let data = match data {
            Some(d) => crate::skin::safe_size(&file, d),
            None => disk::read(&stock.join(&file)).with_context(|| format!("reading {file}"))?,
        };
        // the game falls back to `default`, so files identical to it can stay out
        if theirs.get(&file.to_ascii_lowercase()).is_some_and(|p| disk::read(p).is_ok_and(|v| v == data)) {
            continue;
        }
        z.start_file(format!("{name}/{file}"), opts())?;
        z.write_all(&data)?;
        files += 1;
    }
    let (portable, assets) = recipe.portable();
    z.start_file(format!("{name}/{MARKER}"), opts())?;
    z.write_all(portable.to_json().as_bytes())?;
    for (rel, src) in assets {
        z.start_file(format!("{name}/{rel}"), opts())?;
        z.write_all(&disk::read(&src)?)?;
    }
    z.start_file(format!("{name}/{name}_README.txt"), opts())?;
    z.write_all(readme(name).as_bytes())?;
    let out = z.finish()?;
    progress(1.0, "Done");
    Ok((out, crate::BuildReport { folder: PathBuf::from(name), files, log: b.log, warnings: b.warnings, skipped: b.skipped, game_ui: None }))
}

fn readme(name: &str) -> String {
    format!(
        "{name} - an EverQuest Legends UI made with Lokisoft EQL Forge\r\n\
         =============================================================\r\n\r\n\
         Install: extract this zip into your EverQuest Legends 'uifiles' folder,\r\n\
         so you get  uifiles\\{name}\\  with the files inside.\r\n\r\n\
         In game:   /loadskin {name} 1     (keeps your window positions)\r\n\
         Back:      /loadskin default_modern 1\r\n\
         If chat windows go missing after loading, camp to character select and\r\n\
         log back in.\r\n\r\n\
         This UI was built from the game's files on the day it was made. After a\r\n\
         game patch it can get out of date. With EQL Forge you can rebuild it from\r\n\
         your own patched game: open this zip (or the {name} folder) in EQL Forge\r\n\
         and press Build. The settings are in EQLForge_recipe.json.\r\n\r\n\
         EverQuest is a registered trademark of Daybreak Game Company LLC.\r\n"
    )
}

/// Zip an already-built UI folder (skips files identical to `default`).
pub fn zip_ui_folder(skin: &Path, default: Option<PathBuf>, out: &Path, progress: crate::build::Progress) -> Result<(usize, usize)> {
    if !skin.join(MARKER).is_file() {
        bail!("{} wasn't made with EQL Forge.", skin.display());
    }
    let name = skin.file_name().unwrap().to_string_lossy().to_string();
    let mut files = vec![];
    for e in walk(skin)? {
        let rel = e.strip_prefix(skin).unwrap().to_string_lossy().replace('\\', "/");
        files.push((rel, e));
    }
    files.sort();
    let f = std::fs::File::create(out).with_context(|| format!("can't write {}", out.display()))?;
    let mut z = zip::ZipWriter::new(f);
    let (mut kept, mut skipped) = (0, 0);
    let n = files.len().max(1) as f32;
    for (i, (rel, path)) in files.iter().enumerate() {
        if i % 50 == 0 {
            progress(i as f32 / n, "Packing files");
        }
        let data = std::fs::read(path)?;
        let top_level = !rel.contains('/');
        if top_level && rel != MARKER && same_as_default(&default, rel, &data) {
            skipped += 1;
            continue;
        }
        z.start_file(format!("{name}/{rel}"), opts())?;
        z.write_all(&data)?;
        kept += 1;
    }
    z.start_file(format!("{name}/{name}_README.txt"), opts())?;
    z.write_all(readme(&name).as_bytes())?;
    z.finish()?;
    progress(1.0, "Done");
    Ok((kept, skipped))
}

/// Build a recipe and zip it in one go (nothing is written to the game).
pub fn export_ui_zip(game: &Path, recipe: &Recipe, out: &Path, progress: crate::build::Progress) -> Result<(usize, usize)> {
    let tmp = crate::skin::private_temp_dir("export")?;
    let dst = tmp.join(&recipe.name);
    let r = (|| {
        crate::build::build(game, recipe, Some(dst.clone()), &mut |f, m| progress(f * 0.7, m))?;
        let default = crate::install::find_skin(game, "default").ok();
        zip_ui_folder(&dst, default, out, &mut |f, m| progress(0.7 + f * 0.3, m))
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    r
}

fn walk(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut out = vec![];
    for e in std::fs::read_dir(dir)? {
        let p = e?.path();
        if p.is_dir() {
            out.extend(walk(&p)?);
        } else {
            out.push(p);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn share_roundtrip_with_image() {
        let tmp = std::env::temp_dir().join(format!("eqlf-share-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let img = tmp.join("bg.png");
        image::RgbaImage::from_pixel(4, 4, image::Rgba([1, 2, 3, 255])).save(&img).unwrap();
        let mut r = Recipe { name: "Shared1".into(), ..Default::default() };
        r.background.material = "custom".into();
        r.background.image = Some(img.to_string_lossy().to_string());
        let out = tmp.join("x.eqlforge");
        export_share(&r, Some(b"png"), &out).unwrap();
        std::fs::remove_file(&img).unwrap();
        let back = import_any(&out, &tmp.join("lib")).unwrap();
        assert_eq!(back.kind, "share");
        assert_eq!(back.recipe.name, "Shared1");
        assert!(back.recipe.missing_images().is_empty());
        assert_eq!(back.preview_png.as_deref(), Some(&b"png"[..]));
        let _ = std::fs::remove_dir_all(&tmp);
    }

    /// A shared file can't make EQL Forge pick up a file from elsewhere on the computer.
    #[test]
    fn shared_recipe_cant_name_outside_files() {
        let tmp = std::env::temp_dir().join(format!("eqlf-share-evil-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let secret = tmp.join("secret.png");
        image::RgbaImage::from_pixel(2, 2, image::Rgba([9, 9, 9, 255])).save(&secret).unwrap();
        let lib = tmp.join("lib");
        for img in [secret.to_string_lossy().to_string(), "../secret.png".into(), "../../secret.png".into()] {
            let mut r = Recipe { name: "Evil".into(), ..Default::default() };
            r.background.material = "custom".into();
            r.background.image = Some(img.clone());
            // as a recipe .json
            let json = tmp.join("evil.json");
            std::fs::write(&json, r.to_json()).unwrap();
            assert_eq!(import_any(&json, &lib).unwrap().recipe.background.image, None, "{img}");
            // inside a share zip
            let out = tmp.join("evil.eqlforge");
            let mut z = zip::ZipWriter::new(std::fs::File::create(&out).unwrap());
            z.start_file(SHARE_RECIPE, opts()).unwrap();
            z.write_all(r.to_json().as_bytes()).unwrap();
            z.finish().unwrap();
            assert_eq!(import_any(&out, &lib).unwrap().recipe.background.image, None, "{img}");
            // inside a UI folder
            let dir = tmp.join("sub").join("EvilUi");
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join(MARKER), r.to_json()).unwrap();
            assert_eq!(import_any(&dir, &lib).unwrap().recipe.background.image, None, "{img}");
        }
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
