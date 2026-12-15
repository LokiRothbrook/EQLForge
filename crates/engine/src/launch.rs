//! Starting the game the way the player normally does: through Lutris or
//! Steam when that's how it's installed, or the game's own LaunchPad on
//! Windows. Without one of those there is no Play button (EQL Forge never
//! guesses at a Wine setup: the wrong Wine can change a prefix).

use anyhow::{bail, Context, Result};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub enum Launcher {
    /// A Lutris game (by its slug); `flatpak` when Lutris is the Flatpak.
    Lutris { slug: String, flatpak: bool },
    /// A Steam game.
    Steam { appid: String },
    /// The game's own launcher, run directly (Windows).
    LaunchPad { exe: PathBuf },
}

impl Launcher {
    /// How the game will be started, for the button's tooltip.
    pub fn name(&self) -> &'static str {
        match self {
            Launcher::Lutris { .. } => "Lutris",
            Launcher::Steam { .. } => "Steam",
            Launcher::LaunchPad { .. } => "LaunchPad",
        }
    }
}

/// How to start the game in this folder, if there's a way.
pub fn find(game: &Path) -> Option<Launcher> {
    let game = std::fs::canonicalize(game).ok()?;
    if let Some(appid) = steam_appid(&game) {
        return Some(Launcher::Steam { appid });
    }
    if cfg!(target_os = "linux") {
        return lutris_game(&game);
    }
    if cfg!(windows) {
        let exe = game.join("LaunchPad.exe");
        return exe.is_file().then_some(Launcher::LaunchPad { exe });
    }
    None
}

/// Start the game. Returns once it has been handed to its launcher.
pub fn launch(game: &Path) -> Result<()> {
    if crate::settings::game_running() {
        bail!("EverQuest Legends is already running.");
    }
    match find(game).context("EQL Forge doesn't know how to start the game from this folder.")? {
        Launcher::Lutris { slug, flatpak } => {
            let uri = format!("lutris:rungame/{slug}");
            // like Lutris's own shortcuts: skip its start-up checks
            if flatpak {
                spawn("flatpak", &["run", "--env=LUTRIS_SKIP_INIT=1", "net.lutris.Lutris", &uri], &[])
            } else {
                spawn("lutris", &[&uri], &[("LUTRIS_SKIP_INIT", "1")])
            }
        }
        Launcher::Steam { appid } => open_uri(&format!("steam://rungameid/{appid}")),
        Launcher::LaunchPad { exe } => run_exe(&exe),
    }
}

/// The folder is `…/steamapps/common/<dir>`, and a Steam manifest says which game that is.
fn steam_appid(game: &Path) -> Option<String> {
    let common = game.parent()?;
    let steamapps = common.parent()?;
    if !common.file_name()?.eq_ignore_ascii_case("common") || !steamapps.file_name()?.eq_ignore_ascii_case("steamapps") {
        return None;
    }
    let dir = game.file_name()?.to_str()?;
    for e in std::fs::read_dir(steamapps).ok()?.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        if !(name.starts_with("appmanifest_") && name.ends_with(".acf")) {
            continue;
        }
        let text = std::fs::read_to_string(e.path()).unwrap_or_default();
        if acf_value(&text, "installdir").is_some_and(|d| d.eq_ignore_ascii_case(dir)) {
            return acf_value(&text, "appid");
        }
    }
    None
}

fn acf_value(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|l| {
        let mut parts = l.split('"').filter(|p| !p.trim().is_empty());
        (parts.next()?.eq_ignore_ascii_case(key)).then(|| parts.next().map(str::to_string))?
    })
}

/// A Lutris game whose program is in the game folder.
fn lutris_game(game: &Path) -> Option<Launcher> {
    let home = PathBuf::from(std::env::var_os("HOME")?);
    let dirs = [
        (home.join(".local/share/lutris/games"), false),
        (home.join(".config/lutris/games"), false),
        (home.join(".var/app/net.lutris.Lutris/data/lutris/games"), true),
        (home.join(".var/app/net.lutris.Lutris/config/lutris/games"), true),
    ];
    for (dir, flatpak) in dirs {
        let Ok(rd) = std::fs::read_dir(&dir) else { continue };
        for e in rd.flatten() {
            let Ok(text) = std::fs::read_to_string(e.path()) else { continue };
            let Some((slug, exe)) = lutris_entry(&text) else { continue };
            let exe = std::fs::canonicalize(&exe).unwrap_or(exe);
            if exe.parent() == Some(game) && (flatpak || on_path("lutris")) {
                return Some(Launcher::Lutris { slug, flatpak });
            }
        }
    }
    None
}

/// The game's slug and program from a Lutris game file (`game_slug:` and
/// `game:` → `exe:` at the top level, not the installer script's).
fn lutris_entry(text: &str) -> Option<(String, PathBuf)> {
    let unquote = |v: &str| v.trim().trim_matches(|c| c == '\'' || c == '"').to_string();
    let (mut section, mut slug, mut exe) = ("", None, None);
    for line in text.lines() {
        if !line.starts_with(' ') && !line.trim().is_empty() {
            section = line.split(':').next().unwrap_or("");
            if let Some(v) = line.strip_prefix("game_slug:") {
                slug = Some(unquote(v));
            }
        } else if section == "game" {
            if let Some(v) = line.strip_prefix("  exe:") {
                exe = Some(PathBuf::from(unquote(v)));
            }
        }
    }
    let slug = slug.filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'))?;
    Some((slug, exe?))
}

