import { createPortal } from "react-dom";
import { useEffect, useState } from "react";
import { open, save } from "@tauri-apps/plugin-dialog";
import { listen } from "@tauri-apps/api/event";
import { api, FoundState, FoundUi, InstallInfo, Recipe, SavedUi, SharedFile, ThemePack, TrashItem, UiSummary, errText } from "../api";
import { askUser, Check, ErrorNotice, Notice } from "../widgets";
import { listText, skippedText } from "../buildNotes";
import { isNewer } from "../updates";

/** "Name", "Name2", "Name3"... whichever isn't taken. */
export function uniqueName(base: string, taken: string[]): string {
  const clean = base.replace(/[^A-Za-z0-9_]/g, "") || "MyUI";
  const low = taken.map((t) => t.toLowerCase());
  if (!low.includes(clean.toLowerCase())) return clean;
  const stem = clean.replace(/\d+$/, "");
  for (let i = 2; ; i++) if (!low.includes(`${stem}${i}`.toLowerCase())) return `${stem}${i}`;
}

/** The game's own UIs: never a name for one of ours. */
const RESERVED = ["default", "default_modern", "default_light", "default_old"];

interface Props {
  /** This copy of EQL Forge's version (to spot recipes from newer ones). */
  version: string;
  game: string | null;
  install: InstallInfo | null;
  refreshInstall: () => Promise<unknown>;
  uis: UiSummary[];
  reloadUis: () => Promise<void>;
  onCreate: () => void;
  onEdit: (ui: UiSummary) => void;
  /** A saved UI was removed (the editor closes it if it was open). */
  onDeleted: (id: string) => void;
  pendingFile: string | null;
  clearPendingFile: () => void;
}

type Msg = { kind: string; text: string; undo?: () => void } | null;

/** "1.2 GB", "340 MB". */
export function sizeText(bytes: number) {
  return bytes >= 1e9 ? `${(bytes / 1e9).toFixed(1)} GB` : bytes >= 1e6 ? `${Math.round(bytes / 1e6)} MB` : `${Math.max(1, Math.round(bytes / 1e3))} KB`;
}

/** Days deleted UIs stay in the Trash, in words. */
function keepText(days: number | null) {
  return days === null ? "until you empty it" : days === 1 ? "for 1 day" : `for ${days} days`;
}

