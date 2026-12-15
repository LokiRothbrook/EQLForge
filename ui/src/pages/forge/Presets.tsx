import { useState } from "react";
import { api, errText } from "../../api";
import { askUser } from "../../widgets";
import { pickColors } from "./LookStep";
import type { Props } from "./types";

export function SavePreset(p: Props) {
  const r = p.recipe;
  const [name, setName] = useState("");
  const [msg, setMsg] = useState<{ kind: string; text: string } | null>(null);
  const mine = p.myPresets ?? [];
  const save = async () => {
    try {
      const pr = await api.saveMyPreset(name, r.palette.main, r.palette.accent, r.palette.lightBackground);
      p.setRecipe({ ...r, palette: { ...r.palette, preset: pr.id } });
      p.reloadMyPresets?.();
      setMsg({ kind: "ok", text: `Saved "${pr.name}". It's in My colors, here and in step 2.` });
      setName("");
    } catch (e) {
      setMsg({ kind: "bad", text: errText(e) });
    }
  };
  const remove = async (id: string, nm: string) => {
    if (!(await askUser(`Delete your color preset "${nm}"? UIs already built with it keep their colors.`, "Delete preset", "Delete"))) return;
    await api.deleteMyPreset(id).catch(() => {});
    p.reloadMyPresets?.();
  };
  return (
    <div className="card">
      <h3>My colors</h3>
      <div className="row">
        <input type="text" placeholder="Name, e.g. Raid night teal" value={name} onChange={(e) => setName(e.target.value)} className="grow" />
        <button className="btn primary" disabled={!name.trim()} onClick={save}>
          Save these colors
        </button>
      </div>
      {mine.some((x) => x.name.toLowerCase() === name.trim().toLowerCase()) && (
        <div className="small faint" style={{ marginTop: 4 }}>
          A preset with this name exists; saving replaces it.
        </div>
      )}
      {msg && <div className={`notice small ${msg.kind}`}>{msg.text}</div>}
      {mine.length > 0 ? (
        <div className="presets" style={{ marginTop: 10 }}>
          {mine.map((pr) => (
            <div
              key={pr.id}
              className={`preset ${r.palette.preset === pr.id ? "active" : ""}`}
              style={{ position: "relative" }}
              onClick={() => pickColors(p, { preset: pr.id, main: pr.main, accent: pr.accent, lightBackground: pr.lightBackground })}
            >
              <div className="bar" style={{ background: `linear-gradient(90deg, ${pr.main} 0 60%, ${pr.accent} 60%)` }} />
              <div className="row">
                <span className="nm grow ellipsis">{pr.name}</span>
                <button
                  className="btn link small"
                  title="Delete this preset"
                  onClick={(e) => {
                    e.stopPropagation();
                    remove(pr.id, pr.name);
                  }}
                >
                  ✕
                </button>
              </div>
            </div>
          ))}
        </div>
      ) : (
        <p className="small faint" style={{ marginTop: 8 }}>
          Colors you save show up here and in step 2, ready for your next UI.
        </p>
      )}
    </div>
  );
}