fn on_path(cmd: &str) -> bool {
    std::env::var_os("PATH").is_some_and(|p| std::env::split_paths(&p).any(|d| d.join(cmd).is_file()))
}

/// Start a program and let it run on its own.
#[allow(unused_mut)]
fn spawn(cmd: &str, args: &[&str], env: &[(&str, &str)]) -> Result<()> {
    let mut c = std::process::Command::new(cmd);
    c.args(args).envs(env.iter().copied()).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null());
    #[cfg(target_os = "linux")]
    clean_appimage_env(&mut c);
    let mut child = c.spawn().with_context(|| format!("couldn't start {cmd}"))?;
    // collect it when it ends, so it doesn't linger
    std::thread::spawn(move || child.wait());
    Ok(())
}

/// Inside the AppImage these point at the AppImage's own libraries, which
/// other programs (Lutris is Python and GTK) must not load.
#[cfg(target_os = "linux")]
fn clean_appimage_env(c: &mut std::process::Command) {
    let Some(appdir) = std::env::var_os("APPDIR") else { return };
    let appdir = appdir.to_string_lossy().to_string();
    for (k, v) in std::env::vars_os() {
        let (k, v) = (k.to_string_lossy().to_string(), v.to_string_lossy().to_string());
        if !v.contains(&appdir) {
            continue;
        }
        // keep the parts of a list that aren't the AppImage's
        let kept: Vec<&str> = v.split(':').filter(|p| !p.is_empty() && !p.contains(&appdir)).collect();
        if kept.is_empty() || !v.contains(':') {
            c.env_remove(&k);
        } else {
            c.env(&k, kept.join(":"));
        }
    }
    for k in ["APPDIR", "APPIMAGE", "ARGV0", "OWD"] {
        c.env_remove(k);
    }
}

fn open_uri(uri: &str) -> Result<()> {
    #[cfg(windows)]
    return shell_open(uri, None);
    #[cfg(target_os = "macos")]
    return spawn("open", &[uri], &[]);
    #[cfg(not(any(windows, target_os = "macos")))]
    spawn("xdg-open", &[uri], &[])
}

fn run_exe(exe: &Path) -> Result<()> {
    #[cfg(windows)]
    return shell_open(&exe.to_string_lossy(), exe.parent());
    #[cfg(not(windows))]
    {
        let _ = exe;
        bail!("LaunchPad can only be started this way on Windows.")
    }
}

/// Like double-clicking it in Explorer (so Windows can ask for admin rights
/// if the launcher needs them), started in `dir`.
#[cfg(windows)]
fn shell_open(target: &str, dir: Option<&Path>) -> Result<()> {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    let wide = |s: &str| s.encode_utf16().chain(std::iter::once(0)).collect::<Vec<u16>>();
    let (verb, file) = (wide("open"), wide(target));
    let dir = dir.map(|d| wide(&d.to_string_lossy()));
    // SAFETY: every string is NUL-terminated and outlives the call.
    let r = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            verb.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            dir.as_ref().map_or(std::ptr::null(), |d| d.as_ptr()),
            SW_SHOWNORMAL,
        )
    };
    if r as isize <= 32 {
        bail!("Windows couldn't start {target} (error {}).", r as isize);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_lutris_game_files() {
        let y =
            "game:\n  exe: /g/EQ/LaunchPad.exe\n  prefix: /g\ngame_slug: everquest-legends\nscript:\n  game:\n    exe: _xXx_AUTO_WIN32_xXx_\nslug: x-setup\n";
        assert_eq!(lutris_entry(y), Some(("everquest-legends".into(), PathBuf::from("/g/EQ/LaunchPad.exe"))));
        assert_eq!(lutris_entry("game:\n  exe: '/a b/c.exe'\ngame_slug: \"eq\"\n").unwrap().1, PathBuf::from("/a b/c.exe"));
        assert!(lutris_entry("game_slug: eq; rm\ngame:\n  exe: /x.exe\n").is_none());
        assert!(lutris_entry("script:\n  game:\n    exe: /x.exe\ngame_slug: eq\n").is_none());
    }

    #[test]
    fn reads_steam_manifests() {
        let acf = "\"AppState\"\n{\n\t\"appid\"\t\t\"123450\"\n\t\"installdir\"\t\t\"EverQuest Legends\"\n}";
        assert_eq!(acf_value(acf, "installdir").as_deref(), Some("EverQuest Legends"));
        assert_eq!(acf_value(acf, "appid").as_deref(), Some("123450"));
        let tmp = std::env::temp_dir().join(format!("eqlf-steam-{}", std::process::id()));
        let game = tmp.join("steamapps/common/EverQuest Legends");
        std::fs::create_dir_all(&game).unwrap();
        std::fs::write(tmp.join("steamapps/appmanifest_123450.acf"), acf).unwrap();
        assert_eq!(find(&game), Some(Launcher::Steam { appid: "123450".into() }));
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
