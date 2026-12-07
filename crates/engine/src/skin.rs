//! In-memory view of a skin being built.
//!
//! The stock skin (the player's own `uifiles/default_modern`) is read lazily:
//! only the XML and textures a feature touches are loaded. Writing copies
//! every stock file (any file missing from a custom skin falls back to
//! `uifiles/default`, not `default_modern`, so the copy must be complete)
//! and replaces the ones we changed. Nothing is ever written into a stock
//! skin folder.

use crate::img::io;
use crate::xml::XFile;
use anyhow::{bail, Context, Result};
use image::RgbaImage;
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

/// Marker file that identifies folders EQL Forge built (safe to replace).
pub const MARKER: &str = "EQLForge_recipe.json";

pub const STOCK_SKINS: &[&str] = &["default", "default_modern", "default_light", "default_old"];

pub struct Texture {
    pub name: String,
    pub img: RgbaImage,
    pub orig: RgbaImage,
    pub dirty: bool,
    /// Per-pixel part index (0 = global palette), see `Builder::part_index`.
    pub parts: Option<Vec<u8>>,
    /// Keep the palette off this texture (player images, bag colors).
    pub no_remap: bool,
    /// How many times it was painted (lets a build tell which options changed something).
    pub edits: u32,
}

impl Texture {
    /// Mark the image changed (after painting on `img`).
    pub fn touch(&mut self) {
        self.dirty = true;
        self.edits += 1;
    }
}

pub struct SkinFs {
    pub src: PathBuf,
    /// lowercase name -> real file name (":crc" companions skipped)
    pub files: BTreeMap<String, String>,
    pub xml: HashMap<String, XFile>,
    pub tex: HashMap<String, Option<Texture>>,
    /// Brand-new files (textures, cursors, ini) by lowercase name.
    pub new_files: BTreeMap<String, (String, Vec<u8>)>,
    /// Stock files to leave out of the output (e.g. replaced by new names).
    pub removed: Vec<String>,
}

impl SkinFs {
    pub fn open(src: &Path) -> Result<SkinFs> {
        if !src.is_dir() {
            bail!("stock skin folder not found: {}", src.display());
        }
        let mut files = BTreeMap::new();
        for e in std::fs::read_dir(src)? {
            let e = e?;
            let name = e.file_name().to_string_lossy().to_string();
            if name.ends_with(":crc") || !e.file_type()?.is_file() {
                continue;
            }
            files.insert(name.to_ascii_lowercase(), name);
        }
        Ok(SkinFs {
            src: src.to_path_buf(),
            files,
            xml: HashMap::new(),
            tex: HashMap::new(),
            new_files: BTreeMap::new(),
            removed: vec![],
        })
    }

    pub fn exists(&self, name: &str) -> bool {
        let k = name.to_ascii_lowercase();
        self.files.contains_key(&k) || self.new_files.contains_key(&k)
    }

    pub fn real_name(&self, name: &str) -> Option<String> {
        let k = name.to_ascii_lowercase();
        self.files.get(&k).cloned().or_else(|| self.new_files.get(&k).map(|(n, _)| n.clone()))
    }

    pub fn xml_names(&self) -> Vec<String> {
        let mut v: Vec<String> = self.files.values().filter(|n| n.to_ascii_lowercase().ends_with(".xml")).cloned().collect();
        for (k, (n, _)) in &self.new_files {
            if k.ends_with(".xml") && !self.files.contains_key(k) {
                v.push(n.clone());
            }
        }
        v.sort_by_key(|a| a.to_ascii_lowercase());
        v
    }

    pub fn read_raw(&self, name: &str) -> Result<Vec<u8>> {
        let k = name.to_ascii_lowercase();
        if let Some((_, d)) = self.new_files.get(&k) {
            return Ok(d.clone());
        }
        let real = self.files.get(&k).with_context(|| format!("{name} is not in the stock skin"))?;
        Ok(std::fs::read(self.src.join(real))?)
    }

    /// Open (cached) an XML file for editing.
    pub fn xml(&mut self, name: &str) -> Result<&mut XFile> {
        let k = name.to_ascii_lowercase();
        if !self.xml.contains_key(&k) {
            let real = self.real_name(name).with_context(|| format!("{name} not found"))?;
            let data = self.read_raw(name)?;
            self.xml.insert(k.clone(), XFile::new(&real, data));
        }
        Ok(self.xml.get_mut(&k).unwrap())
    }

