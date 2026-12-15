export default function Help({ version, backupFolder }: { version: string; backupFolder: string }) {
  return (
    <div className="welcome" style={{ maxWidth: 760 }}>
      <div className="card">
        <h2>How EQL Forge works</h2>
        <p className="lead">
          EQL Forge reads the game's own <code>uifiles/default_modern</code> UI from your install, applies your choices, and writes the result as a new skin
          folder next to it. The game's files are never changed, and nothing from the game is downloaded or uploaded.
        </p>
        <h3 style={{ marginTop: 14 }}>Using your UI in game</h3>
        <p>
          <code>/loadskin YourUIName 1</code> loads it and keeps your window positions. <code>/loadskin YourUIName 0</code> also applies EQL Forge's designed
          layout (this resets window positions). <code>/loadskin default_modern 1</code> goes back to the game's UI.
        </p>
        <h3 style={{ marginTop: 14 }}>After a game patch</h3>
        <p>
          Patches can change the game's UI files. Open EQL Forge, open your UI from "Start from something you made", and press <b>Rebuild</b>. It is rebuilt
          from the new game files with all your choices.
        </p>
        <h3 style={{ marginTop: 14 }}>If something goes wrong</h3>
        <p>
          Every change EQL Forge makes to your game settings is backed up first. In <b>Settings &amp; Backups</b>, pick a backup and press <b>Restore</b>. If
          chat windows disappear after loading a skin, camp to character select and log back in.
        </p>
        <h3 style={{ marginTop: 14 }}>Sharing</h3>
        <p>"Save recipe file" writes a small file with your choices only (no game files), which others can open in their own EQL Forge.</p>
      </div>
      <p className="hint">
        EQL Forge {version} · Lokisoft · Backups are kept in <span className="mono">{backupFolder}</span>. EverQuest is a registered trademark of Daybreak Game
        Company LLC; EQL Forge is a fan-made tool and isn't affiliated with Daybreak.
      </p>
    </div>
  );
}
