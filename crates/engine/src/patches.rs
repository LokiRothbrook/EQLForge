//! Telling when a game patch changed the UI files a skin was built from.
//!
//! Every build records a fingerprint of the stock skin folder it read
//! (`default_modern`). When the game is patched, the fingerprint of that
//! folder changes, and the app can tell the player to rebuild.

use anyhow::Result;
use sha2::{Digest, Sha256};
use std::path::Path;

/// Fingerprint of a stock skin folder. Covers every file's name and size, the
/// full text of the window layouts (`.xml`), and the game's own `:crc`
/// companion files, which change whenever a texture does. About 30 ms on
/// `default_modern`.
pub fn fingerprint(stock: &Path) -> Result<String> {
    let mut names: Vec<(String, std::path::PathBuf, u64)> = vec![];
    for e in std::fs::read_dir(stock)? {
        let e = e?;
        if !e.file_type()?.is_file() {
            continue;
        }
        let name = e.file_name().to_string_lossy().to_ascii_lowercase();
        names.push((name, e.path(), e.metadata()?.len()));
    }
    names.sort();
    let mut h = Sha256::new();
    for (name, path, size) in &names {
        h.update(name.as_bytes());
        h.update(size.to_le_bytes());
        if name.ends_with(".xml") || name.ends_with(":crc") {
            h.update(std::fs::read(path)?);
        }
    }
    Ok(hex::encode(&h.finalize()[..16]))
}

/// Fingerprint of the game's copy of the stock skin `base` (usually `default_modern`).
pub fn game_fingerprint(game: &Path, base: &str) -> Result<String> {
    fingerprint(&crate::install::find_skin(game, base)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changes_with_xml_and_sizes() {
        let d = std::env::temp_dir().join(format!("eqlf-fp-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("EQUI_PetInfoWindow.xml"), "<a/>").unwrap();
        std::fs::write(d.join("art.tga"), [0u8; 10]).unwrap();
        let a = fingerprint(&d).unwrap();
        assert_eq!(a, fingerprint(&d).unwrap(), "stable");
        std::fs::write(d.join("EQUI_PetInfoWindow.xml"), "<b/>").unwrap();
        let b = fingerprint(&d).unwrap();
        assert_ne!(a, b, "xml text counts");
        std::fs::write(d.join("art.tga"), [0u8; 11]).unwrap();
        assert_ne!(b, fingerprint(&d).unwrap(), "texture size counts");
        let _ = std::fs::remove_dir_all(&d);
    }
}
