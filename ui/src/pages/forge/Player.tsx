import { isWeb } from "../../platform";
import { Check, ColorInput } from "../../widgets";
import { buffWin, BuffWinCard } from "./Buffs";
import { Closeup } from "./common";
import type { Props } from "./types";

// id, caption, description, group (ids and order match the engine's STAT_ROWS)
export const STAT_ROWS: [string, string, string, string][] = [
  ["ac", "AC", "Armor class (mitigation)", "Combat"],
  ["atk", "ATK", "Attack (offense)", "Combat"],
  ["haste", "Haste", "Melee haste %", "Combat"],
  ["hpRegen", "HP Reg", "Health regen per tick", "Health and regen"],
  ["manaRegen", "MP Reg", "Mana regen per tick", "Health and regen"],
  ["endRegen", "EN Reg", "Endurance regen per tick", "Health and regen"],
  ["weight", "Wt", "Weight / max weight", "Other"],
  ["avoidance", "Avoid", "Avoidance (evasion)", "Combat"],
  ["accuracy", "Accur", "Accuracy", "Combat"],
  ["luck", "Luck", "Luck", "Other"],
  ["hp", "HP", "Health / max health", "Health and regen"],
  ["mana", "MP", "Mana / max mana", "Health and regen"],
  ["endurance", "EN", "Endurance / max endurance", "Health and regen"],
  ["speed", "Speed", "Movement speed", "Other"],
  ["exp", "Exp", "Experience %", "Other"],
  ["aaExp", "AA Exp", "AA experience %", "Other"],
  ["aaUnspent", "AA Pts", "Unspent AA points", "Other"],
  ["str", "STR", "Strength", "Attributes"],
  ["sta", "STA", "Stamina", "Attributes"],
  ["agi", "AGI", "Agility", "Attributes"],
  ["dex", "DEX", "Dexterity", "Attributes"],
  ["wis", "WIS", "Wisdom", "Attributes"],
  ["int", "INT", "Intelligence", "Attributes"],
  ["cha", "CHA", "Charisma", "Attributes"],
  ["magic", "Magic", "Magic resist", "Resists"],
  ["fire", "Fire", "Fire resist", "Resists"],
  ["cold", "Cold", "Cold resist", "Resists"],
  ["disease", "Disease", "Disease resist", "Resists"],
  ["poison", "Poison", "Poison resist", "Resists"],
  ["corruption", "Corrupt", "Corruption resist", "Resists"],
  ["heal", "Heal", "Heal amount", "Spells and shielding"],
  ["spellDamage", "Sp Dmg", "Spell damage", "Spells and shielding"],
  ["spellShield", "Sp Shld", "Spell shielding", "Spells and shielding"],
  ["shielding", "Shield", "Shielding", "Spells and shielding"],
  ["damageShield", "Dmg Shd", "Damage shield", "Spells and shielding"],
  ["strikethrough", "Strike", "Strikethrough", "Spells and shielding"],
];

// equipment slot number, name, group (23-34 are the 12 bag slots)
export const SLOT_OPTS: [number, string, string][] = [
  [13, "Primary", "Weapons"],
  [14, "Secondary", "Weapons"],
  [11, "Range", "Weapons"],
  [22, "Ammo", "Weapons"],
  [2, "Head", "Armor"],
  [3, "Face", "Armor"],
  [6, "Shoulders", "Armor"],
  [8, "Back", "Armor"],
  [17, "Chest", "Armor"],
  [7, "Arms", "Armor"],
  [9, "Left wrist", "Armor"],
  [10, "Right wrist", "Armor"],
  [12, "Hands", "Armor"],
  [20, "Waist", "Armor"],
  [18, "Legs", "Armor"],
  [19, "Feet", "Armor"],
  [0, "Charm", "Jewelry and more"],
  [1, "Left ear", "Jewelry and more"],
  [4, "Right ear", "Jewelry and more"],
  [5, "Neck", "Jewelry and more"],
  [15, "Left ring", "Jewelry and more"],
  [16, "Right ring", "Jewelry and more"],
  [21, "Power source", "Jewelry and more"],
  ...Array.from({ length: 12 }, (_, i) => [23 + i, `Bag ${i + 1}`, "Bags"] as [number, string, string]),
];

