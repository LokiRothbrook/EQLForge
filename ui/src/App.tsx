import { useEffect, useRef, useState } from "react";
import { api, AppInfo, InstallInfo, PalettePreset, Recipe, UiSummary, errText } from "./api";
import Forge from "./pages/Forge";
import Backups from "./pages/Backups";
import Help from "./pages/Help";
import Overview, { uniqueName } from "./pages/Overview";
import Welcome, { GameChooser } from "./pages/Welcome";
import icon from "./icon.png";

type Screen = "overview" | "forge" | "backups" | "help" | "game";

/** The UI open in the forge. `baseline` = as last saved (or as created). */
export interface Session {
  id: string | null;
  recipe: Recipe;
  baseline: Recipe;
  /** The recipe as last built (null = never). */
  built: Recipe | null;
  /** Bumped to open the forge fresh (new or another UI). */
  key: number;
}

const same = (a: Recipe | null, b: Recipe | null) => JSON.stringify(a) === JSON.stringify(b);

export default function App() {
  const [screen, setScreen] = useState<Screen>("overview");
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [presets, setPresets] = useState<PalettePreset[]>([]);
  const [game, setGame] = useState<string | null>(null);
  const [install, setInstall] = useState<InstallInfo | null>(null);
  const [checked, setChecked] = useState(false);
  const [started, setStarted] = useState(false);
  const [session, setSession] = useState<Session | null>(null);
  const [uis, setUis] = useState<UiSummary[]>([]);
  const [running, setRunning] = useState(false);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [pendingFile, setPendingFile] = useState<string | null>(null);
  const [leaving, setLeaving] = useState<{ to: Screen; then?: () => void } | null>(null);
  const [migrated, setMigrated] = useState(true);
  const def = useRef<Recipe | null>(null);
  const loaded = useRef(false);

  const reloadUis = async () => setUis(await api.listUis());

  useEffect(() => {
    (async () => {
      try {
        const [cfg, inf, pre, d, list] = await Promise.all([api.getConfig(), api.appInfo(), api.palettePresets(), api.defaultRecipe(), api.listUis()]);
        def.current = d;
        setInfo(inf);
        setPresets(pre);
        let inst: InstallInfo | null = null;
        if (cfg.gamePath) {
          setGame(cfg.gamePath);
          inst = await api.inspectInstall(cfg.gamePath);
          setInstall(inst);
        }
        let all = list;
        let editingId = cfg.editingId ?? null;
        // older versions kept one recipe: move it into My UIs once
        if (!cfg.migrated && cfg.recipe && all.length === 0) {
          const base = { ...d, ...(cfg.baseline ?? cfg.recipe) };
          const builtOne = !!inst?.forged.some((s) => s.toLowerCase() === base.name.toLowerCase());
          try {
            const saved = await api.saveUi(cfg.gamePath, null, base, builtOne);
            editingId = saved.id;
            all = await api.listUis();
          } catch {
            /* keep going; the draft below still holds it */
          }
        }
        setMigrated(true);
        setUis(all);
        // unsaved edits from last time come back as a draft (offered on My UIs)
        if (cfg.recipe && cfg.baseline && !same(cfg.recipe, cfg.baseline)) {
          const ui = all.find((u) => u.id === editingId);
          setSession({ id: ui ? ui.id : null, recipe: { ...d, ...cfg.recipe }, baseline: { ...d, ...cfg.baseline }, built: ui?.built ?? null, key: 1 });
        }
        setChecked(true);
        // a verified game folder skips the welcome screen
        if (inst?.ok) setStarted(true);
        loaded.current = true;
        const f = await api.startupFile().catch(() => null);
        if (f) setPendingFile(f);
      } catch (e) {
        setLoadError(errText(e));
      }
    })();
  }, []);

  // remember the game folder and any open UI (so edits survive a restart)
  useEffect(() => {
    if (!loaded.current) return;
    const t = setTimeout(
      () => api.setConfig({ gamePath: game, welcomed: true, recipe: session?.recipe ?? null, baseline: session?.baseline ?? null, editingId: session?.id ?? null, migrated }).catch(() => {}),
      400,
    );
    return () => clearTimeout(t);
  }, [game, session, migrated]);

  // double-clicking a .eqlforge file while the app is open
  useEffect(() => {
    if (!("__TAURI_INTERNALS__" in window)) return;
    let un: (() => void) | undefined;
    import("@tauri-apps/api/event").then(({ listen }) =>
      listen<string>("open-file", (e) => {
        setPendingFile(e.payload);
        requestScreen("overview");
      }).then((f) => (un = f)),
    );
    return () => un?.();
  }, []); // eslint-disable-line react-hooks/exhaustive-deps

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
  const refreshInstall = async () => {
    if (game) setInstall(await api.inspectInstall(game));
  };

  const dirty = !!session && !same(session.recipe, session.baseline);
  const sessionRef = useRef(session);
  sessionRef.current = session;

  /** Save the open UI. Returns false (and says why) if it couldn't. */
  const saveSession = async (built = false): Promise<boolean> => {
    const s = sessionRef.current;
    if (!s) return false;
    try {
      const saved = await api.saveUi(game, s.id, s.recipe, built);
      setSession((cur) => (cur ? { ...cur, id: saved.id, baseline: s.recipe, built: saved.built } : cur));
      await reloadUis();
      return true;
    } catch (e) {
      alert(errText(e));
      return false;
    }
  };

  /** My UIs ends the editing session: ask first if there are unsaved edits. */
  const requestScreen = (to: Screen) => {
    if (to === "overview" && screen === "forge" && sessionRef.current && !same(sessionRef.current.recipe, sessionRef.current.baseline)) {
      setLeaving({ to });
      return;
    }
    if (to === "overview" && screen === "forge") setSession(null);
    setScreen(to);
    if (to === "overview") reloadUis();
  };

  const openSession = (s: Omit<Session, "key">) => {
    setSession({ ...s, key: Date.now() });
    setScreen("forge");
  };
  const createNew = () => {
    const d = def.current!;
    const name = uniqueName("MyUI", uis.map((u) => u.name));
    const r = { ...structuredClone(d), name };
    openSession({ id: null, recipe: r, baseline: r, built: null });
  };
  const editUi = (u: UiSummary) => {
    const d = def.current!;
    const r = { ...d, ...u.recipe };
    openSession({ id: u.id, recipe: r, baseline: r, built: u.built });
  };

  if (loadError) return <div className="welcome notice bad">EQL Forge couldn't start: {loadError}</div>;
  if (!info || !checked) return <div className="welcome muted">Loading…</div>;

  const welcome = !started || !install?.ok;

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
        {!welcome && (
          <nav className="tabs">
            <button className={`tab ${screen === "overview" ? "active" : ""}`} onClick={() => requestScreen("overview")}>My UIs</button>
            {session && (
              <button className={`tab ${screen === "forge" ? "active" : ""}`} onClick={() => setScreen("forge")}>
                Forge: {session.recipe.name}{dirty ? " ●" : ""}
              </button>
            )}
            <button className={`tab ${screen === "backups" ? "active" : ""}`} onClick={() => requestScreen("backups")}>Settings &amp; Backups</button>
            <button className={`tab ${screen === "help" ? "active" : ""}`} onClick={() => requestScreen("help")}>Help</button>
          </nav>
        )}
        <div className="spacer" />
        {!welcome && running && (
          <span className="chip" title="Settings can't be changed while the game runs">
            <span className="dot warn" /> Game is running
          </span>
        )}
        {!welcome && (
          <button className="chip chipbtn" title="Change the game folder" onClick={() => setScreen("game")}>
            <span className={`dot ${install?.ok ? "ok" : ""}`} />
            {game}
          </button>
        )}
      </header>
      <main className="main">
        {welcome ? (
          <Welcome game={game} install={install} chooseGame={chooseGame} onStart={() => { setStarted(true); setScreen("overview"); reloadUis(); }} />
        ) : screen === "game" ? (
          <div className="welcome">
            <GameChooser game={game} install={install} chooseGame={chooseGame} />
            <button className="btn" onClick={() => setScreen(session ? "forge" : "overview")}>Done</button>
          </div>
        ) : screen === "forge" && session ? (
          <Forge
            key={session.key}
            info={info}
            presets={presets}
            game={game}
            install={install}
            savedId={session.id}
            recipe={session.recipe}
            setRecipe={(r) => setSession((s) => (s ? { ...s, recipe: r } : s))}
            dirty={dirty}
            notBuilt={!dirty && !!session.id && !same(session.built, session.baseline)}
            neverBuilt={!session.built}
            uiNames={uis.filter((u) => u.id !== session.id).map((u) => u.name)}
            save={() => saveSession(false)}
            markBuilt={() => saveSession(true)}
            refreshInstall={refreshInstall}
          />
        ) : screen === "backups" ? (
          <Backups game={install?.ok ? game : null} running={running} goForge={() => (session ? setScreen("forge") : setScreen("overview"))} />
        ) : screen === "help" ? (
          <Help version={info.version} backupFolder={info.backupFolder} />
        ) : (
          <Overview
            game={game}
            install={install}
            refreshInstall={refreshInstall}
            uis={uis}
            reloadUis={reloadUis}
            onCreate={() => (session && dirty ? setLeaving({ to: "overview", then: createNew }) : createNew())}
            onEdit={(u) => {
              if (session && dirty && session.id !== u.id) {
                alert(`Save or discard your changes to ${session.recipe.name} first (in the yellow box above).`);
                return;
              }
              if (session && session.id === u.id) setScreen("forge");
              else editUi(u);
            }}
            draft={session && dirty ? { name: session.recipe.name, isNew: !session.id } : null}
            onContinueDraft={() => setScreen("forge")}
            onDiscardDraft={() => setSession(null)}
            onDeleted={(id) => setSession((s) => (s?.id === id ? null : s))}
            pendingFile={pendingFile}
            clearPendingFile={() => setPendingFile(null)}
          />
        )}
      </main>
      {leaving && session && (
        <LeaveDialog
          name={session.recipe.name}
          isNew={!session.id}
          canBuild={!!install?.ok}
          game={game}
          recipe={session.recipe}
          save={saveSession}
          onDone={() => {
            const l = leaving;
            setLeaving(null);
            setSession(null);
            setScreen(l.to);
            reloadUis();
            l.then?.();
          }}
          onCancel={() => setLeaving(null)}
        />
      )}
    </div>
  );
}

