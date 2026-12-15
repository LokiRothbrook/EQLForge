import { useEffect, useMemo, useRef, useState } from "react";
import { save } from "@tauri-apps/plugin-dialog";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { isWeb, listen, pickFile, webPlatform } from "../platform";
import { api, AppInfo, BuildReport, Group, GroupBars, InstallInfo, PalettePreset, Recipe, WindowLook, errText, TargetBars, BuffWin } from "../api";
import { skippedText } from "../buildNotes";
import { ISSUES_URL, openLink } from "../updates";
import { askUser, Check, ColorInput } from "../widgets";

type Step = "look" | "customize" | "build";
type Section =
  | "colors"
  | "background"
  | "frames"
  | "titles"
  | "buttons"
  | "slots"
  | "spellbar"
  | "gauges"
  | "cursors"
  | "ring"
  | "bags"
  | "compass"
  | "player"
  | "target"
  | "pet"
  | "buffs"
  | "group"
  | "spellbook"
  | "layout"
  | "experimental";

const SECTIONS: { id: Section; label: string; key: string }[] = [
  { id: "colors", label: "Colors", key: "palette" },
  { id: "background", label: "Backgrounds", key: "background" },
  { id: "frames", label: "Borders", key: "frames" },
  { id: "titles", label: "Title bars", key: "titles" },
  { id: "buttons", label: "Buttons, icons & text", key: "buttons" },
  { id: "slots", label: "Item slots & hotbuttons", key: "slots" },
  { id: "spellbar", label: "Spell bar", key: "slots" },
  { id: "gauges", label: "Health & mana bars", key: "gauges" },
  { id: "cursors", label: "Cursors", key: "cursors" },
  { id: "ring", label: "Target ring", key: "targetRing" },
  { id: "bags", label: "Bags & bank", key: "bags" },
  { id: "compass", label: "Compass & clock", key: "compass" },
  { id: "player", label: "Player window", key: "playerWindow" },
  { id: "target", label: "Target window", key: "playerWindow" },
  { id: "pet", label: "Pet window", key: "playerWindow" },
  { id: "buffs", label: "Buff & song windows", key: "playerWindow" },
  { id: "group", label: "Group window", key: "group" },
  { id: "spellbook", label: "Spellbook", key: "spellbook" },
  { id: "layout", label: "Window layout", key: "hudLayouts" },
  { id: "experimental", label: "Experimental", key: "windows" },
];

interface Props {
  info: AppInfo;
  presets: PalettePreset[];
  game: string | null;
  install: InstallInfo | null;
  recipe: Recipe;
  setRecipe: (r: Recipe) => void;
  refreshInstall: () => Promise<unknown>;
  /** Saved UI id (null = new, not saved yet). */
  savedId: string | null;
  /** Edits not saved yet. */
  dirty: boolean;
  /** Saved, but the saved version isn't built yet. */
  notBuilt: boolean;
  neverBuilt: boolean;
  /** Names of the player's other UIs (names must be unique). */
  uiNames: string[];
  /** Save the UI; false if it couldn't be saved. */
  save: () => Promise<boolean>;
  /** The current recipe was just built: save it as built. */
  markBuilt: () => Promise<boolean>;
  /** Leave the Forge for My UIs (asks first about unsaved edits). */
  done?: () => void;
  myPresets?: PalettePreset[];
  reloadMyPresets?: () => void;
  missing?: string[];
}

export default function Forge(props: Props) {
  const [myPresets, setMyPresets] = useState<PalettePreset[]>([]);
  const [missing, setMissing] = useState<string[]>([]);
  const reloadMyPresets = () => {
    api
      .listMyPresets()
      .then(setMyPresets)
      .catch(() => {});
  };
  useEffect(reloadMyPresets, []);
  const imgKey = JSON.stringify(props.recipe.background);
  useEffect(() => {
    api
      .missingImages(props.recipe)
      .then(setMissing)
      .catch(() => setMissing([]));
  }, [imgKey]); // eslint-disable-line react-hooks/exhaustive-deps
  const p: Props = { ...props, myPresets, reloadMyPresets, missing };
  const [step, setStep] = useState<Step>(props.savedId ? "customize" : "look");
  const [autoBuild, setAutoBuild] = useState(0);
  // A new UI must have a starting look picked (and a good name) before moving on.
  const [lookPicked, setLookPicked] = useState(!!props.savedId);
  const picked = lookPicked || !!p.savedId;
  const nameBad = nameProblems(p).length > 0;
  const canGo = picked && !nameBad;
  const gateHint = !picked ? "Pick a starting look to continue. Default keeps the game's own look." : nameBad ? "Fix the name of your UI to continue." : "";
  const [saving, setSaving] = useState(false);
  const [section, setSection] = useState<Section>("colors");
  const scrollRef = useRef<HTMLDivElement>(null);
  useEffect(() => {
    scrollRef.current?.scrollTo({ top: 0 });
  }, [step, section]);
  const ready = !!p.install?.ok;
  const web = webPlatform();
  // a new UI counts as unsaved even before it's changed
  const unsaved = p.dirty || !p.savedId;
  const impl = (k: string) => p.info.implemented.includes(k);

  const go = (s: Step) => {
    if (!ready) return;
    if (s !== "look" && !canGo) return;
    setStep(s);
  };
  const [previewOpen, setPreviewOpen] = useState(() => localStorage.getItem("eqlforge.previewOpen") !== "0");
  const togglePreview = () => {
    localStorage.setItem("eqlforge.previewOpen", previewOpen ? "0" : "1");
    setPreviewOpen(!previewOpen);
  };

  return (
    <div className={`forge ${previewOpen ? "" : "nopreview"}`}>
      <aside className="steps">
        {/* pinned: the editing box never scrolls away; the steps below scroll on their own */}
        <div className="editing">
          <div className="faint small">Editing</div>
          <div className="ellipsis" title={p.recipe.name}>
            {p.recipe.name}
          </div>
          {web ? (
            <div className="small faint">Kept in this browser</div>
          ) : (
            <div className={`small ${unsaved ? "warnc" : "faint"}`}>{unsaved ? (p.savedId ? "● Unsaved changes" : "● New, not saved yet") : "Saved"}</div>
          )}
          {!web && !p.dirty && p.notBuilt && <div className="small warnc">● {p.neverBuilt ? "Not built yet" : "Saved changes not built yet"}</div>}
          {!web && !p.dirty && p.savedId && !p.notBuilt && <div className="small okc">● Built</div>}
          <div className="row" style={{ gap: 6, marginTop: 6 }}>
            {!web && (
              <button
                className="btn small"
                disabled={!unsaved || saving || nameBad}
                title={nameBad ? "Fix the name of your UI first" : undefined}
                onClick={async () => {
                  setSaving(true);
                  await p.save();
                  setSaving(false);
                }}
              >
                Save
              </button>
            )}
            <button
              className="btn small primary"
              disabled={!ready || saving || !canGo}
              title={!canGo ? gateHint : web ? "Build it and get your files" : "Save, then build it into the game folder"}
              onClick={async () => {
                setSaving(true);
                const ok = !unsaved || (await p.save());
                setSaving(false);
                if (ok) {
                  setStep("build");
                  setAutoBuild(Date.now());
                }
              }}
            >
              Build
            </button>
          </div>
        </div>
        <div className="steps-nav">
          <StepBtn n={1} label="Starting look" sub="Name and style" active={step === "look"} done={false} onClick={() => go("look")} />
          <StepBtn
            n={2}
            label="Customize"
            sub="Colors & features"
            active={step === "customize"}
            done={false}
            disabled={!canGo}
            onClick={() => go("customize")}
          />
          {step === "customize" && (
            <div className="substeps">
              {SECTIONS.map((s) => (
                <button key={s.id} className={`substep ${section === s.id ? "active" : ""}`} onClick={() => setSection(s.id)}>
                  {s.label}
                </button>
              ))}
            </div>
          )}
          <StepBtn
            n={3}
            label={web ? "Build & download" : "Build & install"}
            sub={web ? "Get your files" : "Write your UI"}
            active={step === "build"}
            done={false}
            disabled={!canGo}
            onClick={() => go("build")}
          />
        </div>
      </aside>

      <section className="content">
        <div className="content-scroll" ref={scrollRef}>
          <div className="section">
            {ready && missing.length > 0 && (
              <div className="notice bad">
                {web ? (
                  p.recipe.background.image ? (
                    "Your background image isn't kept when the page is closed. Choose it again, or pick another background, before you build."
                  ) : (
                    "You haven't chosen your background image yet. Choose one, or pick another background, before you build."
                  )
                ) : (
                  <>
                    Your custom background image is missing ({missing.join(", ")}). The preview uses the nebula instead, and building is blocked until you fix
                    it.
                  </>
                )}
                <div className="row" style={{ marginTop: 8 }}>
                  <button
                    className="btn small"
                    onClick={() => {
                      setStep("customize");
                      setSection("background");
                    }}
                  >
                    Fix it in Backgrounds
                  </button>
                </div>
              </div>
            )}
            {step === "look" && <LookStep {...p} picked={picked} onPicked={() => setLookPicked(true)} />}
            {step === "customize" && <Customize {...p} section={section} impl={impl} />}
            {step === "build" &&
              (web ? <web.Build recipe={p.recipe} autoBuild={autoBuild} nameProblems={nameProblems(p)} /> : <BuildStep {...p} autoBuild={autoBuild} />)}
          </div>
        </div>
        {(() => {
          const i = SECTIONS.findIndex((x) => x.id === section);
          const next = step === "customize" && i < SECTIONS.length - 1 ? SECTIONS[i + 1] : null;
          // Experimental is opt-in: the section before it goes straight to building
          const toBuild = step === "customize" && (!next || next.id === "experimental");
          const back =
            step === "build" ? () => setStep("customize") : step === "customize" ? () => (i > 0 ? setSection(SECTIONS[i - 1].id) : setStep("look")) : null;
          const backLabel =
            step === "build" ? "Back to Customize" : step === "customize" ? (i > 0 ? `Back to ${SECTIONS[i - 1].label}` : "Back to Starting look") : "";
          return (
            <div className="navbar">
              <button className="btn" disabled={!back} title={back ? backLabel : undefined} onClick={() => back?.()}>
                ‹ Back
              </button>
              <span className="hint grow center">
                {step === "look" && !canGo ? gateHint : step === "customize" ? `Section ${i + 1} of ${SECTIONS.length}` : ""}
              </span>
              {next?.id === "experimental" && (
                <button className="btn" title="Opt-in options that are still being tested" onClick={() => setSection("experimental")}>
                  Experimental
                </button>
              )}
              {step === "build" && p.done && (
                <button className="btn primary" title={web ? "Back to the first page" : "Back to My UIs"} onClick={() => p.done?.()}>
                  {web ? "Back to start" : "Done ✓"}
                </button>
              )}
              {step !== "build" && (
                <button
                  className="btn primary"
                  disabled={step === "look" && !canGo}
                  onClick={() => {
                    if (step === "look") {
                      setSection(SECTIONS[0].id);
                      setStep("customize");
                    } else if (toBuild) setStep("build");
                    else if (next) setSection(next.id);
                  }}
                >
                  {step === "look" ? "Next: customize" : toBuild ? (web ? "Next: build & download" : "Next: build & install") : `Next: ${next!.label}`} ›
                </button>
              )}
            </div>
          );
        })()}
      </section>

      {previewOpen ? (
        <aside className="previewcol">
          <div className="previewhead">
            <h3>Preview</h3>
            <button className="btn small" title="Hide the preview to make room" onClick={togglePreview}>
              Hide ›
            </button>
          </div>
          <Preview game={ready ? p.game : null} recipe={p.recipe} />
          <p className="hint">Drawn from your own game files the way the game puts windows together. Text and exact sizes in game may differ a little.</p>
        </aside>
      ) : (
        <button className="previewtab" title="Show the preview" onClick={togglePreview}>
          <span>‹ Preview</span>
        </button>
      )}
    </div>
  );
}