export const SLOT_GROUPS = ["Weapons", "Armor", "Jewelry and more", "Bags"];

export const STAT_GROUPS = ["Combat", "Health and regen", "Attributes", "Resists", "Spells and shielding", "Other"];

export const STAT_SAMPLE: Record<string, string> = {
  ac: "1240",
  atk: "986",
  haste: "45%",
  hpRegen: "38",
  manaRegen: "22",
  endRegen: "15",
  weight: "88/212",
  avoidance: "312",
  accuracy: "275",
  luck: "40",
  hp: "9812/9812",
  mana: "7420/8100",
  endurance: "3100/3100",
  speed: "38",
  exp: "42.5",
  aaExp: "8.1",
  aaUnspent: "14",
  str: "255",
  sta: "248",
  agi: "190",
  dex: "201",
  wis: "180",
  int: "255",
  cha: "120",
  magic: "210",
  fire: "195",
  cold: "188",
  disease: "160",
  poison: "170",
  corruption: "90",
  heal: "120",
  spellDamage: "85",
  spellShield: "12",
  shielding: "15",
  damageShield: "40",
  strikethrough: "8",
};

export const PANEL_OPTS: [string, string, string][] = [
  ["right", "Small, on the right", "Beside the bars"],
  ["left", "Small, on the left", "Beside the bars"],
  ["below", "Large, below", "Two columns, room for every stat"],
  ["above", "Large, above", "Two columns, room for every stat"],
  ["none", "No stats panel", "Just the bars"],
];

export const BUFF_OPTS: [string, string][] = [
  ["top", "On top"],
  ["bottom", "On the bottom"],
  ["off", "Off"],
];

export const BUFF_SIZE_OPTS: [string, string][] = [
  ["0", "Regular"],
  ["30", "Large"],
  ["36", "Extra large"],
];

/** Like the game's own layouts and their "Large ... Indicator" versions. */
export const BORDER_OPTS: [string, string][] = [
  ["regular", "Regular"],
  ["large", "Large"],
];

export const ATTACK_STYLE_OPTS: [string, string][] = [
  ["text", "Text"],
  ["swords", "Swords, gold hilts"],
  ["swords_red", "Swords, all red"],
];

/** Buff placements that work with a stats panel: below needs them on top, above needs them below. */
export function buffAllowed(panel: string, buffs: string) {
  return !(panel === "below" && buffs === "bottom") && !(panel === "above" && buffs === "top");
}

export const FORGE_LAYOUT_NOTE =
  "Every entry in this window's right-click menu becomes an EQL Forge layout: the first one is what you set up here and the others are handy variations of it. They can all be resized.";

export const layoutNote = () =>
  `${FORGE_LAYOUT_NOTE} ${isWeb() ? "If the window opens at an odd size, drag its edges." : "If the window opens at an odd size, use Reset window sizes after building."}`;

