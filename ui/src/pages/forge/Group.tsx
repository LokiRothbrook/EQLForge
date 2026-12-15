import { Group } from "../../api";
import { ISSUES_URL, openLink } from "../../updates";
import { Check } from "../../widgets";
import { STAT_ROWS, SLOT_OPTS } from "./Player";
import { Closeup } from "./common";
import type { Props } from "./types";

export const GROUP_DEFAULT: Group = {
  slots: 0,
  fKeys: false,
  you: false,
  sidePanel: false,
  order: ["group", "stats", "items"],
  youStats: true,
  statsMode: "all",
  style: "stock",
  stats: null,
  sections: null,
  equipment: true,
  equipSlots: null,
  bags: true,
  bagSlots: null,
  slotSize: 26,
};

// the panel's sections, as the engine names them (features::group::SECTIONS)
export const GROUP_SECTIONS: [string, string, string][] = [
  ["Vitals", "Vitals", "Health, mana and endurance, current and max"],
  ["Combat", "Combat", "Armor class, attack, haste, velocity, avoidance, accuracy"],
  ["Regen", "Regeneration", "Health, mana and endurance regen"],
  ["Progress", "Progress", "Weight, experience, AA experience and unspent AA points"],
  ["Stats", "Stats", "Strength, stamina, agility, dexterity, wisdom, intelligence, charisma"],
  ["Resists", "Resists", "Magic, fire, cold, disease, poison, corruption"],
  ["Mods", "Modifiers", "Heal amount, spell damage, spell shield, shielding, damage shield, strikethrough, luck"],
];

// the window's sections, left to right (features::group::order)
export const GROUP_PARTS: [string, string, string][] = [
  ["group", "Group rows", "Group"],
  ["stats", "Stats", "Stats"],
  ["items", "Equipment & bags", "Items"],
];

// every way to put the three side by side, the group rows first
export const GROUP_ARRANGEMENTS: string[][] = [
  ["group", "stats", "items"],
  ["group", "items", "stats"],
  ["stats", "group", "items"],
  ["items", "group", "stats"],
  ["stats", "items", "group"],
  ["items", "stats", "group"],
];

export function groupOrder(o: string[] | undefined): string[] {
  const ids = GROUP_PARTS.map((x) => x[0]);
  const v: string[] = [];
  for (const k of [...(o ?? []), ...ids]) if (ids.includes(k) && !v.includes(k)) v.push(k);
  return v;
}

/** Checkboxes for some of the equipment or bag slots; null = all of them. */
export function SlotPicks({ ids, picked, set }: { ids: number[]; picked: number[] | null | undefined; set: (v: number[] | null) => void }) {
  const on = picked ?? ids;
  return (
    <div className="row" style={{ flexWrap: "wrap", gap: "2px 14px", marginLeft: 22 }}>
      {SLOT_OPTS.filter(([n]) => ids.includes(n)).map(([n, label]) => (
        <label key={n} className="check small">
          <input
            type="checkbox"
            checked={on.includes(n)}
            onChange={(e) => {
              const v = ids.filter((k) => (k === n ? e.target.checked : on.includes(k)));
              set(v.length === ids.length ? null : v);
            }}
          />
          {label}
        </label>
      ))}
    </div>
  );
}

