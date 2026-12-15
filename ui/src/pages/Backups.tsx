import { useEffect, useMemo, useState } from "react";
import { askUser } from "../widgets";
import { api, IniEntry, Snapshot, errText } from "../api";
import About from "./About";

interface Props {
  version: string;
  game: string | null;
  goForge: () => void;
}

function size(n: number) {
  return n > 1e6 ? `${(n / 1e6).toFixed(1)} MB` : `${Math.max(1, Math.round(n / 1e3))} KB`;
}

/** Friendly names for the game's config files. */
function describe(rel: string): string {
  const low = rel.toLowerCase();
  if (low === "eqclient.ini") return "Game options (graphics, sound, interface)";
  if (low === "defaults.ini") return "Default options";
  if (low.startsWith("ui_")) {
    const core = rel.slice(3, -4);
    const [name, ...server] = core.split("_");
    return `Window positions and UI for ${name} (${server.join("_")})`;
  }
  if (low.startsWith("userdata/")) return "Address book, ignore list, chat";
  if (low.startsWith("launchpad")) return "Launcher settings";
  if (low.startsWith("eqls")) return "Legends settings";
  if (low === "_characters.ini") return "Character list";
  if (/^[a-z]+_[a-z0-9]+\.ini$/i.test(rel)) {
    const [name, ...server] = rel.slice(0, -4).split("_");
    return `Hotkeys, socials and options for ${name} (${server.join("_")})`;
  }
  return "";
}

