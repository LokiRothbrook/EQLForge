import { PartChoice } from "./common";
import type { Props } from "./types";

export const SB_DEFAULT = { shape: "stock", size: "large", gems: "stock", colors: "rainbow", book: "left", orientation: "vertical", columns: 1, decor: "" };

/** What can sit along the bone and holy bars (the first is the default). */
export const SB_DECOR: Record<string, [string, string][]> = {
  bones: [
    ["skulls", "Small skulls"],
    ["flames", "Flames on bone stubs (animated)"],
    ["flaming", "Flaming skulls (animated)"],
    ["wisps", "Soul wisps (animated)"],
  ],
  femurs: [
    ["wisps", "Soul wisps (animated)"],
    ["skulls", "Small skulls"],
    ["flames", "Flames on knucklebones (animated)"],
    ["flaming", "Flaming skulls (animated)"],
  ],
  holy: [
    ["crosses", "Gold crosses"],
    ["stars", "Twinkling stars (animated)"],
  ],
};

/** Spell bar shapes still being tested: picked in the Experimental section. */
export const EXPERIMENTAL_SHAPES: [string, string, string][] = [
  ["arch", "Arch", "The 14 gems in an arch on a metal band, the spellbook in a medallion beside the bottom gem."],
  ["cluster", "Cluster", "A honeycomb of gems, rows of 4 and 3, the spellbook hanging below."],
];

