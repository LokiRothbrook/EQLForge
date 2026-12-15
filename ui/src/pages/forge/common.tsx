import { useEffect, useRef, useState } from "react";
import { api, Recipe, errText } from "../../api";
import { Check, ColorInput, ErrorNotice } from "../../widgets";
import type { Props, Section } from "./types";

export const METALS: [string, string, string, string][] = [
  ["gold", "Gold", "#966420", "#e2b65c"],
  ["silver", "Silver", "#808894", "#c8d0dc"],
  ["steel", "Steel", "#606872", "#a8b0bc"],
  ["bronze", "Bronze", "#804e26", "#c88c4e"],
  ["copper", "Copper", "#964626", "#d87e50"],
  ["brass", "Brass", "#8c7230", "#d4ba64"],
  ["darkiron", "Dark iron", "#38363c", "#6c6a72"],
  ["bone", "Bone", "#94866c", "#d4cab2"],
  ["rust", "Rust", "#6c381c", "#aa643a"],
  ["verdigris", "Verdigris", "#427662", "#80b496"],
  ["gunmetal", "Gunmetal", "#464c56", "#808894"],
  ["moonsilver", "Moonsilver", "#6c6c96", "#beb4de"],
];

export const CLASS_METAL: Record<string, string> = {
  warrior: "steel",
  cleric: "gold",
  paladin: "silver",
  ranger: "bronze",
  shadowknight: "darkiron",
  druid: "verdigris",
  monk: "brass",
  bard: "gold",
  rogue: "gunmetal",
  shaman: "bone",
  necromancer: "bone",
  wizard: "silver",
  magician: "copper",
  enchanter: "moonsilver",
  beastlord: "bone",
  berserker: "rust",
};

/** Trim metal for every Fantasy metal part: the class's metal, one made
 * from your colors or any color, or one of the named metals. */
/** A color that can follow the UI's colors: null = the set's own, "main", "accent" or "#rrggbb". */
export function FollowColor(p: {
  label: string;
  value: string | null | undefined;
  own: string;
  fallback: string;
  noAccent?: boolean;
  disabled?: boolean;
  onChange: (v: string | null) => void;
}) {
  const v = p.value || "";
  const mode = v.startsWith("#") ? "#" : v;
  return (
    <div className="row" style={{ gap: 6, alignItems: "flex-end" }}>
      <div className="field" style={{ margin: 0 }}>
        <label>{p.label}</label>
        <select
          value={mode}
          disabled={p.disabled}
          onChange={(e) => {
            const m = e.target.value;
            p.onChange(m === "" ? null : m === "#" ? p.fallback : m);
          }}
          style={{ minWidth: 150 }}
        >
          <option value="">{p.own}</option>
          <option value="main">My main color</option>
          {!p.noAccent && <option value="accent">My accent color</option>}
          <option value="#">Custom color</option>
        </select>
      </div>
      {mode === "#" && !p.disabled && (
        <input type="color" value={v} onChange={(e) => p.onChange(e.target.value)} title={`${p.label} color`} style={{ height: 34, width: 44 }} />
      )}
    </div>
  );
}