export function PlayerSection(p: Props & { part: "player" | "target" | "pet" | "buffs" }) {
  const show = (k: string) => p.part === k;
  const r = p.recipe;
  const pw = {
    ...r.playerWindow,
    stats: r.playerWindow.stats ?? ["ac", "atk", "haste", "hpRegen", "manaRegen", "weight"],
    statsPanel: r.playerWindow.statsPanel ?? "right",
    buffs: r.playerWindow.buffs ?? "top",
    targetBuffs: r.playerWindow.targetBuffs ?? "top",
    targetConBorder: r.playerWindow.targetConBorder ?? true,
    petBuffs: r.playerWindow.petBuffs ?? "top",
    slots: r.playerWindow.slots ?? [13, 14, 11],
    slotSize: r.playerWindow.slotSize ?? 28,
    slotAlign: r.playerWindow.slotAlign ?? "left",
    slotsAbove: r.playerWindow.slotsAbove ?? false,
    // older recipes picked a thickness: anything above 3 px is the large border now
    targetBuffSize: r.playerWindow.targetBuffSize ?? 0,
    playerBuffSize: r.playerWindow.playerBuffSize ?? 0,
    petBuffSize: r.playerWindow.petBuffSize ?? 0,
    buffLayout: r.playerWindow.buffLayout ?? "stock",
    songLayout: r.playerWindow.songLayout ?? "stock",
    orb: r.playerWindow.orb ?? false,
    largeConBorder: r.playerWindow.largeConBorder ?? (r.playerWindow.conBorderSize ?? 3) > 3,
    largeAttackBorder: r.playerWindow.largeAttackBorder ?? (r.playerWindow.attackBorderSize ?? 3) > 3,
    attackLabel: r.playerWindow.attackLabel ?? false,
    attackStyle: r.playerWindow.attackStyle ?? "text",
    forgeTarget: r.playerWindow.targetLayout ?? r.playerWindow.statsLayout,
    forgePet: r.playerWindow.petLayout ?? r.playerWindow.statsLayout,
    pctTarget: r.playerWindow.targetPercent ?? r.playerWindow.percentLabels,
    pctPet: r.playerWindow.petPercent ?? r.playerWindow.percentLabels,
  };
  // each window keeps its own switches: pin the ones older recipes left to follow the player window
  const setPw = (o: Partial<typeof pw>) => {
    const { forgeTarget, forgePet, pctTarget, pctPet, ...rest } = pw;
    p.setRecipe({
      ...r,
      playerWindow: {
        ...rest,
        targetLayout: forgeTarget,
        petLayout: forgePet,
        targetPercent: pctTarget,
        petPercent: pctPet,
        groupPercent: r.playerWindow.groupPercent ?? r.playerWindow.percentLabels,
        ...o,
      },
    });
  };
  const toggle = (id: string, on: boolean) => {
    const keep = STAT_ROWS.map((s) => s[0]).filter((k) => (k === id ? on : pw.stats.includes(k)));
    setPw({ stats: keep });
  };
  const pickPanel = (panel: string) => {
    // moving the panel can push the buffs to the other side
    const buffs = buffAllowed(panel, pw.buffs) ? pw.buffs : panel === "below" ? "top" : "bottom";
    setPw({ statsPanel: panel, buffs });
  };
  const side = pw.statsPanel === "right" || pw.statsPanel === "left";
  // the small side panel (as the engine lays it out): 104 px of rows, 14 px each, minus the slot rows
  const slotsOn = pw.weaponSlots && pw.slots.length > 0;
  const perRow = Math.max(1, Math.floor((92 + 4) / (pw.slotSize + 4)));
  const slotsH = slotsOn ? Math.ceil(pw.slots.length / perRow) * (pw.slotSize + 4) + 2 : 0;
  const maxRows = side ? Math.max(0, Math.floor((104 - slotsH) / 14)) : 99;
  const toggleSlot = (n: number, on: boolean) => setPw({ slots: SLOT_OPTS.map((o) => o[0]).filter((k) => (k === n ? on : pw.slots.includes(k))) });
  const shown = pw.stats.slice(0, maxRows);
  const radios = (cur: string, opts: [string, string][], set: (v: string) => void, allowed: (v: string) => boolean = () => true) => (
    <div className="row">
      {opts.map(([v, l]) => (
        <label
          key={v}
          className={`check ${allowed(v) ? "" : "faint"}`}
          title={
            allowed(v)
              ? undefined
              : pw.statsPanel === "below"
                ? "A large panel below needs the buffs on top (or off)"
                : "A large panel above needs the buffs on the bottom (or off)"
          }
        >
          <input type="radio" disabled={!allowed(v)} checked={cur === v} onChange={() => set(v)} />
          {l}
        </label>
      ))}
    </div>
  );
  return (
    <>
      {show("player") && (
        <div className="card">
          <h3>
            Player window <span className="small muted">(your health, mana and endurance)</span>
          </h3>
          <Check label="Use the EQL Forge player window" checked={pw.statsLayout} onChange={(v) => setPw({ statsLayout: v })} />
          {!pw.statsLayout && <p className="small muted">The game's own player window layouts stay as they are.</p>}
          <Check label="% next to health, mana and endurance numbers" checked={pw.percentLabels} onChange={(v) => setPw({ percentLabels: v })} />
          <div className="row" style={{ marginTop: 4 }}>
            <span className="lbl2">Pet health bar</span>
            {(
              [
                ["show", "Game's color"],
                ["color", "Your color"],
              ] as const
            ).map(([v, l]) => (
              <label key={v} className="check">
                <input
                  type="radio"
                  checked={(pw.petBarColor ? "color" : "show") === v}
                  onChange={() =>
                    setPw(v === "color" ? { hidePetBar: false, petBarColor: pw.petBarColor ?? r.gauges.hp } : { hidePetBar: false, petBarColor: null })
                  }
                />
                {l}
              </label>
            ))}
            {pw.petBarColor && <ColorInput label="" value={pw.petBarColor} onChange={(v) => setPw({ petBarColor: v })} />}
          </div>
          <p className="small faint" style={{ marginTop: 0 }}>
            The thin bar between your health and mana that shows your pet's health.
          </p>
          {pw.statsLayout && (
            <>
              <Check label="A red sign next to your class while auto attack is on" checked={pw.attackLabel} onChange={(v) => setPw({ attackLabel: v })} />
              {pw.attackLabel && (
                <>
                  <div className="row">
                    <span className="lbl2">Show as</span>
                    {radios(pw.attackStyle, ATTACK_STYLE_OPTS, (v) => setPw({ attackStyle: v }))}
                  </div>
                  <p className="hint">
                    {pw.attackStyle === "text" ? '"Attack On" in red text.' : "Crossed swords about the size of the mail icon."} It sits right after the mail
                    and parcel icons. If it shows in the wrong spot in game, resize your player window a little (drag an edge) and it moves into place.
                  </p>
                </>
              )}
              <p className="hint">While auto attack is on, a red border shows around the health, mana and endurance bars.</p>
              <span className="lbl2">Attack border</span>
              {radios(pw.largeAttackBorder ? "large" : "regular", BORDER_OPTS, (v) => setPw({ largeAttackBorder: v === "large" }))}
            </>
          )}
        </div>
      )}
      {pw.statsLayout && (
        <>
          {show("player") && (
            <>
              <div className="card">
                <h3>Stats panel</h3>
                <div className="presets" style={{ marginTop: 6 }}>
                  {PANEL_OPTS.map(([v, l, d]) => (
                    <button key={v} className={`preset ${pw.statsPanel === v ? "active" : ""}`} onClick={() => pickPanel(v)} title={d}>
                      <div className="nm">{l}</div>
                    </button>
                  ))}
                </div>
                <h3 style={{ marginTop: 14 }}>Buffs</h3>
                {radios(
                  pw.buffs,
                  BUFF_OPTS,
                  (v) => setPw({ buffs: v }),
                  (v) => buffAllowed(pw.statsPanel, v),
                )}
                {!buffAllowed(pw.statsPanel, "bottom") && <p className="hint">A large panel below takes the bottom, so buffs go on top or off.</p>}
                {!buffAllowed(pw.statsPanel, "top") && <p className="hint">A large panel above takes the top, so buffs go on the bottom or off.</p>}
                {pw.buffs !== "off" && (
                  <>
                    <span className="lbl2">Buff icon size</span>
                    {radios(String(pw.playerBuffSize), BUFF_SIZE_OPTS, (v) => setPw({ playerBuffSize: parseInt(v) }))}
                  </>
                )}
                {pw.statsPanel !== "none" && <Check label="Item slots in the panel" checked={pw.weaponSlots} onChange={(v) => setPw({ weaponSlots: v })} />}
                {pw.statsPanel !== "none" && pw.weaponSlots && (
                  <>
                    <div className="row" style={{ marginTop: 6 }}>
                      <span className="lbl2">Slot size</span>
                      <input type="range" min={20} max={48} step={2} value={pw.slotSize} onChange={(e) => setPw({ slotSize: parseInt(e.target.value) })} />
                      <span className="small muted">{pw.slotSize} px</span>
                    </div>
                    <div className="row">
                      <span className="lbl2">Line up</span>
                      {radios(
                        pw.slotAlign,
                        [
                          ["left", "Left"],
                          ["center", "Centered"],
                          ["right", "Right"],
                        ],
                        (v) => setPw({ slotAlign: v }),
                      )}
                    </div>
                    <Check label="Slots above the stats" checked={pw.slotsAbove} onChange={(v) => setPw({ slotsAbove: v })} />
                  </>
                )}
                <StatsMock
                  stats={shown}
                  weapons={slotsOn}
                  slots={pw.slots}
                  size={pw.slotSize}
                  align={pw.slotAlign}
                  above={pw.slotsAbove}
                  panel={pw.statsPanel}
                  buffs={pw.buffs}
                />
              </div>
              {pw.statsPanel !== "none" && pw.weaponSlots && (
                <div className="card">
                  <h3>
                    Slots to show <span className="small muted">({pw.slots.length} picked)</span>
                  </h3>
                  <p className="small muted">They work like the inventory's: click one to pick up what's in it. Slots wrap to more rows when they don't fit.</p>
                  {SLOT_GROUPS.map((g) => (
                    <div key={g} style={{ marginTop: 8 }}>
                      <div className="small faint">{g}</div>
                      <div className="statpick">
                        {SLOT_OPTS.filter((o) => o[2] === g).map(([n, name]) => (
                          <Check key={n} label={name} checked={pw.slots.includes(n)} onChange={(v) => toggleSlot(n, v)} />
                        ))}
                      </div>
                    </div>
                  ))}
                </div>
              )}
              {pw.statsPanel !== "none" && (
                <div className="card">
                  <h3>
                    Stats to show <span className="small muted">({pw.stats.length} picked)</span>
                  </h3>
                  {side && pw.stats.length > maxRows && (
                    <div className="notice warn small">
                      The small panel fits {maxRows} rows{slotsOn ? " above the slots" : ""}; the first {maxRows} you picked are shown. The large panels fit
                      them all.
                    </div>
                  )}
                  {STAT_GROUPS.map((g) => (
                    <div key={g} style={{ marginTop: 8 }}>
                      <div className="small faint">{g}</div>
                      <div className="statpick">
                        {STAT_ROWS.filter((s) => s[3] === g).map(([id, cap, desc]) => (
                          <Check key={id} label={`${cap} — ${desc}`} checked={pw.stats.includes(id)} onChange={(v) => toggle(id, v)} />
                        ))}
                      </div>
                    </div>
                  ))}
                </div>
              )}
            </>
          )}
          {show("player") && <div className="notice small">{layoutNote()}</div>}
        </>
      )}
      {show("target") && (
        <div className="card">
          <h3>Target window</h3>
          <Check label="Use the EQL Forge target window" checked={pw.forgeTarget} onChange={(v) => setPw({ targetLayout: v })} />
          {!pw.forgeTarget && <p className="small muted">The game's own target window layouts stay as they are.</p>}
          <Check label="% next to the target's health, mana and endurance numbers" checked={pw.pctTarget} onChange={(v) => setPw({ targetPercent: v })} />
          {pw.forgeTarget && (
            <>
              <span className="lbl2">Buffs</span>
              {radios(pw.targetBuffs, BUFF_OPTS, (v) => setPw({ targetBuffs: v }))}
              {pw.targetBuffs !== "off" && (
                <>
                  <span className="lbl2">Buff icon size</span>
                  {radios(String(pw.targetBuffSize), BUFF_SIZE_OPTS, (v) => setPw({ targetBuffSize: parseInt(v) }))}
                  <p className="hint">Bigger icons make your DoTs and debuffs easier to spot. The buff area gets taller so about as many buffs still fit.</p>
                </>
              )}
              <Check label="Border in the target's con color" checked={pw.targetConBorder} onChange={(v) => setPw({ targetConBorder: v })} />
              {pw.targetConBorder && (
                <>
                  <span className="lbl2">Border size</span>
                  {radios(pw.largeConBorder ? "large" : "regular", BORDER_OPTS, (v) => setPw({ largeConBorder: v === "large" }))}
                </>
              )}
              <p className="hint">The edge around the target's health bar turns the con color of whatever you target (green, blue, white, yellow, red...).</p>
            </>
          )}
        </div>
      )}
      {show("target") && pw.forgeTarget && <div className="notice small">{layoutNote()}</div>}
      {show("pet") && (
        <div className="card">
          <h3>
            Pet window <span className="small muted">(your pet's health and its target)</span>
          </h3>
          <Check label="Use the EQL Forge pet window" checked={pw.forgePet} onChange={(v) => setPw({ petLayout: v })} />
          {!pw.forgePet && <p className="small muted">The game's own pet window layouts stay as they are.</p>}
          <Check label="% next to your pet's health" checked={pw.pctPet} onChange={(v) => setPw({ petPercent: v })} />
          <Check label="Pet health as numbers (current / max)" checked={pw.petHpNumbers} onChange={(v) => setPw({ petHpNumbers: v })} />
          <Check label="Wider pet window" checked={pw.widePetWindow} onChange={(v) => setPw({ widePetWindow: v })} />
          {pw.forgePet && (
            <>
              <span className="lbl2">Buffs</span>
              {radios(pw.petBuffs, BUFF_OPTS, (v) => setPw({ petBuffs: v }))}
              {pw.petBuffs !== "off" && (
                <>
                  <span className="lbl2">Buff icon size</span>
                  {radios(String(pw.petBuffSize), BUFF_SIZE_OPTS, (v) => setPw({ petBuffSize: parseInt(v) }))}
                </>
              )}
            </>
          )}
        </div>
      )}
      {show("pet") && pw.forgePet && <div className="notice small">{layoutNote()}</div>}
      {show("buffs") && (
        <>
          <BuffWinCard title="Buff window" slots={30} w={buffWin(r.playerWindow, false)} set={(w) => setPw({ buffWindow: w, buffLayout: "stock" })} />
          <BuffWinCard title="Song window" slots={15} w={buffWin(r.playerWindow, true)} set={(w) => setPw({ songWindow: w, songLayout: "stock" })} />
          <div className="notice small">
            The game sets the columns and rows by the window's size, so the window opens in the shape you pick here; with no frame you can still resize it in
            game by its invisible edge. Buffs keep their slot: when one fades the others don't move up, and the window can't grow or shrink while you play.
            Empty slots are see-through and clicks pass through them. A window you've used before opens with the layout and size you last had in game: pick{" "}
            <b>EQL Forge</b> from its right-click menu
            {isWeb() ? (
              "."
            ) : (
              <>
                , or use <b>Reset window sizes</b> after building.
              </>
            )}
          </div>
          <Closeup game={p.game} recipe={r} kind="buffs" title="Buff and song windows close-up" />
        </>
      )}
    </>
  );
}

export function StatsMock({
  stats,
  weapons,
  slots,
  size,
  align,
  above,
  panel,
  buffs,
}: {
  stats: string[];
  weapons: boolean;
  slots: number[];
  size: number;
  align: string;
  above: boolean;
  panel: string;
  buffs: string;
}) {
  const row = (id: string) => {
    const s = STAT_ROWS.find((x) => x[0] === id);
    return (
      <div key={id} className="sm-row">
        <span>{s?.[1]}</span>
        <b>{STAT_SAMPLE[id]}</b>
      </div>
    );
  };
  const px = Math.round(size * 0.85);
  const slotBox = weapons && (
    <div className={`sm-slots${above ? " up" : ""}`} style={{ justifyContent: align === "center" ? "center" : align === "right" ? "flex-end" : "flex-start" }}>
      {slots.map((n) => (
        <i key={n} title={SLOT_OPTS.find((o) => o[0] === n)?.[1]} style={{ width: px, height: px }} />
      ))}
    </div>
  );
  const buffRow = (
    <div className="sm-buffs">
      {Array.from({ length: 12 }, (_, i) => (
        <i key={i} />
      ))}
    </div>
  );
  const bars = (
    <div className="sm-bars">
      <div className="sm-bar hp" />
      <div className="sm-bar mp" />
      <div className="sm-bar en" />
      <div className="sm-cap">Health, mana and endurance bars</div>
    </div>
  );
  const small = (
    <div className="sm-panel">
      {above && slotBox}
      {stats.map(row)}
      {!above && slotBox}
    </div>
  );
  const half = Math.ceil(stats.length / 2);
  const big = (
    <div className="sm-big">
      {above && slotBox}
      <div className="sm-cols">
        <div>{stats.slice(0, half).map(row)}</div>
        <div>{stats.slice(half).map(row)}</div>
      </div>
      {!above && slotBox}
    </div>
  );
  return (
    <div className="statsmock" aria-label="Player window sketch">
      {buffs === "top" && buffRow}
      {panel === "above" && big}
      <div className="sm-mid">
        {panel === "left" && small}
        {bars}
        {panel === "right" && small}
      </div>
      {panel === "below" && big}
      {buffs === "bottom" && buffRow}
    </div>
  );
}