    /// Create a new XML file (e.g. an extra layout `EQUI_InventoryWindow1.xml`).
    pub fn add_xml(&mut self, name: &str, data: Vec<u8>) -> &mut XFile {
        let k = name.to_ascii_lowercase();
        let mut x = XFile::new(name, data);
        x.touch();
        self.xml.insert(k.clone(), x);
        if !self.files.contains_key(&k) {
            self.new_files.insert(k.clone(), (name.to_string(), vec![]));
        }
        self.xml.get_mut(&k).unwrap()
    }

    /// Load (cached) a texture for editing; None if missing or not editable.
    pub fn texture(&mut self, name: &str) -> Option<&mut Texture> {
        let k = name.to_ascii_lowercase();
        if !self.tex.contains_key(&k) {
            let t = self.real_name(name).and_then(|real| {
                let data = self.read_raw(name).ok()?;
                let img = io::decode_texture(&data, Path::new(&real)).ok()?;
                Some(Texture { name: real, orig: img.clone(), img, dirty: false, parts: None, no_remap: false, edits: 0 })
            });
            self.tex.insert(k.clone(), t);
        }
        self.tex.get_mut(&k).and_then(|t| t.as_mut())
    }

    /// Add a brand-new texture (already encoded by the caller's choice of name).
    pub fn add_texture(&mut self, name: &str, img: RgbaImage) {
        let k = name.to_ascii_lowercase();
        self.tex.insert(k, Some(Texture { name: name.to_string(), orig: RgbaImage::new(0, 0), img, dirty: true, parts: None, no_remap: false, edits: 1 }));
    }

    pub fn add_file(&mut self, name: &str, data: Vec<u8>) {
        self.new_files.insert(name.to_ascii_lowercase(), (name.to_string(), data));
    }

    /// Every output file: (real name, bytes or None = copy from stock).
    pub fn plan_output(&self) -> Vec<(String, Option<Vec<u8>>)> {
        let mut out: BTreeMap<String, (String, Option<Vec<u8>>)> = BTreeMap::new();
        for (k, real) in &self.files {
            if self.removed.contains(k) {
                continue;
            }
            out.insert(k.clone(), (real.clone(), None));
        }
        for (k, (n, d)) in &self.new_files {
            out.insert(k.clone(), (n.clone(), Some(d.clone())));
        }
        for (k, x) in &self.xml {
            if x.dirty {
                out.insert(k.clone(), (x.name.clone(), Some(x.t.clone())));
            }
        }
        for (k, t) in &self.tex {
            if let Some(t) = t {
                if t.dirty {
                    out.insert(k.clone(), (t.name.clone(), Some(io::encode_texture(&t.img, &t.name))));
                }
            }
        }
        out.into_values().collect()
    }

    /// Write the skin to `dst`. Refuses to touch stock skins or folders that
    /// EQL Forge didn't build. Writes to a temp folder first, then swaps.
    pub fn write(&self, dst: &Path, recipe_json: &str, assets: &[(String, PathBuf)]) -> Result<usize> {
        check_target(dst)?;
        let parent = dst.parent().context("bad output folder")?;
        std::fs::create_dir_all(parent)?;
        let tmp = parent.join(format!(".{}.eqlforge-tmp", dst.file_name().unwrap().to_string_lossy()));
        if tmp.exists() {
            std::fs::remove_dir_all(&tmp)?;
        }
        std::fs::create_dir_all(&tmp)?;
        let plan = self.plan_output();
        let n = plan.len();
        for (name, data) in plan {
            let to = tmp.join(&name);
            match data {
                Some(d) => std::fs::write(&to, safe_size(&name, d))?,
                None => {
                    std::fs::copy(self.src.join(&name), &to).with_context(|| format!("copying {name}"))?;
                }
            }
        }
        std::fs::write(tmp.join(MARKER), recipe_json)?;
        for (rel, src) in assets {
            let to = tmp.join(rel);
            if let Some(p) = to.parent() {
                std::fs::create_dir_all(p)?;
            }
            std::fs::copy(src, &to).with_context(|| format!("copying your image {}", src.display()))?;
        }
        if dst.exists() {
            let old = parent.join(format!(".{}.eqlforge-old", dst.file_name().unwrap().to_string_lossy()));
            if old.exists() {
                std::fs::remove_dir_all(&old)?;
            }
            std::fs::rename(dst, &old)?;
            std::fs::rename(&tmp, dst)?;
            std::fs::remove_dir_all(&old)?;
        } else {
            std::fs::rename(&tmp, dst)?;
        }
        Ok(n)
    }
}

