//! Where the engine reads the player's files from.
//!
//! In the app and the command line that's simply the disk. In the browser there
//! is no disk: the page mounts the files the player picked, and they are read
//! through a function it hands over, only when needed. New files (a background
//! image the player adds) are kept in memory there.

use std::collections::BTreeMap;
use std::io::{Error, ErrorKind, Result};
use std::path::Path;
use std::sync::RwLock;

/// Reads one mounted file, by its full path.
pub type Reader = fn(&str) -> Option<Vec<u8>>;

struct Mount {
    read: Reader,
    /// Full path -> contents, or None = ask the reader.
    files: BTreeMap<String, Option<Vec<u8>>>,
    /// Folder -> what's in it (name -> is it a file).
    dirs: BTreeMap<String, BTreeMap<String, bool>>,
}

static MOUNT: RwLock<Option<Mount>> = RwLock::new(None);

fn key(p: &Path) -> String {
    let s = p.to_string_lossy().replace('\\', "/");
    if s.len() > 1 {
        s.trim_end_matches('/').to_string()
    } else {
        s
    }
}

impl Mount {
    fn add(&mut self, path: String, data: Option<Vec<u8>>) {
        let (mut child, mut is_file) = (path.as_str(), true);
        while let Some(i) = child.rfind('/') {
            let dir = if i == 0 { "/" } else { &child[..i] };
            let known = self.dirs.entry(dir.to_string()).or_default().insert(child[i + 1..].to_string(), is_file).is_some();
            if known || i == 0 {
                break;
            }
            (child, is_file) = (dir, false);
        }
        self.files.insert(path, data);
    }
}

/// Read files from `paths` (full paths, with `/`) through `read` instead of the disk.
pub fn mount(paths: Vec<String>, read: Reader) {
    let mut m = Mount { read, files: BTreeMap::new(), dirs: BTreeMap::new() };
    for p in paths {
        m.add(p, None);
    }
    *MOUNT.write().unwrap() = Some(m);
}

fn mounted<T>(f: impl FnOnce(&Mount) -> T) -> Option<T> {
    MOUNT.read().unwrap().as_ref().map(f)
}

fn missing(p: &Path) -> Error {
    Error::new(ErrorKind::NotFound, format!("{} not found", p.display()))
}

pub fn read(p: &Path) -> Result<Vec<u8>> {
    match mounted(|m| {
        let k = key(p);
        match m.files.get(&k) {
            Some(Some(d)) => Some(d.clone()),
            Some(None) => (m.read)(&k),
            None => None,
        }
    }) {
        Some(d) => d.ok_or_else(|| missing(p)),
        None => std::fs::read(p),
    }
}

pub fn is_file(p: &Path) -> bool {
    mounted(|m| m.files.contains_key(&key(p))).unwrap_or_else(|| p.is_file())
}

pub fn is_dir(p: &Path) -> bool {
    mounted(|m| m.dirs.contains_key(&key(p))).unwrap_or_else(|| p.is_dir())
}

pub fn exists(p: &Path) -> bool {
    mounted(|m| m.files.contains_key(&key(p)) || m.dirs.contains_key(&key(p))).unwrap_or_else(|| p.exists())
}

/// What's in a folder: (name, is it a file).
pub fn list(dir: &Path) -> Result<Vec<(String, bool)>> {
    if let Some(l) = mounted(|m| m.dirs.get(&key(dir)).map(|d| d.iter().map(|(n, f)| (n.clone(), *f)).collect())) {
        return l.ok_or_else(|| missing(dir));
    }
    let mut out = vec![];
    for e in std::fs::read_dir(dir)? {
        let e = e?;
        out.push((e.file_name().to_string_lossy().to_string(), e.file_type()?.is_file()));
    }
    Ok(out)
}

/// Write a file, making its folder first.
pub fn write(p: &Path, data: &[u8]) -> Result<()> {
    if let Some(m) = MOUNT.write().unwrap().as_mut() {
        m.add(key(p), Some(data.to_vec()));
        return Ok(());
    }
    if let Some(d) = p.parent() {
        std::fs::create_dir_all(d)?;
    }
    std::fs::write(p, data)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mounted_files_make_folders() {
        // a Mount of its own: the shared one would change what other tests read
        let mut m = Mount { read: |_| None, files: BTreeMap::new(), dirs: BTreeMap::new() };
        m.add("/game/uifiles/default/EQUI.xml".into(), None);
        m.add("/game/uifiles/default/a.tga".into(), None);
        m.add("/game/eqgame.exe".into(), None);
        assert_eq!(m.dirs["/"].get("game"), Some(&false));
        assert_eq!(m.dirs["/game"].keys().collect::<Vec<_>>(), ["eqgame.exe", "uifiles"]);
        assert_eq!(m.dirs["/game"]["uifiles"], false);
        assert_eq!(m.dirs["/game/uifiles/default"].len(), 2);
        assert!(m.dirs["/game/uifiles/default"]["EQUI.xml"]);
        assert_eq!(key(Path::new("/game/uifiles/")), "/game/uifiles");
    }
}