function StepBtn(p: { n: number; label: string; sub: string; active: boolean; done: boolean; disabled?: boolean; onClick: () => void }) {
  return (
    <button
      className={`step ${p.active ? "active" : ""} ${p.done ? "done" : ""}`}
      disabled={p.disabled}
      title={p.disabled ? "Pick a starting look and a good name first" : undefined}
      onClick={p.onClick}
    >
      <span className="num">{p.done ? "✓" : p.n}</span>
      <span>
        <div className="lbl">{p.label}</div>
        <div className="sub">{p.sub}</div>
      </span>
    </button>
  );
}

const METALS: [string, string, string, string][] = [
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
const CLASS_METAL: Record<string, string> = {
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
function FollowColor(p: {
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

function MetalPicker(p: Props) {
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
function PartColor(p: Props & { id: string; title: string; desc: string }) {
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

/** A close-up preview for one section, built from the player's own files. */
function Closeup({ game, recipe, kind, title }: { game: string | null; recipe: Recipe; kind: string; title: string }) {
  const [img, setImg] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const seq = useRef(0);
  const key = JSON.stringify(recipe);
  useEffect(() => {
    if (!game) return;
    const my = ++seq.current;
    const t = setTimeout(async () => {
      setBusy(true);
      try {
        const u = await api.closeup(game, recipe, kind);
        if (my === seq.current) setImg(u);
      } catch {
        /* the main preview shows errors */
      } finally {
        if (my === seq.current) setBusy(false);
      }
    }, 350);
    return () => clearTimeout(t);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [game, key, kind]);
  if (!game) return null;
  return (
    <div className="card">
      <h3>{title}</h3>
      <div className="preview-frame" style={{ marginTop: 8 }}>
        {img ? (
          <img src={img} alt={title} />
        ) : (
          <div className="preview-empty" style={{ aspectRatio: "560/300" }}>
            Building close-up…
          </div>
        )}
        {busy && img && <span className="busy">Updating…</span>}
      </div>
    </div>
  );
}

/** The game ignores skin cursors while "use system cursor" is on. */
function SystemCursorNotice({ game }: { game: string | null }) {
  const [on, setOn] = useState(false);
  const [msg, setMsg] = useState<{ kind: string; text: string } | null>(null);
  const check = () => {
    if (!game) return;
    api
      .readIni(game, "eqclient.ini")
      .then((es) => setOn(es.some((e) => e.section.toLowerCase() === "defaults" && e.key.toLowerCase() === "systemcursor" && e.value.trim() === "1")))
      .catch(() => setOn(false));
  };
  useEffect(check, [game]);
  if (!game || (!on && !msg)) return null;
  const turnOff = async () => {
    try {
      if (await api.gameRunning()) {
        setMsg({
          kind: "bad",
          text: "EverQuest Legends is running. Close the game first, then press the button again: the game saves its settings when it exits, which would turn the system cursor back on.",
        });
        return;
      }
      await api.editIni(game, "eqclient.ini", [{ section: "Defaults", key: "SystemCursor", value: "0" }]);
      setMsg({ kind: "ok", text: "System cursor turned off. Your UI's cursors show the next time you start the game." });
      check();
    } catch (e) {
      setMsg({ kind: "bad", text: errText(e) });
    }
  };
  return (
    <>
      {on && (
        <div className="notice warn small" style={{ margin: "6px 0 10px" }}>
          The game's <b>Use system cursor</b> option is on, so it shows your computer's arrow instead of any UI's cursors.
          <div className="row" style={{ marginTop: 8 }}>
            <button className="btn small" onClick={turnOff}>
              Turn off system cursor
            </button>
          </div>
        </div>
      )}
      {msg && (
        <div className={`notice ${msg.kind} small`} style={{ margin: "6px 0 10px" }}>
          {msg.text}
        </div>
      )}
    </>
  );
}

// ------------------------------------------------------------------ preview
function Preview({ game, recipe }: { game: string | null; recipe: Recipe }) {
  const [img, setImg] = useState<string | null>(null);
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const seq = useRef(0);
  const key = JSON.stringify(recipe);

  useEffect(() => {
    if (!game) return;
    const my = ++seq.current;
    const t = setTimeout(async () => {
      setBusy(true);
      try {
        const url = await api.preview(game, recipe);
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
  }, [game, key]);

  if (!game)
    return (
      <div className="preview-frame">
        <div className="preview-empty">Choose your game folder to see a preview built from your own files.</div>
      </div>
    );
  return (
    <>
      <div className="preview-frame">
        {img ? <img src={img} alt="Preview of your UI" /> : <div className="preview-empty">Building preview…</div>}
        {busy && img && <span className="busy">Updating…</span>}
      </div>
      {error && <div className="notice bad small">{error}</div>}
    </>
  );
}

// ------------------------------------------------------------------ step 1
// ------------------------------------------------------------------ step 2
function LookStep(p: Props & { picked: boolean; onPicked: () => void }) {
  const r = p.recipe;
  const groups = useMemo(() => {
    const g: Record<string, PalettePreset[]> = {};
    p.presets.forEach((x) => (g[x.group] ||= []).push(x));
    return g;
  }, [p.presets]);

  const isDefault = Object.entries(r.look).every(([k, v]) => k === "tintStrength" || v === "stock");
  const start = async (kind: string, preset: string | null, texture?: string) => {
    p.setRecipe(await api.startingLook(r, kind, preset, texture));
    p.onPicked();
  };
  const choose = (pr: PalettePreset) => {
    p.onPicked();
    p.setRecipe({ ...r, palette: { preset: pr.id, main: pr.main, accent: pr.accent, lightBackground: pr.lightBackground } });
  };

  return (
    <>
      <h2>Name and starting look</h2>
      <NameCard {...p} />
      <p className="lead">Pick a starting look. It's only a starting point: every color and feature can be changed in the next step.</p>

      <div className="card">
        <h3>Classic</h3>
        <p className="small muted">
          Default is the game's own interface, untouched. The others add clean borders, buttons and slots in calm colors on a plain background.
        </p>
        <div className="presets" style={{ marginTop: 10 }}>
          <button className={`preset ${p.picked && isDefault ? "active" : ""}`} onClick={() => start("default", null)}>
            <div className="bar" style={{ background: "linear-gradient(90deg,#2b2b2b,#555,#2b2b2b)" }} />
            <div className="nm">Default</div>
          </button>
          {(groups["Classic"] ?? []).map((pr) => (
            <button
              key={pr.id}
              className={`preset ${p.picked && !isDefault && r.palette.preset === pr.id ? "active" : ""}`}
              onClick={() => start("classic", pr.id)}
            >
              <div className="bar" style={{ background: `linear-gradient(90deg, ${pr.main} 0 60%, ${pr.accent} 60%)` }} />
              <div className="nm">{pr.name}</div>
            </button>
          ))}
        </div>
      </div>

      <div className="card">
        <h3>Neon</h3>
        <p className="small muted">NeonNorrath: glowing borders, glass buttons, a nebula background, liquid bars, neon cursors and target ring.</p>
        <div className="presets" style={{ marginTop: 10 }}>
          {(groups["Neon"] ?? []).map((pr) => (
            <button
              key={pr.id}
              className={`preset ${p.picked && !isDefault && r.palette.preset === pr.id ? "active" : ""}`}
              onClick={() => start("neon", pr.id)}
            >
              <div className="bar" style={{ background: `linear-gradient(90deg, ${pr.main} 0 60%, ${pr.accent} 60%)` }} />
              <div className="nm">{pr.name}</div>
            </button>
          ))}
        </div>
      </div>

      <FantasyCard {...p} start={start} groups={groups} isDefault={isDefault} picked={p.picked} />

      {(p.myPresets?.length ?? 0) > 0 && (
        <div className="card">
          <h3>My colors</h3>
          <p className="small muted">Your saved colors. They change the colors only and keep the parts you've picked.</p>
          <div className="presets" style={{ marginTop: 10 }}>
            {p.myPresets!.map((pr) => (
              <button key={pr.id} className={`preset ${p.picked && r.palette.preset === pr.id ? "active" : ""}`} onClick={() => choose(pr)}>
                <div className="bar" style={{ background: `linear-gradient(90deg, ${pr.main} 0 60%, ${pr.accent} 60%)` }} />
                <div className="nm">{pr.name}</div>
              </button>
            ))}
          </div>
        </div>
      )}

      <div className="notice small">
        Every part (borders, title bars, buttons, backgrounds, bars and more) can be switched on or off one by one in the next step, and every color can be
        changed there.
      </div>
    </>
  );
}

/** The UI's name: also its folder in uifiles and what /loadskin takes. */
function nameProblems(p: Props): string[] {
  const name = p.recipe.name;
  const problems: string[] = [];
  if (!name) problems.push("Give your UI a name.");
  else if (!/^[A-Za-z0-9_]+$/.test(name)) problems.push("Use only letters, numbers and _ (no spaces).");
  if (["default", "default_modern", "default_light", "default_old"].includes(name.toLowerCase())) problems.push(`${name} is one of the game's own skins.`);
  if (p.uiNames.some((n) => n.toLowerCase() === name.toLowerCase())) problems.push(`You already have a UI called ${name}.`);
  const exists = p.install?.skins.some((s) => s.toLowerCase() === name.toLowerCase());
  const forged = p.install?.forged.some((s) => s.toLowerCase() === name.toLowerCase());
  if (exists && !forged) problems.push(`The game folder already has a UI called ${name} that wasn't made by EQL Forge.`);
  return problems;
}

function NameCard(p: Props) {
  const r = p.recipe;
  const name = r.name;
  const problems = nameProblems(p);
  const forged = p.install?.forged.some((s) => s.toLowerCase() === name.toLowerCase());
  return (
    <div className="card">
      <div className="field" style={{ margin: 0 }}>
        <label>Name of your UI</label>
        <input
          type="text"
          value={name}
          maxLength={40}
          onChange={(e) => p.setRecipe({ ...r, name: e.target.value.replace(/\s/g, "") })}
          style={{ maxWidth: 320 }}
        />
        <span className="small faint">
          Letters, numbers and _ only. In game you'll load it with <code>/loadskin {name || "Name"} 1</code>.
        </span>
      </div>
      {problems.map((x) => (
        <div className="notice bad small" key={x}>
          {x}
        </div>
      ))}
      {!problems.length && forged && p.savedId && <div className="notice small">Building replaces the {name} in your game folder.</div>}
    </div>
  );
}

// On the game's own look, picking colors switches to the Classic parts so the colors show (as if a
// Classic look had been picked in step 2). Picking the game's Default colors on an unchanged
// Classic look goes back to the game's own parts.
// A color preset changes only colors. Parts still on the game's own look
// get a colorable stand-in so the new colors show: plain background,
// simple line borders, game's own title bars in your color.
function pickColors(p: Props, palette: Recipe["palette"]) {
  const r = p.recipe;
  if (palette.preset === "default") return p.setRecipe({ ...r, palette });
  p.setRecipe({
    ...r,
    palette,
    background: r.background.material === "stock" ? { ...r.background, material: "plain" } : r.background,
    look: {
      ...r.look,
      frames: r.look.frames === "stock" ? "line" : r.look.frames,
      titles: r.look.titles === "stock" ? "tinted" : r.look.titles,
    },
  });
}

// ------------------------------------------------------------------ step 3
function Customize(p: Props & { section: Section; impl: (k: string) => boolean }) {
  const r = p.recipe;
  const set = (patch: Partial<Recipe>) => p.setRecipe({ ...r, ...patch });
  const sec = SECTIONS.find((s) => s.id === p.section)!;
  const L = r.look;
  const autoWeapon = CLASS_WEAPON[r.palette.preset.startsWith("fantasy-") ? r.palette.preset.slice(8) : ""] ?? "sword";
  const setLook = (patch: Partial<Recipe["look"]>) => set({ look: { ...L, ...patch } });

  const body = (() => {
    switch (p.section) {
      case "colors":
        return (
          <>
            <div className="card">
              <h3>Main and accent colors</h3>
              <p className="small muted">
                The main color is used for frames and glows, the accent for highlights and pressed buttons. Health, mana, con colors and bag colors keep their
                own colors.
              </p>
              <div className="row" style={{ marginTop: 10 }}>
                <ColorInput label="Main" value={r.palette.main} onChange={(v) => pickColors(p, { ...r.palette, main: v, preset: "custom" })} />
                <ColorInput label="Accent" value={r.palette.accent} onChange={(v) => pickColors(p, { ...r.palette, accent: v, preset: "custom" })} />
              </div>
            </div>
            <SavePreset {...p} />
            <div className="card">
              <h3>Presets</h3>
              <div className="presets">
                {p.presets.map((pr) => (
                  <button
                    key={pr.id}
                    className={`preset ${r.palette.preset === pr.id ? "active" : ""}`}
                    onClick={() => pickColors(p, { preset: pr.id, main: pr.main, accent: pr.accent, lightBackground: pr.lightBackground })}
                  >
                    <div className="bar" style={{ background: `linear-gradient(90deg, ${pr.main} 0 60%, ${pr.accent} 60%)` }} />
                    <div className="nm">{pr.name}</div>
                  </button>
                ))}
              </div>
            </div>
          </>
        );
      case "background":
        return <BackgroundSection {...p} />;
      case "gauges":
        return (
          <>
            <PartChoice
              title="Bar style"
              value={r.gauges.liquid ? "liquid" : L.gauges}
              onChange={(v) =>
                v === "liquid" ? set({ gauges: { ...r.gauges, liquid: true } }) : set({ gauges: { ...r.gauges, liquid: false }, look: { ...L, gauges: v } })
              }
              options={[
                ["stock", "Game's own", "The game's flat bars."],
                ["neon", "Segmented", "Glossy bars with segment lines and a framed background."],
                ["liquid", "Liquid", "Sloshing surface and rising bubbles in your bar colors."],
              ]}
            />
            <BarColors {...p} />
          </>
        );
      case "frames":
        return (
          <>
            <PartChoice
              title="Window borders"
              value={L.frames}
              onChange={(v) => setLook({ frames: v })}
              options={[
                ["stock", "Game's own", "The game's thin dark borders."],
                ["line", "Simple line border", "A clean border in your color around every window."],
                ["neon", "Neon glow", "Rounded borders with a soft outer glow and accent corners."],
                ["metal", "Metal trim", "A slim shaded metal rim with rolled edges and small corner rivets, in your trim metal. Windows keep their size."],
                [
                  "ornate",
                  "Ornate",
                  "A thick sculpted frame: metal rails around a channel of your window texture with a decoration set in it, ornaments on the corners and a jeweled crest on fixed-size windows. Windows grow by the frame's thickness so nothing inside them moves.",
                ],
              ]}
            />
            {L.frames === "ornate" && <OrnateChoices {...p} />}
            {(L.frames === "metal" || L.frames === "ornate") && <MetalPicker {...p} />}
            {L.frames !== "stock" && L.frames !== "metal" && L.frames !== "ornate" && (
              <div className="card">
                {L.frames === "neon" && (
                  <Check label="Slow pulse on window borders" checked={r.frames.pulse} onChange={(v) => set({ frames: { ...r.frames, pulse: v } })} />
                )}
                <div className="row" style={{ marginTop: 6 }}>
                  <Check
                    label="Use my own border color"
                    checked={!!r.frames.borderColor}
                    onChange={(v) => set({ frames: { ...r.frames, borderColor: v ? r.palette.main : null } })}
                  />
                  {r.frames.borderColor && (
                    <ColorInput label="Border" value={r.frames.borderColor} onChange={(v) => set({ frames: { ...r.frames, borderColor: v } })} />
                  )}
                </div>
                {!r.frames.borderColor && <p className="hint">Without your own color, borders use your main color from Colors.</p>}
              </div>
            )}
          </>
        );
      case "titles":
        return (
          <>
            <PartChoice
              title="Title bars"
              value={L.titles}
              onChange={(v) => setLook({ titles: v })}
              options={[
                ["stock", "Game's own", "The game's plain dark title bars."],
                ["tinted", "Game's own, custom color", "The game's flat title bars in a color you pick. Starts the same color as your borders."],
                ["metal", "Fantasy metal", "Shaded metal rims, a scrollwork panel and a slowly glowing gem in your accent color, from the Heraldry themes."],
                ["neon", "Nebula band", "A slowly drifting nebula band with a colored base line."],
              ]}
            />
            {L.titles === "tinted" && (
              <div className="card">
                <h3>Title bar color</h3>
                <div className="row" style={{ marginTop: 6 }}>
                  <ColorInput
                    label={r.titleBars.color ? "Your color" : "Same as your borders"}
                    value={r.titleBars.color ?? r.frames.borderColor ?? r.palette.main}
                    onChange={(v) => set({ titleBars: { ...r.titleBars, color: v } })}
                  />
                  {r.titleBars.color && (
                    <button className="btn small" onClick={() => set({ titleBars: { ...r.titleBars, color: null } })}>
                      Match my borders
                    </button>
                  )}
                </div>
                <div className="row" style={{ marginTop: 10 }}>
                  <span className="lbl2">Brightness</span>
                  <input
                    type="range"
                    min={0.1}
                    max={1}
                    step={0.05}
                    value={r.titleBars.brightness}
                    onChange={(e) => set({ titleBars: { ...r.titleBars, brightness: parseFloat(e.target.value) } })}
                  />
                  <span className="small muted">{Math.round(r.titleBars.brightness * 100)}%</span>
                  {r.titleBars.brightness !== 0.4 && (
                    <button className="btn small" onClick={() => set({ titleBars: { ...r.titleBars, brightness: 0.4 } })}>
                      Reset
                    </button>
                  )}
                </div>
                <p className="hint" style={{ marginTop: 6 }}>
                  Window names are white, so darker bars read best. 100% is exactly the color you picked.
                </p>
              </div>
            )}
            {L.titles === "metal" && <MetalPicker {...p} />}
            <div className="card">
              <h3>Close, minimize and help buttons</h3>
              <div className="row" style={{ marginTop: 6 }}>
                <Check
                  label="Use my own button color"
                  checked={!!r.titleBars.buttonColor}
                  onChange={(v) => set({ titleBars: { ...r.titleBars, buttonColor: v ? r.palette.accent : null } })}
                />
                {r.titleBars.buttonColor && (
                  <ColorInput label="Buttons" value={r.titleBars.buttonColor} onChange={(v) => set({ titleBars: { ...r.titleBars, buttonColor: v } })} />
                )}
              </div>
              <p className="hint" style={{ marginTop: 6 }}>
                Without your own color they use your accent color, made lighter when it is too close to the title bar color to see.
              </p>
            </div>
          </>
        );
      case "buttons":
        return (
          <>
            <PartChoice
              title="Buttons and checkboxes"
              value={L.buttons}
              onChange={(v) => setLook({ buttons: v })}
              options={[
                ["stock", "Game's own", "Includes the close and minimize buttons and spellbook page arrows."],
                ["neon", "Glass buttons", "Dark glass with a colored edge that glows on hover."],
              ]}
            />
            <PartChoice
              title="Scrollbars"
              value={L.scrollbars}
              onChange={(v) => setLook({ scrollbars: v })}
              options={[
                ["stock", "Game's own", "The game's scrollbars. Give them your own color below if you like."],
                ["neon", "Rounded", "Rounded arrows, a slim center line and a softly glowing thumb."],
              ]}
            />
            <PartColor
              {...p}
              id="scrollbars"
              title="Scrollbar color"
              desc={L.scrollbars === "neon" ? "The arrows, thumb and line." : "Tints the game's own scrollbar art."}
            />
            <PartChoice
              title="Icons"
              value={L.icons}
              onChange={(v) => setLook({ icons: v })}
              options={[
                ["stock", "Game's own", "Toolbar, menu bar, difficulty selector and slider bars."],
                ["neon", "Neon line icons", "Line-art toolbar icons, an EQL sign menu button, lightning difficulty rings."],
                [
                  "metal",
                  "Fantasy metal",
                  "Metal medallions with engraved icons, a shield crest and coin pouch on the menu bar, numeral difficulty medallions (from the Heraldry themes).",
                ],
              ]}
            />
            {L.icons === "metal" && <MetalPicker {...p} />}
            <Closeup game={p.game} recipe={r} kind="icons" title="Icons close-up" />
            <PartChoice
              title="Sliders, bars & check boxes"
              value={L.chrome === "stock" ? "stock" : "neon"}
              onChange={(v) => setLook({ chrome: v })}
              options={[
                ["stock", "Game's own", "The game's gray window art."],
                ["neon", "Your colors", "The rest of the window art (sliders, bar frames, check boxes, tabs) dark and deep in your colors."],
              ]}
            />
            {L.chrome !== "stock" && <PartColor {...p} id="chrome" title="Custom color" desc="Leave it off to use your theme colors." />}
            <PartChoice
              title="Text colors"
              value={L.text}
              onChange={(v) => setLook({ text: v })}
              options={[
                ["stock", "Game's own", "Yellow selected tabs and hover text."],
                ["neon", "Your colors", "Selected tabs, ticked boxes and hover text in your colors; white health and mana numbers."],
              ]}
            />
            <Closeup game={p.game} recipe={r} kind="art" title="Window art & text close-up" />
          </>
        );
      case "slots":
        return (
          <>
            <PartChoice
              title="Item slots, spell gems and hotbuttons"
              value={L.slots}
              onChange={(v) => setLook({ slots: v })}
              options={[
                ["stock", "Game's own", "The game's recessed boxes. Give them your own color below if you like."],
                ["neon", "Bracketed", "Corner brackets, labeled equipment slots, glowing spell gem frames."],
                [
                  "metal",
                  "Fantasy metal",
                  "Metal frames with corner studs and engraved labels, gem-studded spell gem frames, metal hotbutton frames (from the Heraldry themes).",
                ],
              ]}
            />
            <PartColor
              {...p}
              id="slots"
              title={L.slots === "metal" ? "Gem color" : "Slot color"}
              desc={
                L.slots === "metal"
                  ? "The gems on spell gem frames and the hotbutton hover glow. The metal is picked in Title bars or Icons."
                  : L.slots === "neon"
                    ? "The brackets, labels and glows."
                    : "Tints the game's own slot and hotbutton art."
              }
            />
            {L.slots === "metal" && <MetalPicker {...p} />}
            <Closeup game={p.game} recipe={r} kind="slots" title="Slots close-up" />
          </>
        );
      case "spellbar":
        return (
          <>
            <SpellBarChoices {...p} />
            <Closeup game={p.game} recipe={r} kind="spellbar" title="Spell bar close-up" />
          </>
        );
      case "cursors":
        return (
          <div className="card">
            <h3>Cursors</h3>
            {isWeb() ? (
              <div className="notice small">
                If your new cursors don't show in game, turn off <b>Use system cursor</b> in the game's options.
              </div>
            ) : (
              <SystemCursorNotice game={p.game} />
            )}
            <div className="row">
              {[
                ["stock", "Game's own"],
                ["neon", "Neon set"],
                ["fantasy", "Fantasy set"],
              ].map(([s, l]) => (
                <label key={s} className="check">
                  <input
                    type="radio"
                    checked={r.cursors.set === s || (s === "neon" && r.cursors.set === "custom")}
                    onChange={() => set({ cursors: { ...r.cursors, set: s } })}
                  />
                  {l}
                </label>
              ))}
            </div>
            {(r.cursors.set === "neon" || r.cursors.set === "custom") && (
              <>
                <div className="row" style={{ marginTop: 12, alignItems: "flex-end" }}>
                  <FollowColor
                    label="Border"
                    value={r.cursors.border}
                    own="Neon's own"
                    fallback={r.palette.main}
                    onChange={(v) => set({ cursors: { ...r.cursors, border: v } })}
                  />
                  <FollowColor
                    label="Fill"
                    value={r.cursors.fill}
                    own="Neon's own"
                    fallback="#1e0b38"
                    onChange={(v) => set({ cursors: { ...r.cursors, fill: v } })}
                  />
                  <FollowColor
                    label="Glow"
                    value={r.cursors.glow}
                    own="Neon's own"
                    fallback={r.palette.main}
                    disabled={!r.cursors.glowOn}
                    onChange={(v) => set({ cursors: { ...r.cursors, glow: v } })}
                  />
                  <Check label="Glow" checked={r.cursors.glowOn} onChange={(v) => set({ cursors: { ...r.cursors, glowOn: v } })} />
                </div>
                <p className="hint">"Neon's own" keeps NeonNorrath's look in your colors. Attack cursors always use your accent color so they stand out.</p>
              </>
            )}
            {r.cursors.set === "fantasy" && (
              <>
                <div className="row" style={{ marginTop: 12, alignItems: "flex-end" }}>
                  <div className="field" style={{ margin: 0 }}>
                    <label>Metal</label>
                    <select
                      value={r.cursors.metal?.startsWith("#") ? "#" : (r.cursors.metal ?? "")}
                      onChange={(e) => set({ cursors: { ...r.cursors, metal: e.target.value === "#" ? r.palette.main : e.target.value } })}
                      style={{ minWidth: 190 }}
                    >
                      <option value="">Same as title bars</option>
                      <option value="follow">My main color</option>
                      <option value="follow-accent">My accent color</option>
                      {METALS.map(([id, name]) => (
                        <option key={id} value={id}>
                          {name}
                        </option>
                      ))}
                      <option value="#">Custom color</option>
                    </select>
                  </div>
                  {r.cursors.metal?.startsWith("#") && (
                    <ColorInput label="Metal color" value={r.cursors.metal} onChange={(v) => set({ cursors: { ...r.cursors, metal: v } })} />
                  )}
                  <FollowColor
                    label="Gem"
                    value={r.cursors.gem || null}
                    own="My accent color"
                    noAccent
                    fallback={r.palette.accent}
                    onChange={(v) => set({ cursors: { ...r.cursors, gem: v ?? "" } })}
                  />
                  <div className="field" style={{ margin: 0 }}>
                    <label>Attack cursor weapon</label>
                    <select
                      value={r.cursors.weapon ?? ""}
                      onChange={(e) => set({ cursors: { ...r.cursors, weapon: e.target.value } })}
                      style={{ minWidth: 190 }}
                    >
                      <option value="">Auto ({CURSOR_WEAPONS.find((w) => w[0] === autoWeapon)?.[1]})</option>
                      {CURSOR_WEAPONS.map(([id, name]) => (
                        <option key={id} value={id}>
                          {name}
                        </option>
                      ))}
                    </select>
                  </div>
                </div>
                <p className="hint">Raised metal with a gem. Auto weapon uses your Fantasy class's weapon from Heraldry.</p>
              </>
            )}
            {r.cursors.set !== "stock" && <CursorPreview recipe={r} />}
            <p className="hint">Cursors are still images: the game shows only the first frame of animated cursors.</p>
          </div>
        );
      case "ring":
        return <RingSection {...p} />;
      case "bags":
        return <BagsSection {...p} />;
      case "compass":
        return (
          <div className="card">
            <h3>Compass</h3>
            <div className="row">
              {[
                ["stock", "Game's own"],
                ["info", "Compass with info rows"],
                ["clock", "Big digital clock"],
              ].map(([v, l]) => (
                <label key={v} className="check">
                  <input type="radio" checked={r.compass.mode === v} onChange={() => set({ compass: { ...r.compass, mode: v } })} />
                  {l}
                </label>
              ))}
            </div>
            {r.compass.mode === "clock" && (
              <>
                <Check
                  label="Norrath time under the clock"
                  checked={r.compass.showNorrathTime}
                  onChange={(v) => set({ compass: { ...r.compass, showNorrathTime: v } })}
                />
                <Check label="Zone name under the clock" checked={r.compass.showZone} onChange={(v) => set({ compass: { ...r.compass, showZone: v } })} />
                <p className="hint">The time shows in your accent color.</p>
              </>
            )}
            {r.compass.mode === "info" && (
              <>
                <p className="small muted" style={{ marginTop: 10 }}>
                  Rows to show:
                </p>
                <Check label="Location (X Y Z)" checked={r.compass.showLocation} onChange={(v) => set({ compass: { ...r.compass, showLocation: v } })} />
                <Check label="Zone name" checked={r.compass.showZone} onChange={(v) => set({ compass: { ...r.compass, showZone: v } })} />
                <Check label="Norrath time" checked={r.compass.showNorrathTime} onChange={(v) => set({ compass: { ...r.compass, showNorrathTime: v } })} />
                <Check label="Local time" checked={r.compass.showLocalTime} onChange={(v) => set({ compass: { ...r.compass, showLocalTime: v } })} />
              </>
            )}
          </div>
        );
      case "player":
      case "target":
      case "pet":
      case "buffs":
        return <PlayerSection {...p} part={p.section} />;
      case "group":
        return <GroupSection {...p} />;
      case "spellbook":
        return <SpellbookSection {...p} />;
      case "layout":
        return (
          <div className="card">
            <h3>Window layout</h3>
            <Check label="Include designed layouts for 720p, 1080p, 1440p and 4K" checked={r.hudLayouts} onChange={(v) => set({ hudLayouts: v })} />
            <p className="hint">
              Used only if you load the UI with <code>/loadskin Name 0</code>, which resets your window positions. <code>/loadskin Name 1</code> keeps your own
              layout.
            </p>
          </div>
        );
      case "experimental":
        return <ExperimentalSection {...p} />;
    }
  })();

  return (
    <>
      <h2>{sec.label}</h2>
      <div>{body}</div>
    </>
  );
}

function RingSection(p: Props) {
  const r = p.recipe;
  const [rings, setRings] = useState<{ id: string; label: string }[]>([]);
  const [img, setImg] = useState<string | null>(null);
  useEffect(() => {
    api
      .ringList()
      .then(setRings)
      .catch(() => {});
  }, []);
  useEffect(() => {
    let live = true;
    api
      .ringPreview(r.targetRing.style)
      .then((u) => live && setImg(u))
      .catch(() => live && setImg(null));
    return () => {
      live = false;
    };
  }, [r.targetRing.style]);
  return (
    <div className="card">
      <h3>Target ring</h3>
      <p className="small muted">
        The ring under your target. It takes the target's con color in game (the preview shows yellow). Class rings come from the Heraldry, Reliquary and Mythos
        skins and turn slowly.
      </p>
      <div className="notice small">
        After loading the UI in game, the new ring only shows once the game reloads its target indicator: exit and restart the game, or type{" "}
        <span className="mono">/indicator off</span> and then <span className="mono">/indicator on</span> in chat.
      </div>
      <div className="row" style={{ alignItems: "flex-start", marginTop: 10 }}>
        <div className="list grow" style={{ maxHeight: 380, overflow: "auto" }}>
          {rings.map((x) => (
            <div
              key={x.id}
              className={`item ${r.targetRing.style === x.id ? "sel" : ""}`}
              style={{ cursor: "pointer" }}
              onClick={() => p.setRecipe({ ...r, targetRing: { style: x.id } })}
            >
              <span className={`dot ${r.targetRing.style === x.id ? "ok" : ""}`} />
              {x.label}
            </div>
          ))}
        </div>
        <div
          style={{
            width: 180,
            height: 180,
            borderRadius: 8,
            background: "radial-gradient(#5a6b4e, #2d3a2a)",
            display: "grid",
            placeItems: "center",
            border: "1px solid var(--line)",
          }}
        >
          {img ? <img src={img} alt="Ring preview" width={160} height={160} /> : <span className="faint small">Game's own ring</span>}
        </div>
      </div>
    </div>
  );
}

function CursorPreview({ recipe }: { recipe: Recipe }) {
  const [img, setImg] = useState<string | null>(null);
  const key = JSON.stringify([recipe.cursors, recipe.palette, recipe.frames.metal]);
  useEffect(() => {
    const t = setTimeout(
      () =>
        api
          .cursorPreview(recipe)
          .then(setImg)
          .catch(() => {}),
      150,
    );
    return () => clearTimeout(t);
  }, [key]); // eslint-disable-line react-hooks/exhaustive-deps
  return img ? (
    <div style={{ marginTop: 12, padding: 10, background: "#3a4a40", borderRadius: 6, display: "inline-block" }}>
      <img src={img} alt="Cursor preview" style={{ imageRendering: "pixelated", height: 64 }} />
    </div>
  ) : null;
}

/** One part's art choice as a set of radio rows. */
const ORNATE_DECOS: [string, string][] = [
  ["rivets", "Rivets"],
  ["chain", "Chain"],
  ["scroll", "Scrollwork"],
  ["runes", "Glowing runes"],
  ["vines", "Vines"],
  ["beads", "Beads"],
  ["gems", "Set gems"],
];
const ORNATE_CORNERS: [string, string][] = [
  ["boss", "Round boss"],
  ["star", "Star"],
  ["diamond", "Diamond"],
  ["knot", "Knot"],
];
// each Fantasy class's own decoration and corner (paint/ornate.rs class_style)
const CLASS_ORNATE: Record<string, [string, string]> = {
  warrior: ["rivets", "boss"],
  cleric: ["scroll", "star"],
  paladin: ["gems", "star"],
  ranger: ["vines", "knot"],
  shadowknight: ["chain", "diamond"],
  druid: ["vines", "knot"],
  monk: ["beads", "boss"],
  bard: ["scroll", "diamond"],
  rogue: ["rivets", "diamond"],
  shaman: ["beads", "knot"],
  necromancer: ["runes", "diamond"],
  wizard: ["runes", "star"],
  magician: ["runes", "boss"],
  enchanter: ["gems", "star"],
  beastlord: ["beads", "knot"],
  berserker: ["chain", "boss"],
};

const SB_DEFAULT = { shape: "stock", size: "large", gems: "stock", colors: "rainbow", book: "left", orientation: "vertical", columns: 1, decor: "" };

/** What can sit along the bone and holy bars (the first is the default). */
const SB_DECOR: Record<string, [string, string][]> = {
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

const GROUP_DEFAULT: Group = {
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
const GROUP_SECTIONS: [string, string, string][] = [
  ["Vitals", "Vitals", "Health, mana and endurance, current and max"],
  ["Combat", "Combat", "Armor class, attack, haste, velocity, avoidance, accuracy"],
  ["Regen", "Regeneration", "Health, mana and endurance regen"],
  ["Progress", "Progress", "Weight, experience, AA experience and unspent AA points"],
  ["Stats", "Stats", "Strength, stamina, agility, dexterity, wisdom, intelligence, charisma"],
  ["Resists", "Resists", "Magic, fire, cold, disease, poison, corruption"],
  ["Mods", "Modifiers", "Heal amount, spell damage, spell shield, shielding, damage shield, strikethrough, luck"],
];

// the window's sections, left to right (features::group::order)
const GROUP_PARTS: [string, string, string][] = [
  ["group", "Group rows", "Group"],
  ["stats", "Stats", "Stats"],
  ["items", "Equipment & bags", "Items"],
];
// every way to put the three side by side, the group rows first
const GROUP_ARRANGEMENTS: string[][] = [
  ["group", "stats", "items"],
  ["group", "items", "stats"],
  ["stats", "group", "items"],
  ["items", "group", "stats"],
  ["stats", "items", "group"],
  ["items", "stats", "group"],
];

function groupOrder(o: string[] | undefined): string[] {
  const ids = GROUP_PARTS.map((x) => x[0]);
  const v: string[] = [];
  for (const k of [...(o ?? []), ...ids]) if (ids.includes(k) && !v.includes(k)) v.push(k);
  return v;
}

/** Checkboxes for some of the equipment or bag slots; null = all of them. */
function SlotPicks({ ids, picked, set }: { ids: number[]; picked: number[] | null | undefined; set: (v: number[] | null) => void }) {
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

function GroupSection(p: Props) {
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

/** Spell bar shapes still being tested: picked in the Experimental section. */
const EXPERIMENTAL_SHAPES: [string, string, string][] = [
  ["arch", "Arch", "The 14 gems in an arch on a metal band, the spellbook in a medallion beside the bottom gem."],
  ["cluster", "Cluster", "A honeycomb of gems, rows of 4 and 3, the spellbook hanging below."],
];

function SpellBarChoices(p: Props) {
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
          {(sb.shape === "vine" || ["bones", "femurs", "holy", "lightning", "elemental", "gems"].includes(sb.shape)) && (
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

function OrnateChoices(p: Props) {
  const r = p.recipe;
  const cls = r.palette.preset.startsWith("fantasy-") ? r.palette.preset.slice(8) : "";
  const [autoDeco, autoCorner] = CLASS_ORNATE[cls] ?? ["scroll", "boss"];
  const label = (list: [string, string][], id: string) => list.find((x) => x[0] === id)?.[1] ?? id;
  const set = (k: "ornateDeco" | "ornateCorner", v: string) => p.setRecipe({ ...r, frames: { ...r.frames, [k]: v } });
  return (
    <div className="card">
      <h3>Ornate frame</h3>
      <div className="row">
        <div className="field" style={{ margin: 0 }}>
          <label>Decoration</label>
          <select value={r.frames.ornateDeco ?? ""} onChange={(e) => set("ornateDeco", e.target.value)} style={{ minWidth: 180 }}>
            <option value="">Auto ({label(ORNATE_DECOS, autoDeco)})</option>
            {ORNATE_DECOS.map(([id, nm]) => (
              <option key={id} value={id}>
                {nm}
              </option>
            ))}
          </select>
        </div>
        <div className="field" style={{ margin: 0 }}>
          <label>Corners</label>
          <select value={r.frames.ornateCorner ?? ""} onChange={(e) => set("ornateCorner", e.target.value)} style={{ minWidth: 180 }}>
            <option value="">Auto ({label(ORNATE_CORNERS, autoCorner)})</option>
            {ORNATE_CORNERS.map(([id, nm]) => (
              <option key={id} value={id}>
                {nm}
              </option>
            ))}
          </select>
        </div>
      </div>
      <p className="hint" style={{ marginTop: 8 }}>
        {cls ? "Auto uses your Fantasy class's own decoration and corners." : "Pick a Fantasy color set to get a class's own decoration and corners."} Big
        windows get the thick frame, group and extended target windows a medium one, hotbars, the spell bar and other small windows a slim one. The player,
        target and pet windows keep a metal trim on their panels.
      </p>
    </div>
  );
}

function PartChoice(p: { title: string; value: string; onChange: (v: string) => void; options: [string, string, string][] }) {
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

function SavePreset(p: Props) {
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

function FantasyTextures(p: Props) {
  const r = p.recipe;
  const bg = r.background;
  const set = (patch: Partial<Recipe["background"]>) => p.setRecipe({ ...r, background: { ...bg, ...patch } });
  const [tiles, setTiles] = useState<import("../api").TextureTile[]>([]);
  const [resolved, setResolved] = useState<(import("../api").TextureColors & { detailAmount: number }) | null>(null);
  const key = JSON.stringify([r.palette, bg.colors, bg.brightness, bg.texture, bg.detailAmount]);
  useEffect(() => {
    const t = setTimeout(() => {
      api
        .fantasyTiles(r)
        .then(setTiles)
        .catch(() => {});
      api
        .textureColors(r)
        .then(setResolved)
        .catch(() => {});
    }, 250);
    return () => clearTimeout(t);
  }, [key]); // eslint-disable-line react-hooks/exhaustive-deps
  const cur = tiles.find((t) => t.id === bg.texture);
  const colors = bg.colors ?? resolved;
  // where the colors come from: Natural, Follow my colors, a class color set or Custom
  const sets = p.presets.filter((x) => x.group === "Fantasy");
  const best = cur?.best ?? [];
  const sortedSets = [...sets.filter((x) => best.includes(x.id)), ...sets.filter((x) => !best.includes(x.id))];
  const defMode = cur?.natural ? "natural" : "follow";
  const mode = bg.colors
    ? "custom"
    : bg.colorMode && (bg.colorMode === "natural" || bg.colorMode === "follow" || sets.some((x) => x.id === bg.colorMode))
      ? bg.colorMode
      : defMode;
  const pickMode = (v: string) => {
    if (v === "custom") {
      if (resolved) set({ colors: { base: resolved.base, dark: resolved.dark, detail: resolved.detail, detail2: resolved.detail2 } });
    } else set({ colorMode: v, colors: null });
  };
  const detail = (cur?.detailName ?? "detail").toLowerCase();
  const modeHint =
    mode === "natural"
      ? `${cur?.label ?? "This texture"} in its own colors.`
      : mode === "follow"
        ? cur?.natural
          ? `The surface keeps its natural color; the ${detail} follows your colors, toned to suit it.`
          : "Surface from your main color, details from your accent."
        : mode === "custom"
          ? "Your own colors for this texture."
          : `The ${sets.find((x) => x.id === mode)?.name ?? ""} colors from the Heraldry and Mythos themes.`;
  const setColor = (k: keyof import("../api").TextureColors, v: string) => {
    const base = bg.colors ?? (resolved ? { base: resolved.base, dark: resolved.dark, detail: resolved.detail, detail2: resolved.detail2 } : null);
    if (base) set({ colors: { ...base, [k]: v } });
  };
  return (
    <div style={{ marginTop: 12 }}>
      <div className="bgtiles">
        {tiles.map((t) => (
          <button
            key={t.id}
            title={t.desc}
            className={`bgtile ${bg.texture === t.id ? "active" : ""}`}
            onClick={() => set({ texture: t.id, colors: null, colorMode: "", detailAmount: null })}
          >
            <img src={t.thumb} alt="" />
            <div className="nm">{t.label}</div>
          </button>
        ))}
      </div>
      <div className="card" style={{ marginTop: 12 }}>
        <h3>Texture colors</h3>
        <div className="field" style={{ margin: 0 }}>
          <select value={mode} onChange={(e) => pickMode(e.target.value)} style={{ maxWidth: 340 }}>
            <option value="natural">Natural (the texture's own colors)</option>
            <option value="follow">Follow my colors</option>
            <optgroup label="Color sets">
              {sortedSets.map((pr) => (
                <option key={pr.id} value={pr.id}>
                  {best.includes(pr.id) ? `★ ${pr.name} (best for this texture)` : pr.name}
                </option>
              ))}
            </optgroup>
            <option value="custom">Custom (pick each color)</option>
          </select>
        </div>
        {colors && (
          <div className="row" style={{ marginTop: 8, opacity: bg.colors ? 1 : 0.6 }}>
            <ColorInput label="Surface" value={colors.base} onChange={(v) => setColor("base", v)} />
            <ColorInput label="Shadow" value={colors.dark} onChange={(v) => setColor("dark", v)} />
            <ColorInput label={cur?.detailName ?? "Detail"} value={colors.detail} onChange={(v) => setColor("detail", v)} />
            {cur?.hasDetail2 && <ColorInput label="Second paint" value={colors.detail2} onChange={(v) => setColor("detail2", v)} />}
          </div>
        )}
        <p className="hint">
          {modeHint} {mode !== "custom" && "Changing a color here switches to Custom, starting from these."}
        </p>
        <div className="row" style={{ marginTop: 10 }}>
          <span className="lbl2">{cur?.detailName ?? "Detail"} strength</span>
          <input
            type="range"
            min={0}
            max={2}
            step={0.05}
            value={bg.detailAmount ?? resolved?.detailAmount ?? 1}
            onChange={(e) => set({ detailAmount: parseFloat(e.target.value) })}
          />
          <span className="small muted">{Math.round((bg.detailAmount ?? resolved?.detailAmount ?? 1) * 100)}%</span>
          {bg.detailAmount !== null && (
            <button className="btn link small" onClick={() => set({ detailAmount: null })}>
              Reset
            </button>
          )}
        </div>
        <div className="row" style={{ marginTop: 10 }}>
          <span className="lbl2">Pattern number</span>
          <input
            type="number"
            min={0}
            max={999999999}
            value={bg.seed}
            style={{ width: 130 }}
            onChange={(e) => set({ seed: Math.max(0, Math.min(999999999, parseInt(e.target.value || "0"))) })}
          />
          <button className="btn small" onClick={() => set({ seed: Math.floor(Math.random() * 999999) + 1 })}>
            Random
          </button>
          {bg.seed !== 7 && (
            <button className="btn link small" onClick={() => set({ seed: 7 })}>
              Original pattern
            </button>
          )}
        </div>
      </div>
    </div>
  );
}

function BackgroundTiles(p: Props) {
  const r = p.recipe;
  const bg = r.background;
  const set = (patch: Partial<Recipe["background"]>) => p.setRecipe({ ...r, background: { ...bg, ...patch } });
  const [tiles, setTiles] = useState<import("../api").BackgroundTile[]>([]);
  const key = JSON.stringify([r.palette, bg.brightness]);
  useEffect(() => {
    const t = setTimeout(
      () =>
        api
          .backgroundTiles(r)
          .then(setTiles)
          .catch(() => {}),
      250,
    );
    return () => clearTimeout(t);
  }, [key]); // eslint-disable-line react-hooks/exhaustive-deps
  const current = bg.material === "plain" ? "plain" : bg.preset;
  const tileSeed = tiles.find((t) => t.id === bg.preset)?.seed;
  return (
    <div style={{ marginTop: 12 }}>
      <div className="bgtiles">
        {/* plain has its own choice above */}
        {tiles
          .filter((t) => t.id !== "plain")
          .map((t) => (
            <button
              key={t.id}
              title={t.desc}
              className={`bgtile ${current === t.id ? "active" : ""}`}
              onClick={() => (t.id === "plain" ? set({ material: "plain" }) : set({ material: "nebula", preset: t.id, seed: t.seed }))}
            >
              {t.thumb ? <img src={t.thumb} alt="" /> : <div className="ph" />}
              <div className="nm">{t.label}</div>
            </button>
          ))}
      </div>
      {bg.material === "nebula" && (
        <div className="row" style={{ marginTop: 12 }}>
          <span className="lbl2">Pattern number</span>
          <input
            type="number"
            min={0}
            max={999999999}
            value={bg.seed}
            style={{ width: 130 }}
            onChange={(e) => set({ seed: Math.max(0, Math.min(999999999, parseInt(e.target.value || "0"))) })}
          />
          <button className="btn small" onClick={() => set({ seed: Math.floor(Math.random() * 999999) + 1 })}>
            Random
          </button>
          {tileSeed !== undefined && bg.seed !== tileSeed && (
            <button className="btn link small" onClick={() => set({ seed: tileSeed })}>
              Back to this tile's pattern
            </button>
          )}
        </div>
      )}
      {bg.material === "nebula" && (
        <p className="hint">
          The tile picks the kind of nebula; the number picks the exact arrangement. Use the same tile and number on another UI to get the same background.
        </p>
      )}
    </div>
  );
}

function BackgroundSection(p: Props) {
  const r = p.recipe;
  const set = (patch: Partial<Recipe["background"]>) => p.setRecipe({ ...r, background: { ...r.background, ...patch } });
  const [report, setReport] = useState<import("../api").ImageReport | null>(null);

  const pickImage = async () => {
    const f = await pickFile({ filters: [{ name: "Images", extensions: ["png", "jpg", "jpeg", "webp", "tga", "bmp"] }] });
    if (!f) return;
    try {
      setReport(await api.analyzeImage(f));
      // a copy goes into EQL Forge's own image folder, so moving or deleting
      // the original later doesn't break this UI
      const kept = await api.importImage(f);
      set({ material: "custom", image: kept });
    } catch (e) {
      alert(errText(e));
    }
  };

  return (
    <>
      <div className="card">
        <h3>Window background</h3>
        <div className="choices">
          {[
            ["stock", "Game's own", "The game's default background."],
            ["plain", "Plain", "One flat color from your theme."],
            ["nebula", "Nebula", "Pick one of the tiles below."],
            ["fantasy", "Fantasy texture", "Leather, marble, stone, star chart and more, in your colors."],
            ["custom", "My own image", "Any picture, made into a seamless tile."],
          ].map(([v, l, d]) => {
            const on = r.background.material === v;
            return (
              <label key={v} className={`choice ${on ? "on" : ""}`}>
                <input
                  type="radio"
                  checked={on}
                  onChange={() =>
                    v === "custom"
                      ? r.background.image
                        ? set({ material: "custom" })
                        : pickImage()
                      : v === "fantasy"
                        ? set({ material: "fantasy", seed: 7 })
                        : set({ material: v })
                  }
                />
                <span>
                  <b>{l}</b>
                  <span className="small muted"> · {d}</span>
                </span>
              </label>
            );
          })}
        </div>
        {r.background.material === "nebula" && <BackgroundTiles {...p} />}
        {r.background.material === "fantasy" && <FantasyTextures {...p} />}
        {r.background.material !== "stock" && (
          <div className="row" style={{ marginTop: 12 }}>
            <span className="lbl2">Brightness</span>
            <input
              type="range"
              min={0.4}
              max={1.6}
              step={0.05}
              value={r.background.brightness}
              onChange={(e) => set({ brightness: parseFloat(e.target.value) })}
            />
            <span className="small muted">{Math.round(r.background.brightness * 100)}%</span>
          </div>
        )}
      </div>
      {r.background.material === "custom" && (
        <div className="card">
          <h3>Your image</h3>
          {(p.missing?.length ?? 0) > 0 ? (
            <div className="notice bad small">
              {r.background.image && isWeb() ? (
                "Choose your image again."
              ) : r.background.image ? (
                <>
                  This image can't be found: <span className="mono">{r.background.image}</span>
                </>
              ) : (
                "No image chosen yet."
              )}
              <div className="row" style={{ marginTop: 8 }}>
                <button className="btn small" onClick={pickImage}>
                  Choose an image…
                </button>
                <button className="btn small" onClick={() => set({ material: "nebula", image: null })}>
                  Use the nebula instead
                </button>
              </div>
            </div>
          ) : (
            <>
              <p className="small faint">
                {isWeb()
                  ? "Your image stays on your computer. It's packed into your UI and your recipe file when you build."
                  : "EQL Forge keeps its own copy of your image, and bundles it inside the UI folder when you build, so shared UIs keep it too."}
              </p>
              <button className="btn small" onClick={pickImage}>
                Choose another…
              </button>
            </>
          )}
          <div className="notice small">
            Any PNG, JPG, WebP or TGA works. EQL Forge makes it square, resizes it to 1024×1024 (the game needs power-of-two sizes) and blends the edges so it
            repeats without lines. 512×512 or larger looks best; dark, calm images keep text easy to read.
          </div>
          {report && report.advice.length > 0 && (
            <div className="notice warn small">
              {report.advice.map((a) => (
                <div key={a}>• {a}</div>
              ))}
            </div>
          )}
          {report && report.advice.length === 0 && <div className="notice ok small">This image looks good for a background.</div>}
        </div>
      )}
    </>
  );
}

const BW_DEFAULT: BuffWin = {
  style: "stock",
  iconSide: "right",
  direction: "down",
  lines: 1,
  shown: 0,
  icon: 0,
  gap: 1,
  nameWidth: 124,
  start: "top-left",
  timer: "",
  timerFont: 0,
  titlebar: "show",
  frame: false,
};
const sameBuffWin = (a: BuffWin, b: BuffWin) => (Object.keys(BW_DEFAULT) as (keyof BuffWin)[]).every((k) => a[k] === b[k]);
/** The buff or song window's design; older recipes picked one of three fixed layouts (as the engine reads them). */
function buffWin(pw: Recipe["playerWindow"], song: boolean): BuffWin {
  const w = { ...BW_DEFAULT, ...(song ? pw.songWindow : pw.buffWindow) };
  if (w.style !== "stock") return w;
  // the game's own layouts stay as they are; only a frame can be added
  if (w.frame) return { ...BW_DEFAULT, frame: true };
  const old = (song ? pw.songLayout : pw.buffLayout) ?? "stock";
  if (old === "right" || old === "left") return { ...BW_DEFAULT, style: "names", iconSide: old, icon: 18 };
  if (old === "strip") return { ...BW_DEFAULT, style: "icons", direction: "across", lines: 2 };
  return BW_DEFAULT;
}
const buffWinsChanged = (pw: Recipe["playerWindow"]) => [false, true].some((s) => !sameBuffWin(buffWin(pw, s), BW_DEFAULT));

function BuffWinCard(p: { title: string; slots: number; w: BuffWin; set: (w: BuffWin) => void }) {
  const w = p.w;
  const set = (o: Partial<BuffWin>) => p.set({ ...w, ...o });
  const ours = w.style !== "stock";
  const names = w.style === "names";
  const num = (label: string, value: number, min: number, max: number, onChange: (v: number) => void, hint?: string) => (
    <div className="field" style={{ margin: 0 }}>
      <label>{label}</label>
      <input
        type="number"
        min={min}
        max={max}
        value={value}
        style={{ width: 80 }}
        onChange={(e) => onChange(Math.max(min, Math.min(max, parseInt(e.target.value || "0"))))}
      />
      {hint && <span className="small faint">{hint}</span>}
    </div>
  );
  const across = w.direction === "across";
  const n = w.shown ? Math.min(w.shown, p.slots) : p.slots;
  const lines = Math.max(1, Math.min(w.lines, n));
  const per = Math.ceil(n / lines);
  const timerKind = w.timer === "" ? "" : w.timer === "accent" ? "accent" : "custom";
  return (
    <div className="card">
      <h3>{p.title}</h3>
      <div className="row" style={{ alignItems: "flex-start", flexWrap: "wrap", gap: 14 }}>
        <div className="field" style={{ margin: 0 }}>
          <label>Layout</label>
          <select value={w.style} onChange={(e) => set({ style: e.target.value })} style={{ minWidth: 200 }}>
            <option value="stock">Game's own</option>
            <option value="names">Icons with spell names</option>
            <option value="icons">Icons only</option>
          </select>
        </div>
        {ours && (
          <div className="field" style={{ margin: 0 }}>
            <label>Fill</label>
            <select value={w.direction} onChange={(e) => set({ direction: e.target.value })}>
              <option value="down">Down, then the next column (vertical)</option>
              <option value="across">Across, then the next row (horizontal)</option>
            </select>
          </div>
        )}
        {ours && num(across ? "Rows" : "Columns", w.lines, 1, p.slots, (v) => set({ lines: v }), `${across ? `${per} per row` : `${per} per column`}`)}
        {ours && num("Room for", w.shown || p.slots, 1, p.slots, (v) => set({ shown: v >= p.slots ? 0 : v }), `of ${p.slots} slots`)}
      </div>
      {ours && (
        <div className="row" style={{ alignItems: "flex-start", flexWrap: "wrap", gap: 14, marginTop: 10 }}>
          {num("Icon size", w.icon || (names ? 20 : 30), 12, 64, (v) => set({ icon: v }), "px")}
          {num("Gap", w.gap, 0, 20, (v) => set({ gap: v }), "px between icons")}
          {names && num("Name width", w.nameWidth, 40, 320, (v) => set({ nameWidth: v }), "px")}
          {names && (
            <div className="field" style={{ margin: 0 }}>
              <label>Icons on the</label>
              <select value={w.iconSide} onChange={(e) => set({ iconSide: e.target.value })}>
                <option value="right">Right of the names</option>
                <option value="left">Left of the names</option>
              </select>
            </div>
          )}
          <div className="field" style={{ margin: 0 }}>
            <label>First slot</label>
            <select value={names ? (w.start.startsWith("bottom") ? "bottom-left" : "top-left") : w.start} onChange={(e) => set({ start: e.target.value })}>
              {names ? (
                <>
                  <option value="top-left">At the top (grows down)</option>
                  <option value="bottom-left">At the bottom (grows up)</option>
                </>
              ) : (
                <>
                  <option value="top-left">Top left</option>
                  <option value="top-right">Top right</option>
                  <option value="bottom-left">Bottom left</option>
                  <option value="bottom-right">Bottom right</option>
                </>
              )}
            </select>
          </div>
        </div>
      )}
      {ours && (
        <div className="row" style={{ alignItems: "flex-start", flexWrap: "wrap", gap: 14, marginTop: 10 }}>
          <div className="field" style={{ margin: 0 }}>
            <label>Countdown color</label>
            <div className="row" style={{ gap: 6 }}>
              <select value={timerKind} onChange={(e) => set({ timer: e.target.value === "custom" ? "#ffd040" : e.target.value })}>
                <option value="">The game's</option>
                <option value="accent">Your accent color</option>
                <option value="custom">Pick a color</option>
              </select>
              {timerKind === "custom" && <input type="color" value={w.timer} onChange={(e) => set({ timer: e.target.value })} />}
            </div>
          </div>
          <div className="field" style={{ margin: 0 }}>
            <label>Countdown size</label>
            <select value={w.timerFont} onChange={(e) => set({ timerFont: parseInt(e.target.value) })}>
              <option value={0}>The game's</option>
              <option value={1}>Small</option>
              <option value={2}>Medium</option>
              <option value={3}>Large</option>
              <option value={4}>Larger</option>
            </select>
          </div>
          {!w.frame && (
            <div className="field" style={{ margin: 0 }}>
              <label>Title bar</label>
              <select value={w.titlebar} onChange={(e) => set({ titlebar: e.target.value })}>
                <option value="show">Always shown</option>
                <option value="locked">Hidden while the window is locked</option>
              </select>
            </div>
          )}
        </div>
      )}
      {!ours && (
        <p className="small muted" style={{ marginTop: 8 }}>
          The game's own layouts, as they are. Pick one of the others to design the window.
        </p>
      )}
      <div style={{ marginTop: 8 }}>
        <Check label="Draw a frame around the window" checked={w.frame} onChange={(v) => set({ frame: v })} />
      </div>
    </div>
  );
}

const BAG_DEFAULT_COLORS = ["#a855ff", "#ff46d6", "#28c8ff", "#34e8b2", "#ffb830", "#ff2e6e", "#466eff", "#a0ff3c", "#ff8030", "#ce96ff", "#28e6e6", "#ff78aa"];
/// Heraldic tinctures, as in the fantasy themes: gules, azure, vert, or, purpure, argent,
/// tenne, celeste, murrey, brunatre, eau, rose.
const BAG_CLASSIC_COLORS = ["#c42228", "#285ac8", "#2e9642", "#dcb034", "#8238a4", "#c4cad4", "#d27422", "#70ace2", "#962860", "#80562c", "#22968c", "#e27896"];

function BagsSection(p: Props) {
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

function FantasyCard(
  p: Props & {
    start: (kind: string, preset: string | null, texture?: string) => Promise<void>;
    groups: Record<string, PalettePreset[]>;
    isDefault: boolean;
    picked: boolean;
  },
) {
  const r = p.recipe;
  const isFantasy = p.picked && r.background.material === "fantasy";
  const [texture, setTexture] = useState(isFantasy ? r.background.texture : "leather");
  const [tiles, setTiles] = useState<import("../api").TextureTile[]>([]);
  const key = JSON.stringify([r.palette, r.background.colors, r.background.brightness]);
  useEffect(() => {
    const t = setTimeout(
      () =>
        api
          .fantasyTiles(r)
          .then(setTiles)
          .catch(() => {}),
      250,
    );
    return () => clearTimeout(t);
  }, [key]); // eslint-disable-line react-hooks/exhaustive-deps
  const pick = (t: string) => {
    setTexture(t);
    if (isFantasy) p.setRecipe({ ...r, background: { ...r.background, texture: t, colors: null, colorMode: "", detailAmount: null } });
  };
  const thumb = tiles.find((t) => t.id === texture)?.thumb;
  return (
    <div className="card">
      <h3>Fantasy</h3>
      <p className="small muted">
        Textured window backgrounds from the Heraldry, Reliquary and Mythos themes, with simple borders and metal title bars set with a gem. Pick a texture,
        then a color set.
      </p>
      <div className="row" style={{ marginTop: 10, alignItems: "flex-start" }}>
        <div className="field" style={{ margin: 0 }}>
          <label>Background texture</label>
          <select value={texture} onChange={(e) => pick(e.target.value)} style={{ minWidth: 220 }}>
            {(tiles.length ? tiles : [{ id: "leather", label: "Worn leather" } as import("../api").TextureTile]).map((t) => (
              <option key={t.id} value={t.id}>
                {t.label}
              </option>
            ))}
          </select>
          <span className="small faint">{tiles.find((t) => t.id === texture)?.desc}</span>
        </div>
        <div className="grow" />
        {thumb ? (
          <img src={thumb} alt="" style={{ width: 96, height: 96, borderRadius: 6, border: "1px solid var(--line)" }} />
        ) : (
          <div style={{ width: 96, height: 96 }} />
        )}
      </div>
      <div className="presets" style={{ marginTop: 12 }}>
        {(p.groups["Fantasy"] ?? []).map((pr) => (
          <button
            key={pr.id}
            className={`preset ${isFantasy && r.palette.preset === pr.id ? "active" : ""}`}
            onClick={() => p.start("fantasy", pr.id, texture)}
          >
            <div className="bar" style={{ background: `linear-gradient(90deg, ${pr.main} 0 60%, ${pr.accent} 60%)` }} />
            <div className="nm">{pr.name}</div>
          </button>
        ))}
      </div>
      <div className="notice small">
        The texture's colors follow the color set you pick. In Customize → Backgrounds you can switch textures and change each color (surface, shadow, veins or
        lines) and how bright the details are.
      </div>
    </div>
  );
}

function OutputFileReader({ game, onPick }: { game: string | null; onPick: (inv: number[], bank: number[]) => void }) {
  const [files, setFiles] = useState<import("../api").OutputFile[] | null>(null);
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

// id, caption, description, group (ids and order match the engine's STAT_ROWS)
const STAT_ROWS: [string, string, string, string][] = [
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
const SLOT_OPTS: [number, string, string][] = [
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
const SLOT_GROUPS = ["Weapons", "Armor", "Jewelry and more", "Bags"];
const STAT_GROUPS = ["Combat", "Health and regen", "Attributes", "Resists", "Spells and shielding", "Other"];
const STAT_SAMPLE: Record<string, string> = {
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

const CURSOR_WEAPONS: [string, string][] = [
  ["sword", "Sword"],
  ["rapier", "Rapier"],
  ["greatsword", "Greatsword"],
  ["dagger", "Dagger"],
  ["mace", "Mace"],
  ["axe", "Axe"],
  ["staff", "Staff"],
  ["wand", "Wand"],
  ["arrow", "Arrow"],
  ["scimitar", "Scimitar"],
  ["scythe", "Scythe"],
  ["spear", "Spear"],
  ["fist", "Fist"],
  ["claw", "Claws"],
];
const CLASS_WEAPON: Record<string, string> = {
  warrior: "sword",
  cleric: "mace",
  paladin: "sword",
  ranger: "arrow",
  shadowknight: "greatsword",
  druid: "scimitar",
  monk: "fist",
  bard: "rapier",
  rogue: "dagger",
  shaman: "spear",
  necromancer: "scythe",
  wizard: "staff",
  magician: "staff",
  enchanter: "wand",
  beastlord: "claw",
  berserker: "axe",
};

const SIGILS: [string, string][] = [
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
const CLASS_SIGIL: Record<string, string> = {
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

function BarColors(p: Props) {
  const r = p.recipe;
  const g = r.gauges;
  const setG = (o: Partial<typeof g>) => p.setRecipe({ ...r, gauges: { ...g, ...o } });
  // what the casting, experience, AA and target of target bars look like until a color is picked
  const [auto, setAuto] = useState(["#820082", "#dc9600", "#339633", "#00643c"]);
  const t = g.target ?? { colors: "player" };
  const setT = (o: Partial<TargetBars>) => setG({ target: { ...t, ...o } });
  const gb = g.group ?? { colors: "player" };
  const setGB = (o: Partial<GroupBars>) => setG({ group: { ...gb, ...o } });
  const look = JSON.stringify([r.look.gauges, r.look.text, r.palette]);
  useEffect(() => {
    let live = true;
    api
      .barDefaults(r)
      .then((v) => {
        if (live) setAuto(v);
      })
      .catch(() => {});
    return () => {
      live = false;
    };
    // only when the look changes: `look` covers every part of `r` the defaults depend on
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [look]);
  const reset = async () => {
    const d = (await api.defaultRecipe()).gauges;
    setG({
      hp: d.hp,
      mana: d.mana,
      endurance: d.endurance,
      casting: null,
      exp: null,
      aa: null,
      target: { ...d.target!, colors: t.colors },
      group: { ...d.group!, colors: gb.colors },
    });
  };
  const casting = g.casting ?? auto[0];
  return (
    <div className="card">
      <h3>Bar colors</h3>
      <p className="small muted">
        Your health color is also used for pet health bars, so every health bar matches. The casting bar is the one that covers your mana bar while you cast.
      </p>
      <h4 className="barhead">Player Window</h4>
      <div className="row" style={{ marginTop: 6 }}>
        <ColorInput label="Health" value={g.hp} onChange={(v) => setG({ hp: v })} />
        <ColorInput label="Mana" value={g.mana} onChange={(v) => setG({ mana: v })} />
        <ColorInput label="Endurance" value={g.endurance} onChange={(v) => setG({ endurance: v })} />
      </div>
      <div className="row" style={{ marginTop: 10 }}>
        <ColorInput label="Casting" value={casting} onChange={(v) => setG({ casting: v })} />
        <ColorInput label="Experience" value={g.exp ?? auto[1]} onChange={(v) => setG({ exp: v })} />
        <ColorInput label="AA" value={g.aa ?? auto[2]} onChange={(v) => setG({ aa: v })} />
      </div>
      <h4 className="barhead">Target Window</h4>
      <label className="check">
        <input type="radio" checked={t.colors !== "custom"} onChange={() => setT({ colors: "player" })} />
        <span>
          Use Player Info Colors <span className="small muted">(health, mana, endurance and casting match your player window)</span>
        </span>
      </label>
      <label className="check">
        <input type="radio" checked={t.colors === "custom"} onChange={() => setT({ colors: "custom" })} />
        <span>Custom Colors</span>
      </label>
      {t.colors === "custom" && (
        <div className="row" style={{ marginTop: 6 }}>
          <ColorInput label="Health" value={t.hp ?? g.hp} onChange={(v) => setT({ hp: v })} />
          <ColorInput label="Mana" value={t.mana ?? g.mana} onChange={(v) => setT({ mana: v })} />
          <ColorInput label="Endurance" value={t.endurance ?? g.endurance} onChange={(v) => setT({ endurance: v })} />
          <ColorInput label="Target of target" value={t.tot ?? auto[3] ?? "#00643c"} onChange={(v) => setT({ tot: v })} />
          <ColorInput label="Casting" value={t.casting ?? casting} onChange={(v) => setT({ casting: v })} />
        </div>
      )}
      <h4 className="barhead">Group Window</h4>
      <label className="check">
        <input type="radio" checked={gb.colors !== "custom"} onChange={() => setGB({ colors: "player" })} />
        <span>
          Use Player Info Colors <span className="small muted">(every member's bars match your player window)</span>
        </span>
      </label>
      <label className="check">
        <input type="radio" checked={gb.colors === "custom"} onChange={() => setGB({ colors: "custom" })} />
        <span>Custom Colors</span>
      </label>
      {gb.colors === "custom" && (
        <div className="row" style={{ marginTop: 6 }}>
          <ColorInput label="Health" value={gb.hp ?? g.hp} onChange={(v) => setGB({ hp: v })} />
          <ColorInput label="Mana" value={gb.mana ?? g.mana} onChange={(v) => setGB({ mana: v })} />
          <ColorInput label="Endurance" value={gb.endurance ?? g.endurance} onChange={(v) => setGB({ endurance: v })} />
          <ColorInput label="Pet health" value={gb.pet ?? gb.hp ?? g.hp} onChange={(v) => setGB({ pet: v })} />
        </div>
      )}
      <div className="row" style={{ marginTop: 12 }}>
        <button className="btn small" onClick={reset}>
          Reset colors
        </button>
      </div>
    </div>
  );
}

function SpellbookSection(p: Props) {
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

const PANEL_OPTS: [string, string, string][] = [
  ["right", "Small, on the right", "Beside the bars"],
  ["left", "Small, on the left", "Beside the bars"],
  ["below", "Large, below", "Two columns, room for every stat"],
  ["above", "Large, above", "Two columns, room for every stat"],
  ["none", "No stats panel", "Just the bars"],
];
const BUFF_OPTS: [string, string][] = [
  ["top", "On top"],
  ["bottom", "On the bottom"],
  ["off", "Off"],
];
const BUFF_SIZE_OPTS: [string, string][] = [
  ["0", "Regular"],
  ["30", "Large"],
  ["36", "Extra large"],
];
/** Like the game's own layouts and their "Large ... Indicator" versions. */
const BORDER_OPTS: [string, string][] = [
  ["regular", "Regular"],
  ["large", "Large"],
];
const ATTACK_STYLE_OPTS: [string, string][] = [
  ["text", "Text"],
  ["swords", "Swords, gold hilts"],
  ["swords_red", "Swords, all red"],
];

/** Buff placements that work with a stats panel: below needs them on top, above needs them below. */
function buffAllowed(panel: string, buffs: string) {
  return !(panel === "below" && buffs === "bottom") && !(panel === "above" && buffs === "top");
}

const FORGE_LAYOUT_NOTE =
  "Every entry in this window's right-click menu becomes an EQL Forge layout: the first one is what you set up here and the others are handy variations of it. They can all be resized.";
const layoutNote = () =>
  `${FORGE_LAYOUT_NOTE} ${isWeb() ? "If the window opens at an odd size, drag its edges." : "If the window opens at an odd size, use Reset window sizes after building."}`;

function PlayerSection(p: Props & { part: "player" | "target" | "pet" | "buffs" }) {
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

function StatsMock({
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

const WINDOW_GROUPS: [string, string, string][] = [
  ["chat", "Chat windows", "Every chat window and its tabs"],
  ["hotbars", "Hotbars", "All hotbutton bars"],
  ["player", "Player, target and group", "Player, target, target of target, group, pet and extended target windows"],
  ["inventory", "Inventory and bank", "Inventory, bank and shared bank windows"],
  ["spells", "Spells and buffs", "Spell gem bar, buff and song windows"],
];
const NEBULAS: [string, string][] = [
  ["original", "Original nebula"],
  ["void", "Deep void"],
  ["dense", "Dense nebula"],
  ["starfield", "Starfield"],
  ["lanes", "Dust lanes"],
  ["haze", "Soft haze"],
];
const TEXTURES: [string, string][] = [
  ["leather", "Worn leather"],
  ["marble", "Veined marble"],
  ["plate", "Hammered plate"],
  ["stone", "Cracked stone"],
  ["bark", "Mossy bark"],
  ["wood", "Lacquered wood"],
  ["damask", "Damask cloth"],
  ["hide", "Painted hide"],
  ["starchart", "Star chart"],
  ["fur", "Striped fur"],
];
const GROUP_START: Record<string, [string, string]> = {
  chat: ["#16a34a", "#84cc16"],
  hotbars: ["#dc2626", "#f97316"],
  player: ["#2563eb", "#38bdf8"],
  inventory: ["#a16207", "#facc15"],
  spells: ["#7c3aed", "#ec4899"],
};

function ExperimentalSection(p: Props) {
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
function WindowSizes(p: { game: string; skin: string }) {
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

function BuildStep(p: Props & { autoBuild: number }) {
  const r = p.recipe;
  const [problems, setProblems] = useState<string[]>([]);
  const [progress, setProgress] = useState<{ fraction: number; message: string } | null>(null);
  const [report, setReport] = useState<BuildReport | null>(null);
  const [error, setError] = useState<string | null>(null);
  const exists = p.install?.skins.some((s) => s.toLowerCase() === r.name.toLowerCase());
  const forged = p.install?.forged.some((s) => s.toLowerCase() === r.name.toLowerCase());

  useEffect(() => {
    api
      .validateRecipe(r)
      .then((v) =>
        setProblems(
          p.uiNames.some((n) => n.toLowerCase() === r.name.toLowerCase())
            ? [...v, `You already have a UI called ${r.name}. Rename this one on the Starting look page.`]
            : v,
        ),
      )
      .catch(() => {});
  }, [r]); // eslint-disable-line react-hooks/exhaustive-deps

  useEffect(() => {
    const un = listen<{ fraction: number; message: string }>("build-progress", (e) => setProgress(e.payload));
    return () => {
      un.then((f) => f());
    };
  }, []);

  const build = async () => {
    if (!p.game) return;
    if ((p.dirty || !p.savedId) && !(await p.save())) return;
    setError(null);
    setReport(null);
    setProgress({ fraction: 0, message: "Starting" });
    try {
      setReport(await api.buildSkin(p.game, r));
      await p.markBuilt();
      await p.refreshInstall();
    } catch (e) {
      setError(errText(e));
    } finally {
      setProgress(null);
    }
  };

  // the Build button in the editing box: start once the checks are in
  const autoRan = useRef(0);
  useEffect(() => {
    if (!p.autoBuild || autoRan.current === p.autoBuild || progress) return;
    const t = setTimeout(() => {
      autoRan.current = p.autoBuild;
      if (problems.length === 0 && !(exists && !forged)) build();
    }, 300);
    return () => clearTimeout(t);
  }, [p.autoBuild, problems]); // eslint-disable-line react-hooks/exhaustive-deps

  const [shareMsg, setShareMsg] = useState<{ kind: string; text: string } | null>(null);
  const [zipProgress, setZipProgress] = useState<{ fraction: number; message: string } | null>(null);
  useEffect(() => {
    const un = listen<{ fraction: number; message: string }>("export-progress", (e) => setZipProgress(e.payload));
    return () => {
      un.then((f) => f());
    };
  }, []);
  const shareRecipe = async () => {
    const f = await save({ defaultPath: `${r.name}.eqlforge`, filters: [{ name: "EQL Forge recipe", extensions: ["eqlforge"] }] });
    if (!f) return;
    try {
      await api.exportShare(p.game, r, f);
      setShareMsg({ kind: "ok", text: `Saved ${f}. Anyone with EQL Forge can double-click it to open your UI.` });
    } catch (e) {
      setShareMsg({ kind: "bad", text: errText(e) });
    }
  };
  const exportZip = async () => {
    if (!p.game) return;
    const f = await save({ defaultPath: `${r.name}.zip`, filters: [{ name: "Zip", extensions: ["zip"] }] });
    if (!f) return;
    setShareMsg(null);
    setZipProgress({ fraction: 0, message: "Starting" });
    try {
      const rep = await api.exportUiZip(p.game, r, f);
      setShareMsg({
        kind: "ok",
        text: `Saved ${f} (${rep.kept} files; ${rep.skipped} unchanged game files left out). Players extract it into uifiles; no app needed.`,
      });
    } catch (e) {
      setShareMsg({ kind: "bad", text: errText(e) });
    } finally {
      setZipProgress(null);
    }
  };

  return (
    <>
      <h2>Build &amp; install</h2>
      <p className="lead">
        Your UI is written as a new folder in the game's <code>uifiles</code> folder. The game's own UI files are never changed.
      </p>
      <div className="card">
        <p>
          Building <b>{r.name}</b> <span className="small faint">(rename it on the Starting look page)</span>. It's saved to My UIs first.
        </p>
        {exists && !forged && (
          <div className="notice bad">
            A UI called <b>{r.name}</b> already exists and wasn't made by EQL Forge. Pick another name so it isn't replaced.
          </div>
        )}
        {forged && (
          <div className="notice">
            This replaces the <b>{r.name}</b> you built before.
          </div>
        )}
        {problems.map((x) => (
          <div className="notice bad" key={x}>
            {x}
          </div>
        ))}
        <div className="row" style={{ marginTop: 14 }}>
          <button className="btn primary big" disabled={!!progress || problems.length > 0 || (exists && !forged)} onClick={build}>
            {progress ? "Building…" : forged ? "Rebuild my UI" : "Build my UI"}
          </button>
        </div>
        {progress && (
          <div style={{ marginTop: 14 }}>
            <div className="progress">
              <div style={{ width: `${Math.round(progress.fraction * 100)}%` }} />
            </div>
            <div className="small muted" style={{ marginTop: 6 }}>
              {progress.message}…
            </div>
          </div>
        )}
        {error && <div className="notice bad">{error}</div>}
      </div>

      {(r.playerWindow.statsLayout || buffWinsChanged(r.playerWindow)) && p.game && <WindowSizes game={p.game} skin={r.name} />}

      <div className="card">
        <h3>Share</h3>
        <div className="row" style={{ alignItems: "flex-start" }}>
          <div className="grow">
            <button className="btn" onClick={shareRecipe}>
              Share recipe…
            </button>
            <p className="small muted">
              A small <code>.eqlforge</code> file with your settings and images. Friends with EQL Forge double-click it, and it's built from their own game
              files, so it keeps working after patches. Best way to share.
            </p>
          </div>
          <div className="grow">
            <button className="btn" disabled={!!zipProgress || problems.length > 0} onClick={exportZip}>
              Export UI zip…
            </button>
            <p className="small muted">
              The finished UI in a zip, for players without EQL Forge: they extract it into <code>uifiles</code>. It's a snapshot of today's game files, so it
              can go out of date after a patch. Your recipe is inside, so EQL Forge users can rebuild it.
            </p>
          </div>
        </div>
        {zipProgress && (
          <div style={{ marginTop: 10 }}>
            <div className="progress">
              <div style={{ width: `${Math.round(zipProgress.fraction * 100)}%` }} />
            </div>
            <div className="small muted" style={{ marginTop: 6 }}>
              {zipProgress.message}…
            </div>
          </div>
        )}
        {shareMsg && <div className={`notice small ${shareMsg.kind}`}>{shareMsg.text}</div>}
      </div>

      {report && (
        <div className="card">
          <h3>Done!</h3>
          <div className="notice ok">
            Wrote {report.files} files to <span className="mono small">{report.folder}</span>.
          </div>
          {report.skipped.length > 0 && <div className="notice warn small">{skippedText(report.skipped)}</div>}
          {report.warnings
            .filter((w) => !report.skipped.some((s) => w.startsWith(`${s} skipped:`)))
            .map((w) => (
              <div className="notice warn small" key={w}>
                {w}
              </div>
            ))}
          <p>
            <b>To use it in game</b>, type:
          </p>
          <p>
            <code>/loadskin {r.name} 1</code> &nbsp;<span className="muted small">keeps your window positions</span>
          </p>
          {r.hudLayouts && (
            <p>
              <code>/loadskin {r.name} 0</code> &nbsp;<span className="muted small">uses EQL Forge's designed layout (resets window positions)</span>
            </p>
          )}
          <div className="notice small">
            If chat windows go missing after loading a UI, camp to the character screen and log back in instead of using <code>/loadskin</code> again.
          </div>
          <div className="row">
            <button className="btn" onClick={() => revealItemInDir(report.folder).catch(() => {})}>
              Open the folder
            </button>
          </div>
          <details style={{ marginTop: 10 }}>
            <summary className="small muted">Build details</summary>
            <pre className="small mono muted" style={{ whiteSpace: "pre-wrap" }}>
              {report.log.join("\n")}
            </pre>
          </details>
        </div>
      )}
    </>
  );
}