export default function Overview(p: Props) {
  const [msg, setMsg] = useState<Msg>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [building, setBuilding] = useState<{ id: string; fraction: number; message: string } | null>(null);
  const [incoming, setIncoming] = useState<SharedFile | null>(null);
  const [incomingProblems, setIncomingProblems] = useState<string[]>([]);
  const [deleting, setDeleting] = useState<UiSummary | null>(null);
  const [themes, setThemes] = useState(false);
  const [showHidden, setShowHidden] = useState(false);
  const [trash, setTrash] = useState<TrashItem[]>([]);
  const [trashOpen, setTrashOpen] = useState(false);
  const [keepDays, setKeepDays] = useState<number | null>(30);
  const [found, setFound] = useState<FoundUi[]>([]);
  const [foundState, setFoundState] = useState<FoundState>({ seen: [], hidden: [] });
  const reloadTrash = async () => {
    setTrash(await api.trashList().catch(() => []));
    setKeepDays(await api.trashKeepDays().catch(() => 30));
  };
  // clear out expired Trash items once when My UIs opens
  useEffect(() => {
    api
      .trashCleanup()
      .catch(() => 0)
      .then(reloadTrash);
  }, []);
  // UIs hidden from the found list before hidden found UIs joined My UIs
  useEffect(() => {
    if (!p.game) return;
    api
      .adoptHiddenFound(p.game)
      .then((n) => (n > 0 ? p.reloadUis() : undefined))
      .catch(() => {});
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [p.game]);
  // EQL Forge UIs in the game folder, and which ones the player has seen or hidden
  useEffect(() => {
    if (!p.game) return setFound([]);
    let gone = false;
    api
      .foundUis(p.game)
      .then((f) => !gone && setFound(f))
      .catch(() => {});
    api
      .foundState()
      .then((st) => !gone && setFoundState(st))
      .catch(() => {});
    return () => {
      gone = true;
    };
  }, [p.game, p.install, p.uis]);
  // UIs built from game files a patch has changed since
  const [outdated, setOutdated] = useState<string[]>([]);
  useEffect(() => {
    if (!p.game) return setOutdated([]);
    let gone = false;
    api
      .outdatedUis(p.game)
      .then((ids) => !gone && setOutdated(ids))
      .catch(() => {});
    return () => {
      gone = true;
    };
  }, [p.game, p.uis]);
  // the patch notice is about UIs built here; ones added from the game folder say so on their card
  const patched = p.uis.filter((u) => outdated.includes(u.id) && !u.builtElsewhere);
  const outdatedNames = patched.map((u) => u.name);
  const names = p.uis.map((u) => u.name);
  /** Names a new UI can't take: My UIs, every folder in the game, the game's own. */
  const takenNames = [...names, ...(p.install?.skins ?? []), ...RESERVED];
  const mine = new Set(p.uis.flatMap((u) => [u.name.toLowerCase(), u.folder.toLowerCase()]));
  const isHiddenFound = (f: FoundUi) => foundState.hidden.includes(f.name.toLowerCase());
  const foundOnly = found.filter((f) => !mine.has(f.name.toLowerCase()));
  const foundShown = foundOnly.filter((f) => showHidden || !isHiddenFound(f));
  // newly found ones worth telling about (seen ones stay in the list below)
  const foundNew = foundOnly.filter((f) => !f.problem && !isHiddenFound(f) && !foundState.seen.includes(f.name.toLowerCase()));
  const hiddenCount = p.uis.filter((u) => u.hidden).length + foundOnly.filter(isHiddenFound).length;
  const shownUis = p.uis.filter((u) => showHidden || !u.hidden);
  const newer = (madeWith?: string | null) => !!madeWith && isNewer(madeWith, p.version);

  useEffect(() => {
    const un = listen<{ fraction: number; message: string }>("build-progress", (e) => setBuilding((b) => (b ? { ...b, ...e.payload } : b)));
    return () => {
      un.then((f) => f());
    };
  }, []);

  // a .eqlforge file was double-clicked
  useEffect(() => {
    if (p.pendingFile) {
      readShared(p.pendingFile);
      p.clearPendingFile();
    }
  }, [p.pendingFile]); // eslint-disable-line react-hooks/exhaustive-deps

  const readShared = async (path: string) => {
    setMsg(null);
    try {
      const f = await api.readShare(path);
      // checked under the name it will get (odd characters are dropped from names)
      setIncomingProblems(await api.validateRecipe({ ...f.recipe, name: uniqueName(f.recipe.name, takenNames) }).catch(() => []));
      setIncoming(f);
    } catch (e) {
      setMsg({ kind: "bad", text: errText(e) });
    }
  };
  const importFile = async () => {
    const f = await open({ filters: [{ name: "EQL Forge recipe or UI zip", extensions: ["eqlforge", "zip", "json"] }] });
    if (typeof f === "string") readShared(f);
  };
  const openFolder = async () => {
    const d = await open({ directory: true, title: "Choose a UI folder made with EQL Forge (it has an EQLForge_recipe.json file)" });
    if (typeof d === "string") readShared(d);
  };
  /** Add a recipe to My UIs under a free name; returns the saved UI (null if it failed, with a message). */
  const addRecipe = async (r: Recipe, built: boolean, what: string): Promise<SavedUi | null> => {
    try {
      const name = uniqueName(r.name, takenNames);
      const saved = await api.saveUi(p.game, null, { ...r, name }, built);
      await p.reloadUis();
      setMsg({
        kind: "ok",
        text: name === r.name ? `Added ${name} to My UIs.` : `Added ${what} to My UIs as ${name} (the name ${r.name} was taken).`,
      });
      return saved;
    } catch (e) {
      setMsg({ kind: "bad", text: errText(e) });
      return null;
    }
  };
  const asSummary = (u: SavedUi): UiSummary => ({
    ...u,
    name: u.recipe.name,
    needsBuild: true,
    preview: null,
    folder: u.recipe.name,
    hidden: false,
    builtElsewhere: false,
  });
  const addIncoming = async (andBuild: boolean) => {
    if (!incoming) return;
    const saved = await addRecipe(incoming.recipe, false, incoming.recipe.name);
    setIncoming(null);
    if (saved && andBuild) await build(asSummary(saved));
  };
  /** Add UIs from the game folder; `rebuild` rebuilds them here (not ones from a newer EQL Forge). */
  const addFound = async (list: FoundUi[], rebuild: boolean) => {
    if (!p.game || !list.length) return;
    setMsg(null);
    const added: UiSummary[] = [];
    try {
      for (const f of list) {
        const u = await api.adoptFoundUi(p.game, f.name, f.name);
        added.push({ ...asSummary(u), builtElsewhere: true });
      }
      await api.markFound(
        list.map((f) => f.name),
        false,
      );
    } catch (e) {
      setMsg({ kind: "bad", text: errText(e) });
      await p.reloadUis();
      return;
    }
    await p.reloadUis();
    const toBuild = rebuild ? added.filter((u) => !newer(list.find((f) => f.name === u.name)?.madeWith)) : [];
    if (toBuild.length) await rebuildAll(toBuild, `Added ${listText(added.map((u) => u.name))} to My UIs.`);
    else
      setMsg({
        kind: "ok",
        text: `Added ${listText(added.map((u) => u.name))} to My UIs. Rebuild ${added.length === 1 ? "it" : "them"} so ${added.length === 1 ? "it matches" : "they match"} your game's current files.`,
      });
  };
  const markFound = async (list: FoundUi[], hidden: boolean | null) => {
    try {
      setFoundState(
        await api.markFound(
          list.map((f) => f.name),
          hidden,
        ),
      );
    } catch (e) {
      setMsg({ kind: "bad", text: errText(e) });
    }
  };
  // valid found UIs join My UIs as hidden UIs; damaged ones are only hidden in the found list
  const hideFound = async (list: FoundUi[]) => {
    if (!p.game || !list.length) return;
    setMsg(null);
    try {
      const n = await api.hideFoundUis(
        p.game,
        list.map((f) => f.name),
      );
      setFoundState(await api.foundState());
      await p.reloadUis();
      const joined = list.filter((f) => !f.problem);
      if (n > 0)
        setMsg({
          kind: "ok",
          text: `Hid ${listText(joined.map((f) => f.name))}. ${joined.length === 1 ? "It's" : "They're"} in My UIs as hidden: tick Show hidden to see ${joined.length === 1 ? "it" : "them"}. ${joined.length === 1 ? "It stays" : "They stay"} in the game, and Rebuild all leaves ${joined.length === 1 ? "it" : "them"} alone.`,
        });
    } catch (e) {
      setMsg({ kind: "bad", text: errText(e) });
    }
  };
  const setHidden = async (u: UiSummary, hidden: boolean) => {
    try {
      await api.setUiHidden(u.id, hidden);
      await p.reloadUis();
      setMsg({
        kind: "ok",
        text: hidden
          ? `Hid ${u.name}. It stays in the game and keeps its settings; Rebuild all leaves it alone. Tick Show hidden to see it again.`
          : `${u.name} is back in My UIs.`,
      });
    } catch (e) {
      setMsg({ kind: "bad", text: errText(e) });
    }
  };
  const restore = async (it: TrashItem) => {
    try {
      const name = await api.trashRestore(it.id, p.game);
      await p.reloadUis();
      await p.refreshInstall();
      await reloadTrash();
      setMsg({ kind: "ok", text: name === it.name ? `${name} is back.` : `${it.name} is back as ${name} (its name was taken).` });
    } catch (e) {
      setMsg({ kind: "bad", text: errText(e) });
    }
  };

  /** Build one UI into the game folder; returns the parts it skipped. */
  const buildOne = async (game: string, u: UiSummary) => {
    setBuilding({ id: u.id, fraction: 0, message: "Starting" });
    const problems = await api.validateRecipe(u.recipe);
    if (problems.length) throw problems.join(" ");
    // renamed, but its game folder still has the old name: finish that first
    if (u.builtAt && u.folder !== u.name) {
      const users = await api.skinUsers(game, u.folder).catch(() => []);
      if (users.length) throw `it's still called ${u.folder} in your game folder. Open it and press Save to finish renaming it.`;
      await api.renameBuiltUi(game, u.id, []);
    }
    const rep = await api.buildSkin(game, u.recipe);
    await api.saveUi(game, u.id, u.recipe, true);
    return rep.skipped;
  };
  const build = async (u: UiSummary) => {
    if (!p.game) return;
    setMsg(null);
    try {
      const skipped = await buildOne(p.game, u);
      await p.reloadUis();
      await p.refreshInstall();
      const load = `In game, type /loadskin ${u.name} 1`;
      setMsg(skipped.length ? { kind: "warn", text: `Built ${u.name}. ${skippedText(skipped)} ${load}` } : { kind: "ok", text: `Built ${u.name}. ${load}` });
    } catch (e) {
      setMsg({ kind: "bad", text: `${u.name} wasn't built: ${errText(e)}` });
    } finally {
      setBuilding(null);
    }
  };
  // every UI that has been built before (ones never built stay drafts); hidden ones are left alone
  const builtUis = p.uis.filter((u) => u.builtAt && !u.hidden);
  /** Rebuild several UIs one after another; one that fails doesn't stop the rest. */
  const rebuildAll = async (list: UiSummary[], before = "") => {
    if (!p.game || !list.length) return;
    setMsg(null);
    const failed: string[] = [];
    const skippedIn: string[] = [];
    for (const [i, u] of list.entries()) {
      setBusy(`Rebuilding ${i + 1} of ${list.length}: ${u.name}…`);
      try {
        const skipped = await buildOne(p.game, u);
        if (skipped.length) skippedIn.push(`${u.name} (${listText(skipped)})`);
      } catch (e) {
        failed.push(`${u.name} (${errText(e)})`);
      }
    }
    setBuilding(null);
    setBusy(null);
    await p.reloadUis();
    await p.refreshInstall();
    const done = list.length - failed.length;
    const parts = [...(before ? [before] : []), `Rebuilt ${done} of ${list.length} UI${list.length === 1 ? "" : "s"}.`];
    if (failed.length) parts.push(`Not built: ${failed.join("; ")}.`);
    if (skippedIn.length)
      parts.push(
        `Some parts couldn't be applied this time in ${listText(skippedIn)}, most likely because the game update changed those parts of the game's UI. Everything else was built. An EQL Forge update will bring them back.`,
      );
    parts.push("In game, type /loadskin followed by your UI's name and 1 to load the new build.");
    setMsg({ kind: failed.length ? "bad" : skippedIn.length ? "warn" : "ok", text: parts.join(" ") });
  };
  const share = async (u: UiSummary) => {
    const f = await save({ defaultPath: `${u.name}.eqlforge`, filters: [{ name: "EQL Forge recipe", extensions: ["eqlforge"] }] });
    if (!f) return;
    try {
      await api.exportShare(p.game, u.recipe, f);
      setMsg({ kind: "ok", text: `Saved ${f}. Anyone with EQL Forge can double-click it to open your UI.` });
    } catch (e) {
      setMsg({ kind: "bad", text: errText(e) });
    }
  };
  const zip = async (u: UiSummary) => {
    if (!p.game) return;
    const f = await save({ defaultPath: `${u.name}.zip`, filters: [{ name: "Zip", extensions: ["zip"] }] });
    if (!f) return;
    setBusy(`Packing ${u.name}…`);
    try {
      const rep = await api.exportUiZip(p.game, u.recipe, f);
      setMsg({ kind: "ok", text: `Saved ${f} (${rep.kept} files). Players extract it into uifiles; no app needed.` });
    } catch (e) {
      setMsg({ kind: "bad", text: errText(e) });
    } finally {
      setBusy(null);
    }
  };
  const duplicate = async (u: UiSummary) => {
    try {
      const name = uniqueName(`${u.name}Copy`, takenNames);
      await api.saveUi(p.game, null, { ...u.recipe, name }, false);
      await p.reloadUis();
      setMsg({ kind: "ok", text: `Made a copy called ${name}.` });
    } catch (e) {
      setMsg({ kind: "bad", text: errText(e) });
    }
  };

  return (
    <div className="overview">
      <div className="row" style={{ alignItems: "flex-end" }}>
        <div className="grow">
          <h2>My UIs</h2>
          <p className="lead" style={{ margin: 0 }}>
            Everything you've made with EQL Forge. Create a new one, or edit, build and share the ones you have.
          </p>
        </div>
        <button
          className="btn big"
          onClick={() => {
            setTrashOpen(true);
            api
              .trashCleanup()
              .catch(() => 0)
              .then(reloadTrash);
          }}
          title="UIs you deleted, kept for a while in case you want them back"
        >
          Trash{trash.length ? ` (${trash.length})` : ""}
        </button>
        <button
          className="btn big"
          disabled={!!building || !!busy || !p.game || !builtUis.length}
          onClick={() => rebuildAll(builtUis)}
          title="Rebuild every UI you've built (except hidden ones), one after another, from the game's current files"
        >
          Rebuild all
        </button>
        <button className="btn big" onClick={() => setThemes(true)}>
          Add a prebuilt theme
        </button>
        <button className="btn primary big" onClick={p.onCreate}>
          + Create new UI
        </button>
      </div>
      {themes && (
        <ThemeDialog
          onCancel={() => setThemes(false)}
          onPick={async (id) => {
            setThemes(false);
            try {
              await addRecipe(await api.themeRecipe(id), false, "the theme");
            } catch (e) {
              setMsg({ kind: "bad", text: errText(e) });
            }
          }}
        />
      )}

      {outdatedNames.length > 0 && (
        <div className="notice warn">
          <b>EverQuest Legends has been updated</b> since you built {listText(outdatedNames)}. Rebuild {outdatedNames.length === 1 ? "it" : "them"} so{" "}
          {outdatedNames.length === 1 ? "it matches" : "they match"} the game&apos;s new UI files.
          <div style={{ marginTop: 8 }}>
            <button className="btn small primary" disabled={!!building || !!busy || !p.game} onClick={() => rebuildAll(patched)}>
              {outdatedNames.length === 1 ? `Rebuild ${outdatedNames[0]}` : `Rebuild all ${outdatedNames.length}`}
            </button>
          </div>
        </div>
      )}
      {foundNew.length > 0 && (
        <div className="notice">
          <b>Found {foundNew.length === 1 ? "a UI" : `${foundNew.length} UIs`} made with EQL Forge in your game folder:</b>{" "}
          {listText(foundNew.map((f) => f.name))}. Add {foundNew.length === 1 ? "it" : "them"} to My UIs to edit and rebuild{" "}
          {foundNew.length === 1 ? "it" : "them"} here?
          {foundNew.some((f) => newer(f.madeWith)) && (
            <>
              {" "}
              {listText(foundNew.filter((f) => newer(f.madeWith)).map((f) => f.name))} came from a newer EQL Forge, so{" "}
              {foundNew.filter((f) => newer(f.madeWith)).length === 1 ? "it's" : "they're"} added without rebuilding.
            </>
          )}
          <div className="row" style={{ marginTop: 8 }}>
            <button className="btn small primary" disabled={!!building || !!busy} onClick={() => addFound(foundNew, true)}>
              Add and rebuild
            </button>
            <button className="btn small" onClick={() => markFound(foundNew, null)}>
              Not now
            </button>
            <button
              className="btn small"
              disabled={!!building || !!busy}
              onClick={() => hideFound(foundNew)}
              title="Add them to My UIs as hidden UIs: they stay in the game, and Rebuild all leaves them alone. Tick Show hidden to see them."
            >
              Don&apos;t ask again
            </button>
          </div>
        </div>
      )}
      {msg &&
        (msg.undo ? (
          <div className={`notice ${msg.kind}`}>
            {msg.text}{" "}
            <button className="btn link small" onClick={msg.undo}>
              Undo
            </button>
          </div>
        ) : (
          <Notice kind={msg.kind} text={msg.text} />
        ))}
      {busy && <div className="notice small">{busy}</div>}
      {hiddenCount > 0 && (
        <div className="row" style={{ justifyContent: "flex-end", margin: "0 0 -6px" }}>
          <Check label={`Show hidden (${hiddenCount})`} checked={showHidden} onChange={setShowHidden} />
        </div>
      )}

      {p.uis.length === 0 ? (
        <div className="card empty">
          <h3>No UIs yet</h3>
          <p className="muted">
            Click <b>Create new UI</b> to make your first one, or import one a friend shared below.
          </p>
        </div>
      ) : (
        <div className="uigrid">
          {shownUis.map((u) => {
            const inGame = p.install?.forged.some((s) => s.toLowerCase() === u.folder.toLowerCase());
            const b = building?.id === u.id ? building : null;
            return (
              <div className={`uicard${u.hidden ? " hidden" : ""}`} key={u.id}>
                <div className="thumb">{u.preview ? <img src={u.preview} alt="" /> : <div className="ph">Preview after the next save</div>}</div>
                <div className="body">
                  <div className="row" style={{ gap: 6 }}>
                    <h3 className="grow ellipsis" title={u.name}>
                      {u.name}
                    </h3>
                    {u.hidden && <span className="small faint">Hidden</span>}
                  </div>
                  <div className="small">
                    {!u.builtAt ? (
                      <span className="warnc">● Not built yet</span>
                    ) : u.needsBuild ? (
                      <span className="warnc">● Saved changes not built yet</span>
                    ) : u.builtElsewhere ? (
                      <span className="warnc" title="It was built by another copy of EQL Forge, maybe from older game files">
                        ● Added from the game folder: rebuild
                      </span>
                    ) : outdated.includes(u.id) ? (
                      <span className="warnc">● Game updated: rebuild</span>
                    ) : (
                      <span className="okc">● Built</span>
                    )}
                    {u.builtAt && !inGame && <span className="faint"> · not in the game folder</span>}
                  </div>
                  <div className="small faint">
                    Changed {u.modified}
                    {u.builtAt && <> · built {u.builtAt}</>}
                  </div>
                  {b ? (
                    <div style={{ marginTop: 8 }}>
                      <div className="progress">
                        <div style={{ width: `${Math.round(b.fraction * 100)}%` }} />
                      </div>
                      <div className="small muted" style={{ marginTop: 4 }}>
                        {b.message}…
                      </div>
                    </div>
                  ) : (
                    <div className="row actions">
                      <button className="btn small primary" onClick={() => p.onEdit(u)}>
                        Edit
                      </button>
                      <button className="btn small" disabled={!!building || !!busy || !p.game} onClick={() => build(u)}>
                        {u.builtAt ? "Rebuild" : "Build"}
                      </button>
                      <button className="btn small" onClick={() => share(u)} title="A small .eqlforge file friends with EQL Forge can open">
                        Share…
                      </button>
                      <button className="btn small" disabled={!!busy} onClick={() => zip(u)} title="The finished UI as a zip, for players without EQL Forge">
                        Zip…
                      </button>
                      <button className="btn small" onClick={() => duplicate(u)}>
                        Duplicate
                      </button>
                      <button
                        className="btn small"
                        onClick={() => setHidden(u, !u.hidden)}
                        title={u.hidden ? "Show it in My UIs again" : "Keep it (and its build in the game) but stop showing and rebuilding it"}
                      >
                        {u.hidden ? "Unhide" : "Hide"}
                      </button>
                      <button className="btn small danger" onClick={() => setDeleting(u)}>
                        Delete
                      </button>
                    </div>
                  )}
                </div>
              </div>
            );
          })}
        </div>
      )}

      <div className="card">
        <h3>Import</h3>
        <p className="small muted">Someone shared a UI with you? Add it to My UIs. It's built from your own game files, so it keeps working after patches.</p>
        <div className="row" style={{ marginTop: 6 }}>
          <button className="btn" onClick={importFile}>
            Import a shared recipe or UI zip…
          </button>
          <button className="btn" onClick={openFolder}>
            Import a UI folder…
          </button>
        </div>
        {incoming && (
          <div className="card" style={{ borderColor: "var(--gold)", marginTop: 12 }}>
            <h3>Add "{incoming.recipe.name}" to My UIs?</h3>
            <p className="small muted">
              {incoming.kind === "share"
                ? "A shared EQL Forge recipe."
                : incoming.kind === "ui zip"
                  ? "A UI zip made with EQL Forge: it will be rebuilt from your own game files."
                  : incoming.kind === "ui folder"
                    ? "A UI folder made with EQL Forge."
                    : "A recipe file."}{" "}
              {incomingProblems.length === 0 && "Nothing is written to the game until you build it."}
            </p>
            {newer(incoming.recipe.madeWith) && (
              <div className="notice warn small">
                It was made with EQL Forge {incoming.recipe.madeWith}, newer than yours ({p.version}). Settings your version doesn&apos;t have yet are left out.
                Update EQL Forge to keep them all.
              </div>
            )}
            {incomingProblems.length > 0 && (
              <div className="notice warn small">It can be added, but it needs fixing before it builds: {incomingProblems.join(" ")}</div>
            )}
            {incoming.preview && (
              <img src={incoming.preview} alt="Preview" style={{ maxWidth: 260, borderRadius: 6, border: "1px solid var(--line)", margin: "8px 0" }} />
            )}
            <div className="row">
              <button className="btn primary" disabled={!p.game || incomingProblems.length > 0 || !!building || !!busy} onClick={() => addIncoming(true)}>
                Add and build
              </button>
              <button className="btn" onClick={() => addIncoming(false)}>
                Add only
              </button>
              <button className="btn" onClick={() => setIncoming(null)}>
                Cancel
              </button>
            </div>
          </div>
        )}
      </div>

      {foundShown.length > 0 && (
        <div className="card">
          <h3>Found in your game folder</h3>
          <p className="small muted">
            UIs built with EQL Forge that aren&apos;t in My UIs (for example from another computer, a friend or an older version). Each keeps its settings
            inside its folder.
          </p>
          <div className="list">
            {foundShown.map((f) => (
              <div className="item" key={f.name} style={isHiddenFound(f) ? { opacity: 0.6 } : undefined}>
                <span className="grow">
                  {f.name}
                  {isHiddenFound(f) && <span className="small faint"> · hidden</span>}
                  {f.problem && <div className="small warnc">Can&apos;t be added: {f.problem}</div>}
                  {!f.problem && newer(f.madeWith) && (
                    <div className="small faint">
                      Made with a newer EQL Forge ({f.madeWith}): it&apos;s added as it is. Update EQL Forge before rebuilding it.
                    </div>
                  )}
                </span>
                {!f.problem && !newer(f.madeWith) && (
                  <button className="btn small primary" disabled={!!building || !!busy || !p.game} onClick={() => addFound([f], true)}>
                    Add and rebuild
                  </button>
                )}
                {!f.problem && (
                  <button className="btn small" disabled={!!building || !!busy} onClick={() => addFound([f], false)}>
                    {newer(f.madeWith) ? "Add to My UIs" : "Add only"}
                  </button>
                )}
                {f.problem ? (
                  <button className="btn small" onClick={() => markFound([f], !isHiddenFound(f))}>
                    {isHiddenFound(f) ? "Unhide" : "Hide"}
                  </button>
                ) : (
                  <button
                    className="btn small"
                    disabled={!!building || !!busy}
                    onClick={() => hideFound([f])}
                    title="Add it to My UIs as a hidden UI: it stays in the game, and Rebuild all leaves it alone"
                  >
                    Hide
                  </button>
                )}
              </div>
            ))}
          </div>
        </div>
      )}

      {deleting && (
        <DeleteDialog
          ui={deleting}
          game={p.game}
          inGame={!!p.install?.forged.some((s) => s.toLowerCase() === deleting.folder.toLowerCase())}
          keepDays={keepDays}
          onCancel={() => setDeleting(null)}
          onHide={() => {
            const u = deleting;
            setDeleting(null);
            setHidden(u, true);
          }}
          onDelete={async () => {
            const u = deleting;
            setDeleting(null);
            try {
              const item = await api.deleteUi(u.id, p.game);
              p.onDeleted(u.id);
              await p.reloadUis();
              await p.refreshInstall();
              await reloadTrash();
              setMsg(
                item ? { kind: "ok", text: `Moved ${u.name} to the Trash.`, undo: () => restore(item) } : { kind: "ok", text: `Deleted ${u.name} for good.` },
              );
            } catch (e) {
              setMsg({ kind: "bad", text: errText(e) });
            }
          }}
        />
      )}
      {trashOpen && (
        <TrashDialog
          items={trash}
          keepDays={keepDays}
          game={p.game}
          onClose={() => setTrashOpen(false)}
          onRestore={restore}
          reload={reloadTrash}
          setMsg={setMsg}
        />
      )}
    </div>
  );
}

/** Ready-made looks: pick one and it's added to My UIs, ready to edit or build. */
function ThemeDialog(p: { onCancel: () => void; onPick: (id: string) => void }) {
  const [packs, setPacks] = useState<ThemePack[]>([]);
  useEffect(() => {
    api
      .themePacks()
      .then(setPacks)
      .catch(() => setPacks([]));
  }, []);
  const groups = ["Fantasy", "Neon", "Classic"].map((g) => [g, packs.filter((x) => x.group === g)] as const).filter(([, v]) => v.length);
  const blurb: Record<string, string> = {
    Fantasy: "One for each class: its texture, metal trim, spellbook sigil, cursor and target ring.",
    Neon: "Glowing frames, nebula backgrounds and liquid gauges.",
    Classic: "Close to the game's own look, in calmer colors.",
  };
  return createPortal(
    <div className="modal-back" onClick={p.onCancel}>
      <div className="modal card themes" onClick={(e) => e.stopPropagation()}>
        <h3>Add a prebuilt theme</h3>
        <p className="small muted">
          Pick a theme and it's added to My UIs. Then press <b>Edit</b> to change anything you like, or <b>Build</b> to use it as it is.
        </p>
        <div className="themescroll">
          {groups.map(([g, list]) => (
            <div key={g}>
              <h4>{g}</h4>
              <p className="small faint" style={{ marginTop: 0 }}>
                {blurb[g]}
              </p>
              <div className="themegrid">
                {list.map((t) => (
                  <button key={t.id} className="themetile" title={t.desc} onClick={() => p.onPick(t.id)}>
                    <span className="swatch" style={{ background: `linear-gradient(135deg, ${t.main} 0 55%, ${t.accent} 55% 100%)` }} />
                    <span className="tname">{t.name}</span>
                  </button>
                ))}
              </div>
            </div>
          ))}
        </div>
        <div className="row" style={{ marginTop: 12 }}>
          <button className="btn" onClick={p.onCancel}>
            Cancel
          </button>
        </div>
      </div>
    </div>,
    document.body,
  );
}

const BUILT_IN = ["default_modern", "default_light", "default"];

function DeleteDialog(p: {
  ui: UiSummary;
  game: string | null;
  inGame: boolean;
  keepDays: number | null;
  onCancel: () => void;
  onHide: () => void;
  onDelete: () => void;
}) {
  const [users, setUsers] = useState<{ label: string; file: string }[]>([]);
  const [skins, setSkins] = useState<string[]>([]);
  const [to, setTo] = useState("default_modern");
  const [err, setErr] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const folder = p.ui.folder;
  useEffect(() => {
    if (!p.game || !p.inGame) return;
    api
      .skinUsers(p.game, folder)
      .then(setUsers)
      .catch(() => setUsers([]));
    api
      .gameSkins(p.game)
      .then((all) => {
        const others = all.filter((s) => s.toLowerCase() !== folder.toLowerCase());
        const builtIn = others
          .filter((s) => BUILT_IN.includes(s.toLowerCase()))
          .sort((a, b) => BUILT_IN.indexOf(a.toLowerCase()) - BUILT_IN.indexOf(b.toLowerCase()));
        const list = [...builtIn, ...others.filter((s) => !BUILT_IN.includes(s.toLowerCase()))];
        setSkins(list);
        if (list.length && !list.includes("default_modern")) setTo(list[0]);
      })
      .catch(() => setSkins([]));
  }, [p.game, p.inGame, folder]);
  const inUse = p.inGame && users.length > 0;
  const forGood = p.keepDays === 0;
  const go = async () => {
    setErr(null);
    if (inUse && p.game) {
      setBusy(true);
      try {
        if (await api.gameRunning()) {
          setErr(
            `EverQuest Legends is running. Close the game first: it saves its settings when it exits, which would switch your characters back to ${folder}.`,
          );
          return;
        }
        await api.switchSkin(
          p.game,
          users.map((u) => u.file),
          to,
        );
      } catch (e) {
        setErr(errText(e));
        return;
      } finally {
        setBusy(false);
      }
    }
    p.onDelete();
  };
  const where = p.inGame ? "from My UIs and your game folder" : "from My UIs";
  return createPortal(
    <div className="modal-back" onClick={busy ? undefined : p.onCancel}>
      <div className="modal card" onClick={(e) => e.stopPropagation()}>
        <h3>Delete {p.ui.name}?</h3>
        {forGood ? (
          <p className="small">
            <b>It&apos;s deleted for good</b> {where}. This can&apos;t be undone: the Trash is set to delete right away (you can change that in Trash).
          </p>
        ) : (
          <p className="small">
            It&apos;s removed {where} and kept in the Trash {keepText(p.keepDays)}, so you can put it back.
          </p>
        )}
        <p className="small muted">Just want it out of sight? Hide it instead: it stays in the game, keeps working and keeps its settings.</p>
        {inUse && (
          <div className="notice warn small" style={{ marginTop: 8 }}>
            <b>{folder} is in use</b> by {users.map((u) => u.label).join(", ")}. Pick the UI {users.length === 1 ? "that character" : "those characters"} should
            use instead. The game must be closed.
            <div className="row" style={{ marginTop: 8 }}>
              <span className="lbl2">Switch to</span>
              <select value={to} onChange={(e) => setTo(e.target.value)} style={{ minWidth: 220 }}>
                {skins.map((s) => (
                  <option key={s} value={s}>
                    {BUILT_IN.includes(s.toLowerCase()) ? `${s} (the game's own)` : s}
                  </option>
                ))}
              </select>
            </div>
          </div>
        )}
        {err && <ErrorNotice text={err} small style={{ marginTop: 8 }} />}
        <div className="row" style={{ marginTop: 12 }}>
          <button className="btn danger" disabled={busy || (inUse && !skins.length)} onClick={go}>
            {inUse ? `Switch to ${to} and delete${forGood ? " for good" : ""}` : forGood ? "Delete for good" : "Delete"}
          </button>
          {!p.ui.hidden && (
            <button className="btn" disabled={busy} onClick={p.onHide}>
              Hide instead
            </button>
          )}
          <button className="btn" disabled={busy} onClick={p.onCancel}>
            Cancel
          </button>
        </div>
      </div>
    </div>,
    document.body,
  );
}

const KEEP_OPTIONS: [string, number | null][] = [
  ["Until I empty it", null],
  ["30 days", 30],
  ["7 days", 7],
  ["1 day", 1],
  ["Don't keep: delete right away", 0],
];

/** Deleted UIs: restore one, delete it for good, empty it all, and how long they stay. */
function TrashDialog(p: {
  items: TrashItem[];
  keepDays: number | null;
  game: string | null;
  onClose: () => void;
  onRestore: (it: TrashItem) => Promise<void>;
  reload: () => Promise<void>;
  setMsg: (m: Msg) => void;
}) {
  const [busy, setBusy] = useState(false);
  const [err, setErr] = useState<string | null>(null);
  const total = p.items.reduce((n, it) => n + it.bytes, 0);
  const run = async (f: () => Promise<void>) => {
    setBusy(true);
    setErr(null);
    try {
      await f();
    } catch (e) {
      setErr(errText(e));
    } finally {
      setBusy(false);
    }
  };
  const setKeep = (days: number | null) =>
    run(async () => {
      const gone = await api.trashExpired(days);
      if (
        gone.length &&
        !(await askUser(
          `${gone.length === 1 ? "1 UI in the Trash is" : `${gone.length} UIs in the Trash are`} older than that (${listText(gone.map((g) => g.name))}). ${gone.length === 1 ? "It's" : "They're"} deleted for good when you change this.`,
          "Delete older UIs now?",
          "Change and delete",
          "Cancel",
        ))
      )
        return;
      await api.setTrashKeepDays(days);
      await p.reload();
    });
  const what = (it: TrashItem) =>
    !it.savedUi
      ? "its game folder (taken out by an older EQL Forge)"
      : it.folder
        ? "with its build from the game folder"
        : "from My UIs (it wasn't in the game)";
  return createPortal(
    <div className="modal-back" onClick={busy ? undefined : p.onClose}>
      <div className="modal card" style={{ width: 640 }} onClick={(e) => e.stopPropagation()}>
        <h3>Trash</h3>
        <p className="small muted">
          UIs you deleted. Restore puts one back in My UIs{p.game ? " and its build back in your game folder" : ""}. If its name is taken by then, it comes back
          as Name2.
        </p>
        {p.items.length === 0 ? (
          <div className="notice small">The Trash is empty.</div>
        ) : (
          <div className="list" style={{ maxHeight: 340, overflowY: "auto" }}>
            {p.items.map((it) => (
              <div className="item" key={it.id}>
                <span className="grow">
                  <b>{it.name}</b> <span className="small faint">· {sizeText(it.bytes)}</span>
                  <div className="small faint">
                    Deleted {it.deleted}, {what(it)}
                  </div>
                </span>
                <button className="btn small primary" disabled={busy} onClick={() => run(() => p.onRestore(it))}>
                  Restore
                </button>
                <button
                  className="btn small danger"
                  disabled={busy}
                  onClick={() =>
                    run(async () => {
                      if (!(await askUser(`${it.name} is deleted for good. This can't be undone.`, `Delete ${it.name} for good?`, "Delete for good", "Cancel")))
                        return;
                      await api.trashDelete(it.id);
                      await p.reload();
                    })
                  }
                >
                  Delete for good
                </button>
              </div>
            ))}
          </div>
        )}
        {err && <ErrorNotice text={err} small style={{ marginTop: 8 }} />}
        <div className="row" style={{ marginTop: 12, alignItems: "center" }}>
          <span className="lbl2">Keep deleted UIs</span>
          <select
            value={p.keepDays === null ? "forever" : String(p.keepDays)}
            disabled={busy}
            onChange={(e) => setKeep(e.target.value === "forever" ? null : Number(e.target.value))}
          >
            {KEEP_OPTIONS.map(([label, d]) => (
              <option key={label} value={d === null ? "forever" : String(d)}>
                {label}
              </option>
            ))}
          </select>
          <span className="grow" />
          {p.items.length > 0 && <span className="small faint">{sizeText(total)} in all</span>}
          <button
            className="btn danger"
            disabled={busy || !p.items.length}
            onClick={() =>
              run(async () => {
                if (
                  !(await askUser(
                    `Everything in the Trash (${p.items.length} UI${p.items.length === 1 ? "" : "s"}, ${sizeText(total)}) is deleted for good. This can't be undone.`,
                    "Empty the Trash?",
                    "Empty Trash",
                    "Cancel",
                  ))
                )
                  return;
                const n = await api.trashEmpty();
                await p.reload();
                p.setMsg({ kind: "ok", text: `Emptied the Trash (${n} UI${n === 1 ? "" : "s"}).` });
              })
            }
          >
            Empty Trash
          </button>
          <button className="btn" disabled={busy} onClick={p.onClose}>
            Close
          </button>
        </div>
      </div>
    </div>,
    document.body,
  );
}