export default function Backups({ version, game, goForge }: Props) {
  const [snaps, setSnaps] = useState<Snapshot[]>([]);
  const [sel, setSel] = useState<Snapshot | null>(null);
  const [label, setLabel] = useState("");
  const [msg, setMsg] = useState<{ kind: string; text: string } | null>(null);
  const [view, setView] = useState<"backups" | "edit" | "about">("backups");
  const [keep, setKeep] = useState<number | null>(null);

  useEffect(() => {
    api
      .backupLimit()
      .then(setKeep)
      .catch(() => setKeep(30));
  }, []);

  const reload = async () => {
    if (!game) return;
    try {
      const s = await api.listSnapshots(game);
      setSnaps(s);
      setSel((cur) => (cur ? (s.find((x) => x.id === cur.id) ?? null) : null));
    } catch (e) {
      setMsg({ kind: "bad", text: errText(e) });
    }
  };

  useEffect(() => {
    reload();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [game]);

  const tabs = (
    <>
      <button className={`tab ${view === "backups" ? "active" : ""}`} onClick={() => setView("backups")}>
        Backups
      </button>
      <button className={`tab ${view === "edit" ? "active" : ""}`} onClick={() => setView("edit")}>
        Change settings
      </button>
      <button className={`tab ${view === "about" ? "active" : ""}`} onClick={() => setView("about")}>
        About
      </button>
    </>
  );

  if (view === "about") {
    return (
      <div className="backups about-page">
        <div>
          <div className="row">
            <h2 className="grow">Settings &amp; Backups</h2>
            {tabs}
          </div>
          <About version={version} />
        </div>
      </div>
    );
  }

  if (!game) {
    return (
      <div className="welcome card">
        <h2>Settings &amp; Backups</h2>
        <p className="lead">Choose your game folder first: click the game folder at the top right.</p>
        <div className="row">
          <button className="btn primary" onClick={goForge}>
            Choose game folder
          </button>
          <button className="btn" onClick={() => setView("about")}>
            About EQL Forge
          </button>
        </div>
      </div>
    );
  }

  const create = async () => {
    try {
      const s = await api.createSnapshot(game, label.trim() || "Manual backup");
      setLabel("");
      setMsg({ kind: "ok", text: `Backed up ${s.files.length} files.` });
      await reload();
      setSel(s);
    } catch (e) {
      setMsg({ kind: "bad", text: errText(e) });
    }
  };

  const restore = async (s: Snapshot, only?: string[]) => {
    const what = only ? `${only[0]}` : `all ${s.files.length} files`;
    const ok = await askUser(
      `Restore ${what} from "${s.label}" (${s.created})?\n\nYour current settings are backed up first, so you can undo this.`,
      "Restore backup",
      "Restore",
      "Cancel",
    );
    if (!ok) return;
    try {
      const n = await api.restoreSnapshot(game, s.id, only);
      setMsg({ kind: "ok", text: `Restored ${n} file${n === 1 ? "" : "s"}. A backup of how things were just before is at the top of the list.` });
      await reload();
    } catch (e) {
      setMsg({ kind: "bad", text: errText(e) });
    }
  };

  const changeKeep = async (n: number) => {
    const autos = snaps.filter((s) => s.automatic).length;
    const goes = n > 0 ? Math.max(0, autos - n) : 0;
    if (goes > 0) {
      const ok = await askUser(
        `Keep only the ${n} newest automatic backups?\n\nThis deletes the ${goes} older automatic backup${goes === 1 ? "" : "s"} now. Backups you made yourself are kept.`,
        "Fewer backups",
        "Delete older backups",
        "Cancel",
      );
      if (!ok) return;
    }
    try {
      const removed = await api.setBackupLimit(game, n);
      setKeep(n);
      if (removed > 0) setMsg({ kind: "ok", text: `Removed ${removed} older automatic backup${removed === 1 ? "" : "s"}.` });
      await reload();
    } catch (e) {
      setMsg({ kind: "bad", text: errText(e) });
    }
  };

  const remove = async (s: Snapshot) => {
    const ok = await askUser(`Delete the backup "${s.label}" (${s.created})? This can't be undone.`, "Delete backup", "Delete", "Keep it");
    if (!ok) return;
    await api.deleteSnapshot(game, s.id).catch((e) => setMsg({ kind: "bad", text: errText(e) }));
    if (sel?.id === s.id) setSel(null);
    reload();
  };

  return (
    <div className="backups">
      <div>
        <div className="row">
          <h2 className="grow">Settings &amp; Backups</h2>
          {tabs}
        </div>
        <p className="lead">
          A backup is a copy of all the game's settings files: options, window positions, hotkeys and chat setup. EQL Forge makes one automatically before it
          changes anything.
        </p>
        <p className="small muted">
          Restoring and changing settings need the game closed: it rewrites its settings files when it exits. EQL Forge checks when you press the button.
        </p>
        {msg && <div className={`notice ${msg.kind}`}>{msg.text}</div>}

        {view === "backups" ? (
          <>
            <div className="card">
              <h3>Make a backup now</h3>
              <div className="row">
                <input
                  type="text"
                  placeholder="Name (optional), e.g. Before raid night"
                  value={label}
                  onChange={(e) => setLabel(e.target.value)}
                  className="grow"
                />
                <button className="btn primary" onClick={create}>
                  Back up
                </button>
              </div>
            </div>
            <div className="list">
              {snaps.length === 0 && <div className="item muted">No backups yet.</div>}
              {snaps.map((s) => (
                <div key={s.id} className={`item ${sel?.id === s.id ? "sel" : ""}`} onClick={() => setSel(s)} style={{ cursor: "pointer" }}>
                  <div className="grow">
                    <div className="ellipsis">{s.label}</div>
                    <div className="small faint">
                      {s.created} · {s.files.length} files · {size(s.bytes)}
                    </div>
                  </div>
                  <button
                    className="btn small danger hover-only"
                    title="Delete this backup"
                    onClick={(e) => {
                      e.stopPropagation();
                      remove(s);
                    }}
                  >
                    Delete
                  </button>
                  {s.automatic ? (
                    <span className="badge">auto</span>
                  ) : (
                    <span className="badge" style={{ color: "var(--gold)" }}>
                      saved
                    </span>
                  )}
                </div>
              ))}
            </div>
            <div className="row" style={{ marginTop: 10, gap: 8 }}>
              <span className="small">Automatic backups to keep:</span>
              <select value={keep ?? 30} disabled={keep === null} onChange={(e) => changeKeep(parseInt(e.target.value))}>
                {[5, 10, 20, 30, 50, 100].map((n) => (
                  <option key={n} value={n}>
                    {n} newest
                  </option>
                ))}
                <option value={0}>All of them</option>
              </select>
            </div>
            <p className="hint" style={{ marginTop: 6 }}>
              EQL Forge makes an automatic backup before every build, settings change and restore; older ones are removed past this number. Backups you make
              yourself are never removed.
            </p>
          </>
        ) : (
          <SettingsEditor
            game={game}
            onSaved={(t) => {
              setMsg({ kind: "ok", text: t });
              reload();
            }}
          />
        )}
      </div>

      <div>
        {view === "backups" && sel ? (
          <div className="card">
            <div className="row">
              <div className="grow">
                <h3>{sel.label}</h3>
                <div className="small faint">{sel.created}</div>
              </div>
              <button className="btn primary" onClick={() => restore(sel)}>
                Restore all
              </button>
              <button className="btn danger" onClick={() => remove(sel)}>
                Delete
              </button>
            </div>
            <div className="list" style={{ marginTop: 12, maxHeight: 520, overflow: "auto" }}>
              {sel.files.map((f) => (
                <div className="item" key={f}>
                  <div className="grow">
                    <div className="mono small ellipsis">{f}</div>
                    <div className="small faint">{describe(f)}</div>
                  </div>
                  <button className="btn small" onClick={() => restore(sel, [f])}>
                    Restore this file
                  </button>
                </div>
              ))}
            </div>
          </div>
        ) : view === "backups" ? (
          <div className="card muted">Pick a backup to see what's in it and restore it.</div>
        ) : null}
      </div>
    </div>
  );
}

function SettingsEditor({ game, onSaved }: { game: string; onSaved: (t: string) => void }) {
  const [files, setFiles] = useState<string[]>([]);
  const [file, setFile] = useState<string>("");
  const [entries, setEntries] = useState<IniEntry[]>([]);
  const [edits, setEdits] = useState<Record<string, string>>({});
  const [filter, setFilter] = useState("");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    api.configFiles(game).then((f) => {
      const ini = f.filter((x) => x.toLowerCase().endsWith(".ini"));
      setFiles(ini);
      setFile((cur) => cur || ini.find((x) => x.toLowerCase() === "eqclient.ini") || ini[0] || "");
    });
  }, [game]);

  const load = async (f: string) => {
    setEdits({});
    setError(null);
    try {
      setEntries(await api.readIni(game, f));
    } catch (e) {
      setError(errText(e));
    }
  };

  useEffect(() => {
    if (file) load(file);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [file]);

  const k = (e: IniEntry) => `${e.section}\u0000${e.key}`;
  const shown = useMemo(() => {
    const q = filter.trim().toLowerCase();
    return entries.filter((e) => !q || e.key.toLowerCase().includes(q) || e.section.toLowerCase().includes(q) || e.value.toLowerCase().includes(q));
  }, [entries, filter]);
  const changed = Object.keys(edits).filter((key) => {
    const e = entries.find((x) => k(x) === key);
    return e && e.value !== edits[key];
  });

  const saveAll = async () => {
    const changes = changed.map((key) => {
      const [section, kk] = key.split("\u0000");
      return { section, key: kk, value: edits[key] };
    });
    try {
      await api.editIni(game, file, changes);
      onSaved(`Saved ${changes.length} change${changes.length === 1 ? "" : "s"} to ${file}. The previous version is in your backups.`);
      load(file);
    } catch (e) {
      setError(errText(e));
    }
  };

  return (
    <div className="card">
      <div className="row">
        <select value={file} onChange={(e) => setFile(e.target.value)} className="grow">
          {files.map((f) => (
            <option key={f} value={f}>
              {f} {describe(f) ? `— ${describe(f)}` : ""}
            </option>
          ))}
        </select>
      </div>
      <div className="row" style={{ marginTop: 10 }}>
        <input type="text" placeholder="Search settings…" value={filter} onChange={(e) => setFilter(e.target.value)} className="grow" />
        <button className="btn primary" disabled={changed.length === 0} onClick={saveAll}>
          Save {changed.length > 0 ? `${changed.length} change${changed.length === 1 ? "" : "s"}` : ""}
        </button>
        {changed.length > 0 && (
          <button className="btn" onClick={() => setEdits({})}>
            Undo
          </button>
        )}
      </div>
      <div className="notice small">
        Change a value and press Save. EQL Forge backs up the file first, so a wrong value is one click to undo in Backups. The game only reads these files when
        it starts.
      </div>
      {error && <div className="notice bad">{error}</div>}
      <div style={{ maxHeight: 460, overflow: "auto", marginTop: 8 }}>
        <table className="ini">
          <thead>
            <tr>
              <th>Section</th>
              <th>Setting</th>
              <th style={{ width: "40%" }}>Value</th>
            </tr>
          </thead>
          <tbody>
            {shown.slice(0, 600).map((e) => {
              const key = k(e);
              const v = edits[key] ?? e.value;
              return (
                <tr key={key} className={v !== e.value ? "changed" : ""}>
                  <td className="faint small">{e.section}</td>
                  <td className="mono small">{e.key}</td>
                  <td>
                    <input type="text" value={v} onChange={(ev) => setEdits({ ...edits, [key]: ev.target.value })} />
                  </td>
                </tr>
              );
            })}
          </tbody>
        </table>
        {shown.length > 600 && <p className="hint">Showing the first 600 of {shown.length}. Search to narrow it down.</p>}
      </div>
    </div>
  );
}
