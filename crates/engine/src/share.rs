//! Sharing.
//!
//! * `.eqlforge` share files: a zip with the recipe, the player's own images
//!   and a preview picture. Small, and each player rebuilds from their own
//!   (patched) game files.
//! * Standalone UI zips: a built skin, ready to extract into `uifiles`
//!   without EQL Forge. Files identical to the game's `uifiles/default` are
//!   left out (the game falls back to those), and the recipe rides along so
//!   EQL Forge users can rebuild it on their own game.

use crate::recipe::{import_image, Recipe};
use crate::skin::MARKER;
use anyhow::{bail, Context, Result};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use zip::write::SimpleFileOptions;

pub const EXT: &str = "eqlforge";
const SHARE_RECIPE: &str = "recipe.json";
const SHARE_PREVIEW: &str = "preview.png";

fn opts() -> SimpleFileOptions {
    SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated)
}

/// Write a `.eqlforge` share file.
pub fn export_share(recipe: &Recipe, preview_png: Option<&[u8]>, out: &Path) -> Result<()> {
    let missing = recipe.missing_images();
    if !missing.is_empty() {
        bail!("Your background image can't be found ({}). Fix it in Backgrounds first.", missing.join(", "));
    }
    let (portable, assets) = recipe.portable();
    let f = std::fs::File::create(out).with_context(|| format!("can't write {}", out.display()))?;
    let mut z = zip::ZipWriter::new(f);
    z.start_file(SHARE_RECIPE, opts())?;
    z.write_all(portable.to_json().as_bytes())?;
    for (rel, src) in assets {
        z.start_file(rel, opts())?;
        z.write_all(&std::fs::read(&src)?)?;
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
    z.finish()?;
    Ok(())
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
        let t = std::fs::read_to_string(path)?;
        return Ok(Imported { recipe: Recipe::from_json(&t)?, preview_png: None, kind: "recipe file" });
    }
    let f = std::fs::File::open(path).with_context(|| format!("can't open {}", path.display()))?;
    let mut z = zip::ZipArchive::new(f).context("This isn't an EQL Forge file or a zip.")?;
    let names: Vec<String> = (0..z.len()).filter_map(|i| z.by_index(i).ok().map(|e| e.name().replace('\\', "/"))).collect();
    // the recipe: recipe.json (share) or <Skin>/EQLForge_recipe.json (UI zip)
    let (recipe_name, base, kind) = if names.iter().any(|n| n == SHARE_RECIPE) {
        (SHARE_RECIPE.to_string(), String::new(), "share")
    } else if let Some(n) = names.iter().find(|n| n.rsplit('/').next() == Some(MARKER)) {
        let base = n[..n.len() - MARKER.len()].to_string();
        (n.clone(), base, "ui zip")
    } else {
        bail!("This zip has no EQL Forge recipe in it.");
    };
    let read = |z: &mut zip::ZipArchive<std::fs::File>, n: &str| -> Result<Vec<u8>> {
        let mut e = z.by_name(n)?;
        let mut v = Vec::new();
        e.read_to_end(&mut v)?;
        Ok(v)
    };
    let mut recipe = Recipe::from_json(&String::from_utf8_lossy(&read(&mut z, &recipe_name)?))?;
    if let Some(img) = recipe.background.image.clone() {
        let inner = format!("{base}{img}");
        if !Path::new(&img).is_absolute() && names.contains(&inner) {
            let data = read(&mut z, &inner)?;
            let tmp = std::env::temp_dir().join(format!("eqlf-import-{}-{}", std::process::id(), Path::new(&img).file_name().unwrap().to_string_lossy()));
            std::fs::write(&tmp, data)?;
            let kept = import_image(&tmp, library);
            let _ = std::fs::remove_file(&tmp);
            recipe.background.image = Some(kept?.to_string_lossy().to_string());
        }
    }
    if kind == "ui zip" {
        let folder = base.trim_end_matches('/').rsplit('/').next().unwrap_or("").to_string();
        if !folder.is_empty() && folder.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
            recipe.name = folder;
        }
    }
    let preview_png = if names.iter().any(|n| n == SHARE_PREVIEW) { read(&mut z, SHARE_PREVIEW).ok() } else { None };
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
    let tmp = std::env::temp_dir().join(format!("eqlforge-export-{}", std::process::id()));
    if tmp.exists() {
        std::fs::remove_dir_all(&tmp)?;
    }
    std::fs::create_dir_all(&tmp)?;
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
        let mut r = Recipe::default();
        r.name = "Shared1".into();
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
}
