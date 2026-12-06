import { useEffect, useRef, useState } from "react";
import { api, AppInfo, InstallInfo, PalettePreset, Recipe, errText } from "./api";
import Forge from "./pages/Forge";
import { askUser } from "./widgets";
import Backups from "./pages/Backups";
import Help from "./pages/Help";
import icon from "./icon.png";

type Tab = "forge" | "backups" | "help";

export default function App() {
  const [tab, setTab] = useState<Tab>("forge");
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [presets, setPresets] = useState<PalettePreset[]>([]);
  const [game, setGame] = useState<string | null>(null);
  const [install, setInstall] = useState<InstallInfo | null>(null);
  const [recipe, setRecipe] = useState<Recipe | null>(null);
  const [baseline, setBaseline] = useState<Recipe | null>(null);
  const [welcomed, setWelcomed] = useState(true);
  const [running, setRunning] = useState(false);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [pendingFile, setPendingFile] = useState<string | null>(null);
  const loaded = useRef(false);

  useEffect(() => {
    (async () => {
      try {
        const [cfg, inf, pre, def] = await Promise.all([api.getConfig(), api.appInfo(), api.palettePresets(), api.defaultRecipe()]);
        setInfo(inf);
        setPresets(pre);
        const r = cfg.recipe ? { ...def, ...cfg.recipe } : def;
        setRecipe(r);
        setBaseline(cfg.baseline ? { ...def, ...cfg.baseline } : r);
        setWelcomed(cfg.welcomed);
        if (cfg.gamePath) {
          setGame(cfg.gamePath);
          setInstall(await api.inspectInstall(cfg.gamePath));
        }
        loaded.current = true;
        const f = await api.startupFile().catch(() => null);
        if (f) {
          setPendingFile(f);
          setWelcomed(true);
        }
      } catch (e) {
        setLoadError(errText(e));
      }
    })();
  }, []);

  // remember the game folder and the recipe being edited
  useEffect(() => {
    if (!loaded.current) return;
    const t = setTimeout(() => api.setConfig({ gamePath: game, recipe, welcomed, baseline }).catch(() => {}), 400);
    return () => clearTimeout(t);
  }, [game, recipe, welcomed, baseline]);

  const dirty = !!recipe && !!baseline && JSON.stringify(recipe) !== JSON.stringify(baseline);

  /** Load a whole recipe (open / import), asking first if edits would be lost. */
  const replaceRecipe = async (next: Recipe, what: string): Promise<boolean> => {
    if (dirty) {
      const ok = await askUser(
        `You have changes to "${recipe!.name}" that haven't been built or saved yet.\n\nOpen ${what} anyway? Your changes will be lost.`,
        "Unsaved changes",
        "Open anyway",
      );
      if (!ok) return false;
    }
    setRecipe(next);
    setBaseline(next);
    return true;
  };

  // double-clicking a .eqlforge file while the app is open
  useEffect(() => {
    if (!("__TAURI_INTERNALS__" in window)) return;
    let un: (() => void) | undefined;
    import("@tauri-apps/api/event").then(({ listen }) =>
      listen<string>("open-file", (e) => {
        setPendingFile(e.payload);
        setTab("forge");
        setWelcomed(true);
      }).then((f) => (un = f)),
    );
    return () => un?.();
  }, []);

  // the game rewrites its settings files when it exits: keep an eye on it
  useEffect(() => {
    const poll = () => api.gameRunning().then(setRunning).catch(() => {});
    poll();
    const t = setInterval(poll, 5000);
    return () => clearInterval(t);
  }, []);

  const chooseGame = async (path: string) => {
    const i = await api.inspectInstall(path);
    setInstall(i);
    if (i.ok) setGame(i.path);
    return i;
  };

  if (loadError) return <div className="welcome notice bad">EQL Forge couldn't start: {loadError}</div>;
  if (!recipe || !info) return <div className="welcome muted">Loading…</div>;

  return (
    <div className="app">
      <header className="topbar">
        <div className="brand">
          <img src={icon} alt="" />
          <div>
            <div className="name">EQL Forge</div>
            <div className="by">Lokisoft</div>
          </div>
        </div>
        {welcomed && (
          <nav className="tabs">
            <button className={`tab ${tab === "forge" ? "active" : ""}`} onClick={() => setTab("forge")}>Forge a UI</button>
            <button className={`tab ${tab === "backups" ? "active" : ""}`} onClick={() => setTab("backups")}>Settings &amp; Backups</button>
            <button className={`tab ${tab === "help" ? "active" : ""}`} onClick={() => setTab("help")}>Help</button>
          </nav>
        )}
        <div className="spacer" />
        {welcomed && running && (
          <span className="chip" title="Settings can't be changed while the game runs">
            <span className="dot warn" /> Game is running
          </span>
        )}
        {welcomed && (
          <span className="chip" title={game ?? ""}>
            <span className={`dot ${install?.ok ? "ok" : ""}`} />
            {install?.ok ? game : "No game folder chosen"}
          </span>
        )}
      </header>
      <main className="main">
        {!welcomed ? (
          <Welcome onStart={() => { setTab("forge"); setWelcomed(true); }} />
        ) : tab === "forge" ? (
          <Forge
            info={info}
            presets={presets}
            game={game}
            install={install}
            chooseGame={chooseGame}
            recipe={recipe}
            setRecipe={setRecipe}
            dirty={dirty}
            replaceRecipe={replaceRecipe}
            markSaved={() => setBaseline(recipe)}
            pendingFile={pendingFile}
            clearPendingFile={() => setPendingFile(null)}
            refreshInstall={async () => game && setInstall(await api.inspectInstall(game))}
          />
        ) : tab === "backups" ? (
          <Backups game={install?.ok ? game : null} running={running} goForge={() => setTab("forge")} />
        ) : (
          <Help version={info.version} backupFolder={info.backupFolder} />
        )}
      </main>
    </div>
  );
}

function Welcome({ onStart }: { onStart: () => void }) {
  return (
    <div className="welcome card">
      <h2>Welcome to EQL Forge</h2>
      <p className="lead">Build your own EverQuest Legends UI from the game files already on your computer. Nothing from the game is downloaded or shared.</p>
      <ol>
        <li><b>Point EQL Forge at your game folder.</b> It reads the game's own <code>default_modern</code> UI from there.</li>
        <li><b>Pick a starting look</b>, then change colors, backgrounds and features. The preview updates as you go.</li>
        <li><b>Build.</b> Your UI is written as a new skin next to the game's own; the game's files are never changed.</li>
        <li>In game, type <code>/loadskin YourUIName 1</code>.</li>
      </ol>
      <div className="notice">Your game settings are backed up automatically before EQL Forge changes anything. You can restore any backup from <b>Settings &amp; Backups</b>.</div>
      <div className="row" style={{ marginTop: 16 }}>
        <button className="btn primary big" onClick={onStart}>Let's begin</button>
      </div>
    </div>
  );
}

