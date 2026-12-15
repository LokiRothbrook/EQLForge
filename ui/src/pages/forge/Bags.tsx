import { useEffect, useState } from "react";
import { webPlatform } from "../../platform";
import { api, Recipe } from "../../api";
import { Check } from "../../widgets";
import type { Props } from "./types";

export const BAG_DEFAULT_COLORS = [
  "#a855ff",
  "#ff46d6",
  "#28c8ff",
  "#34e8b2",
  "#ffb830",
  "#ff2e6e",
  "#466eff",
  "#a0ff3c",
  "#ff8030",
  "#ce96ff",
  "#28e6e6",
  "#ff78aa",
];

/// Heraldic tinctures, as in the fantasy themes: gules, azure, vert, or, purpure, argent,
/// tenne, celeste, murrey, brunatre, eau, rose.
export const BAG_CLASSIC_COLORS = [
  "#c42228",
  "#285ac8",
  "#2e9642",
  "#dcb034",
  "#8238a4",
  "#c4cad4",
  "#d27422",
  "#70ace2",
  "#962860",
  "#80562c",
  "#22968c",
  "#e27896",
];

export function BagsSection(p: Props) {
  const web = webPlatform();
  const r = p.recipe;
  const tabs = r.bags.mode === "views" || r.bags.mode === "legacy";
  // older recipes had one choice for the inventory and the bank
  const b = { ...r.bags, bankColors: r.bags.bankColors ?? [], bankMode: r.bags.bankMode || (tabs ? "views" : "classic") };
  const bankViews = b.bankMode === "views";
  const plain = b.slotStyle === "plain";
  const set = (patch: Partial<Recipe["bags"]>) => p.setRecipe({ ...r, bags: { ...b, ...patch } });
  const color = (key: "inventory" | "bank", i: number) => (key === "bank" ? b.bankColors[i] : b.colors[i]) ?? BAG_DEFAULT_COLORS[i % BAG_DEFAULT_COLORS.length];
  const setColor = (key: "inventory" | "bank", i: number, v: string) => {
    const n = key === "bank" ? 16 : 12;
    const c = [...Array(n)].map((_, k) => color(key, k));
    c[i] = v;
    set(key === "bank" ? { bankColors: c } : { colors: c });
  };
  const sizes = (list: number[], key: "inventory" | "bank", title: string) => (
    <div className="field">
      <label>{title}</label>
      <div className="bagrow">
        {list.map((n, i) => (
          <div className="bagcell" key={i}>
            <input
              type="number"
              min={0}
              max={50}
              value={n}
              onChange={(e) => {
                const v = Math.max(0, Math.min(50, parseInt(e.target.value || "0")));
                const nl = [...list];
                nl[i] = v;
                set({ [key]: nl } as Partial<Recipe["bags"]>);
              }}
            />
            {!plain && (
              <label className="bagcolor" title={`Color for ${key === "bank" ? "bank " : ""}bag ${i + 1} (click to change)`}>
                <span className="swatch" style={{ background: color(key, i) }} />
                <span className="pen">✎</span>
                <input type="color" value={color(key, i)} onChange={(e) => setColor(key, i, e.target.value)} />
              </label>
            )}
            <span className="faint small">{i + 1}</span>
          </div>
        ))}
      </div>
    </div>
  );
  return (
    <>
      <div className="card">
        <h3>Inventory window</h3>
        <label className="check">
          <input type="radio" checked={b.mode === "views"} onChange={() => set({ mode: "views" })} />
          <span>
            <b>Forge inventory</b> <span className="small muted">(redesigned inventory window with Bags and Bank tabs)</span>
          </span>
        </label>
        <label className="check">
          <input type="radio" checked={b.mode === "legacy"} onChange={() => set({ mode: "legacy" })} />
          <span>
            <b>Game's own with Bags and Bank tabs</b> <span className="small muted">(slightly wider to fit the tabs)</span>
          </span>
        </label>
        <label className="check">
          <input type="radio" checked={b.mode === "classic"} onChange={() => set({ mode: "classic" })} />
          <span>
            <b>Game's own inventory window</b>
          </span>
        </label>
        <h3 style={{ marginTop: 14 }}>Bank window</h3>
        <label className="check">
          <input type="radio" checked={bankViews} onChange={() => set({ bankMode: "views" })} />
          <span>
            <b>Forge bank</b> <span className="small muted">(every bank bag on one screen{plain ? "" : ", color-coded"})</span>
          </span>
        </label>
        <label className="check">
          <input type="radio" checked={!bankViews} onChange={() => set({ bankMode: "classic" })} />
          <span>
            <b>Game's own bank window</b>
          </span>
        </label>
      </div>
      {(tabs || bankViews) && (
        <>
          <div className="card">
            <h3>{plain ? "Bag sizes" : "Bag sizes and colors"}</h3>
            <div className="row" style={{ gap: 8, marginBottom: 8, flexWrap: "wrap" }}>
              <span className="small muted">Bag colors:</span>
              <button
                className={`btn small${!plain && !b.colors.length ? " primary" : ""}`}
                title="Bright neon colors (the default)"
                onClick={() => set({ colors: [], bankColors: [], slotStyle: plain ? "fill" : b.slotStyle })}
              >
                Neon
              </button>
              <button
                className={`btn small${!plain && b.colors.join() === BAG_CLASSIC_COLORS.join() ? " primary" : ""}`}
                title="Heraldic colors, like the fantasy themes"
                onClick={() =>
                  set({
                    colors: [...BAG_CLASSIC_COLORS],
                    bankColors: [...Array(16)].map((_, i) => BAG_CLASSIC_COLORS[i % 12]),
                    slotStyle: plain ? "fill" : b.slotStyle,
                  })
                }
              >
                Classic
              </button>
              <button
                className={`btn small${plain ? " primary" : ""}`}
                title="No colors: the game's own boxes and frames"
                onClick={() => set({ slotStyle: "plain" })}
              >
                No colors
              </button>
            </div>
            <p className="small muted">
              How many slots each bag has (0 = no bag; the largest bags hold 50).
              {plain
                ? " Bags aren't color-coded: every slot and bag frame uses the game's own boxes."
                : " Click the colored bar under a bag to change its color."}
            </p>
            {sizes(b.inventory, "inventory", "Inventory bags")}
            {sizes(b.bank, "bank", "Bank bags")}
            <div className="row" style={{ marginTop: 6 }}>
              {web ? (
                <web.Inventory onPick={(inv, bank) => set({ inventory: inv, bank })} />
              ) : (
                <OutputFileReader game={p.game} onPick={(inv, bank) => set({ inventory: inv, bank })} />
              )}
            </div>
            <div className="field" style={{ marginTop: 10 }}>
              <label>Item slots show their bag's color</label>
              <label className="check">
                <input type="radio" checked={(b.slotStyle ?? "fill") === "fill"} onChange={() => set({ slotStyle: "fill" })} />
                Filled (tinted inside, colored border)
              </label>
              <label className="check">
                <input type="radio" checked={b.slotStyle === "border"} onChange={() => set({ slotStyle: "border" })} />
                Border only (plain dark inside)
              </label>
              <label className="check">
                <input type="radio" checked={plain} onChange={() => set({ slotStyle: "plain" })} />
                No colors (the game's own boxes)
              </label>
            </div>
          </div>
          {tabs && (
            <div className="card">
              <h3>Bank preview</h3>
              <Check
                label="Add a Bank tab to the inventory window (view only, with tooltips)"
                checked={b.bankPreview}
                onChange={(v) => set({ bankPreview: v })}
              />
              <p className="hint">You can see your bank items and their tooltips anywhere; moving items still needs a banker.</p>
            </div>
          )}
        </>
      )}
    </>
  );
}

export function OutputFileReader({ game, onPick }: { game: string | null; onPick: (inv: number[], bank: number[]) => void }) {
  const [files, setFiles] = useState<import("../../api").OutputFile[] | null>(null);
  const [used, setUsed] = useState<string | null>(null);
  const look = () =>
    game &&
    api
      .findOutputfiles(game)
      .then(setFiles)
      .catch(() => setFiles([]));
  useEffect(() => {
    look();
  }, [game]); // eslint-disable-line react-hooks/exhaustive-deps
  return (
    <div className="notice small" style={{ marginTop: 12 }}>
      <div className="row">
        <span className="grow">
          Let EQL Forge read your bag sizes: in game, type <code>/outputfile inventory</code>, then pick your character here.
        </span>
        <button className="btn small" onClick={look}>
          Look again
        </button>
      </div>
      {files && files.length === 0 && <div style={{ marginTop: 6 }}>No inventory files found yet.</div>}
      {files && files.length > 0 && (
        <div className="list" style={{ marginTop: 8 }}>
          {files.map((f) => (
            <div className="item" key={f.file}>
              <div className="grow">
                <div>{f.character}</div>
                <div className="faint small">
                  Saved {f.modified} · bags {f.inventory.filter((n) => n > 0).length} · bank bags {f.bank.filter((n) => n > 0).length}
                </div>
              </div>
              <button
                className="btn small"
                onClick={() => {
                  onPick(f.inventory, f.bank);
                  setUsed(f.file);
                }}
              >
                {used === f.file ? "Used ✓" : "Use these sizes"}
              </button>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
