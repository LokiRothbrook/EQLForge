import { useEffect, useState } from "react";
import { api, WindowLook, errText } from "../../api";
import { Check, ColorInput } from "../../widgets";
import { NEBULAS, TEXTURES } from "./Background";
import { SB_DEFAULT, EXPERIMENTAL_SHAPES } from "./SpellBar";
import { Closeup } from "./common";
import type { Props } from "./types";

export const WINDOW_GROUPS: [string, string, string][] = [
  ["chat", "Chat windows", "Every chat window and its tabs"],
  ["hotbars", "Hotbars", "All hotbutton bars"],
  ["player", "Player, target and group", "Player, target, target of target, group, pet and extended target windows"],
  ["inventory", "Inventory and bank", "Inventory, bank and shared bank windows"],
  ["spells", "Spells and buffs", "Spell gem bar, buff and song windows"],
];

export const GROUP_START: Record<string, [string, string]> = {
  chat: ["#16a34a", "#84cc16"],
  hotbars: ["#dc2626", "#f97316"],
  player: ["#2563eb", "#38bdf8"],
  inventory: ["#a16207", "#facc15"],
  spells: ["#7c3aed", "#ec4899"],
};

export function ExperimentalSection(p: Props) {
  const r = p.recipe;
  const setLook = (id: string, look: WindowLook | null) => {
    const windows = { ...(r.windows ?? {}) };
    if (look) windows[id] = look;
    else delete windows[id];
    p.setRecipe({ ...r, windows });
  };
  return (
    <>
      {Object.keys(r.parts).some((k) => !["scrollbars", "slots", "titles"].includes(k)) && (
        <div className="notice small">
          This UI has part colors from the old Advanced section (frames, buttons, bar frames, backgrounds or other art). They still apply.{" "}
          <button
            className="btn link small"
            onClick={() =>
              p.setRecipe({ ...r, parts: Object.fromEntries(Object.entries(r.parts).filter(([k]) => ["scrollbars", "slots", "titles"].includes(k))) })
            }
          >
            Clear them
          </button>
        </div>
      )}
      <div className="card">
        <h3>
          Spell bar shapes <span className="small muted">(still being tested)</span>
        </h3>
        {(() => {
          const sb = { ...SB_DEFAULT, ...(r.spellBar ?? {}) };
          const setShape = (shape: string) => p.setRecipe({ ...r, spellBar: { ...sb, shape } });
          const on = EXPERIMENTAL_SHAPES.some(([v]) => v === sb.shape);
          return (
            <>
              <label className="check">
                <input type="radio" checked={!on} onChange={() => on && setShape("stock")} />
                Off <span className="small muted">(use the shape from the Spell bar step)</span>
              </label>
              {EXPERIMENTAL_SHAPES.map(([v, l, d]) => (
                <label key={v} className="check">
                  <input type="radio" checked={sb.shape === v} onChange={() => setShape(v)} />
                  <span>
                    <b>{l}</b> <span className="small muted">· {d}</span>
                  </span>
                </label>
              ))}
              <p className="hint">Gems, gem colors, size and the arch's spellbook side are set in the Spell bar step.</p>
            </>
          );
        })()}
      </div>
      <div className="card">
        <h3>
          Health and mana orbs <span className="small muted">(mostly broken)</span>
        </h3>
        <Check
          label="Make the first player window layout health and mana orbs"
          checked={r.playerWindow.orb ?? false}
          onChange={(v) => p.setRecipe({ ...r, playerWindow: { ...r.playerWindow, orb: v, statsLayout: v ? true : r.playerWindow.statsLayout } })}
        />
        <p className="hint">
          Two round globes that fill from the bottom up, with your name, level and an endurance bar. It works in game but needs a lot more work to look right.
          It turns on EQL Forge layouts for the player window; your bars design stays in the other right-click layouts.
        </p>
      </div>
      <div className="notice warn">Experimental: these haven't been tried in game yet. If a window looks wrong, turn its group off here and rebuild.</div>
      <div className="notice small">
        Give groups of windows a background of their own, like a green galaxy behind chat and a red one behind your hotbars. Groups you leave off keep the
        background from Backgrounds. Borders, title bars and buttons stay the same everywhere.
      </div>
      {WINDOW_GROUPS.map(([id, label, desc]) => {
        const look = r.windows?.[id];
        const set = (o: Partial<WindowLook>) => setLook(id, { ...look!, ...o });
        return (
          <div className="card" key={id}>
            <div className="row">
              <div className="grow">
                <h3>{label}</h3>
                <div className="small muted">{desc}</div>
              </div>
              <Check
                label="Own background"
                checked={!!look}
                onChange={(v) =>
                  setLook(
                    id,
                    v
                      ? {
                          material: "nebula",
                          preset: "original",
                          texture: "leather",
                          main: GROUP_START[id][0],
                          accent: GROUP_START[id][1],
                          brightness: 1,
                          seed: 1234,
                        }
                      : null,
                  )
                }
              />
            </div>
            {look && (
              <>
                <div className="row" style={{ marginTop: 10 }}>
                  {[
                    ["nebula", "Galaxy"],
                    ["fantasy", "Fantasy texture"],
                    ["plain", "Plain"],
                  ].map(([v, l]) => (
                    <label key={v} className="check">
                      <input type="radio" checked={look.material === v} onChange={() => set({ material: v, seed: v === "fantasy" ? 7 : look.seed })} />
                      {l}
                    </label>
                  ))}
                </div>
                <div className="row" style={{ marginTop: 8 }}>
                  {look.material === "nebula" && (
                    <select value={look.preset} onChange={(e) => set({ preset: e.target.value })}>
                      {NEBULAS.map(([v, l]) => (
                        <option key={v} value={v}>
                          {l}
                        </option>
                      ))}
                    </select>
                  )}
                  {look.material === "fantasy" && (
                    <select value={look.texture} onChange={(e) => set({ texture: e.target.value })}>
                      {TEXTURES.map(([v, l]) => (
                        <option key={v} value={v}>
                          {l}
                        </option>
                      ))}
                    </select>
                  )}
                  <ColorInput label="Main" value={look.main} onChange={(v) => set({ main: v })} />
                  {look.material !== "plain" && <ColorInput label="Accent" value={look.accent} onChange={(v) => set({ accent: v })} />}
                  <label className="small">
                    Brightness{" "}
                    <input
                      type="range"
                      min={0.5}
                      max={1.5}
                      step={0.05}
                      value={look.brightness}
                      onChange={(e) => set({ brightness: parseFloat(e.target.value) })}
                    />
                  </label>
                  {look.material !== "plain" && (
                    <button className="btn small" onClick={() => set({ seed: Math.floor(Math.random() * 999999) + 1 })}>
                      New pattern
                    </button>
                  )}
                </div>
                {look.material === "fantasy" && ["bark", "hide", "fur"].includes(look.texture) && (
                  <p className="hint">This texture keeps its natural surface; its details follow these colors, toned to suit it.</p>
                )}
              </>
            )}
          </div>
        );
      })}
      <Closeup game={p.game} recipe={r} kind="windows" title="Window backgrounds close-up" />
    </>
  );
}