/// A UI folder name the game accepts and that can't point anywhere else:
/// letters, digits and `_` only (no dots, slashes or drive letters).
pub fn valid_skin_name(name: &str) -> bool {
    !name.is_empty() && name.len() <= 64 && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// A relative path that stays inside the folder it's joined to: no root,
/// no drive letter, no `..`.
pub fn safe_rel(rel: &str) -> bool {
    use std::path::Component;
    let rel = rel.replace('\\', "/");
    let p = Path::new(&rel);
    !rel.is_empty() && !rel.contains(':') && p.components().all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
}

/// A new, empty temp folder only we made (random name, created with
/// `create_dir` so a folder or link someone else left there is never reused).
pub fn private_temp_dir(what: &str) -> Result<PathBuf> {
    use rand::Rng;
    for _ in 0..16 {
        let p = std::env::temp_dir().join(format!("eqlforge-{what}-{:016x}", rand::thread_rng().gen::<u64>()));
        match std::fs::create_dir(&p) {
            Ok(()) => return Ok(p),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.into()),
        }
    }
    bail!("couldn't make a temp folder")
}

/// A folder we may (re)write: new, empty, or built by EQL Forge before.
pub fn check_target(dst: &Path) -> Result<()> {
    let name = dst.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    if STOCK_SKINS.iter().any(|s| s.eq_ignore_ascii_case(&name)) {
        bail!("refusing to write into the game's own skin folder '{name}'");
    }
    if dst.exists() {
        let empty = std::fs::read_dir(dst)?.next().is_none();
        if !empty && !dst.join(MARKER).exists() {
            bail!(
                "'{}' already exists and was not made by EQL Forge; pick another name so it isn't overwritten",
                name
            );
        }
    }
    Ok(())
}

/// The game reads each XML file into a buffer exactly the file's size and then looks for the
/// end of the text without a limit. When the size is an exact multiple of the 4 KB memory page,
/// nothing follows the text and the game reads past the end of its memory and crashes while
/// "Parsing UI XML" (an 8192-byte EQUI_DragonHoardWnd.xml did this). One more line break fixes it.
pub fn safe_size(name: &str, mut d: Vec<u8>) -> Vec<u8> {
    if name.to_ascii_lowercase().ends_with(".xml") && !d.is_empty() && d.len() % 4096 == 0 {
        let crlf = d.windows(2).any(|w| w == b"\r\n");
        d.extend_from_slice(if crlf { b"\r\n" } else { b"\n" });
    }
    d
}

#[cfg(test)]
mod tests {
    use super::{safe_rel, safe_size, valid_skin_name};

    #[test]
    fn names_and_paths() {
        assert!(valid_skin_name("Crimson_Default"));
        for bad in ["", "..", "a/b", "a\\b", "C:", "C:x", "a.b", "a b"] {
            assert!(!valid_skin_name(bad), "{bad}");
        }
        assert!(safe_rel("eqclient.ini") && safe_rel("userdata/x.ini"));
        for bad in ["", "../x.ini", "a/../../x", "/etc/x.ini", "C:x.ini", "C:\\x.ini", "\\\\srv\\x"] {
            assert!(!safe_rel(bad), "{bad}");
        }
    }

    #[test]
    fn page_sized_xml_padded() {
        let d = [b"<XML>\r\n".to_vec(), vec![b' '; 8192 - 7]].concat();
        assert_eq!(d.len(), 8192);
        let out = safe_size("EQUI_DragonHoardWnd.xml", d.clone());
        assert_eq!(out.len(), 8194);
        assert!(out.ends_with(b"\r\n"));
        assert_eq!(safe_size("x.tga", d.clone()).len(), 8192);
        assert_eq!(safe_size("a.xml", vec![b'a'; 100]).len(), 100);
    }
}
