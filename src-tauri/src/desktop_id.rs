//! The window's app id on Wayland. KDE's Alt-Tab finds a window's icon by
//! looking for a menu entry file named exactly like the app id, but the entry
//! is named by whatever installed the app ("EQL Forge.desktop" from the .deb
//! and .rpm, "eql_forge.desktop" from Gear Lever). So the app looks for its
//! own entry and takes that name.

use std::path::{Path, PathBuf};

/// The program's own name, which is the app id when nothing better is found.
const PROGRAM: &str = "eqlforge";

/// Call before GTK starts.
pub fn set() {
    let wayland = std::env::var_os("WAYLAND_DISPLAY").is_some_and(|v| !v.is_empty());
    let forced_x11 = std::env::var("GDK_BACKEND").is_ok_and(|v| v.starts_with("x11"));
    if !wayland || forced_x11 {
        return; // X11 windows carry their own icon and match by class
    }
    let appimage = std::env::var("APPIMAGE").ok().filter(|v| !v.is_empty());
    if let Some(id) = find(&entry_folders(), appimage.as_deref()) {
        glib::set_prgname(Some(id.as_str()));
    }
}

/// The folders the desktop reads menu entries from, the player's own first.
fn entry_folders() -> Vec<PathBuf> {
    let home = std::env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")));
    let shared = std::env::var("XDG_DATA_DIRS").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    // an AppImage adds its own mounted folder, which the desktop can't see
    let mounted = std::env::var_os("APPDIR").filter(|v| !v.is_empty()).map(PathBuf::from);
    home.into_iter()
        .chain(shared.split(':').filter(|d| !d.is_empty()).map(PathBuf::from))
        .filter(|d| !mounted.as_ref().is_some_and(|m| d.starts_with(m)))
        .map(|d| d.join("applications"))
        .collect()
}

/// The name (without .desktop) of the menu entry that belongs to this app:
/// the one that starts this very AppImage or program, else one made for it.
fn find(folders: &[PathBuf], appimage: Option<&str>) -> Option<String> {
    let mut best: Option<(u8, String)> = None;
    for folder in folders {
        let Ok(list) = std::fs::read_dir(folder) else { continue };
        let mut paths: Vec<PathBuf> = list.flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "desktop")).collect();
        paths.sort();
        for p in paths {
            let Some(name) = p.file_stem().and_then(|s| s.to_str()) else { continue };
            let Some(score) = score(&p, name, appimage) else { continue };
            if best.as_ref().is_none_or(|b| score > b.0) {
                best = Some((score, name.to_string()));
            }
        }
    }
    best.map(|b| b.1)
}

fn score(path: &Path, name: &str, appimage: Option<&str>) -> Option<u8> {
    let text = String::from_utf8_lossy(&std::fs::read(path).ok()?).into_owned();
    let (mut exec, mut class, mut hidden, mut main) = (String::new(), "", false, false);
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            main = line == "[Desktop Entry]";
        } else if let (true, Some((k, v))) = (main, line.split_once('=')) {
            match k.trim() {
                "Exec" => exec = v.replace(['"', '\\'], ""),
                "StartupWMClass" => class = v.trim(),
                "Hidden" => hidden = v.trim() == "true",
                _ => {}
            }
        }
    }
    if hidden {
        return None;
    }
    let program = exec.split_whitespace().next().unwrap_or("");
    let starts_me = match appimage {
        Some(a) => exec.contains(a),
        None => Path::new(program).file_name().is_some_and(|f| f == PROGRAM),
    };
    if starts_me {
        Some(3)
    } else if class == PROGRAM {
        Some(2)
    } else if name == PROGRAM {
        Some(1)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(tag: &str, entries: &[(&str, &str)]) -> PathBuf {
        let d = std::env::temp_dir().join(format!("eqlforge-desktop-id-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        for (n, body) in entries {
            std::fs::write(d.join(format!("{n}.desktop")), format!("[Desktop Entry]\nType=Application\n{body}\n")).unwrap();
        }
        d
    }

    #[test]
    fn finds_the_entry_that_starts_this_app() {
        let other = ("curseforge", "Exec=/opt/curseforge %U\nStartupWMClass=CurseForge");
        // Gear Lever: named after the app, starts the AppImage through env
        let gear = folder("gear", &[other, ("eql_forge", "Exec=env DESKTOPINTEGRATION=1 /home/me/AppImages/eql_forge.appimage %F\nStartupWMClass=eqlforge")]);
        let img = Some("/home/me/AppImages/eql_forge.appimage");
        assert_eq!(find(std::slice::from_ref(&gear), img).as_deref(), Some("eql_forge"));
        // the .deb and .rpm
        let deb = folder("deb", &[other, ("EQL Forge", "Exec=eqlforge %F\nStartupWMClass=eqlforge")]);
        assert_eq!(find(std::slice::from_ref(&deb), None).as_deref(), Some("EQL Forge"));
        // both installed: each copy finds its own
        assert_eq!(find(&[deb.clone(), gear.clone()], img).as_deref(), Some("eql_forge"));
        assert_eq!(find(&[gear.clone(), deb.clone()], None).as_deref(), Some("EQL Forge"));
        // not installed
        let none = folder("none", &[other, ("gone", "Exec=eqlforge\nHidden=true")]);
        assert_eq!(find(std::slice::from_ref(&none), None), None);
        for d in [gear, deb, none] {
            let _ = std::fs::remove_dir_all(d);
        }
    }
}