export function GroupSection(p: Props) {
  const r = p.recipe;
  const g = { ...GROUP_DEFAULT, ...(r.group ?? {}) };
  const set = (o: Partial<typeof g>) => p.setRecipe({ ...r, group: { ...g, ...o } });
  const always = g.slots > 0;
  const gStats = g.stats ?? r.playerWindow.stats ?? [];
  const secs = g.sections ?? GROUP_SECTIONS.map((x) => x[0]);
  const order = groupOrder(g.order);
  const partOn = (k: string) => k === "group" || (k === "stats" ? g.youStats : g.equipment !== false || g.bags !== false);
  return (
    <>
      <div className="notice warn">
        <b>Experimental.</b> The group window options are new, and a lot of them can only be checked in real groups and raids, so not everything has been tested
        yet. If something looks or works wrong, please{" "}
        <button className="btn link small" onClick={() => openLink(ISSUES_URL)}>
          report it on GitHub
        </button>{" "}
        and say which options you had on. Turning an option off and rebuilding puts that part back the way it was.
      </div>
      <div className="card">
        <h3>Group window</h3>
        <span className="lbl2">Member rows</span>
        <label className="check">
          <input type="radio" checked={!always} onChange={() => set({ slots: 0 })} />
          Grow as members join (the game's)
        </label>
        <label className="check">
          <input type="radio" checked={always} onChange={() => set({ slots: 7 })} />
          Always show all 7 members (a full raid: you and 7)
        </label>
        <Check label="A row for yourself on top (health, mana, endurance)" checked={g.you} onChange={(v) => set({ you: v })} />
        {g.you && (
          <p className="hint" style={{ marginLeft: 22 }}>
            Your name shows on one line above your bar.
          </p>
        )}
        <Check
          label="% next to the members' health numbers"
          checked={r.playerWindow.groupPercent ?? r.playerWindow.percentLabels}
          onChange={(v) =>
            p.setRecipe({
              ...r,
              playerWindow: {
                ...r.playerWindow,
                groupPercent: v,
                targetPercent: r.playerWindow.targetPercent ?? r.playerWindow.percentLabels,
                petPercent: r.playerWindow.petPercent ?? r.playerWindow.percentLabels,
                targetLayout: r.playerWindow.targetLayout ?? r.playerWindow.statsLayout,
                petLayout: r.playerWindow.petLayout ?? r.playerWindow.statsLayout,
              },
            })
          }
        />
        {always && (
          <>
            <Check label="Show the F key that targets each one (F1 you, F2 to F8 the members)" checked={g.fKeys} onChange={(v) => set({ fKeys: v })} />
            <Check
              label="Medallions beside the rows, with the F keys on them"
              checked={g.fKeys && g.style === "medallion"}
              disabled={!g.fKeys}
              onChange={(v) => set({ style: v ? "medallion" : "stock" })}
            />
          </>
        )}
        <p className="hint">
          {always
            ? "Empty member rows stay in place, so the window keeps one size. The F keys, medallions and panel need that."
            : 'The window grows and shrinks with your group, so there\'s no room for F keys, medallions or the panel. Pick "Always show all 7" for those.'}{" "}
          The bar colors are in <b>Health &amp; mana bars</b>.
        </p>
      </div>
      {always && (
        <div className="card">
          <h3>Character panel</h3>
          <Check label="Stats, equipment and bags beside the rows, like the inventory window" checked={!!g.sidePanel} onChange={(v) => set({ sidePanel: v })} />
          {g.sidePanel && (
            <div style={{ marginLeft: 22 }}>
              <span className="small">Layout, left to right:</span>
              <div className="row" style={{ gap: 8, margin: "6px 0 10px", flexWrap: "wrap" }}>
                {GROUP_ARRANGEMENTS.map((arr) => {
                  const picked = arr.join() === order.join();
                  return (
                    <button
                      key={arr.join()}
                      className={`grouparr ${picked ? "on" : ""}`}
                      title={arr.map((k) => GROUP_PARTS.find((x) => x[0] === k)![1]).join(", ")}
                      onClick={() => set({ order: arr })}
                    >
                      {arr.map((k) => (
                        <span key={k} className={`ga-${k}`} style={{ opacity: partOn(k) ? 1 : 0.35 }}>
                          {GROUP_PARTS.find((x) => x[0] === k)![2]}
                        </span>
                      ))}
                    </button>
                  );
                })}
              </div>
              <Check label="Stats (your name, level and class on top)" checked={g.youStats} onChange={(v) => set({ youStats: v })} />
              {g.youStats && (
                <div style={{ marginLeft: 22 }}>
                  <label className="check">
                    <input type="radio" checked={g.statsMode !== "picked"} onChange={() => set({ statsMode: "all" })} />
                    Every stat, in the inventory window's sections
                  </label>
                  {g.statsMode !== "picked" && (
                    <div className="row" style={{ flexWrap: "wrap", gap: "2px 14px", marginLeft: 22 }}>
                      {GROUP_SECTIONS.map(([id, label, desc]) => (
                        <label key={id} className="check small" title={desc}>
                          <input
                            type="checkbox"
                            checked={secs.includes(id)}
                            onChange={(e) => set({ sections: GROUP_SECTIONS.map((x) => x[0]).filter((k) => (k === id ? e.target.checked : secs.includes(k))) })}
                          />
                          {label}
                        </label>
                      ))}
                    </div>
                  )}
                  <label className="check">
                    <input type="radio" checked={g.statsMode === "picked"} onChange={() => set({ statsMode: "picked" })} />
                    Only the ones I pick
                  </label>
                  {g.statsMode === "picked" && (
                    <div className="row" style={{ flexWrap: "wrap", gap: "2px 14px", marginLeft: 22 }}>
                      {STAT_ROWS.map(([id, label, desc]) => (
                        <label key={id} className="check small" title={desc}>
                          <input
                            type="checkbox"
                            checked={gStats.includes(id)}
                            onChange={(e) => set({ stats: STAT_ROWS.map((x) => x[0]).filter((k) => (k === id ? e.target.checked : gStats.includes(k))) })}
                          />
                          {label}
                        </label>
                      ))}
                    </div>
                  )}
                </div>
              )}
              <Check
                label="Equipment slots (laid out like the inventory when all are on)"
                checked={g.equipment !== false}
                onChange={(v) => set({ equipment: v })}
              />
              {g.equipment !== false && (
                <SlotPicks ids={SLOT_OPTS.map((x) => x[0]).filter((n) => n <= 22)} picked={g.equipSlots} set={(v) => set({ equipSlots: v })} />
              )}
              <Check label="Bag slots" checked={g.bags !== false} onChange={(v) => set({ bags: v })} />
              {g.bags !== false && <SlotPicks ids={Array.from({ length: 12 }, (_, i) => 23 + i)} picked={g.bagSlots} set={(v) => set({ bagSlots: v })} />}
              {(g.equipment !== false || g.bags !== false) && (
                <label className="small" style={{ marginLeft: 22 }}>
                  Slot size{" "}
                  <select value={g.slotSize ?? 26} onChange={(e) => set({ slotSize: parseInt(e.target.value) })}>
                    {[20, 22, 24, 26, 28, 32].map((n) => (
                      <option key={n} value={n}>
                        {n} px
                      </option>
                    ))}
                  </select>
                </label>
              )}
              <p className="hint">
                The slots work like the inventory's: click to pick up or equip, right-click a bag to open it. Each section fills columns as tall as the rows;
                turning stats sections or slots off makes it narrower.
              </p>
            </div>
          )}
        </div>
      )}
      <Closeup game={p.game} recipe={r} kind="group" title="Group window close-up" />
    </>
  );
}