export function MetalPicker(p: Props) {
  const r = p.recipe;
  const cls = r.palette.preset.startsWith("fantasy-") ? r.palette.preset.slice(8) : "";
  const auto = CLASS_METAL[cls] ?? "gold";
  const autoName = METALS.find((m) => m[0] === auto)![1];
  const cur = r.frames.metal || "";
  const named = METALS.find((m) => m[0] === cur);
  const custom = cur.startsWith("#") ? cur : null;
  const [lastCustom, setLastCustom] = useState(custom ?? r.palette.main);
  const [tones, setTones] = useState<Record<string, string[]>>({});
  const toneKey = JSON.stringify([r.palette.main, r.palette.accent, lastCustom]);
  useEffect(() => {
    const t = setTimeout(() => {
      const choices = ["follow", "follow-accent", lastCustom];
      api
        .metalTones(r, choices)
        .then((v) => setTones(Object.fromEntries(choices.map((c, i) => [c, v[i]]))))
        .catch(() => {});
    }, 150);
    return () => clearTimeout(t);
  }, [toneKey]); // eslint-disable-line react-hooks/exhaustive-deps
  const grad = (t?: string[]) => (t ? `linear-gradient(180deg, ${t[3]}, ${t[2]} 35%, ${t[1]} 75%, ${t[0]})` : "var(--line)");
  const namedSwatch = (id: string) => {
    const m = METALS.find((x) => x[0] === id)!;
    return `linear-gradient(180deg, ${m[3]}, ${m[2]})`;
  };
  const pick = (id: string) => p.setRecipe({ ...r, frames: { ...r.frames, metal: id } });
  const tile = (id: string, active: boolean, bg: string, label: string) => (
    <button key={id} className={`preset ${active ? "active" : ""}`} onClick={() => pick(id)}>
      <div className="bar" style={{ background: bg }} />
      <div className="nm">{label}</div>
    </button>
  );
  return (
    <div className="card">
      <h3>Metal</h3>
      <p className="small muted">
        One metal for every Fantasy metal part (title bars, icons, item slots, the grimoire spellbook). Gems use your accent color; faces and panels are dark
        pieces of your window texture.
      </p>
      <div className="presets" style={{ marginTop: 10 }}>
        {tile("", cur === "", namedSwatch(auto), `Auto (${autoName})`)}
        {tile("follow", cur === "follow", grad(tones["follow"]), "My main color")}
        {tile("follow-accent", cur === "follow-accent", grad(tones["follow-accent"]), "My accent color")}
        {tile(lastCustom, !!custom, grad(tones[lastCustom]), "Custom")}
      </div>
      <div className="row" style={{ marginTop: 10 }}>
        {custom && (
          <ColorInput
            label="Custom metal"
            value={custom}
            onChange={(v) => {
              setLastCustom(v);
              pick(v);
            }}
          />
        )}
        <div className="field" style={{ margin: 0 }}>
          <label>Named metals</label>
          <select value={named ? cur : ""} onChange={(e) => e.target.value && pick(e.target.value)} style={{ minWidth: 180 }}>
            <option value="">Pick a metal…</option>
            {METALS.map(([id, name]) => (
              <option key={id} value={id}>
                {name}
              </option>
            ))}
          </select>
        </div>
        {named && (
          <div className="bar" style={{ width: 48, height: 22, borderRadius: 4, background: namedSwatch(named[0]), alignSelf: "flex-end" }} title={named[1]} />
        )}
      </div>
      <p className="hint" style={{ marginTop: 8 }}>
        {cur === ""
          ? cls
            ? "Auto uses the metal your Fantasy class had in Heraldry."
            : "Auto uses gold. Pick a Fantasy color set to match a class's metal."
          : cur.startsWith("follow") || custom
            ? "Metal made from a color is kept a little muted so it still looks like metal, even from a very bright color."
            : `${named?.[1] ?? ""} for every metal part.`}
      </p>
    </div>
  );
}

/** A part's own color (scrollbars, slots): sets the part's main and accent. */
export function PartColor(p: Props & { id: string; title: string; desc: string }) {
  const r = p.recipe;
  const o = r.parts[p.id] ?? {};
  const own = o.main ?? o.accent ?? null;
  const setColor = (c: string | null) => {
    const parts = { ...r.parts };
    if (c) parts[p.id] = { main: c, accent: c };
    else delete parts[p.id];
    p.setRecipe({ ...r, parts });
  };
  return (
    <div className="card">
      <h3>{p.title}</h3>
      <p className="small muted">{p.desc}</p>
      <div className="row" style={{ marginTop: 8 }}>
        <Check label="Use my own color" checked={!!own} onChange={(v) => setColor(v ? r.palette.accent : null)} />
        {own && <ColorInput label="" value={own} onChange={setColor} />}
        {!own && <span className="small faint">Following your main and accent colors.</span>}
      </div>
    </div>
  );
}

// ------------------------------------------------------------------ preview
/** What the preview panel shows on each page: one or more views, each an
 * engine close-up ("overview" is all the main windows together). */
