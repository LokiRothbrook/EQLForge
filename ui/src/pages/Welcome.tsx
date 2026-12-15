import { useEffect, useState } from "react";
import { open } from "@tauri-apps/plugin-dialog";
import { api, InstallInfo, errText } from "../api";
import { ErrorNotice } from "../widgets";

/** Finds or asks for the EverQuest Legends folder and checks it. */
export function GameChooser(p: { game: string | null; install: InstallInfo | null; chooseGame: (path: string) => Promise<InstallInfo> }) {
  const [found, setFound] = useState<InstallInfo[] | null>(null);
  const [checking, setChecking] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);

  useEffect(() => {
    api
      .detectInstalls()
      .then(setFound)
      .catch(() => setFound([]));
  }, []);

  const pick = async (path: string) => {
    setChecking(true);
    setProblem(null);
    try {
      const i = await p.chooseGame(path);
      if (!i.ok) setProblem(i.problem);
    } catch (e) {
      setProblem(errText(e));
    } finally {
      setChecking(false);
    }
  };

  const browse = async () => {
    const d = await open({ directory: true, title: "Choose your EverQuest Legends folder (the one with eqgame.exe)" });
    if (typeof d === "string") pick(d);
  };

  return (
    <div className="card">
      <h3>Where is EverQuest Legends?</h3>
      <p className="small muted">
        EQL Forge builds your UI from the game's own files, so it needs the game folder: the one that has <code>eqgame.exe</code> and a <code>uifiles</code>{" "}
        folder in it.
      </p>
      {p.install?.ok && (
        <div className="notice ok">
          Found it: <b>{p.install.path}</b> has {p.install.skins.length} UI skins
          {p.install.characters.length > 0 && <> and settings for {p.install.characters.join(", ")}</>}.
        </div>
      )}
      <h3 style={{ marginTop: 12 }}>Found on this computer</h3>
      {found === null ? (
        <p className="muted">Looking…</p>
      ) : found.length === 0 ? (
        <p className="muted">
          Nothing found in the usual places. Use <b>Browse</b> below.
        </p>
      ) : (
        <div className="list">
          {found.map((f) => (
            <div className={`item ${p.game === f.path && p.install?.ok ? "sel" : ""}`} key={f.path}>
              <span className={`dot ${f.ok ? "ok" : ""}`} />
              <span className="grow ellipsis mono small" title={f.path}>
                {f.path}
              </span>
              <button className="btn small" disabled={checking} onClick={() => pick(f.path)}>
                {p.game === f.path && p.install?.ok ? "In use" : "Use this"}
              </button>
            </div>
          ))}
        </div>
      )}
      <div className="row" style={{ marginTop: 12 }}>
        <button className="btn" onClick={browse} disabled={checking}>
          Browse…
        </button>
        <span className="hint">
          On Linux, the game is usually inside a Wine or Lutris folder, under <code>drive_c</code>.
        </span>
      </div>
      {checking && <div className="notice small">Checking the folder…</div>}
      {problem && <ErrorNotice text={problem} />}
    </div>
  );
}

/** First screen: stays until a game folder is found and checked. */
export default function Welcome(p: {
  game: string | null;
  install: InstallInfo | null;
  chooseGame: (path: string) => Promise<InstallInfo>;
  onStart: () => void;
}) {
  const ready = !!p.install?.ok;
  return (
    <div className="welcome">
      <div className="card">
        <h2>Welcome to EQL Forge</h2>
        <p className="lead">Build your own EverQuest Legends UI from the game files already on your computer. Nothing from the game is downloaded or shared.</p>
        <ol>
          <li>
            <b>Point EQL Forge at your game folder</b> (below). It reads the game's own <code>default_modern</code> UI from there.
          </li>
          <li>
            <b>Create a UI</b>: name it, pick a starting look, then change colors, backgrounds and features. The preview updates as you go.
          </li>
          <li>
            <b>Build.</b> Your UI is written as a new skin next to the game's own; the game's files are never changed.
          </li>
          <li>
            In game, type <code>/loadskin YourUIName 1</code>.
          </li>
        </ol>
        <div className="notice">
          Your game settings are backed up automatically before EQL Forge changes anything. You can restore any backup from <b>Settings &amp; Backups</b>.
        </div>
      </div>
      <GameChooser game={p.game} install={p.install} chooseGame={p.chooseGame} />
      <div className="row" style={{ marginTop: 4 }}>
        <button className="btn primary big" disabled={!ready} onClick={p.onStart}>
          Let's begin
        </button>
        {!ready && <span className="hint">Choose your game folder first.</span>}
      </div>
    </div>
  );
}
