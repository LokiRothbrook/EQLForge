# Lokisoft EQL Forge

Build your own EverQuest Legends UI from the game files already on your
computer. EQL Forge reads the game's `uifiles/default_modern`, applies your
choices (colors, frames, backgrounds, bag views, compass/clock, cursors,
target rings, ...) and writes a new skin folder next to it. Nothing from the
game is shipped, downloaded or uploaded, and the game's own files are never
changed. It also backs up and edits the game's settings files safely.

## Layout

| Path | What |
|---|---|
| `crates/engine` | The engine (Rust): stock skin reader, recipe, features, painters, preview, settings backups |
| `crates/cli` | `eqlforge` command line (testing and power users) |
| `src-tauri` | Desktop app shell (Tauri v2): thin commands over the engine |
| `ui` | Interface (React + TypeScript + Vite) |

## Develop

```bash
pnpm install
pnpm tauri dev
```

`pnpm dev` alone opens the interface in a browser with mock data (no game access).

Command line:

```bash
cargo run --release -p eqlforge-cli -- build "/path/to/EverQuest-Legends" recipe.json --out /tmp/MySkin
cargo run --release -p eqlforge-cli -- preview "/path/to/EverQuest-Legends" preview.png neon-cyan
cargo run --release -p eqlforge-cli -- presets
```

## Recipes

A recipe is a small JSON file with the player's choices (see
`eqlforge recipe` for the full default). Recipes never contain game files,
so they can be shared. Built skins carry their recipe as
`EQLForge_recipe.json`, which also marks the folder as safe for EQL Forge
to replace.

## Where features come from

The Neon style is a port of the NeonNorrath build pipeline; class rings come
from Heraldry / Reliquary / Mythos. The original Python projects are the
reference: XML output matches NeonNorrath's apart from item and texture
names (`EF_` / `eqlf_` prefixes).

## Releases

Push a `v*` tag; `.github/workflows/release.yml` builds Windows (NSIS),
Linux (AppImage, deb, rpm; built on Ubuntu 22.04 for older-distro support)
and macOS installers into a draft release. For the self-updater, generate a
key with `pnpm tauri signer generate`, add the private key and password as
repository secrets, and put the public key in `tauri.conf.json`
(`plugins.updater.pubkey`).

EverQuest is a registered trademark of Daybreak Game Company LLC. EQL Forge
is a fan-made tool and is not affiliated with Daybreak.