export const PANEL_VIEWS: Record<Section | "look" | "build", { title: string; views: [string, string][] }> = {
  look: { title: "Overview", views: [["overview", ""]] },
  build: { title: "Overview", views: [["overview", ""]] },
  colors: { title: "Overview", views: [["overview", ""]] },
  background: { title: "Backgrounds", views: [["overview", ""]] },
  frames: { title: "Borders", views: [["overview", ""]] },
  titles: { title: "Title bars", views: [["titles", ""]] },
  buttons: {
    title: "Buttons, icons & text",
    views: [
      ["icons", "Icons"],
      ["art", "Window art & text"],
    ],
  },
  slots: { title: "Item slots & hotbuttons", views: [["slots", ""]] },
  spellbar: { title: "Spell bar", views: [["spellbar", ""]] },
  gauges: {
    title: "Health & mana bars",
    views: [
      ["player", "Player window"],
      ["target", "Target window"],
    ],
  },
  cursors: { title: "Cursors", views: [["cursor", ""]] },
  ring: { title: "Target ring", views: [["ring", ""]] },
  bags: { title: "Bags & bank", views: [["bags", ""]] },
  compass: { title: "Compass & clock", views: [["compass", ""]] },
  player: { title: "Player window", views: [["player", ""]] },
  target: { title: "Target window", views: [["target", ""]] },
  pet: { title: "Pet window", views: [["pet", ""]] },
  buffs: { title: "Buff & song windows", views: [["buffs", ""]] },
  group: { title: "Group window", views: [["group", ""]] },
  spellbook: { title: "Spellbook", views: [["spellbook", ""]] },
  layout: { title: "Window layout", views: [] },
  experimental: { title: "Window backgrounds", views: [] },
};

function loadView(game: string, recipe: Recipe, kind: string): Promise<string | null> {
  switch (kind) {
    case "overview":
      return api.preview(game, recipe);
    case "cursor":
      return recipe.cursors.set === "stock" ? Promise.resolve(null) : api.cursorPreview(recipe);
    case "ring":
      return api.ringPreview(recipe.targetRing.style);
    default:
      return api.closeup(game, recipe, kind);
  }
}

const EMPTY: Record<string, string> = {
  cursor: "The game's own cursors.",
  ring: "The game's own target ring.",
};

/** One picture in the preview panel, redrawn a moment after the recipe changes. */
function PreviewView({ game, recipe, kind, caption }: { game: string; recipe: Recipe; kind: string; caption: string }) {
  const [img, setImg] = useState<string | null | undefined>(undefined);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const seq = useRef(0);
  const key = JSON.stringify(recipe);

  useEffect(() => {
    const my = ++seq.current;
    const t = setTimeout(async () => {
      setBusy(true);
      try {
        const url = await loadView(game, recipe, kind);
        if (my === seq.current) {
          setImg(url);
          setError(null);
        }
      } catch (e) {
        if (my === seq.current) setError(errText(e));
      } finally {
        if (my === seq.current) setBusy(false);
      }
    }, 350);
    return () => clearTimeout(t);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [game, key, kind]);

  const small = kind === "cursor" || kind === "ring";
  return (
    <>
      {caption && <div className="preview-caption">{caption}</div>}
      <div className={`preview-frame ${kind === "overview" ? "" : "fit"} ${small ? "small" : ""}`}>
        {img === undefined ? (
          <div className="preview-empty short">Building preview…</div>
        ) : img === null ? (
          <div className="preview-empty short">{EMPTY[kind] ?? "Nothing to show."}</div>
        ) : (
          <img src={img} alt={caption || "Preview"} />
        )}
        {busy && img && <span className="busy">Updating…</span>}
      </div>
      {error && <ErrorNotice text={error} small />}
    </>
  );
}

/** The preview panel: what the current page changes, or every main window. */
export function Preview({ game, recipe, page, overview }: { game: string | null; recipe: Recipe; page: keyof typeof PANEL_VIEWS; overview: boolean }) {
  if (!game)
    return (
      <div className="preview-frame">
        <div className="preview-empty">Choose your game folder to see a preview built from your own files.</div>
      </div>
    );
  const views = overview ? PANEL_VIEWS.look.views : PANEL_VIEWS[page].views;
  if (!views.length)
    return (
      <div className="preview-frame">
        <div className="preview-empty short">No preview available for this page.</div>
      </div>
    );
  return (
    <>
      {views.map(([kind, caption]) => (
        <PreviewView key={kind} game={game} recipe={recipe} kind={kind} caption={caption} />
      ))}
    </>
  );
}

export function PartChoice(p: { title: string; value: string; onChange: (v: string) => void; options: [string, string, string][] }) {
  return (
    <div className="card">
      <h3>{p.title}</h3>
      <div className="choices">
        {p.options.map(([v, label, desc]) => (
          <label key={v} className={`choice ${p.value === v ? "on" : ""}`}>
            <input type="radio" checked={p.value === v} onChange={() => p.onChange(v)} />
            <span>
              <b>{label}</b>
              {desc && <span className="small muted"> · {desc}</span>}
            </span>
          </label>
        ))}
      </div>
    </div>
  );
}
