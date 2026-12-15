<p align="center">
  <img src="src-tauri/icons/128x128.png" width="96" alt="EQL Forge icon" />
</p>

<h1 align="center">EQL Forge</h1>

<p align="center">
  <b>Build your own EverQuest Legends UI, made from the game files already on your computer.</b><br />
  Neon, fantasy and classic looks, your own colors, all your bags in one window, item slots on your player window and much more. No art editing, no XML.
</p>

<p align="center">
  <a href="https://github.com/LokiRothbrook/EQLForge/releases/latest"><b>Download</b></a> ·
  <a href="https://eqlforge.lokisoft.xyz/">Website</a> ·
  <a href="#features">Features</a> ·
  <a href="#using-your-ui-in-game">Using it in game</a> ·
  <a href="#building-from-source">Build from source</a>
</p>

![Six looks made with EQL Forge](docs/screenshots/looks.png)

## How it works

EQL Forge reads the game's own `uifiles/default_modern` UI from your install, applies your choices, and writes the result as a **new skin folder** right next to it. Then you load it in game with `/loadskin`.

- **Nothing from the game is shipped, downloaded or uploaded.** Every skin is built on your computer from your own copy of the game.
- **The game's own files are never changed.** Your UI is a separate folder; `/loadskin default_modern 1` always takes you back.
- **Patch-proof.** When a game patch changes the UI files, press Rebuild and your UI is made again from the new files with all your choices.
- **Your settings are safe.** Every change EQL Forge makes to your game settings files is backed up first, and you can restore any backup in one click.

## Features

### Start from a look, then make it yours

Pick a starting look (Classic, Neon or one of 16 Fantasy class themes) and change anything you like from there. The preview on the right is drawn from your own game files and updates as you go.

![Picking a starting look](docs/screenshots/forge-start.png)

Each of the 16 Fantasy class themes comes with its own colors and a textured background:

![Fantasy class themes](docs/screenshots/forge-fantasy.png)

### Colors and backgrounds

33 ready-made color presets (Neon, Classic and one for every class), any main and accent color you like, and your own saved color sets.

![All the color presets](docs/screenshots/forge-colors.png)

Nebula and starfield backgrounds, ten recolorable fantasy textures, each with your own colors or their natural ones, or any picture of your own made into a seamless tile.

![Backgrounds](docs/screenshots/forge-backgrounds.png)

![Ten fantasy textures](docs/screenshots/textures.png)

### Borders, title bars and every other part

- **Borders and title bars:** glowing neon borders, simple line borders, tinted or metal title bars with a pulsing gem, or the game's own. Pick your own color for the close, minimize and help buttons, or let EQL Forge choose one that stands out from the bar.
- **Every part is its own choice:** buttons, scrollbars, icons, item slots, health and mana bars, window art and text can each use the game's own art or a new style.

### Buttons, icons, slots and window art

Neon line icons or engraved fantasy metal medallions for the toolbar, the EQL and store buttons and the difficulty selector, glass buttons, rounded scrollbars, and item slots, hotbuttons and spell gems to match. Close-ups show each part before you build.

![Buttons and icons, with a close-up](docs/screenshots/forge-icons.png)

![Neon and fantasy icons: toolbar, EQL and store buttons, difficulty selector](docs/screenshots/icons.png)

![Neon item slots and window art](docs/screenshots/slots-art.png)

![Fantasy item slots and window art](docs/screenshots/fantasy-parts.png)

### All your bags in one window

Every inventory bag in one window, color-coded so you always know which bag an item is in, plus matching bank windows with a bank bag bar. EQL Forge can read your real bag sizes from the game (`/outputfile inventory`), so the window fits your bags exactly. Use the Neon or Classic color presets, pick each bag's color, and choose filled slots or border-only slots. Put the Bags and Bank tabs on a wider inventory window or on the game's own one, left as it is, and pick our bank window or the game's own; mix and match as you like.

![Bags and bank](docs/screenshots/forge-bags.png)

### Player, target and pet windows

- A stats panel on your player window (small on either side, or large above or below) with the stats you pick, including **unspent AA points**.
- **Item slots on your player window:** primary, secondary and range by default, or any worn slot or bag slot you choose. Pick their size and line them up left, centered or right.
- **Auto attack and con borders:** a red border around your bars flashes while auto attack is on, and the target window's border shows the target's con color. Each comes in a regular or large size, like the game's own layouts, and you choose how fast the attack border flashes.
- **Bigger buff icons:** large or extra large buff icons on your player window and the target window, so your DoTs and debuffs are easy to spot.
- Buffs on top, on the bottom or off, % next to your health, mana and endurance, a wider pet window with HP numbers.

![Player window options](docs/screenshots/forge-player.png)

### Target rings

Neon plasma rings, or a ring for every class from the fantasy themes, always in your target's con color.

![Class target rings in con colors](docs/screenshots/rings.png)

### And more

- **Cursors:** neon or fantasy cursor sets.
- **Compass and clock:** a compass with only the info rows you want (zone, location, Norrath time, local time), or a big digital clock.
- **Spellbook:** galaxy or grimoire spellbook styles.
- **Animated health and mana bars** with a liquid look.
- **Window layout:** optional designed window layouts for 720p, 1080p, 1440p and 4K.

