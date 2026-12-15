import { createPortal } from "react-dom";
import { useEffect, useRef, useState } from "react";
import { api, AppInfo, InstallInfo, PalettePreset, Recipe, UiSummary, errText } from "./api";
import { skippedText } from "./buildNotes";
import Forge from "./pages/Forge";
import Backups from "./pages/Backups";
import Help from "./pages/Help";
import Overview, { uniqueName } from "./pages/Overview";
import Welcome, { GameChooser } from "./pages/Welcome";
import icon from "./icon.png";
import { checkOnStart, DONATE_URL, findUpdate, ISSUES_URL, openLink, Release, setSelfUpdate, skippedVersion } from "./updates";
import UpdateDialog from "./UpdateDialog";
import BugIcon from "./BugIcon";
import CoffeeIcon from "./CoffeeIcon";
import ContextMenu from "./ContextMenu";
import { askUser, DialogHost, TooltipHost, ErrorNotice } from "./widgets";
import { listen } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";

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
  const [loadError, setLoadError] = useState<string | null>(null);
  const [pendingFile, setPendingFile] = useState<string | null>(null);
  const [leaving, setLeaving] = useState<{ to: Screen; then?: () => void } | null>(null);
  const [migrated, setMigrated] = useState(true);
  const [update, setUpdate] = useState<Release | null>(null);
  const [renaming, setRenaming] = useState<RenameAsk | null>(null);
  const def = useRef<Recipe | null>(null);
  const loaded = useRef(false);

  const reloadUis = async () => setUis(await api.listUis());

  useEffect(() => {
    (async () => {
      try {
        const [cfg, inf, pre, d, list] = await Promise.all([api.getConfig(), api.appInfo(), api.palettePresets(), api.defaultRecipe(), api.listUis()]);
        def.current = d;
        setInfo(inf);
        setSelfUpdate(!!inf.selfUpdate);
        // a newer release on GitHub: tell the player (unless they skipped that version)
        if (checkOnStart()) {
          findUpdate(inf.version).then((rel) => {
            if (rel && rel.version !== skippedVersion()) setUpdate(rel);
          });
        }
        setPresets(pre);
        let inst: InstallInfo | null = null;
        if (cfg.gamePath) {
          setGame(cfg.gamePath);
          inst = await api.inspectInstall(cfg.gamePath);
          setInstall(inst);
        }
        let all = list;
        // older versions kept one recipe: move it into My UIs once
        if (!cfg.migrated && cfg.recipe && all.length === 0) {
          const base = { ...d, ...(cfg.baseline ?? cfg.recipe) };
          const builtOne = !!inst?.forged.some((s) => s.toLowerCase() === base.name.toLowerCase());
          try {
            await api.saveUi(cfg.gamePath, null, base, builtOne);
            all = await api.listUis();
          } catch {
            /* keep going: it is still in the game folder (Found in your game folder) */
          }
        }
        setMigrated(true);
        setUis(all);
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

  // remember the game folder (open UIs are saved by the player, and closing
  // the app with unsaved changes asks first)
  useEffect(() => {
    if (!loaded.current) return;
    const t = setTimeout(() => api.setConfig({ gamePath: game, welcomed: true, recipe: null, baseline: null, editingId: null, migrated }).catch(() => {}), 400);
    return () => clearTimeout(t);
  }, [game, migrated]);

  // double-clicking a .eqlforge file while the app is open
  useEffect(() => {
    if (!("__TAURI_INTERNALS__" in window)) return;
    let un: (() => void) | undefined;
    listen<string>("open-file", (e) => {
      setPendingFile(e.payload);
      requestScreen("overview");
    }).then((f) => (un = f));
    return () => un?.();
  }, []); // eslint-disable-line react-hooks/exhaustive-deps

  const chooseGame = async (path: string) => {
    const i = await api.inspectInstall(path);
    setInstall(i);
    if (i.ok) setGame(i.path);
    return i;
  };
  const refreshInstall = async () => {
    if (game) setInstall(await api.inspectInstall(game));
  };

  // saved under a new name, but its game folder still has the old one (a rename that failed)
  const renamePending = !!session?.id && !!session.built && session.built.name !== session.baseline.name;
  const dirty = !!session && (!same(session.recipe, session.baseline) || renamePending);
  const sessionRef = useRef(session);
  sessionRef.current = session;

  // closing the window with unsaved changes: save and exit, discard and exit, or stay
  const [closing, setClosing] = useState(false);
  useEffect(() => {
    if (!("__TAURI_INTERNALS__" in window)) return;
    let un: (() => void) | undefined;
    getCurrentWindow()
      .onCloseRequested((e) => {
        const s = sessionRef.current;
        if (s && !same(s.recipe, s.baseline)) {
          e.preventDefault();
          setClosing(true);
        }
      })
      .then((f) => (un = f));
    return () => un?.();
  }, []);
  const exitApp = async () => {
    if (!("__TAURI_INTERNALS__" in window)) {
      setClosing(false);
      return;
    }
    await getCurrentWindow().destroy();
  };

  /** Save the open UI. Returns false (and says why) if it couldn't.
   * A UI that was built under another name gets its game folder renamed
   * too; characters using it are asked about first. */
  const saveSession = async (built = false): Promise<boolean> => {
    const s = sessionRef.current;
    if (!s) return false;
    const oldName = s.built?.name;
    const renamed = !built && !!game && !!s.id && !!oldName && oldName !== s.recipe.name;
    let keepOld = false;
    let files: string[] = [];
    if (renamed) {
      const users = await api.skinUsers(game!, oldName!).catch(() => []);
      if (users.length) {
        const choice = await new Promise<"rename" | "keep" | "cancel">((resolve) =>
          setRenaming({ oldName: oldName!, newName: s.recipe.name, users: users.map((u) => u.label), resolve }),
        );
        setRenaming(null);
        if (choice === "cancel") return false;
        keepOld = choice === "keep";
        files = users.map((u) => u.file);
      }
    }
    try {
      const saved = await api.saveUi(game, s.id, s.recipe, built);
      let builtNow = saved.built;
      if (renamed) {
        try {
          if (keepOld) {
            await api.keepOldFolder(saved.id);
            await api.markFound([oldName!], null);
            builtNow = null;
          } else {
            await api.renameBuiltUi(game!, saved.id, files);
            builtNow = saved.built ? { ...saved.built, name: s.recipe.name } : null;
          }
        } catch (e) {
          alert(`Saved, but ${oldName} in your game folder couldn't be renamed to ${s.recipe.name}: ${errText(e)}`);
          setSession((cur) => (cur ? { ...cur, id: saved.id, baseline: s.recipe, built: saved.built } : cur));
          await reloadUis();
          await refreshInstall();
          return false;
        }
        await refreshInstall();
      }
      setSession((cur) => (cur ? { ...cur, id: saved.id, baseline: s.recipe, built: builtNow } : cur));
      await reloadUis();
      return true;
    } catch (e) {
      alert(errText(e));
      return false;
    }
  };

  /** My UIs ends the editing session: ask first if there are unsaved edits. */
  const requestScreen = (to: Screen) => {
    if (to === "overview" && sessionRef.current && !same(sessionRef.current.recipe, sessionRef.current.baseline)) {
      setLeaving({ to });
      return;
    }
    if (to === "overview") setSession(null);
    setScreen(to);
    if (to === "overview") reloadUis();
  };

  const openSession = (s: Omit<Session, "key">) => {
    setSession({ ...s, key: Date.now() });
    setScreen("forge");
  };
  const createNew = () => {
    const d = def.current!;
    const name = uniqueName(
      "MyUI",
      uis.map((u) => u.name),
    );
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
      <ContextMenu />
      <DialogHost />
      <TooltipHost />
      <header className="topbar">
        <div className="brand">
          <img src={icon} alt="" />
          <div>
            <div className="name">EQL Forge</div>
            <div className="by">Lokisoft{info && <span className="ver">v{info.version}</span>}</div>
          </div>
        </div>
        {!welcome && (
          <nav className="tabs">
            <button className={`tab ${screen === "overview" ? "active" : ""}`} onClick={() => requestScreen("overview")}>
              My UIs
            </button>
            {session && (
              <button className={`tab ${screen === "forge" ? "active" : ""}`} onClick={() => setScreen("forge")}>
                Forge: {session.recipe.name}
                {dirty ? " ●" : ""}
              </button>
            )}
            <button className={`tab ${screen === "backups" ? "active" : ""}`} onClick={() => requestScreen("backups")}>
              Settings &amp; Backups
            </button>
            <button className={`tab ${screen === "help" ? "active" : ""}`} onClick={() => requestScreen("help")}>
              Help
            </button>
          </nav>
        )}
        <div className="spacer" />
        {!welcome && (
          <button
            className="chip chipbtn coffee"
            title="Report a bug (opens the issue tracker on GitHub)"
            aria-label="Report a bug"
            onClick={() => openLink(ISSUES_URL)}
          >
            <BugIcon />
          </button>
        )}
        {!welcome && DONATE_URL && (
          <button className="chip chipbtn coffee" title="Support EQL Forge" aria-label="Support EQL Forge" onClick={() => openLink(DONATE_URL)}>
            <CoffeeIcon />
          </button>
        )}
        {!welcome && (
          <button className="chip chipbtn gamechip" title={`${game}\nClick to change the game folder`} onClick={() => setScreen("game")}>
            <span className={`dot ${install?.ok ? "ok" : ""}`} />
            <span className="ellipsis">{folderName(game ?? "")}</span>
          </button>
        )}
        {!welcome && install?.ok && game && <PlayButton game={game} />}
      </header>
      <main className="main">
        {welcome ? (
          <Welcome
            game={game}
            install={install}
            chooseGame={chooseGame}
            onStart={() => {
              setStarted(true);
              setScreen("overview");
              reloadUis();
            }}
          />
        ) : screen === "game" ? (
          <div className="welcome">
            <GameChooser game={game} install={install} chooseGame={chooseGame} />
            <button className="btn" onClick={() => setScreen(session ? "forge" : "overview")}>
              Done
            </button>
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
            ownFolder={session.built?.name ?? null}
            save={() => saveSession(false)}
            markBuilt={() => saveSession(true)}
            refreshInstall={refreshInstall}
            done={() => requestScreen("overview")}
          />
        ) : screen === "backups" ? (
          <Backups version={info.version} game={install?.ok ? game : null} goForge={() => (session ? setScreen("forge") : setScreen("overview"))} />
        ) : screen === "help" ? (
          <Help version={info.version} backupFolder={info.backupFolder} />
        ) : (
          <Overview
            version={info.version}
            game={game}
            install={install}
            refreshInstall={refreshInstall}
            uis={uis}
            reloadUis={reloadUis}
            onCreate={() => (session && dirty ? setLeaving({ to: "overview", then: createNew }) : createNew())}
            onEdit={(u) => {
              if (session && session.id === u.id) setScreen("forge");
              else editUi(u);
            }}
            onDeleted={(id) => setSession((s) => (s?.id === id ? null : s))}
            pendingFile={pendingFile}
            clearPendingFile={() => setPendingFile(null)}
          />
        )}
      </main>
      {closing && session && (
        <LeaveDialog
          mode="close"
          name={session.recipe.name}
          isNew={!session.id}
          canBuild={false}
          game={game}
          recipe={session.recipe}
          save={saveSession}
          onDone={exitApp}
          onCancel={() => setClosing(false)}
        />
      )}
      {update && info && <UpdateDialog release={update} current={info.version} onClose={() => setUpdate(null)} />}
      {renaming && <RenameDialog ask={renaming} />}
      {leaving && session && (
        <LeaveDialog
          mode="leave"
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
function LeaveDialog(p: {
  mode: "leave" | "close";
  name: string;
  isNew: boolean;
  canBuild: boolean;
  game: string | null;
  recipe: Recipe;
  save: (built?: boolean) => Promise<boolean>;
  onDone: () => void;
  onCancel: () => void;
}) {
  const [busy, setBusy] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  // built, but some options couldn't be applied: say so before leaving
  const [skipped, setSkipped] = useState<string[] | null>(null);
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
      const rep = await api.buildSkin(p.game, p.recipe);
      await p.save(true);
      if (rep.skipped.length) setSkipped(rep.skipped);
      else p.onDone();
    } catch (e) {
      setError(`Saved, but not built: ${errText(e)}`);
    } finally {
      setBusy(null);
    }
  };
  return createPortal(
    <div className="modal-back" onClick={busy || skipped ? undefined : p.onCancel}>
      <div className="modal card" onClick={(e) => e.stopPropagation()}>
        <h3>Unsaved changes to {p.name}</h3>
        <p className="small">
          {p.isNew ? "This new UI hasn't been saved yet." : "You've changed this UI since you last saved it."} If you{" "}
          {p.mode === "close" ? "close EQL Forge" : "go back to My UIs"} without saving, the changes will be lost.
        </p>
        {busy && <div className="notice small">{busy}</div>}
        {error && <ErrorNotice text={error} small />}
        {skipped && (
          <>
            <div className="notice warn small">
              Built {p.name}. {skippedText(skipped)}
            </div>
            <div className="row" style={{ marginTop: 12 }}>
              <button className="btn primary" onClick={p.onDone}>
                OK
              </button>
            </div>
          </>
        )}
        {!skipped && (
          <div className="row" style={{ marginTop: 12 }}>
            <button className="btn primary" disabled={!!busy} onClick={saveOnly}>
              {p.mode === "close" ? "Save and exit" : "Save"}
            </button>
            {p.mode === "leave" && (
              <button className="btn" disabled={!!busy || !p.canBuild} onClick={saveBuild}>
                Save &amp; build
              </button>
            )}
            <button className="btn danger" disabled={!!busy} onClick={p.onDone}>
              {p.mode === "close" ? "Discard and exit" : "Discard changes"}
            </button>
            <button className="btn" disabled={!!busy} onClick={p.onCancel}>
              {p.mode === "close" ? "Cancel" : "Cancel"}
            </button>
          </div>
        )}
      </div>
    </div>,
    document.body,
  );
}

interface RenameAsk {
  oldName: string;
  newName: string;
  /** Characters using the old name ("Name (server)"). */
  users: string[];
  resolve: (choice: "rename" | "keep" | "cancel") => void;
}

/** A built UI was renamed and characters use it: rename it in the game and
 * switch them, keep the old one as a UI of its own, or don't save. */
function RenameDialog({ ask }: { ask: RenameAsk }) {
  const [err, setErr] = useState<string | null>(null);
  const one = ask.users.length === 1;
  const rename = async () => {
    if (await api.gameRunning().catch(() => false)) {
      setErr(
        `EverQuest Legends is running. Close the game first: it saves its settings when it exits, which would switch your characters back to ${ask.oldName}.`,
      );
      return;
    }
    ask.resolve("rename");
  };
  return createPortal(
    <div className="modal-back">
      <div className="modal card" onClick={(e) => e.stopPropagation()}>
        <h3>
          Rename {ask.oldName} to {ask.newName}?
        </h3>
        <p className="small">
          {ask.oldName} is in your game folder and in use by {ask.users.join(", ")}.
        </p>
        <ul className="small" style={{ margin: "6px 0 0", paddingLeft: 18 }}>
          <li>
            <b>Rename and switch</b>: the folder becomes {ask.newName} and {one ? "that character uses" : "those characters use"} it. Their settings are backed
            up first. The game must be closed.
          </li>
          <li>
            <b>Keep {ask.oldName}</b>: it stays in the game as its own UI, and {ask.newName} is built as a new one the next time you build.
          </li>
        </ul>
        {err && <ErrorNotice text={err} small style={{ marginTop: 8 }} />}
        <div className="row" style={{ marginTop: 12 }}>
          <button className="btn primary" onClick={rename}>
            Rename and switch
          </button>
          <button className="btn" onClick={() => ask.resolve("keep")}>
            Keep {ask.oldName}
          </button>
          <button className="btn" onClick={() => ask.resolve("cancel")}>
            Cancel
          </button>
        </div>
      </div>
    </div>,
    document.body,
  );
}

/** The last folder of a path ("EverQuest-Legends"), for the header. */
function folderName(path: string) {
  return path.split(/[\\/]/).filter(Boolean).pop() ?? path;
}

/** Starts the game the way the player normally does (Lutris, Steam or LaunchPad). */
function PlayButton({ game }: { game: string }) {
  const [via, setVia] = useState<string | null>(null);
  const [starting, setStarting] = useState(false);
  useEffect(() => {
    let live = true;
    setVia(null);
    api
      .gameLauncher(game)
      .then((v) => {
        if (live) setVia(v);
      })
      .catch(() => {});
    return () => {
      live = false;
    };
  }, [game]);
  if (!via) return null;
  const play = async () => {
    setStarting(true);
    try {
      await api.launchGame(game);
      // the launcher takes a moment to show up
      setTimeout(() => setStarting(false), 8000);
    } catch (e) {
      setStarting(false);
      await askUser(errText(e), "Couldn't start the game", "OK", "");
    }
  };
  return (
    <button className="chip chipbtn playbtn" title={`Start EverQuest Legends (through ${via})`} disabled={starting} onClick={play}>
      <svg viewBox="0 0 10 12" width="9" height="11" aria-hidden="true">
        <path d="M0 0 L10 6 L0 12 Z" fill="currentColor" />
      </svg>
      {starting ? "Starting…" : "Play"}
    </button>
  );
}
