import { useEffect, useRef, useState } from "react";
import { api, AppInfo, errText, InstallInfo, PalettePreset, Recipe } from "../api";
import icon from "../icon.png";
import Forge from "../pages/Forge";
import { DialogHost, TooltipHost } from "../widgets";
import { askForFile, openGame, readRecipeFile } from "./backend";
import { askForFolder, canPickFolders, findGame } from "./folder";

const DRAFT = "eqlforge.web.draft";
/** The website around this page (the page lives in its /create/ folder). */
const HOME = import.meta.env.DEV ? "/" : "../";

interface Session {
  recipe: Recipe;
  opened: boolean;
  key: number;
}

function readDraft(): Recipe | null {
  try {
    const r = JSON.parse(localStorage.getItem(DRAFT) ?? "null");
    return r && typeof r.name === "string" && r.look && r.palette ? r : null;
  } catch {
    return null;
  }
}

export default function WebApp() {
  const [info, setInfo] = useState<AppInfo | null>(null);
  const [presets, setPresets] = useState<PalettePreset[]>([]);
  const [loadError, setLoadError] = useState<string | null>(null);
  const [install, setInstall] = useState<InstallInfo | null>(null);
  const [label, setLabel] = useState("");
  const [session, setSession] = useState<Session | null>(null);
  const [draft, setDraft] = useState(readDraft);
  const def = useRef<Recipe | null>(null);

  useEffect(() => {
    Promise.all([api.appInfo(), api.palettePresets(), api.defaultRecipe()])
      .then(([i, p, d]) => {
        def.current = d;
        setPresets(p);
        setInfo(i);
      })
      .catch((e) => setLoadError(errText(e)));
  }, []);

  // keep the work if the page is closed or reloaded
  const recipe = session?.recipe;
  useEffect(() => {
    if (!recipe) return;
    const t = setTimeout(() => {
      try {
        localStorage.setItem(DRAFT, JSON.stringify(recipe));
      } catch {
        /* storage is full or off */
      }
    }, 300);
    return () => clearTimeout(t);
  }, [recipe]);

  const open = (r: Recipe, opened: boolean) => setSession({ recipe: { ...def.current!, ...r }, opened, key: Date.now() });
  const backToStart = () => {
    if (session) setDraft(session.recipe);
    setSession(null);
  };

  return (
    <div className="app">
      <DialogHost />
      <TooltipHost />
      <header className="topbar">
        <a className="brand" href={HOME} title="Back to the EQL Forge website (your work is kept in this browser)">
          <img src={icon} alt="" />
          <div>
            <div className="name">EQL Forge</div>
            <div className="by">Lokisoft{info && <span className="ver">v{info.version}</span>}</div>
          </div>
        </a>
        <div className="spacer" />
        <a className="chip chipbtn" href={`${HOME}#download`} title="The app also installs your UI for you, backs up your settings and rebuilds after patches">
          Get the app
        </a>
        {session && install?.ok && (
          <button className="chip chipbtn" title="Pick another folder" onClick={backToStart}>
            <span className="dot ok" />
            {label}
          </button>
        )}
      </header>
      <main className="main">
        {loadError ? (
          <div className="welcome">
            <div className="notice bad">{loadError}</div>
          </div>
        ) : !info ? (
          <div className="welcome">
            <p className="muted">Getting the forge ready…</p>
          </div>
        ) : session && install?.ok ? (
          <Forge
            key={session.key}
            info={info}
            presets={presets}
            game="game"
            install={install}
            savedId={session.opened ? "web" : null}
            recipe={session.recipe}
            setRecipe={(r) => setSession((s) => (s ? { ...s, recipe: r } : s))}
            dirty={false}
            notBuilt={false}
            neverBuilt={false}
            uiNames={[]}
            save={async () => true}
            markBuilt={async () => true}
            refreshInstall={async () => {}}
            done={backToStart}
          />
        ) : (
          <Start
            install={install}
            label={label}
            onInstall={(i, l) => {
              setInstall(i);
              setLabel(l);
            }}
            draft={draft}
            onFresh={() => open({ ...def.current!, name: "MyUI" }, false)}
            onOpen={(r) => open(r, true)}
          />
        )}
      </main>
    </div>
  );
}

