import { useEffect, useState } from "react";
import { open, save } from "@tauri-apps/plugin-dialog";
import { listen } from "@tauri-apps/api/event";
import { api, InstallInfo, Recipe, SharedFile, ThemePack, UiSummary, errText } from "../api";
import { Check } from "../widgets";
import { listText, skippedText } from "../buildNotes";

/** "Name", "Name2", "Name3"... whichever isn't taken. */
export function uniqueName(base: string, taken: string[]): string {
  const clean = base.replace(/[^A-Za-z0-9_]/g, "") || "MyUI";
  const low = taken.map((t) => t.toLowerCase());
  if (!low.includes(clean.toLowerCase())) return clean;
  const stem = clean.replace(/\d+$/, "");
  for (let i = 2; ; i++) if (!low.includes(`${stem}${i}`.toLowerCase())) return `${stem}${i}`;
}

interface Props {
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

type Msg = { kind: string; text: string } | null;

export default function Overview(p: Props) {
  const [msg, setMsg] = useState<Msg>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [building, setBuilding] = useState<{ id: string; fraction: number; message: string } | null>(null);
  const [incoming, setIncoming] = useState<SharedFile | null>(null);
  const [deleting, setDeleting] = useState<UiSummary | null>(null);
  const [themes, setThemes] = useState(false);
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
  const outdatedNames = p.uis.filter((u) => outdated.includes(u.id)).map((u) => u.name);
  const names = p.uis.map((u) => u.name);
  const forgedOnly = (p.install?.forged ?? []).filter((s) => !names.some((n) => n.toLowerCase() === s.toLowerCase()));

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
      setIncoming(await api.readShare(path));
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
  const addRecipe = async (r: Recipe, built: boolean, what: string) => {
    try {
      const name = uniqueName(r.name, names);
      await api.saveUi(p.game, null, { ...r, name }, built);
      await p.reloadUis();
      setMsg({
        kind: "ok",
        text: name === r.name ? `Added ${name} to My UIs.` : `Added ${what} to My UIs as ${name} (you already had a UI called ${r.name}).`,
      });
    } catch (e) {
      setMsg({ kind: "bad", text: errText(e) });
    }
  };
  const addIncoming = async () => {
    if (!incoming) return;
    await addRecipe(incoming.recipe, false, incoming.recipe.name);
    setIncoming(null);
  };
  const addForged = async (skin: string) => {
    if (!p.game) return;
    try {
      const r = await api.loadForgedRecipe(p.game, skin);
      // it's the one in the game folder, so it counts as built
      await addRecipe({ ...r, name: skin }, true, skin);
    } catch (e) {
      setMsg({ kind: "bad", text: errText(e) });
    }
  };

  /** Build one UI into the game folder; returns the parts it skipped. */
  const buildOne = async (game: string, u: UiSummary) => {
    setBuilding({ id: u.id, fraction: 0, message: "Starting" });
    const problems = await api.validateRecipe(u.recipe);
    if (problems.length) throw problems.join(" ");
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
  // every UI that has been built before (ones never built stay drafts)
  const builtUis = p.uis.filter((u) => u.builtAt);
  /** Rebuild several UIs one after another; one that fails doesn't stop the rest. */
  const rebuildAll = async (list: UiSummary[]) => {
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
    const parts = [`Rebuilt ${done} of ${list.length} UI${list.length === 1 ? "" : "s"}.`];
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
      const name = uniqueName(`${u.name}Copy`, names);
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
          disabled={!!building || !!busy || !p.game || !builtUis.length}
          onClick={() => rebuildAll(builtUis)}
          title="Rebuild every UI you've built, one after another, from the game's current files"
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
            <button
              className="btn small primary"
              disabled={!!building || !!busy || !p.game}
              onClick={() => rebuildAll(p.uis.filter((u) => outdated.includes(u.id)))}
            >
              {outdatedNames.length === 1 ? `Rebuild ${outdatedNames[0]}` : `Rebuild all ${outdatedNames.length}`}
            </button>
          </div>
        </div>
      )}
      {msg && <div className={`notice ${msg.kind}`}>{msg.text}</div>}
      {busy && <div className="notice small">{busy}</div>}

      {p.uis.length === 0 ? (
        <div className="card empty">
          <h3>No UIs yet</h3>
          <p className="muted">
            Click <b>Create new UI</b> to make your first one, or import one a friend shared below.
          </p>
        </div>
      ) : (
        <div className="uigrid">
          {p.uis.map((u) => {
            const inGame = p.install?.forged.some((s) => s.toLowerCase() === u.name.toLowerCase());
            const b = building?.id === u.id ? building : null;
            return (
              <div className="uicard" key={u.id}>
                <div className="thumb">{u.preview ? <img src={u.preview} alt="" /> : <div className="ph">Preview after the next save</div>}</div>
                <div className="body">
                  <div className="row" style={{ gap: 6 }}>
                    <h3 className="grow ellipsis" title={u.name}>
                      {u.name}
                    </h3>
                  </div>
                  <div className="small">
                    {!u.builtAt ? (
                      <span className="warnc">● Not built yet</span>
                    ) : u.needsBuild ? (
                      <span className="warnc">● Saved changes not built yet</span>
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
              Nothing is written to the game until you build it.
            </p>
            {incoming.preview && (
              <img src={incoming.preview} alt="Preview" style={{ maxWidth: 260, borderRadius: 6, border: "1px solid var(--line)", margin: "8px 0" }} />
            )}
            <div className="row">
              <button className="btn primary" onClick={addIncoming}>
                Add to My UIs
              </button>
              <button className="btn" onClick={() => setIncoming(null)}>
                Cancel
              </button>
            </div>
          </div>
        )}
      </div>

      {forgedOnly.length > 0 && (
        <div className="card">
          <h3>Found in your game folder</h3>
          <p className="small muted">
            UIs built with EQL Forge that aren't in My UIs yet (for example from another computer or an older version). Each keeps its settings inside its
            folder.
          </p>
          <div className="list">
            {forgedOnly.map((s) => (
              <div className="item" key={s}>
                <span className="grow">{s}</span>
                <button className="btn small" onClick={() => addForged(s)}>
                  Add to My UIs
                </button>
              </div>
            ))}
          </div>
        </div>
      )}

      {deleting && (
        <DeleteDialog
          ui={deleting}
          game={p.game}
          inGame={!!p.install?.forged.some((s) => s.toLowerCase() === deleting.name.toLowerCase())}
          onCancel={() => setDeleting(null)}
          onDelete={async (removeSkin) => {
            const u = deleting;
            setDeleting(null);
            try {
              const moved = await api.deleteUi(u.id, p.game, removeSkin);
              p.onDeleted(u.id);
              await p.reloadUis();
              await p.refreshInstall();
              setMsg({ kind: "ok", text: `Deleted ${u.name}.${moved ? ` Its built folder was moved to ${moved}.` : ""}` });
            } catch (e) {
              setMsg({ kind: "bad", text: errText(e) });
            }
          }}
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
  return (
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
    </div>
  );
}

const BUILT_IN = ["default_modern", "default_light", "default"];

function DeleteDialog(p: { ui: UiSummary; game: string | null; inGame: boolean; onCancel: () => void; onDelete: (removeSkin: boolean) => void }) {
  const [removeSkin, setRemoveSkin] = useState(false);
  const [users, setUsers] = useState<{ label: string; file: string }[]>([]);
  const [skins, setSkins] = useState<string[]>([]);
  const [to, setTo] = useState("default_modern");
  const [err, setErr] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    if (!p.game || !p.inGame) return;
    api
      .skinUsers(p.game, p.ui.name)
      .then(setUsers)
      .catch(() => setUsers([]));
    api
      .gameSkins(p.game)
      .then((all) => {
        const others = all.filter((s) => s.toLowerCase() !== p.ui.name.toLowerCase());
        const builtIn = others
          .filter((s) => BUILT_IN.includes(s.toLowerCase()))
          .sort((a, b) => BUILT_IN.indexOf(a.toLowerCase()) - BUILT_IN.indexOf(b.toLowerCase()));
        const list = [...builtIn, ...others.filter((s) => !BUILT_IN.includes(s.toLowerCase()))];
        setSkins(list);
        if (list.length && !list.includes("default_modern")) setTo(list[0]);
      })
      .catch(() => setSkins([]));
  }, [p.game, p.inGame, p.ui.name]);
  const inUse = removeSkin && users.length > 0;
  const go = async () => {
    setErr(null);
    if (inUse && p.game) {
      setBusy(true);
      try {
        if (await api.gameRunning()) {
          setErr(
            `EverQuest Legends is running. Close the game first: it saves its settings when it exits, which would switch your characters back to ${p.ui.name}.`,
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
    p.onDelete(removeSkin);
  };
  return (
    <div className="modal-back" onClick={busy ? undefined : p.onCancel}>
      <div className="modal card" onClick={(e) => e.stopPropagation()}>
        <h3>Delete {p.ui.name}?</h3>
        <p className="small">It's removed from My UIs. This can't be undone, so share or zip it first if you might want it back.</p>
        {p.inGame ? (
          <>
            <Check label="Also take the built UI out of the game folder" checked={removeSkin} onChange={setRemoveSkin} />
            <p className="small muted">
              {removeSkin
                ? "The folder is moved to EQL Forge's removed-uis folder, not erased, so it can be put back by hand."
                : `The built ${p.ui.name} stays in the game folder and still works in game. It will show under "Found in your game folder".`}
            </p>
            {users.length > 0 && (
              <div className="notice warn small" style={{ marginTop: 8 }}>
                <b>{p.ui.name} is in use</b> by {users.map((u) => u.label).join(", ")}.
                {removeSkin ? (
                  <>
                    {" "}
                    Pick the UI {users.length === 1 ? "that character" : "those characters"} should use instead. The game must be closed.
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
                  </>
                ) : (
                  " It keeps working because the built UI stays in the game folder."
                )}
              </div>
            )}
          </>
        ) : null}
        {err && (
          <div className="notice bad small" style={{ marginTop: 8 }}>
            {err}
          </div>
        )}
        <div className="row" style={{ marginTop: 12 }}>
          <button className="btn danger" disabled={busy || (inUse && !skins.length)} onClick={go}>
            {inUse ? `Switch to ${to} and delete` : "Delete"}
          </button>
          <button className="btn" disabled={busy} onClick={p.onCancel}>
            Cancel
          </button>
        </div>
      </div>
    </div>
  );
}