### Your UIs, saved and shareable

Keep as many UIs as you like. Edit, rebuild, duplicate, or share them: a shared recipe holds only your choices (never game files), so friends open it in their own EQL Forge and it is built from their own install.

- **Rename** a UI you've built and its folder in the game is renamed too (characters using it can be switched over).
- **Hide** UIs you want to keep but not see; **Rebuild all** leaves hidden ones alone.
- **Deleted UIs go to the Trash** for 30 days (or as long as you choose), so a delete can be undone.
- UIs made with EQL Forge that turn up in your game folder (from a friend or another computer) can be added to My UIs in one click.

![My UIs](docs/screenshots/my-uis.png)

### Settings backups and updates

Back up and restore your game's settings files (`eqclient.ini`, your character's UI and window settings), choose how many automatic backups to keep, and edit common settings safely. EQL Forge checks for new versions when it starts and can install them for you with one click (you can turn the check off in **Settings & Backups → About**).

![Settings and backups](docs/screenshots/settings-backups.png)

![About](docs/screenshots/settings-about.png)

## Download and install

Get the newest version from the [EQL Forge website](https://eqlforge.lokisoft.xyz/#download) or the [Releases page](https://github.com/LokiRothbrook/EQLForge/releases/latest):

| System | File |
|---|---|
| Windows 10 or 11 | `EQL.Forge_x.y.z_x64-setup.exe` (installer). Windows 7 and 8 aren't supported. |
| Linux | `.AppImage` (runs anywhere), `.deb` (Debian, Ubuntu, Mint) or `.rpm` (Fedora, openSUSE) |
| macOS | `.dmg` |

The first time you open EQL Forge, point it at your EverQuest Legends folder (the one with `eqgame.exe` in it). It looks for the game on its own first, including Steam, the game's launcher and Lutris or Wine installs on Linux.

Windows may show a SmartScreen notice the first time, because the installer isn't code-signed yet. Choose **More info → Run anyway**. See the [code signing policy](CODE_SIGNING_POLICY.md).

## Using your UI in game

1. In EQL Forge, press **Build**. Your UI is written to the game's `uifiles` folder.
2. In game, type:
   - `/loadskin YourUIName 1` to load it and keep your window positions, or
   - `/loadskin YourUIName 0` to also use EQL Forge's designed window layout (this resets window positions).
3. `/loadskin default_modern 1` goes back to the game's own UI at any time.

**After a game patch:** open EQL Forge, open your UI and press **Rebuild**.

**If something goes wrong:** open **Settings & Backups**, pick a backup and press **Restore**. If chat windows disappear after loading a skin, camp to character select and log back in.

## Building from source

You need [Rust](https://rustup.rs), [Node.js](https://nodejs.org) 22+ and [pnpm](https://pnpm.io), plus the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system.

```bash
pnpm install
pnpm tauri dev        # run the app
pnpm tauri build      # make installers
pnpm dev              # the interface alone in a browser, with mock data (no game needed)
```

### Project layout

| Path | What |
|---|---|
| `crates/engine` | The engine (Rust): reads the stock skin, applies a recipe, paints textures, renders previews, backs up settings |
| `crates/cli` | `eqlforge` command line, for testing and power users |
| `src-tauri` | The desktop app (Tauri v2): thin commands over the engine |
| `ui` | The interface (React, TypeScript, Vite) |
| `scripts` | Helper scripts (README screenshots, Linux desktop entry) |

### Command line

```bash
cargo run --release -p eqlforge-cli -- build "/path/to/EverQuest-Legends" recipe.json --out /tmp/MySkin
cargo run --release -p eqlforge-cli -- preview "/path/to/EverQuest-Legends" preview.png neon-cyan
cargo run --release -p eqlforge-cli -- closeup "/path/to/EverQuest-Legends" icons icons.png recipe.json
cargo run --release -p eqlforge-cli -- presets
cargo run --release -p eqlforge-cli -- recipe     # the full default recipe
```

### Recipes

A recipe is a small JSON file with your choices. Recipes never contain game files, so they can be shared freely. Every built skin carries its recipe as `EQLForge_recipe.json`, which also marks the folder as one EQL Forge may replace.

## Contributing

Bug reports and ideas are welcome in [Issues](https://github.com/LokiRothbrook/EQLForge/issues). Please include your EQL Forge version (Settings & Backups → About) and, for skin problems, the recipe file (it has no game files in it).

## Code signing policy

Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by [SignPath Foundation](https://signpath.org) (application pending: Windows releases aren't signed yet). Who builds, reviews and approves releases, and what EQL Forge sends over the internet (only the update check, which you can turn off), are in the [code signing policy](CODE_SIGNING_POLICY.md).

## Support

EQL Forge is free and always will be. If it made your UI better and you'd like to say thanks, you can [buy me a coffee on Ko-fi](https://ko-fi.com/lokisoft). Totally optional.

## License

[MIT](LICENSE) © 2026 Lokisoft

EverQuest and EverQuest Legends are trademarks of Daybreak Game Company LLC. EQL Forge is a fan-made tool and is not made, endorsed or supported by Daybreak. It contains no game files: every skin is built on your own computer from your own copy of the game.