/** Unsaved changes when going back to My UIs: save, save and build, or drop them. */
function LeaveDialog(p: { name: string; isNew: boolean; canBuild: boolean; game: string | null; recipe: Recipe; save: (built?: boolean) => Promise<boolean>; onDone: () => void; onCancel: () => void }) {
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const saveOnly = async () => {
    setBusy("Saving…");
    if (await p.save(false)) p.onDone();
    setBusy(null);
  };
  const saveBuild = async () => {
    if (!p.game) return;
    setError(null);
    setBusy("Saving…");
    try {
      if (!(await p.save(false))) return;
      const problems = await api.validateRecipe(p.recipe);
      if (problems.length) throw problems.join(" ");
      setBusy(`Building ${p.name}…`);
      await api.buildSkin(p.game, p.recipe);
      await p.save(true);
      p.onDone();
    } catch (e) {
      setError(`Saved, but not built: ${errText(e)}`);
    } finally {
      setBusy(null);
    }
  };
  return (
    <div className="modal-back" onClick={busy ? undefined : p.onCancel}>
      <div className="modal card" onClick={(e) => e.stopPropagation()}>
        <h3>Unsaved changes to {p.name}</h3>
        <p className="small">{p.isNew ? "This new UI hasn't been saved yet." : "You've changed this UI since you last saved it."} If you go back to My UIs without saving, the changes will be lost.</p>
        {busy && <div className="notice small">{busy}</div>}
        {error && <div className="notice bad small">{error}</div>}
        <div className="row" style={{ marginTop: 12 }}>
          <button className="btn primary" disabled={!!busy} onClick={saveOnly}>Save</button>
          <button className="btn" disabled={!!busy || !p.canBuild} onClick={saveBuild}>Save &amp; build</button>
          <button className="btn danger" disabled={!!busy} onClick={p.onDone}>Discard changes</button>
          <button className="btn" disabled={!!busy} onClick={p.onCancel}>Cancel</button>
        </div>
      </div>
    </div>
  );
}