function Start(p: {
  install: InstallInfo | null;
  label: string;
  onInstall: (i: InstallInfo, label: string) => void;
  draft: Recipe | null;
  onFresh: () => void;
  onOpen: (r: Recipe) => void;
}) {
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const [importProblem, setImportProblem] = useState<string | null>(null);
  const ok = !!p.install?.ok;
  const next = useRef<HTMLDivElement>(null);

  const pickFolder = async () => {
    const list = await askForFolder();
    if (!list) return;
    setBusy(true);
    setProblem(null);
    try {
      const g = findGame(list);
      const i = await openGame(g);
      if (!i.ok) throw i.problem ?? "That folder can't be used.";
      p.onInstall(i, g.label);
      setTimeout(() => next.current?.scrollIntoView({ block: "nearest", behavior: "smooth" }), 50);
    } catch (e) {
      setProblem(errText(e));
    } finally {
      setBusy(false);
    }
  };

  const importRecipe = async () => {
    const f = await askForFile(["eqlforge", "zip", "json"]);
    if (!f) return;
    setImportProblem(null);
    try {
      p.onOpen((await readRecipeFile(f)).recipe);
    } catch (e) {
      setImportProblem(errText(e));
    }
  };

  if (!canPickFolders()) {
    return (
      <div className="welcome">
        <div className="card">
          <h2>Make your UI</h2>
          <div className="notice warn">This browser can't open folders. Use Chrome, Edge or Firefox on the computer you play on.</div>
        </div>
      </div>
    );
  }

  return (
    <div className="welcome">
      <div className="card">
        <h2>Make your own EverQuest Legends UI</h2>
        <p className="lead">Right here in your browser, with nothing to install. At the end you download your finished UI and a recipe file to keep.</p>
        <div className="notice ok">
          <b>Your game files stay on your computer.</b> Your browser may ask whether to "upload" the folder. That's just its wording for letting this page read
          it: nothing is sent anywhere.
        </div>
      </div>

      <div className="card">
        <h3>1. Choose your uifiles folder</h3>
        <p className="small muted">
          Your UI is made from the game's own files. Pick the <code>uifiles</code> folder inside your EverQuest Legends folder. If you're not sure where that
          is, right-click the game's shortcut and choose <b>Open file location</b>.
        </p>
        <div className="row" style={{ marginTop: 10 }}>
          <button className={`btn big ${ok ? "" : "primary"}`} disabled={busy} onClick={pickFolder}>
            {busy ? "Reading the folder…" : ok ? "Choose another folder…" : "Choose folder…"}
          </button>
          {ok && !busy && (
            <span className="okc">
              ✓ Found the game's UI in <b>{p.label}</b>
            </span>
          )}
        </div>
        <p className="small faint">Picking the whole game folder works too, but takes longer to read.</p>
        {problem && <div className="notice bad">{problem}</div>}
      </div>

      <div className={`card ${ok ? "" : "off"}`} ref={next}>
        <h3>2. Start your UI</h3>
        <div className="webstart">
          {p.draft && (
            <button className="webchoice" disabled={!ok} onClick={() => p.onOpen(p.draft!)}>
              <b>Continue {p.draft.name}</b>
              <span className="small muted">Pick up where you left off in this browser.</span>
            </button>
          )}
          <button className="webchoice" disabled={!ok} onClick={p.onFresh}>
            <b>Start fresh</b>
            <span className="small muted">Pick a look, then change anything you like.</span>
          </button>
          <button className="webchoice" disabled={!ok} onClick={importRecipe}>
            <b>Import a recipe…</b>
            <span className="small muted">Open a recipe file (.eqlforge) or a UI zip made with EQL Forge.</span>
          </button>
        </div>
        {!ok && <p className="hint">Choose your folder first.</p>}
        {importProblem && <div className="notice bad">{importProblem}</div>}
      </div>
    </div>
  );
}