export function SpellBarChoices(p: Props) {
  const r = p.recipe;
  const sb = { ...SB_DEFAULT, ...(r.spellBar ?? {}) };
  const set = (k: keyof typeof SB_DEFAULT, v: string | number) => p.setRecipe({ ...r, spellBar: { ...sb, [k]: v } });
  // the spaced and named bars are off for now: recipes that picked them show (and build) the game's own
  if (sb.shape === "gems" || sb.shape === "names") sb.shape = "stock";
  const native = false;
  return (
    <>
      <PartChoice
        title="Spell bar shape"
        value={sb.shape}
        onChange={(v) => set("shape", v)}
        options={[
          ["stock", "Game's own", "The game's row or column of gems. You can still pick the layout in game."],
          ["vine", "Vine", "Gems hanging off a winding vine with leaves, in a column or a row, the spellbook at the root."],
          ["bones", "Bones", "Gems along a winding spine, with skulls, flames or soul wisps off it and the spellbook on a red gem in a bone setting."],
          ["femurs", "Femurs", "Femur bones joined end to end in a zigzag, a gem in each bend, down to the spellbook on a red gem."],
          ["lightning", "Lightning", "Gems along a crackling bolt of lightning (animated), with blue sparks and the spellbook on a sapphire."],
          [
            "elemental",
            "Elemental",
            "Gems along flowing strands of fire, water, earth and air (animated), with glowing orbs and the spellbook on a four-element gem.",
          ],
          ["holy", "Holy", "Gems along a gilded rod wound with ribbon, gold crosses or twinkling stars, and the spellbook in a winged sunburst."],
          [
            "galaxy",
            "Galaxy",
            "Gems along a glowing neon tube in your main color through a nebula, with drifting stardust and twinkling stars (animated), and the spellbook in a neon star in your accent color.",
          ],
          [
            "shields",
            "Shields",
            "Gems along a leather-bound steel rod with small shields in your accent color, the spellbook on a round shield over crossed swords.",
          ],
          ["beads", "Beads", "Gems along prayer beads on a red cord with tassels, the spellbook on a bronze medallion in a ring of beads."],
          ["lyre", "Lyre", "Gems along three gold strings with musical notes floating up (animated), the spellbook on the strings of a gold lyre."],
          ["daggers", "Daggers", "Gems along a studded leather strap hung with daggers in drifting shadow (animated), the spellbook on a gold coin."],
          [
            "feathers",
            "Feathers",
            "Gems along a rawhide cord with turquoise beads and hanging feathers under spirit lights (animated), the spellbook in a feathered hoop.",
          ],
          ["illusion", "Illusion", "Gems along a twisting ribbon in your two theme colors (animated) with small crystals, the spellbook in a crystal ball."],
          ["fangs", "Fangs", "Gems along a cord strung with fangs and paw prints, the spellbook on a big paw in your accent color."],
          ["axes", "Axes", "Gems along an iron chain with axe heads, the spellbook on an iron boss over crossed great axes."],
        ]}
      />
      {EXPERIMENTAL_SHAPES.some(([v]) => v === sb.shape) && (
        <div className="notice small">
          This UI uses the <b>{EXPERIMENTAL_SHAPES.find(([v]) => v === sb.shape)?.[1]}</b> spell bar from the Experimental section. Pick a shape above to use
          that instead.
        </div>
      )}
      <div className="card">
        <h3>Spell gems</h3>
        <div className="row">
          <div className="field" style={{ margin: 0 }}>
            <label>Gems</label>
            <select value={sb.gems} onChange={(e) => set("gems", e.target.value)} style={{ minWidth: 180 }}>
              <option value="stock">Game's own (or your slot style)</option>
              <option value="jewel">Jewels in claw settings</option>
              <option value="socket">Round metal sockets</option>
            </select>
          </div>
          {sb.gems !== "stock" && (
            <div className="field" style={{ margin: 0 }}>
              <label>Gem colors</label>
              <select value={sb.colors} onChange={(e) => set("colors", e.target.value)} style={{ minWidth: 180 }}>
                <option value="rainbow">A color per slot</option>
                <option value="accent">All in your accent color</option>
              </select>
            </div>
          )}
          {sb.shape === "arch" && (
            <div className="field" style={{ margin: 0 }}>
              <label>Spellbook</label>
              <select value={sb.book} onChange={(e) => set("book", e.target.value)} style={{ minWidth: 160 }}>
                <option value="left">Beside the bottom left gem</option>
                <option value="right">Beside the bottom right gem</option>
              </select>
            </div>
          )}
          {sb.shape === "names" && (
            <div className="field" style={{ margin: 0 }}>
              <label>Columns</label>
              <select value={sb.columns} onChange={(e) => set("columns", Number(e.target.value))} style={{ minWidth: 140 }}>
                <option value={1}>One column</option>
                <option value={2}>Two columns</option>
              </select>
            </div>
          )}
          {SB_DECOR[sb.shape] && (
            <div className="field" style={{ margin: 0 }}>
              <label>Along the bar</label>
              <select
                value={SB_DECOR[sb.shape].some(([v]) => v === sb.decor) ? sb.decor : SB_DECOR[sb.shape][0][0]}
                onChange={(e) => set("decor", e.target.value)}
                style={{ minWidth: 200 }}
              >
                {SB_DECOR[sb.shape].map(([v, l]) => (
                  <option key={v} value={v}>
                    {l}
                  </option>
                ))}
              </select>
            </div>
          )}
          {(sb.shape === "vine" ||
            [
              "bones",
              "femurs",
              "holy",
              "lightning",
              "elemental",
              "galaxy",
              "shields",
              "beads",
              "lyre",
              "daggers",
              "feathers",
              "illusion",
              "fangs",
              "axes",
              "gems",
            ].includes(sb.shape)) && (
            <div className="field" style={{ margin: 0 }}>
              <label>Direction</label>
              <select value={sb.orientation} onChange={(e) => set("orientation", e.target.value)} style={{ minWidth: 160 }}>
                <option value="vertical">A column (top to bottom)</option>
                <option value="horizontal">A row (left to right)</option>
              </select>
            </div>
          )}
          {sb.shape !== "stock" && sb.shape !== "names" && (
            <div className="field" style={{ margin: 0 }}>
              <label>Size</label>
              <select value={sb.size} onChange={(e) => set("size", e.target.value)} style={{ minWidth: 140 }}>
                <option value="large">Large (40 px gems)</option>
                <option value="small">Small (30 px gems)</option>
              </select>
            </div>
          )}
        </div>
        <p className="hint" style={{ marginTop: 8 }}>
          {native
            ? "Built on the game's own gem layout, in every spell bar layout: slots you haven't unlocked yet fold away, and you can still drag it bigger in game." +
              (sb.shape === "names" ? " Plain gems get jewels here, since each one needs its plate." : "")
            : sb.shape === "stock"
              ? "The game's spell bar layouts. Jewels and sockets go into its square gem layouts; the wide layouts with spell names keep the game's gems."
              : "A shaped spell bar is one fixed piece: it can't be resized or switched to another layout in game. Change it here and rebuild instead. Gems for spell slots you haven't unlocked yet stay hidden, so the shape shows a gap at the end until you earn them. The window's right-click menu shows its name so you can tell it's ours."}
        </p>
      </div>
    </>
  );
}
