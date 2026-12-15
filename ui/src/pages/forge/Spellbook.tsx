import { Closeup } from "./common";
import type { Props } from "./types";

export const SIGILS: [string, string][] = [
  ["swords", "Crossed swords"],
  ["sun", "Sun"],
  ["shield", "Shield"],
  ["bow", "Bow"],
  ["helm", "Horned helm"],
  ["leaf", "Leaf"],
  ["fist", "Fist"],
  ["lute", "Lute"],
  ["daggers", "Daggers"],
  ["totem", "Totem"],
  ["skull", "Skull"],
  ["star", "Star"],
  ["elements", "Elements"],
  ["eye", "Eye"],
  ["claws", "Claws"],
  ["axes", "Axes"],
];

export const CLASS_SIGIL: Record<string, string> = {
  warrior: "swords",
  cleric: "sun",
  paladin: "shield",
  ranger: "bow",
  shadowknight: "helm",
  druid: "leaf",
  monk: "fist",
  bard: "lute",
  rogue: "daggers",
  shaman: "totem",
  necromancer: "skull",
  wizard: "star",
  magician: "elements",
  enchanter: "eye",
  beastlord: "claws",
  berserker: "axes",
};

export function SpellbookSection(p: Props) {
  const r = p.recipe;
  const sb = { ...r.spellbook, sigil: r.spellbook.sigil ?? "" };
  const setSb = (o: Partial<typeof sb>) => p.setRecipe({ ...r, spellbook: { ...sb, ...o } });
  const cls = r.palette.preset.startsWith("fantasy-") ? r.palette.preset.slice(8) : "";
  const auto = CLASS_SIGIL[cls] ?? "star";
  const autoName = SIGILS.find((x) => x[0] === auto)![1];
  const styles: [string, string, string][] = [
    [
      "stock",
      "Game's own (your theme colors)",
      "The game's plain spellbook window, not one of the painted books. It takes the rest of your look: borders, title bar, background, text, buttons and spell slots.",
    ],
    ["galaxy", "Galaxy", "Nebula pages with constellations and glowing rings, in your colors (from the Neon skins)."],
    [
      "og",
      "OG spellbook",
      "The game's classic painted book, with no border or title bar: the book is the window. Click the X on the book to close it. The spell slots, bars and buttons take your theme; the book stays the game's own art, with gilded page arrows to match it.",
    ],
    [
      "grimoire",
      "Fantasy grimoire",
      "A bound book: your window texture as the cover, dark vellum pages with a class sigil, metal rings (from the Heraldry, Reliquary and Mythos skins).",
    ],
  ];
  return (
    <>
      <div className="card">
        <h3>Spellbook</h3>
        {styles.map(([v, l, d]) => (
          <label key={v} className="check" style={{ alignItems: "flex-start" }}>
            <input type="radio" checked={sb.style === v} onChange={() => setSb({ style: v })} />
            <span>
              <b>{l}</b>
              <br />
              <span className="small muted">{d}</span>
            </span>
          </label>
        ))}
      </div>
      {sb.style === "grimoire" && (
        <div className="card">
          <h3>Page sigil</h3>
          <div className="presets" style={{ marginTop: 6 }}>
            <button className={`preset ${!sb.sigil ? "active" : ""}`} onClick={() => setSb({ sigil: "" })}>
              <div className="nm">Auto ({autoName})</div>
            </button>
            {SIGILS.map(([id, name]) => (
              <button key={id} className={`preset ${sb.sigil === id ? "active" : ""}`} onClick={() => setSb({ sigil: id })}>
                <div className="nm">{name}</div>
              </button>
            ))}
          </div>
          <p className="hint" style={{ marginTop: 8 }}>
            {cls ? "Auto uses your Fantasy class's sigil." : "Auto uses the star. Pick a Fantasy color set to match a class."} The metal follows the Metal
            choice in Title bars.
          </p>
        </div>
      )}
      <Closeup game={p.game} recipe={r} kind="spellbook" title="Spellbook close-up" />
    </>
  );
}