// ------------------------------------------------------------------ step 4
/** Forget the old saved sizes of the player, target and pet windows. */
export function WindowSizes(p: { game: string; skin: string }) {
  const [files, setFiles] = useState<{ label: string; file: string }[]>([]);
  const [picked, setPicked] = useState<string[]>([]);
  const [msg, setMsg] = useState<{ kind: string; text: string } | null>(null);
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    api
      .uiFiles(p.game)
      .then((f) => {
        setFiles(f);
        setPicked(f.map((x) => x.file));
      })
      .catch(() => setFiles([]));
  }, [p.game]);
  const run = async () => {
    setBusy(true);
    setMsg(null);
    try {
      if (await api.gameRunning()) {
        setMsg({ kind: "bad", text: "Close EverQuest Legends first: the game rewrites these settings when it exits, which would undo the reset." });
        return;
      }
      const n = await api.resetWindowLayouts(p.game, p.skin, picked);
      setMsg({
        kind: "ok",
        text: n ? `Done for ${n} character file${n === 1 ? "" : "s"}. Your settings were backed up first (Settings & Backups).` : "Nothing needed changing.",
      });
    } catch (e) {
      setMsg({ kind: "bad", text: errText(e) });
    } finally {
      setBusy(false);
    }
  };
  if (!files.length) return null;
  return (
    <div className="card">
      <h3>Reset window sizes</h3>
      <p className="small muted">
        The game remembers the size of each resizable window, and that saved size wins over the one in your UI. Resetting forgets the saved sizes of the player,
        target, pet, buff and song windows (window positions are kept) and picks your design as their layout for <b>{p.skin}</b>, so they open the way you set
        them up. Do this with the game closed.
      </p>
      <div className="statpick">
        {files.map((f) => (
          <Check
            key={f.file}
            label={f.label}
            checked={picked.includes(f.file)}
            onChange={(v) => setPicked(v ? [...picked, f.file] : picked.filter((x) => x !== f.file))}
          />
        ))}
      </div>
      <div className="row" style={{ marginTop: 8 }}>
        <button className="btn" disabled={busy || !picked.length} onClick={run}>
          {busy ? "Resetting…" : "Reset window sizes"}
        </button>
      </div>
      {msg && <div className={`notice small ${msg.kind}`}>{msg.text}</div>}
    </div>
  );
}
