import { useEffect, useMemo, useRef, useState } from "react";
import { open, save } from "@tauri-apps/plugin-dialog";
import { openPath } from "@tauri-apps/plugin-opener";
import { listen } from "@tauri-apps/api/event";
import { api, AppInfo, BuildReport, InstallInfo, PalettePreset, Recipe, SharedFile, WindowLook, errText } from "../api";
import { askUser, Check, ColorInput } from "../widgets";

type Step = "game" | "look" | "customize" | "build";
type Section =
  | "colors" | "background" | "frames" | "titles" | "buttons" | "slots" | "gauges" | "art"
  | "cursors" | "ring" | "bags" | "compass" | "player" | "spellbook" | "layout" | "experimental";

const SECTIONS: { id: Section; label: string; key: string }[] = [
  { id: "colors", label: "Colors", key: "palette" },
  { id: "background", label: "Backgrounds", key: "background" },
  { id: "frames", label: "Borders", key: "frames" },
  { id: "titles", label: "Title bars", key: "titles" },
  { id: "buttons", label: "Buttons & icons", key: "buttons" },
  { id: "slots", label: "Item slots & hotbuttons", key: "slots" },
  { id: "gauges", label: "Health & mana bars", key: "gauges" },
  { id: "art", label: "Window art & text", key: "art" },
  { id: "cursors", label: "Cursors", key: "cursors" },
  { id: "ring", label: "Target ring", key: "targetRing" },
  { id: "bags", label: "Bags & bank", key: "bags" },
  { id: "compass", label: "Compass & clock", key: "compass" },
  { id: "player", label: "Player & pet windows", key: "playerWindow" },
  { id: "spellbook", label: "Spellbook", key: "spellbook" },
  { id: "layout", label: "Window layout", key: "hudLayouts" },
  { id: "experimental", label: "Experimental", key: "windows" },
];

interface Props {
  info: AppInfo;
  presets: PalettePreset[];
  game: string | null;
  install: InstallInfo | null;
  chooseGame: (path: string) => Promise<InstallInfo>;
  recipe: Recipe;
  setRecipe: (r: Recipe) => void;
  refreshInstall: () => Promise<unknown>;
  /** Edits not yet built or saved. */
  dirty: boolean;
  /** Load a whole recipe, asking first if unsaved edits would be lost. */
  replaceRecipe: (r: Recipe, what: string) => Promise<boolean>;
  /** The current recipe was built or saved. */
  markSaved: () => void;
  pendingFile?: string | null;
  clearPendingFile?: () => void;
  myPresets?: PalettePreset[];
  reloadMyPresets?: () => void;
  missing?: string[];
}

export default function Forge(props: Props) {
  const [myPresets, setMyPresets] = useState<PalettePreset[]>([]);
  const [missing, setMissing] = useState<string[]>([]);
  const reloadMyPresets = () => { api.listMyPresets().then(setMyPresets).catch(() => {}); };
  useEffect(reloadMyPresets, []);
  const imgKey = JSON.stringify(props.recipe.background);
  useEffect(() => {
    api.missingImages(props.recipe).then(setMissing).catch(() => setMissing([]));
  }, [imgKey]); // eslint-disable-line react-hooks/exhaustive-deps
  const p: Props = { ...props, myPresets, reloadMyPresets, missing };
  const [step, setStep] = useState<Step>(p.install?.ok ? "look" : "game");
  useEffect(() => {
    if (props.pendingFile && p.install?.ok) setStep("look");
  }, [props.pendingFile]); // eslint-disable-line react-hooks/exhaustive-deps
  const [section, setSection] = useState<Section>("colors");
  const ready = !!p.install?.ok;
  const impl = (k: string) => p.info.implemented.includes(k);

  const go = (s: Step) => {
    if (!ready && s !== "game") return;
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
        <div className="editing">
          <div className="faint small">Editing</div>
          <div className="ellipsis" title={p.recipe.name}>{p.recipe.name}</div>
          <div className={`small ${p.dirty ? "warnc" : "faint"}`}>{p.dirty ? "● Unsaved changes" : "Saved"}</div>
        </div>
        <StepBtn n={1} label="Game folder" sub={ready ? "Found" : "Choose it first"} active={step === "game"} done={ready} onClick={() => go("game")} />
        <StepBtn n={2} label="Starting look" sub="Pick a style" active={step === "look"} done={false} onClick={() => go("look")} />
        <StepBtn n={3} label="Customize" sub="Colors & features" active={step === "customize"} done={false} onClick={() => go("customize")} />
        {step === "customize" && (
          <div className="substeps">
            {SECTIONS.map((s) => (
              <button key={s.id} className={`substep ${section === s.id ? "active" : ""}`} onClick={() => setSection(s.id)}>
                {s.label}
              </button>
            ))}
          </div>
        )}
        <StepBtn n={4} label="Build & install" sub="Write your UI" active={step === "build"} done={false} onClick={() => go("build")} />
      </aside>

      <section className="content">
        <div className="section">
          {ready && step !== "game" && missing.length > 0 && (
            <div className="notice bad">
              Your custom background image is missing ({missing.join(", ")}). The preview uses the nebula instead, and building is blocked until you fix it.
              <div className="row" style={{ marginTop: 8 }}>
                <button className="btn small" onClick={() => { setStep("customize"); setSection("background"); }}>Fix it in Backgrounds</button>
              </div>
            </div>
          )}
          {step === "game" && <GameStep {...p} next={() => setStep("look")} />}
          {step === "look" && <LookStep {...p} next={() => setStep("customize")} />}
          {step === "customize" && <Customize {...p} section={section} impl={impl} />}
          {step === "build" && <BuildStep {...p} />}
          {step !== "game" && step !== "build" && (
            <div className="row" style={{ marginTop: 20 }}>
              {step === "customize" && SECTIONS.findIndex((x) => x.id === section) > 0 && (
                <button className="btn" onClick={() => setSection(SECTIONS[SECTIONS.findIndex((x) => x.id === section) - 1].id)}>Back</button>
              )}
              {(() => {
                const i = SECTIONS.findIndex((x) => x.id === section);
                const next = step === "customize" && i < SECTIONS.length - 1 ? SECTIONS[i + 1] : null;
                // Experimental is opt-in: the section before it goes straight to building
                const toBuild = step === "customize" && (!next || next.id === "experimental");
                const top = () => document.querySelector(".content")?.scrollTo({ top: 0 });
                return (
                  <>
                    <button className="btn primary" onClick={() => {
                      if (step === "look") {
                        setSection(SECTIONS[0].id);
                        setStep("customize");
                      } else if (toBuild) setStep("build");
                      else if (next) setSection(next.id);
                      top();
                    }}>
                      {step === "look" ? "Next: customize" : toBuild ? "Next: build & install" : `Next: ${next!.label}`}
                    </button>
                    {next?.id === "experimental" && (
                      <button className="btn" onClick={() => { setSection("experimental"); top(); }}>Experimental options</button>
                    )}
                  </>
                );
              })()}
              {step === "customize" && <span className="hint">Section {SECTIONS.findIndex((x) => x.id === section) + 1} of {SECTIONS.length}</span>}
            </div>
          )}
        </div>
      </section>

      {previewOpen ? (
        <aside className="previewcol">
          <div className="previewhead">
            <h3>Preview</h3>
            <button className="btn small" title="Hide the preview to make room" onClick={togglePreview}>Hide ›</button>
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

function StepBtn(p: { n: number; label: string; sub: string; active: boolean; done: boolean; onClick: () => void }) {
  return (
    <button className={`step ${p.active ? "active" : ""} ${p.done ? "done" : ""}`} onClick={p.onClick}>
      <span className="num">{p.done ? "✓" : p.n}</span>
      <span>
        <div className="lbl">{p.label}</div>
        <div className="sub">{p.sub}</div>
      </span>
    </button>
  );
}

const METALS: [string, string, string, string][] = [
  ["gold", "Gold", "#966420", "#e2b65c"], ["silver", "Silver", "#808894", "#c8d0dc"], ["steel", "Steel", "#606872", "#a8b0bc"],
  ["bronze", "Bronze", "#804e26", "#c88c4e"], ["copper", "Copper", "#964626", "#d87e50"], ["brass", "Brass", "#8c7230", "#d4ba64"],
  ["darkiron", "Dark iron", "#38363c", "#6c6a72"], ["bone", "Bone", "#94866c", "#d4cab2"], ["rust", "Rust", "#6c381c", "#aa643a"],
  ["verdigris", "Verdigris", "#427662", "#80b496"], ["gunmetal", "Gunmetal", "#464c56", "#808894"], ["moonsilver", "Moonsilver", "#6c6c96", "#beb4de"],
];
const CLASS_METAL: Record<string, string> = {
  warrior: "steel", cleric: "gold", paladin: "silver", ranger: "bronze", shadowknight: "darkiron", druid: "verdigris", monk: "brass", bard: "gold",
  rogue: "gunmetal", shaman: "bone", necromancer: "bone", wizard: "silver", magician: "copper", enchanter: "moonsilver", beastlord: "bone", berserker: "rust",
};

/** Trim metal for the metal title bars; "" follows the Fantasy class. */
function MetalPicker(p: Props) {
  const r = p.recipe;
  const cls = r.palette.preset.startsWith("fantasy-") ? r.palette.preset.slice(8) : "";
  const auto = CLASS_METAL[cls] ?? "gold";
  const autoName = METALS.find((m) => m[0] === auto)![1];
  const cur = r.frames.metal || "";
  const swatch = (id: string) => { const m = METALS.find((x) => x[0] === id)!; return `linear-gradient(180deg, ${m[3]}, ${m[2]})`; };
  const pick = (id: string) => p.setRecipe({ ...r, frames: { ...r.frames, metal: id } });
  return (
    <div className="card">
      <h3>Metal</h3>
      <p className="small muted">One metal for every Fantasy metal part (title bars, icons, item slots, the grimoire spellbook). Gems use your accent color; faces and panels are dark pieces of your window texture.</p>
      <div className="presets" style={{ marginTop: 10 }}>
        <button className={`preset ${cur === "" ? "active" : ""}`} onClick={() => pick("")}>
          <div className="bar" style={{ background: swatch(auto) }} />
          <div className="nm">Auto ({autoName})</div>
        </button>
        {METALS.map(([id, name]) => (
          <button key={id} className={`preset ${cur === id ? "active" : ""}`} onClick={() => pick(id)}>
            <div className="bar" style={{ background: swatch(id) }} />
            <div className="nm">{name}</div>
          </button>
        ))}
      </div>
      <p className="hint" style={{ marginTop: 8 }}>{cls ? `Auto uses the metal your Fantasy class had in Heraldry.` : "Auto uses gold. Pick a Fantasy color set to match a class's metal."}</p>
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
        {img ? <img src={img} alt={title} /> : <div className="preview-empty" style={{ aspectRatio: "560/300" }}>Building close-up…</div>}
        {busy && img && <span className="busy">Updating…</span>}
      </div>
    </div>
  );
}

/** Animated liquid bars in the player's bar colors. */
function LiquidPreview({ recipe }: { recipe: Recipe }) {
  const [frames, setFrames] = useState<string[]>([]);
  const [i, setI] = useState(0);
  const key = `${recipe.gauges.hp}${recipe.gauges.mana}${recipe.gauges.endurance}`;
  useEffect(() => {
    let live = true;
    const t = setTimeout(() => api.liquidFrames(recipe).then((f) => live && setFrames(f)).catch(() => {}), 250);
    return () => { live = false; clearTimeout(t); };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [key]);
  useEffect(() => {
    if (frames.length < 2) return;
    const t = setInterval(() => setI((x) => (x + 1) % frames.length), 210);
    return () => clearInterval(t);
  }, [frames]);
  if (!frames.length) return null;
  return (
    <div style={{ marginTop: 10 }}>
      <div className="small muted" style={{ marginBottom: 4 }}>{recipe.gauges.liquid ? "Your liquid bars:" : "What liquid bars look like (turn them on above):"}</div>
      <img src={frames[i % frames.length]} alt="Liquid bars" style={{ display: "block", borderRadius: 6, border: "1px solid var(--line)", maxWidth: "100%" }} />
    </div>
  );
}

function TintStrength({ L, setLook, note }: { L: Recipe["look"]; setLook: (p: Partial<Recipe["look"]>) => void; note?: string }) {
  return (
    <div className="card">
      <div className="row">
        <span className="lbl2">Tint strength</span>
        <input type="range" min={0.15} max={1} step={0.05} value={L.tintStrength} onChange={(e) => setLook({ tintStrength: parseFloat(e.target.value) })} />
        <span className="small muted">{Math.round(L.tintStrength * 100)}%</span>
        {note && <span className="small faint">{note}</span>}
      </div>
    </div>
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

  if (!game) return <div className="preview-frame"><div className="preview-empty">Choose your game folder to see a preview built from your own files.</div></div>;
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
function GameStep(p: Props & { next: () => void }) {
  const [found, setFound] = useState<InstallInfo[] | null>(null);
  const [checking, setChecking] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);

  useEffect(() => {
    api.detectInstalls().then(setFound).catch(() => setFound([]));
  }, []);

  const pick = async (path: string) => {
    setChecking(true);
    setProblem(null);
    try {
      const i = await p.chooseGame(path);
      if (!i.ok) setProblem(i.problem);
    } catch (e) {
      setProblem(errText(e));
    } finally {
      setChecking(false);
    }
  };

  const browse = async () => {
    const d = await open({ directory: true, title: "Choose your EverQuest Legends folder (the one with eqgame.exe)" });
    if (typeof d === "string") pick(d);
  };

  return (
    <>
      <h2>Where is EverQuest Legends?</h2>
      <p className="lead">EQL Forge builds your UI from the game's own files, so it needs the game folder: the one that has <code>eqgame.exe</code> and a <code>uifiles</code> folder in it.</p>

      {p.install?.ok && (
        <div className="notice ok">
          Using <b>{p.install.path}</b>. Found {p.install.skins.length} UI skins
          {p.install.characters.length > 0 && <> and settings for {p.install.characters.join(", ")}</>}.
        </div>
      )}

      <div className="card">
        <h3>Found on this computer</h3>
        {found === null ? (
          <p className="muted">Looking…</p>
        ) : found.length === 0 ? (
          <p className="muted">Nothing found in the usual places. Use <b>Browse</b> below.</p>
        ) : (
          <div className="list">
            {found.map((f) => (
              <div className={`item ${p.game === f.path ? "sel" : ""}`} key={f.path}>
                <span className={`dot ${f.ok ? "ok" : ""}`} />
                <span className="grow ellipsis mono small" title={f.path}>{f.path}</span>
                <button className="btn small" disabled={checking} onClick={() => pick(f.path)}>{p.game === f.path ? "In use" : "Use this"}</button>
              </div>
            ))}
          </div>
        )}
        <div className="row" style={{ marginTop: 12 }}>
          <button className="btn" onClick={browse} disabled={checking}>Browse…</button>
          <span className="hint">On Linux, the game is usually inside a Wine or Lutris folder, under <code>drive_c</code>.</span>
        </div>
        {problem && <div className="notice bad">{problem}</div>}
      </div>

      {p.install?.ok && (
        <div className="row" style={{ marginTop: 16 }}>
          <button className="btn primary" onClick={p.next}>Next: pick a starting look</button>
        </div>
      )}
    </>
  );
}

// ------------------------------------------------------------------ step 2
function LookStep(p: Props & { next: () => void }) {
  const r = p.recipe;
  const groups = useMemo(() => {
    const g: Record<string, PalettePreset[]> = {};
    p.presets.forEach((x) => (g[x.group] ||= []).push(x));
    return g;
  }, [p.presets]);

  const isDefault = Object.entries(r.look).every(([k, v]) => k === "tintStrength" || v === "stock");
  const start = async (kind: string, preset: string | null, texture?: string) => p.setRecipe(await api.startingLook(r, kind, preset, texture));
  const choose = (pr: PalettePreset) =>
    p.setRecipe({ ...r, palette: { preset: pr.id, main: pr.main, accent: pr.accent, lightBackground: pr.lightBackground } });

  const [opened, setOpened] = useState<string | null>(null);
  const load = async (get: () => Promise<Recipe>, what: string) => {
    try {
      const r2 = await get();
      if (await p.replaceRecipe(r2, what)) {
        setOpened(r2.name);
        p.next();
      }
    } catch (e) {
      alert(errText(e));
    }
  };
  const openForged = (skin: string) => p.game && load(() => api.loadForgedRecipe(p.game!, skin), `"${skin}"`);
  const [incoming, setIncoming] = useState<SharedFile | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [msg, setMsg] = useState<{ kind: string; text: string } | null>(null);
  const readShared = async (path: string) => {
    setMsg(null);
    try {
      setIncoming(await api.readShare(path));
    } catch (e) {
      setMsg({ kind: "bad", text: errText(e) });
    }
  };
  useEffect(() => {
    if (p.pendingFile) {
      readShared(p.pendingFile);
      p.clearPendingFile?.();
    }
  }, [p.pendingFile]); // eslint-disable-line react-hooks/exhaustive-deps
  const importFile = async () => {
    const f = await open({ filters: [{ name: "EQL Forge recipe or UI zip", extensions: ["eqlforge", "zip", "json"] }] });
    if (typeof f === "string") readShared(f);
  };
  const openFolder = async () => {
    const d = await open({ directory: true, title: "Choose a UI folder made with EQL Forge (it has an EQLForge_recipe.json file)" });
    if (typeof d === "string") readShared(d);
  };
  const useIncoming = async () => {
    if (!incoming) return;
    if (await p.replaceRecipe(incoming.recipe, `"${incoming.recipe.name}"`)) {
      setIncoming(null);
      setOpened(incoming.recipe.name);
      p.next();
    }
  };
  const shareSkin = async (skin: string) => {
    if (!p.game) return;
    const f = await save({ defaultPath: `${skin}.eqlforge`, filters: [{ name: "EQL Forge recipe", extensions: ["eqlforge"] }] });
    if (!f) return;
    setBusy(`Sharing ${skin}…`);
    try {
      await api.exportShareSkin(p.game, skin, f);
      setMsg({ kind: "ok", text: `Saved ${f}. Anyone with EQL Forge can double-click it to open your UI.` });
    } catch (e) {
      setMsg({ kind: "bad", text: errText(e) });
    } finally {
      setBusy(null);
    }
  };
  const zipSkin = async (skin: string) => {
    if (!p.game) return;
    const f = await save({ defaultPath: `${skin}.zip`, filters: [{ name: "Zip", extensions: ["zip"] }] });
    if (!f) return;
    setBusy(`Packing ${skin}…`);
    try {
      const rep = await api.zipExistingUi(p.game, skin, f);
      setMsg({ kind: "ok", text: `Saved ${f} (${rep.kept} files). Extract it into uifiles to install; no app needed.` });
    } catch (e) {
      setMsg({ kind: "bad", text: errText(e) });
    } finally {
      setBusy(null);
    }
  };

  return (
    <>
      <h2>Pick a starting look</h2>
      <p className="lead">This is only a starting point. Every color and feature can be changed in the next step.</p>

      <div className="card">
        <h3>Classic</h3>
        <p className="small muted">Default is the game's own interface, untouched. The others add clean borders, buttons and slots in calm colors on a plain background.</p>
        <div className="presets" style={{ marginTop: 10 }}>
          <button className={`preset ${isDefault ? "active" : ""}`} onClick={() => start("default", null)}>
            <div className="bar" style={{ background: "linear-gradient(90deg,#2b2b2b,#555,#2b2b2b)" }} />
            <div className="nm">Default</div>
          </button>
          {(groups["Classic"] ?? []).map((pr) => (
            <button key={pr.id} className={`preset ${!isDefault && r.palette.preset === pr.id ? "active" : ""}`} onClick={() => start("classic", pr.id)}>
              <div className="bar" style={{ background: `linear-gradient(90deg, ${pr.main} 0 60%, ${pr.accent} 60%)` }} />
              <div className="nm">{pr.name}</div>
            </button>
          ))}
        </div>
      </div>

      <FantasyCard {...p} start={start} groups={groups} isDefault={isDefault} />

      <div className="card">
        <h3>Neon</h3>
        <p className="small muted">NeonNorrath: glowing borders, glass buttons, a nebula background, liquid bars, neon cursors and target ring.</p>
        <div className="presets" style={{ marginTop: 10 }}>
          {(groups["Neon"] ?? []).map((pr) => (
            <button key={pr.id} className={`preset ${!isDefault && r.palette.preset === pr.id ? "active" : ""}`} onClick={() => start("neon", pr.id)}>
              <div className="bar" style={{ background: `linear-gradient(90deg, ${pr.main} 0 60%, ${pr.accent} 60%)` }} />
              <div className="nm">{pr.name}</div>
            </button>
          ))}
        </div>
      </div>

      {(p.myPresets?.length ?? 0) > 0 && (
        <div className="card">
          <h3>My colors</h3>
          <p className="small muted">Your saved colors. They change the colors only and keep the parts you've picked.</p>
          <div className="presets" style={{ marginTop: 10 }}>
            {p.myPresets!.map((pr) => (
              <button key={pr.id} className={`preset ${r.palette.preset === pr.id ? "active" : ""}`} onClick={() => choose(pr)}>
                <div className="bar" style={{ background: `linear-gradient(90deg, ${pr.main} 0 60%, ${pr.accent} 60%)` }} />
                <div className="nm">{pr.name}</div>
              </button>
            ))}
          </div>
        </div>
      )}

      <div className="notice small">Every part (borders, title bars, buttons, backgrounds, bars and more) can be switched on or off one by one in the next step, and every color can be changed there.</div>

      <div className="card">
        <h3>Start from something you made</h3>
        {p.install && p.install.forged.length > 0 ? (
          <div className="list">
            {p.install.forged.map((s) => (
              <div className={`item ${s === r.name ? "sel" : ""}`} key={s}>
                <span className="grow">{s}{s === r.name && <span className="faint small"> (editing now)</span>}</span>
                <button className="btn small" onClick={() => openForged(s)}>Open</button>
                <button className="btn small" disabled={!!busy} title="Save a small .eqlforge file with this UI's settings and images to share" onClick={() => shareSkin(s)}>Share recipe…</button>
                <button className="btn small" disabled={!!busy} title="Zip this UI as it is now, for players without EQL Forge" onClick={() => zipSkin(s)}>Export UI zip…</button>
              </div>
            ))}
          </div>
        ) : (
          <p className="muted small">UIs you build with EQL Forge show up here, so you can change them later or rebuild them after a game patch.</p>
        )}
        {opened && <div className="notice ok small">Opened {opened}.</div>}
        {busy && <div className="notice small">{busy}</div>}
        {msg && <div className={`notice small ${msg.kind}`}>{msg.text}</div>}
        {incoming && (
          <div className="card" style={{ borderColor: "var(--gold)" }}>
            <h3>Open "{incoming.recipe.name}"?</h3>
            <p className="small muted">
              {incoming.kind === "share" ? "A shared EQL Forge recipe." : incoming.kind === "ui zip" ? "A UI zip made with EQL Forge: it will be rebuilt from your own game files." : incoming.kind === "ui folder" ? "A UI folder made with EQL Forge." : "A recipe file."}
              {" "}It only changes what you're editing; nothing is written to the game until you build.
            </p>
            {incoming.preview && <img src={incoming.preview} alt="Preview" style={{ width: "100%", borderRadius: 6, border: "1px solid var(--line)", margin: "8px 0" }} />}
            <div className="row">
              <button className="btn primary" onClick={useIncoming}>Open it</button>
              <button className="btn" onClick={() => setIncoming(null)}>Cancel</button>
            </div>
          </div>
        )}
        <p className="small muted" style={{ marginTop: 10 }}>
          Every UI made with EQL Forge keeps its settings inside its own folder (<code>EQLForge_recipe.json</code>, plus any of your own images), so it shows up here on a fresh install too. Someone shared a UI with you? Put its folder in your <code>uifiles</code> folder, or open it from wherever it is:
        </p>
        <div className="row" style={{ marginTop: 6 }}>
          <button className="btn" onClick={openFolder}>Open a UI folder…</button>
          <button className="btn" onClick={importFile}>Open a shared recipe or UI zip…</button>
        </div>
      </div>
    </>
  );
}

// ------------------------------------------------------------------ step 3
function Customize(p: Props & { section: Section; impl: (k: string) => boolean }) {
  const r = p.recipe;
  const set = (patch: Partial<Recipe>) => p.setRecipe({ ...r, ...patch });
  const sec = SECTIONS.find((s) => s.id === p.section)!;
  const L = r.look;
  const setLook = (patch: Partial<Recipe["look"]>) => set({ look: { ...L, ...patch } });
  const allStock = Object.entries(L).every(([k, v]) => k === "tintStrength" || v === "stock");

  const body = (() => {
    switch (p.section) {
      case "colors":
        return (
          <>
            {allStock && <div className="notice">Every part is still the game's own, so these colors don't show yet. They color the parts you switch on in the next sections (borders, title bars, buttons...) and anything set to "tinted".</div>}
            <div className="card">
              <h3>Main and accent colors</h3>
              <p className="small muted">The main color is used for frames and glows, the accent for highlights and pressed buttons. Health, mana, con colors and bag colors keep their own colors.</p>
              <div className="row" style={{ marginTop: 10 }}>
                <ColorInput label="Main" value={r.palette.main} onChange={(v) => set({ palette: { ...r.palette, main: v, preset: "custom" } })} />
                <ColorInput label="Accent" value={r.palette.accent} onChange={(v) => set({ palette: { ...r.palette, accent: v, preset: "custom" } })} />
              </div>
            </div>
            <SavePreset {...p} />
            <div className="card">
              <h3>Presets</h3>
              <div className="presets">
                {p.presets.map((pr) => (
                  <button key={pr.id} className={`preset ${r.palette.preset === pr.id ? "active" : ""}`}
                    onClick={() => set({ palette: { preset: pr.id, main: pr.main, accent: pr.accent, lightBackground: pr.lightBackground } })}>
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
          <PartChoice title="Bar style" value={L.gauges} onChange={(v) => setLook({ gauges: v })} options={[
            ["stock", "Game's own", "The game's flat bars."],
            ["neon", "Segmented", "Glossy bars with segment lines and a framed background."],
          ]} />
          <div className="card">
            <h3>Bar colors</h3>
            <p className="small muted">Your health color is also used for pet health bars, so every health bar matches.</p>
            <div className="row" style={{ marginTop: 10 }}>
              <ColorInput label="Health" value={r.gauges.hp} onChange={(v) => set({ gauges: { ...r.gauges, hp: v } })} />
              <ColorInput label="Mana" value={r.gauges.mana} onChange={(v) => set({ gauges: { ...r.gauges, mana: v } })} />
              <ColorInput label="Endurance" value={r.gauges.endurance} onChange={(v) => set({ gauges: { ...r.gauges, endurance: v } })} />
              <button className="btn small" onClick={async () => { const d = await api.defaultRecipe(); set({ gauges: { ...r.gauges, hp: d.gauges.hp, mana: d.gauges.mana, endurance: d.gauges.endurance } }); }}>Reset</button>
            </div>
            <div className="row" style={{ marginTop: 14 }}>
              <Check label="Liquid bars (sloshing surface and rising bubbles), works with either style" checked={r.gauges.liquid} onChange={(v) => set({ gauges: { ...r.gauges, liquid: v } })} />
            </div>
            <LiquidPreview recipe={r} />
          </div>
          </>
        );
      case "frames":
        return (
          <>
            <PartChoice title="Window borders" value={L.frames} onChange={(v) => setLook({ frames: v })} options={[
              ["stock", "Game's own", "The game's thin dark borders."],
              ["line", "Simple line border", "A clean border in your color around every window."],
              ["neon", "Neon glow", "Rounded borders with a soft outer glow and accent corners."],
            ]} />
            {L.frames !== "stock" && (
              <div className="card">
                {L.frames === "neon" && <Check label="Slow pulse on window borders" checked={r.frames.pulse} onChange={(v) => set({ frames: { ...r.frames, pulse: v } })} />}
                <div className="row" style={{ marginTop: 6 }}>
                  <Check label="Use my own border color" checked={!!r.frames.borderColor} onChange={(v) => set({ frames: { ...r.frames, borderColor: v ? r.palette.main : null } })} />
                  {r.frames.borderColor && <ColorInput label="Border" value={r.frames.borderColor} onChange={(v) => set({ frames: { ...r.frames, borderColor: v } })} />}
                </div>
                {!r.frames.borderColor && <p className="hint">Without your own color, borders use your main color from Colors.</p>}
              </div>
            )}
          </>
        );
      case "titles":
        return (
          <>
            <PartChoice title="Title bars" value={L.titles} onChange={(v) => setLook({ titles: v })} options={[
              ["stock", "Game's own", "The game's plain dark title bars."],
              ["tinted", "Game's own, custom color", "The game's flat title bars in a color you pick. Starts as your accent color (the second color in Colors)."],
              ["metal", "Fantasy metal", "Shaded metal rims, a scrollwork panel and a slowly glowing gem in your accent color, from the Heraldry themes."],
              ["neon", "Nebula band", "A slowly drifting nebula band with a colored base line."],
            ]} />
            {L.titles === "tinted" && (
              <div className="card">
                <h3>Title bar color</h3>
                <div className="row" style={{ marginTop: 6 }}>
                  <ColorInput label={r.titleBars.color ? "Your color" : "Your accent color"} value={r.titleBars.color ?? r.palette.accent}
                    onChange={(v) => set({ titleBars: { ...r.titleBars, color: v } })} />
                  {r.titleBars.color && <button className="btn small" onClick={() => set({ titleBars: { ...r.titleBars, color: null } })}>Use my accent color</button>}
                </div>
                <div className="row" style={{ marginTop: 10 }}>
                  <span className="lbl2">Brightness</span>
                  <input type="range" min={0.1} max={1} step={0.05} value={r.titleBars.brightness} onChange={(e) => set({ titleBars: { ...r.titleBars, brightness: parseFloat(e.target.value) } })} />
                  <span className="small muted">{Math.round(r.titleBars.brightness * 100)}%</span>
                  {r.titleBars.brightness !== 0.4 && <button className="btn small" onClick={() => set({ titleBars: { ...r.titleBars, brightness: 0.4 } })}>Reset</button>}
                </div>
                <p className="hint" style={{ marginTop: 6 }}>Window names are white, so darker bars read best. 100% is exactly the color you picked.</p>
              </div>
            )}
            {L.titles === "metal" && <MetalPicker {...p} />}
          </>
        );
      case "buttons":
        return (
          <>
            <PartChoice title="Buttons and checkboxes" value={L.buttons} onChange={(v) => setLook({ buttons: v })} options={[
              ["stock", "Game's own", "Includes the close and minimize buttons and spellbook page arrows."],
              ["neon", "Glass buttons", "Dark glass with a colored edge that glows on hover."],
            ]} />
            <PartChoice title="Scrollbars" value={L.scrollbars} onChange={(v) => setLook({ scrollbars: v })} options={[
              ["stock", "Game's own", "The game's scrollbars. Give them your own color below if you like."],
              ["neon", "Rounded", "Rounded arrows, a slim center line and a softly glowing thumb."],
            ]} />
            <PartColor {...p} id="scrollbars" title="Scrollbar color" desc={L.scrollbars === "neon" ? "The arrows, thumb and line." : "Tints the game's own scrollbar art."} />
            <PartChoice title="Icons" value={L.icons} onChange={(v) => setLook({ icons: v })} options={[
              ["stock", "Game's own", "Toolbar, menu bar, difficulty selector and slider bars."],
              ["neon", "Neon line icons", "Line-art toolbar icons, an EQL sign menu button, lightning difficulty rings."],
              ["metal", "Fantasy metal", "Metal medallions with engraved icons, a shield crest and coin pouch on the menu bar, numeral difficulty medallions (from the Heraldry themes)."],
            ]} />
            {L.icons === "metal" && <MetalPicker {...p} />}
            <Closeup game={p.game} recipe={r} kind="icons" title="Icons close-up" />
          </>
        );
      case "slots":
        return (
          <>
            <PartChoice title="Item slots, spell gems and hotbuttons" value={L.slots} onChange={(v) => setLook({ slots: v })} options={[
              ["stock", "Game's own", "The game's recessed boxes. Give them your own color below if you like."],
              ["neon", "Bracketed", "Corner brackets, labeled equipment slots, glowing spell gem frames."],
              ["metal", "Fantasy metal", "Metal frames with corner studs and engraved labels, gem-studded spell gem frames, metal hotbutton frames (from the Heraldry themes)."],
            ]} />
            <PartColor {...p} id="slots" title={L.slots === "metal" ? "Gem color" : "Slot color"}
              desc={L.slots === "metal" ? "The gems on spell gem frames and the hotbutton hover glow. The metal is picked in Title bars or Icons." : L.slots === "neon" ? "The brackets, labels and glows." : "Tints the game's own slot and hotbutton art."} />
            {L.slots === "metal" && <MetalPicker {...p} />}
            <Closeup game={p.game} recipe={r} kind="slots" title="Slots close-up" />
          </>
        );
      case "art":
        return (
          <>
            <PartChoice title="Everything else in the windows" value={L.chrome} onChange={(v) => setLook({ chrome: v })} options={[
              ["stock", "Game's own", "The game's gray window art."],
              ["tinted", "Tinted", "The game's own art, gently shifted toward your colors."],
              ["neon", "Recolored", "Dark and deep in your colors, like NeonNorrath."],
            ]} />
            {L.chrome === "tinted" && <TintStrength {...{ L, setLook }} />}
            <PartChoice title="Text colors" value={L.text} onChange={(v) => setLook({ text: v })} options={[
              ["stock", "Game's own", "Yellow selected tabs and hover text."],
              ["neon", "Your colors", "Selected tabs, ticked boxes and hover text in your colors; white health and mana numbers."],
            ]} />
            <Closeup game={p.game} recipe={r} kind="art" title="Window art & text close-up" />
          </>
        );
      case "cursors":
        return (
          <div className="card">
            <h3>Cursors</h3>
            <div className="row">
              {["stock", "neon", "custom"].map((s) => (
                <label key={s} className="check"><input type="radio" checked={r.cursors.set === s} onChange={() => set({ cursors: { ...r.cursors, set: s } })} />{s === "stock" ? "Game's own" : s === "neon" ? "Neon set" : "Build my own"}</label>
              ))}
            </div>
            {r.cursors.set === "custom" && (
              <div className="row" style={{ marginTop: 12 }}>
                <ColorInput label="Fill" value={r.cursors.fill ?? "#a855ff"} onChange={(v) => set({ cursors: { ...r.cursors, fill: v } })} />
                <ColorInput label="Border" value={r.cursors.border ?? "#ffffff"} onChange={(v) => set({ cursors: { ...r.cursors, border: v } })} />
                <Check label="Glow" checked={r.cursors.glowOn} onChange={(v) => set({ cursors: { ...r.cursors, glowOn: v } })} />
                {r.cursors.glowOn && <ColorInput label="Glow color" value={r.cursors.glow ?? "#ff46d6"} onChange={(v) => set({ cursors: { ...r.cursors, glow: v } })} />}
              </div>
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
              {[["stock", "Game's own"], ["info", "Compass with info rows"], ["clock", "Big digital clock"]].map(([v, l]) => (
                <label key={v} className="check"><input type="radio" checked={r.compass.mode === v} onChange={() => set({ compass: { ...r.compass, mode: v } })} />{l}</label>
              ))}
            </div>
            {r.compass.mode === "clock" && (
              <>
                <div className="notice warn small">New: the big clock hasn't been tried in game yet. If it looks wrong, switch back to "Compass with info rows" and rebuild.</div>
                <Check label="Norrath time under the clock" checked={r.compass.showNorrathTime} onChange={(v) => set({ compass: { ...r.compass, showNorrathTime: v } })} />
                <Check label="Zone name under the clock" checked={r.compass.showZone} onChange={(v) => set({ compass: { ...r.compass, showZone: v } })} />
              </>
            )}
            {r.compass.mode === "info" && (
              <>
                <p className="small muted" style={{ marginTop: 10 }}>Rows shown at first (each can be turned on or off in game by right-clicking the compass):</p>
                <Check label="Location (X Y Z)" checked={r.compass.showLocation} onChange={(v) => set({ compass: { ...r.compass, showLocation: v } })} />
                <Check label="Zone name" checked={r.compass.showZone} onChange={(v) => set({ compass: { ...r.compass, showZone: v } })} />
                <Check label="Norrath time" checked={r.compass.showNorrathTime} onChange={(v) => set({ compass: { ...r.compass, showNorrathTime: v } })} />
                <Check label="Local time" checked={r.compass.showLocalTime} onChange={(v) => set({ compass: { ...r.compass, showLocalTime: v } })} />
              </>
            )}
          </div>
        );
      case "player":
        return <PlayerSection {...p} />;
      case "spellbook":
        return <SpellbookSection {...p} />;
      case "layout":
        return (
          <div className="card">
            <h3>Window layout</h3>
            <Check label="Include designed layouts for 720p, 1080p, 1440p and 4K" checked={r.hudLayouts} onChange={(v) => set({ hudLayouts: v })} />
            <p className="hint">Used only if you load the UI with <code>/loadskin Name 0</code>, which resets your window positions. <code>/loadskin Name 1</code> keeps your own layout.</p>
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
  useEffect(() => { api.ringList().then(setRings).catch(() => {}); }, []);
  useEffect(() => {
    let live = true;
    api.ringPreview(r.targetRing.style).then((u) => live && setImg(u)).catch(() => live && setImg(null));
    return () => { live = false; };
  }, [r.targetRing.style]);
  return (
    <div className="card">
      <h3>Target ring</h3>
      <p className="small muted">The ring under your target. It takes the target's con color in game (the preview shows yellow). Class rings come from the Heraldry, Reliquary and Mythos skins and turn slowly.</p>
      <div className="row" style={{ alignItems: "flex-start", marginTop: 10 }}>
        <div className="list grow" style={{ maxHeight: 380, overflow: "auto" }}>
          {rings.map((x) => (
            <div key={x.id} className={`item ${r.targetRing.style === x.id ? "sel" : ""}`} style={{ cursor: "pointer" }} onClick={() => p.setRecipe({ ...r, targetRing: { style: x.id } })}>
              <span className={`dot ${r.targetRing.style === x.id ? "ok" : ""}`} />
              {x.label}
            </div>
          ))}
        </div>
        <div style={{ width: 180, height: 180, borderRadius: 8, background: "radial-gradient(#5a6b4e, #2d3a2a)", display: "grid", placeItems: "center", border: "1px solid var(--line)" }}>
          {img ? <img src={img} alt="Ring preview" width={160} height={160} /> : <span className="faint small">Game's own ring</span>}
        </div>
      </div>
    </div>
  );
}

function CursorPreview({ recipe }: { recipe: Recipe }) {
  const [img, setImg] = useState<string | null>(null);
  const key = JSON.stringify([recipe.cursors, recipe.palette]);
  useEffect(() => {
    const t = setTimeout(() => api.cursorPreview(recipe).then(setImg).catch(() => {}), 150);
    return () => clearTimeout(t);
  }, [key]); // eslint-disable-line react-hooks/exhaustive-deps
  return img ? (
    <div style={{ marginTop: 12, padding: 10, background: "#3a4a40", borderRadius: 6, display: "inline-block" }}>
      <img src={img} alt="Cursor preview" style={{ imageRendering: "pixelated", height: 64 }} />
    </div>
  ) : null;
}

/** One part's art choice as a set of radio rows. */
function PartChoice(p: { title: string; value: string; onChange: (v: string) => void; options: [string, string, string][] }) {
  return (
    <div className="card">
      <h3>{p.title}</h3>
      <div className="choices">
        {p.options.map(([v, label, desc]) => (
          <label key={v} className={`choice ${p.value === v ? "on" : ""}`}>
            <input type="radio" checked={p.value === v} onChange={() => p.onChange(v)} />
            <span><b>{label}</b>{desc && <span className="small muted"> · {desc}</span>}</span>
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
        <button className="btn primary" disabled={!name.trim()} onClick={save}>Save these colors</button>
      </div>
      {mine.some((x) => x.name.toLowerCase() === name.trim().toLowerCase()) && <div className="small faint" style={{ marginTop: 4 }}>A preset with this name exists; saving replaces it.</div>}
      {msg && <div className={`notice small ${msg.kind}`}>{msg.text}</div>}
      {mine.length > 0 ? (
        <div className="presets" style={{ marginTop: 10 }}>
          {mine.map((pr) => (
            <div key={pr.id} className={`preset ${r.palette.preset === pr.id ? "active" : ""}`} style={{ position: "relative" }}
              onClick={() => p.setRecipe({ ...r, palette: { preset: pr.id, main: pr.main, accent: pr.accent, lightBackground: pr.lightBackground } })}>
              <div className="bar" style={{ background: `linear-gradient(90deg, ${pr.main} 0 60%, ${pr.accent} 60%)` }} />
              <div className="row"><span className="nm grow ellipsis">{pr.name}</span>
                <button className="btn link small" title="Delete this preset" onClick={(e) => { e.stopPropagation(); remove(pr.id, pr.name); }}>✕</button>
              </div>
            </div>
          ))}
        </div>
      ) : (
        <p className="small faint" style={{ marginTop: 8 }}>Colors you save show up here and in step 2, ready for your next UI.</p>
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
      api.fantasyTiles(r).then(setTiles).catch(() => {});
      api.textureColors(r).then(setResolved).catch(() => {});
    }, 250);
    return () => clearTimeout(t);
  }, [key]); // eslint-disable-line react-hooks/exhaustive-deps
  const cur = tiles.find((t) => t.id === bg.texture);
  const colors = bg.colors ?? resolved;
  const setColor = (k: keyof import("../api").TextureColors, v: string) => {
    const base = bg.colors ?? (resolved ? { base: resolved.base, dark: resolved.dark, detail: resolved.detail, detail2: resolved.detail2 } : null);
    if (base) set({ colors: { ...base, [k]: v } });
  };
  return (
    <div style={{ marginTop: 12 }}>
      <div className="bgtiles">
        {tiles.map((t) => (
          <button key={t.id} title={t.desc} className={`bgtile ${bg.texture === t.id ? "active" : ""}`} onClick={() => set({ texture: t.id, colors: null, detailAmount: null })}>
            <img src={t.thumb} alt="" />
            <div className="nm">{t.label}</div>
          </button>
        ))}
      </div>
      <div className="card" style={{ marginTop: 12 }}>
        <h3>Texture colors</h3>
        <Check label="Follow my colors (from Colors)" checked={!bg.colors} onChange={(v) => (v ? set({ colors: null }) : resolved && set({ colors: { base: resolved.base, dark: resolved.dark, detail: resolved.detail, detail2: resolved.detail2 } }))} />
        {colors && (
          <div className="row" style={{ marginTop: 8, opacity: bg.colors ? 1 : 0.6 }}>
            <ColorInput label="Surface" value={colors.base} onChange={(v) => setColor("base", v)} />
            <ColorInput label="Shadow" value={colors.dark} onChange={(v) => setColor("dark", v)} />
            <ColorInput label={cur?.detailName ?? "Detail"} value={colors.detail} onChange={(v) => setColor("detail", v)} />
            {cur?.hasDetail2 && <ColorInput label="Second paint" value={colors.detail2} onChange={(v) => setColor("detail2", v)} />}
          </div>
        )}
        {!bg.colors && cur?.natural && <p className="hint">{cur.label} keeps its natural colors; only the {cur.detailName.toLowerCase()} follows your colors. Change any color here to make your own.</p>}
        {!bg.colors && !cur?.natural && <p className="hint">Changing a color here switches to your own texture colors.</p>}
        <div className="row" style={{ marginTop: 10 }}>
          <span className="lbl2">{cur?.detailName ?? "Detail"} strength</span>
          <input type="range" min={0} max={2} step={0.05} value={bg.detailAmount ?? resolved?.detailAmount ?? 1} onChange={(e) => set({ detailAmount: parseFloat(e.target.value) })} />
          <span className="small muted">{Math.round((bg.detailAmount ?? resolved?.detailAmount ?? 1) * 100)}%</span>
          {bg.detailAmount !== null && <button className="btn link small" onClick={() => set({ detailAmount: null })}>Reset</button>}
        </div>
        <div className="row" style={{ marginTop: 10 }}>
          <span className="lbl2">Pattern number</span>
          <input type="number" min={0} max={999999999} value={bg.seed} style={{ width: 130 }} onChange={(e) => set({ seed: Math.max(0, Math.min(999999999, parseInt(e.target.value || "0"))) })} />
          <button className="btn small" onClick={() => set({ seed: Math.floor(Math.random() * 999999) + 1 })}>Random</button>
          {bg.seed !== 7 && <button className="btn link small" onClick={() => set({ seed: 7 })}>Original pattern</button>}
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
    const t = setTimeout(() => api.backgroundTiles(r).then(setTiles).catch(() => {}), 250);
    return () => clearTimeout(t);
  }, [key]); // eslint-disable-line react-hooks/exhaustive-deps
  const current = bg.material === "plain" ? "plain" : bg.preset;
  const tileSeed = tiles.find((t) => t.id === bg.preset)?.seed;
  return (
    <div style={{ marginTop: 12 }}>
      <div className="bgtiles">
        {(tiles.length ? tiles : [{ id: "plain", label: "Plain", desc: "", seed: 0, thumb: "" }]).map((t) => (
          <button key={t.id} title={t.desc} className={`bgtile ${current === t.id ? "active" : ""}`}
            onClick={() => (t.id === "plain" ? set({ material: "plain" }) : set({ material: "nebula", preset: t.id, seed: t.seed }))}>
            {t.thumb ? <img src={t.thumb} alt="" /> : <div className="ph" />}
            <div className="nm">{t.label}</div>
          </button>
        ))}
      </div>
      {bg.material === "nebula" && (
        <div className="row" style={{ marginTop: 12 }}>
          <span className="lbl2">Pattern number</span>
          <input type="number" min={0} max={999999999} value={bg.seed} style={{ width: 130 }}
            onChange={(e) => set({ seed: Math.max(0, Math.min(999999999, parseInt(e.target.value || "0"))) })} />
          <button className="btn small" onClick={() => set({ seed: Math.floor(Math.random() * 999999) + 1 })}>Random</button>
          {tileSeed !== undefined && bg.seed !== tileSeed && <button className="btn link small" onClick={() => set({ seed: tileSeed })}>Back to this tile's pattern</button>}
        </div>
      )}
      {bg.material === "nebula" && <p className="hint">The tile picks the kind of nebula; the number picks the exact arrangement. Use the same tile and number on another UI to get the same background.</p>}
    </div>
  );
}

function BackgroundSection(p: Props) {
  const r = p.recipe;
  const set = (patch: Partial<Recipe["background"]>) => p.setRecipe({ ...r, background: { ...r.background, ...patch } });
  const [report, setReport] = useState<import("../api").ImageReport | null>(null);

  const pickImage = async () => {
    const f = await open({ filters: [{ name: "Images", extensions: ["png", "jpg", "jpeg", "webp", "tga", "bmp"] }] });
    if (typeof f !== "string") return;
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
          {[["stock", "Game's own", "The game's gray rock."], ["painted", "Plain or nebula", "Pick one of the tiles below."], ["fantasy", "Fantasy texture", "Leather, marble, stone, star chart and more, in your colors."], ["custom", "My own image", "Any picture, made into a seamless tile."]].map(([v, l, d]) => {
            const on = v === "painted" ? r.background.material === "plain" || r.background.material === "nebula" : r.background.material === v;
            return (
              <label key={v} className={`choice ${on ? "on" : ""}`}>
                <input type="radio" checked={on} onChange={() => (v === "custom" ? (r.background.image ? set({ material: "custom" }) : pickImage()) : v === "painted" ? set({ material: r.background.material === "nebula" ? "nebula" : "plain" }) : v === "fantasy" ? set({ material: "fantasy", seed: 7 }) : set({ material: v }))} />
                <span><b>{l}</b><span className="small muted"> · {d}</span></span>
              </label>
            );
          })}
        </div>
        {(r.background.material === "plain" || r.background.material === "nebula") && <BackgroundTiles {...p} />}
        {r.background.material === "fantasy" && <FantasyTextures {...p} />}
        {r.background.material !== "stock" && (
          <div className="row" style={{ marginTop: 12 }}>
            <span className="lbl2">Brightness</span>
            <input type="range" min={0.4} max={1.6} step={0.05} value={r.background.brightness} onChange={(e) => set({ brightness: parseFloat(e.target.value) })} />
            <span className="small muted">{Math.round(r.background.brightness * 100)}%</span>
          </div>
        )}
      </div>
      {r.background.material === "custom" && (
        <div className="card">
          <h3>Your image</h3>
          {(p.missing?.length ?? 0) > 0 ? (
            <div className="notice bad small">
              {r.background.image ? <>This image can't be found: <span className="mono">{r.background.image}</span></> : "No image chosen yet."}
              <div className="row" style={{ marginTop: 8 }}>
                <button className="btn small" onClick={pickImage}>Choose an image…</button>
                <button className="btn small" onClick={() => set({ material: "nebula", image: null })}>Use the nebula instead</button>
              </div>
            </div>
          ) : (
            <>
              <p className="small faint">EQL Forge keeps its own copy of your image, and bundles it inside the UI folder when you build, so shared UIs keep it too.</p>
              <button className="btn small" onClick={pickImage}>Choose another…</button>
            </>
          )}
          <div className="notice small">
            Any PNG, JPG, WebP or TGA works. EQL Forge makes it square, resizes it to 1024×1024 (the game needs power-of-two sizes) and blends the edges so it repeats without lines. 512×512 or larger looks best; dark, calm images keep text easy to read.
          </div>
          {report && report.advice.length > 0 && (
            <div className="notice warn small">
              {report.advice.map((a) => <div key={a}>• {a}</div>)}
            </div>
          )}
          {report && report.advice.length === 0 && <div className="notice ok small">This image looks good for a background.</div>}
        </div>
      )}
    </>
  );
}

const BAG_DEFAULT_COLORS = ["#a855ff", "#ff46d6", "#28c8ff", "#34e8b2", "#ffb830", "#ff2e6e", "#466eff", "#a0ff3c", "#ff8030", "#ce96ff", "#28e6e6", "#ff78aa"];

function BagsSection(p: Props) {
  const r = p.recipe;
  const b = { ...r.bags, bankColors: r.bags.bankColors ?? [] };
  const set = (patch: Partial<Recipe["bags"]>) => p.setRecipe({ ...r, bags: { ...b, ...patch } });
  const color = (key: "inventory" | "bank", i: number) =>
    (key === "bank" ? b.bankColors[i] : b.colors[i]) ?? BAG_DEFAULT_COLORS[i % BAG_DEFAULT_COLORS.length];
  const setColor = (key: "inventory" | "bank", i: number, v: string) => {
    const n = key === "bank" ? 24 : 12;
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
            <input type="number" min={0} max={50} value={n} onChange={(e) => {
              const v = Math.max(0, Math.min(50, parseInt(e.target.value || "0")));
              const nl = [...list];
              nl[i] = v;
              set({ [key]: nl } as Partial<Recipe["bags"]>);
            }} />
            <label className="bagcolor" title={`Color for ${key === "bank" ? "bank " : ""}bag ${i + 1} (click to change)`}>
              <span className="swatch" style={{ background: color(key, i) }} />
              <span className="pen">✎</span>
              <input type="color" value={color(key, i)} onChange={(e) => setColor(key, i, e.target.value)} />
            </label>
            <span className="faint small">{i + 1}</span>
          </div>
        ))}
      </div>
    </div>
  );
  return (
    <>
      <div className="card">
        <h3>Bag style</h3>
        <label className="check"><input type="radio" checked={b.mode === "views"} onChange={() => set({ mode: "views" })} />All bags in one window (any bag size, color-coded)</label>
        <label className="check"><input type="radio" checked={b.mode === "classic"} onChange={() => set({ mode: "classic" })} />The game's own bag windows</label>
      </div>
      {b.mode === "views" && (
        <>
          <div className="card">
            <h3>Bag sizes and colors</h3>
            <p className="small muted">How many slots each bag has (0 = no bag; the largest bags hold 50). Click the colored bar under a bag to change its color.</p>
            {sizes(b.inventory, "inventory", "Inventory bags")}
            {sizes(b.bank, "bank", "Bank bags")}
            <div className="row" style={{ marginTop: 6 }}>
              <OutputFileReader game={p.game} onPick={(inv, bank) => set({ inventory: inv, bank })} />
              {(b.colors.length > 0 || b.bankColors.length > 0) && <button className="btn small" onClick={() => set({ colors: [], bankColors: [] })}>Reset bag colors</button>}
            </div>
          </div>
          <div className="card">
            <h3>Bank preview</h3>
            <Check label="Add a Bank tab to the inventory window (view only, with tooltips)" checked={b.bankPreview} onChange={(v) => set({ bankPreview: v })} />
            <p className="hint">You can see your bank items and their tooltips anywhere; moving items still needs a banker. New: not yet tried in this exact form in game.</p>
          </div>
        </>
      )}
    </>
  );
}

function FantasyCard(p: Props & { start: (kind: string, preset: string | null, texture?: string) => Promise<void>; groups: Record<string, PalettePreset[]>; isDefault: boolean }) {
  const r = p.recipe;
  const isFantasy = r.background.material === "fantasy";
  const [texture, setTexture] = useState(isFantasy ? r.background.texture : "leather");
  const [tiles, setTiles] = useState<import("../api").TextureTile[]>([]);
  const key = JSON.stringify([r.palette, r.background.colors, r.background.brightness]);
  useEffect(() => {
    const t = setTimeout(() => api.fantasyTiles(r).then(setTiles).catch(() => {}), 250);
    return () => clearTimeout(t);
  }, [key]); // eslint-disable-line react-hooks/exhaustive-deps
  const pick = (t: string) => {
    setTexture(t);
    if (isFantasy) p.setRecipe({ ...r, background: { ...r.background, texture: t, colors: null, detailAmount: null } });
  };
  const thumb = tiles.find((t) => t.id === texture)?.thumb;
  return (
    <div className="card">
      <h3>Fantasy</h3>
      <p className="small muted">Textured window backgrounds from the Heraldry, Reliquary and Mythos themes, with simple borders and metal title bars set with a gem. Pick a texture, then a color set.</p>
      <div className="row" style={{ marginTop: 10, alignItems: "flex-start" }}>
        <div className="field" style={{ margin: 0 }}>
          <label>Background texture</label>
          <select value={texture} onChange={(e) => pick(e.target.value)} style={{ minWidth: 220 }}>
            {(tiles.length ? tiles : [{ id: "leather", label: "Worn leather" } as import("../api").TextureTile]).map((t) => <option key={t.id} value={t.id}>{t.label}</option>)}
          </select>
          <span className="small faint">{tiles.find((t) => t.id === texture)?.desc}</span>
        </div>
        <div className="grow" />
        {thumb ? <img src={thumb} alt="" style={{ width: 96, height: 96, borderRadius: 6, border: "1px solid var(--line)" }} /> : <div style={{ width: 96, height: 96 }} />}
      </div>
      <div className="presets" style={{ marginTop: 12 }}>
        {(p.groups["Fantasy"] ?? []).map((pr) => (
          <button key={pr.id} className={`preset ${isFantasy && r.palette.preset === pr.id ? "active" : ""}`} onClick={() => p.start("fantasy", pr.id, texture)}>
            <div className="bar" style={{ background: `linear-gradient(90deg, ${pr.main} 0 60%, ${pr.accent} 60%)` }} />
            <div className="nm">{pr.name}</div>
          </button>
        ))}
      </div>
      <div className="notice small">The texture's colors follow the color set you pick. In Customize → Backgrounds you can switch textures and change each color (surface, shadow, veins or lines) and how bright the details are.</div>
    </div>
  );
}

function OutputFileReader({ game, onPick }: { game: string | null; onPick: (inv: number[], bank: number[]) => void }) {
  const [files, setFiles] = useState<import("../api").OutputFile[] | null>(null);
  const [used, setUsed] = useState<string | null>(null);
  const look = () => game && api.findOutputfiles(game).then(setFiles).catch(() => setFiles([]));
  useEffect(() => { look(); }, [game]); // eslint-disable-line react-hooks/exhaustive-deps
  return (
    <div className="notice small" style={{ marginTop: 12 }}>
      <div className="row">
        <span className="grow">Let EQL Forge read your bag sizes: in game, type <code>/outputfile inventory</code>, then pick your character here.</span>
        <button className="btn small" onClick={look}>Look again</button>
      </div>
      {files && files.length === 0 && <div style={{ marginTop: 6 }}>No inventory files found yet.</div>}
      {files && files.length > 0 && (
        <div className="list" style={{ marginTop: 8 }}>
          {files.map((f) => (
            <div className="item" key={f.file}>
              <div className="grow">
                <div>{f.character}</div>
                <div className="faint small">Saved {f.modified} · bags {f.inventory.filter((n) => n > 0).length} · bank bags {f.bank.filter((n) => n > 0).length}</div>
              </div>
              <button className="btn small" onClick={() => { onPick(f.inventory, f.bank); setUsed(f.file); }}>{used === f.file ? "Used ✓" : "Use these sizes"}</button>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

const STAT_ROWS: [string, string, string][] = [
  ["ac", "AC", "Armor class (mitigation)"],
  ["atk", "ATK", "Attack (offense)"],
  ["haste", "Haste", "Melee haste %"],
  ["hpRegen", "HP Reg", "Health regen per tick"],
  ["manaRegen", "MP Reg", "Mana regen per tick"],
  ["endRegen", "EN Reg", "Endurance regen per tick"],
  ["weight", "Wt", "Weight / max weight"],
  ["avoidance", "Avoid", "Avoidance (evasion)"],
  ["accuracy", "Accur", "Accuracy"],
  ["luck", "Luck", "Luck"],
];
const STAT_SAMPLE: Record<string, string> = { ac: "1240", atk: "986", haste: "45%", hpRegen: "38", manaRegen: "22", endRegen: "15", weight: "88/212", avoidance: "312", accuracy: "275", luck: "40" };

const SIGILS: [string, string][] = [
  ["swords", "Crossed swords"], ["sun", "Sun"], ["shield", "Shield"], ["bow", "Bow"],
  ["helm", "Horned helm"], ["leaf", "Leaf"], ["fist", "Fist"], ["lute", "Lute"],
  ["daggers", "Daggers"], ["totem", "Totem"], ["skull", "Skull"], ["star", "Star"],
  ["elements", "Elements"], ["eye", "Eye"], ["claws", "Claws"], ["axes", "Axes"],
];
const CLASS_SIGIL: Record<string, string> = {
  warrior: "swords", cleric: "sun", paladin: "shield", ranger: "bow", shadowknight: "helm", druid: "leaf", monk: "fist", bard: "lute",
  rogue: "daggers", shaman: "totem", necromancer: "skull", wizard: "star", magician: "elements", enchanter: "eye", beastlord: "claws", berserker: "axes",
};

function SpellbookSection(p: Props) {
  const r = p.recipe;
  const sb = { ...r.spellbook, sigil: r.spellbook.sigil ?? "" };
  const setSb = (o: Partial<typeof sb>) => p.setRecipe({ ...r, spellbook: { ...sb, ...o } });
  const cls = r.palette.preset.startsWith("fantasy-") ? r.palette.preset.slice(8) : "";
  const auto = CLASS_SIGIL[cls] ?? "star";
  const autoName = SIGILS.find((x) => x[0] === auto)![1];
  const styles: [string, string, string][] = [
    ["stock", "Game's own", "The plain window background."],
    ["galaxy", "Galaxy", "Nebula pages with constellations and glowing rings, in your colors (from the Neon skins)."],
    ["grimoire", "Fantasy grimoire", "A bound book: your window texture as the cover, dark vellum pages with a class sigil, metal rings (from the Heraldry, Reliquary and Mythos skins)."],
  ];
  return (
    <>
      <div className="card">
        <h3>Spellbook</h3>
        {styles.map(([v, l, d]) => (
          <label key={v} className="check" style={{ alignItems: "flex-start" }}>
            <input type="radio" checked={sb.style === v} onChange={() => setSb({ style: v })} />
            <span><b>{l}</b><br /><span className="small muted">{d}</span></span>
          </label>
        ))}
      </div>
      {sb.style === "grimoire" && (
        <div className="card">
          <h3>Page sigil</h3>
          <div className="presets" style={{ marginTop: 6 }}>
            <button className={`preset ${!sb.sigil ? "active" : ""}`} onClick={() => setSb({ sigil: "" })}><div className="nm">Auto ({autoName})</div></button>
            {SIGILS.map(([id, name]) => (
              <button key={id} className={`preset ${sb.sigil === id ? "active" : ""}`} onClick={() => setSb({ sigil: id })}><div className="nm">{name}</div></button>
            ))}
          </div>
          <p className="hint" style={{ marginTop: 8 }}>{cls ? "Auto uses your Fantasy class's sigil." : "Auto uses the star. Pick a Fantasy color set to match a class."} The metal follows the Metal choice in Title bars.</p>
        </div>
      )}
      <Closeup game={p.game} recipe={r} kind="spellbook" title="Spellbook close-up" />
    </>
  );
}

function PlayerSection(p: Props) {
  const r = p.recipe;
  const pw = { ...r.playerWindow, stats: r.playerWindow.stats ?? ["ac", "atk", "haste", "hpRegen", "manaRegen", "weight"] };
  const setPw = (o: Partial<typeof pw>) => p.setRecipe({ ...r, playerWindow: { ...pw, ...o } });
  const toggle = (id: string, on: boolean) => {
    const keep = STAT_ROWS.map((s) => s[0]).filter((k) => (k === id ? on : pw.stats.includes(k)));
    setPw({ stats: keep });
  };
  const maxRows = pw.weaponSlots ? 6 : 8;
  return (
    <>
      <div className="card">
        <h3>Player window <span className="small muted">(your health, mana and endurance)</span></h3>
        <Check label="% next to health, mana and endurance numbers" checked={pw.percentLabels} onChange={(v) => setPw({ percentLabels: v })} />
        <Check label="Add stats layouts" checked={pw.statsLayout} onChange={(v) => setPw({ statsLayout: v })} />
        {pw.statsLayout && (
          <>
            <p className="small muted">Adds a stats panel beside the bars. In game, right-click the player window and pick <b>EQL Forge - Stats</b>{pw.weaponSlots && <> or <b>EQL Forge - Stats + Weapons</b></>}. The game's own layouts stay as they were.</p>
            <div className="statpick">
              {STAT_ROWS.map(([id, cap, desc]) => (
                <Check key={id} label={`${cap} — ${desc}`} checked={pw.stats.includes(id)} onChange={(v) => toggle(id, v)} />
              ))}
            </div>
            <Check label="Also a layout with your primary, secondary and range weapon slots" checked={pw.weaponSlots} onChange={(v) => setPw({ weaponSlots: v })} />
            {pw.stats.length > maxRows && <div className="notice warn small">Only the first {maxRows} rows fit{pw.weaponSlots ? " above the weapon slots" : ""}; the rest are left out.</div>}
            <StatsMock stats={pw.stats.slice(0, maxRows)} weapons={pw.weaponSlots} />
            <div className="notice warn small">New: the stats layouts haven't been tried in game yet. Weapon slots work like the inventory's: clicking one picks the weapon up.</div>
          </>
        )}
      </div>
      <div className="card">
        <h3>Pet window <span className="small muted">(your pet's health and its target)</span></h3>
        <Check label="Pet health as numbers (current / max)" checked={pw.petHpNumbers} onChange={(v) => setPw({ petHpNumbers: v })} />
        <Check label="Wider pet window" checked={pw.widePetWindow} onChange={(v) => setPw({ widePetWindow: v })} />
      </div>
    </>
  );
}

function StatsMock({ stats, weapons }: { stats: string[]; weapons: boolean }) {
  return (
    <div className="statsmock" aria-label="Stats layout sketch">
      <div className="sm-bars">
        <div className="sm-bar hp" /><div className="sm-bar mp" /><div className="sm-bar en" />
        <div className="sm-cap">Health, mana and endurance bars (unchanged)</div>
      </div>
      <div className="sm-panel">
        {stats.map((id) => {
          const row = STAT_ROWS.find((s) => s[0] === id);
          return <div key={id} className="sm-row"><span>{row?.[1]}</span><b>{STAT_SAMPLE[id]}</b></div>;
        })}
        {weapons && <div className="sm-slots"><i title="Primary" /><i title="Secondary" /><i title="Range" /></div>}
      </div>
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
const NEBULAS: [string, string][] = [["original", "Original nebula"], ["void", "Deep void"], ["dense", "Dense nebula"], ["starfield", "Starfield"], ["lanes", "Dust lanes"], ["haze", "Soft haze"]];
const TEXTURES: [string, string][] = [["leather", "Worn leather"], ["marble", "Veined marble"], ["plate", "Hammered plate"], ["stone", "Cracked stone"], ["bark", "Mossy bark"], ["wood", "Lacquered wood"], ["damask", "Damask cloth"], ["hide", "Painted hide"], ["starchart", "Star chart"], ["fur", "Striped fur"]];
const GROUP_START: Record<string, [string, string]> = { chat: ["#16a34a", "#84cc16"], hotbars: ["#dc2626", "#f97316"], player: ["#2563eb", "#38bdf8"], inventory: ["#a16207", "#facc15"], spells: ["#7c3aed", "#ec4899"] };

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
        <div className="notice small">This UI has part colors from the old Advanced section (frames, buttons, bar frames, backgrounds or other art). They still apply.{" "}
          <button className="btn link small" onClick={() => p.setRecipe({ ...r, parts: Object.fromEntries(Object.entries(r.parts).filter(([k]) => ["scrollbars", "slots", "titles"].includes(k))) })}>Clear them</button>
        </div>
      )}
      <div className="notice warn">Experimental: these haven't been tried in game yet. If a window looks wrong, turn its group off here and rebuild.</div>
      <div className="notice small">Give groups of windows a background of their own, like a green galaxy behind chat and a red one behind your hotbars. Groups you leave off keep the background from Backgrounds. Borders, title bars and buttons stay the same everywhere.</div>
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
              <Check label="Own background" checked={!!look} onChange={(v) => setLook(id, v ? { material: "nebula", preset: "original", texture: "leather", main: GROUP_START[id][0], accent: GROUP_START[id][1], brightness: 1, seed: 1234 } : null)} />
            </div>
            {look && (
              <>
                <div className="row" style={{ marginTop: 10 }}>
                  {[["nebula", "Galaxy"], ["fantasy", "Fantasy texture"], ["plain", "Plain"]].map(([v, l]) => (
                    <label key={v} className="check"><input type="radio" checked={look.material === v} onChange={() => set({ material: v, seed: v === "fantasy" ? 7 : look.seed })} />{l}</label>
                  ))}
                </div>
                <div className="row" style={{ marginTop: 8 }}>
                  {look.material === "nebula" && (
                    <select value={look.preset} onChange={(e) => set({ preset: e.target.value })}>
                      {NEBULAS.map(([v, l]) => <option key={v} value={v}>{l}</option>)}
                    </select>
                  )}
                  {look.material === "fantasy" && (
                    <select value={look.texture} onChange={(e) => set({ texture: e.target.value })}>
                      {TEXTURES.map(([v, l]) => <option key={v} value={v}>{l}</option>)}
                    </select>
                  )}
                  <ColorInput label="Main" value={look.main} onChange={(v) => set({ main: v })} />
                  {look.material !== "plain" && <ColorInput label="Accent" value={look.accent} onChange={(v) => set({ accent: v })} />}
                  <label className="small">Brightness <input type="range" min={0.5} max={1.5} step={0.05} value={look.brightness} onChange={(e) => set({ brightness: parseFloat(e.target.value) })} /></label>
                  {look.material !== "plain" && <button className="btn small" onClick={() => set({ seed: Math.floor(Math.random() * 999999) + 1 })}>New pattern</button>}
                </div>
                {look.material === "fantasy" && ["bark", "wood", "hide", "fur"].includes(look.texture) && <p className="hint">This texture keeps its natural colors.</p>}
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
function BuildStep(p: Props) {
  const r = p.recipe;
  const [problems, setProblems] = useState<string[]>([]);
  const [progress, setProgress] = useState<{ fraction: number; message: string } | null>(null);
  const [report, setReport] = useState<BuildReport | null>(null);
  const [error, setError] = useState<string | null>(null);
  const exists = p.install?.skins.some((s) => s.toLowerCase() === r.name.toLowerCase());
  const forged = p.install?.forged.some((s) => s.toLowerCase() === r.name.toLowerCase());

  useEffect(() => {
    api.validateRecipe(r).then(setProblems).catch(() => {});
  }, [r]);

  useEffect(() => {
    const un = listen<{ fraction: number; message: string }>("build-progress", (e) => setProgress(e.payload));
    return () => { un.then((f) => f()); };
  }, []);

  const build = async () => {
    if (!p.game) return;
    setError(null);
    setReport(null);
    setProgress({ fraction: 0, message: "Starting" });
    try {
      setReport(await api.buildSkin(p.game, r));
      p.markSaved();
      await p.refreshInstall();
    } catch (e) {
      setError(errText(e));
    } finally {
      setProgress(null);
    }
  };

  const [shareMsg, setShareMsg] = useState<{ kind: string; text: string } | null>(null);
  const [zipProgress, setZipProgress] = useState<{ fraction: number; message: string } | null>(null);
  useEffect(() => {
    const un = listen<{ fraction: number; message: string }>("export-progress", (e) => setZipProgress(e.payload));
    return () => { un.then((f) => f()); };
  }, []);
  const shareRecipe = async () => {
    const f = await save({ defaultPath: `${r.name}.eqlforge`, filters: [{ name: "EQL Forge recipe", extensions: ["eqlforge"] }] });
    if (!f) return;
    try {
      await api.exportShare(p.game, r, f);
      p.markSaved();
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
      setShareMsg({ kind: "ok", text: `Saved ${f} (${rep.kept} files; ${rep.skipped} unchanged game files left out). Players extract it into uifiles; no app needed.` });
    } catch (e) {
      setShareMsg({ kind: "bad", text: errText(e) });
    } finally {
      setZipProgress(null);
    }
  };

  return (
    <>
      <h2>Build &amp; install</h2>
      <p className="lead">Your UI is written as a new folder in the game's <code>uifiles</code> folder. The game's own UI files are never changed.</p>
      <div className="card">
        <div className="field">
          <label>Name of your UI (letters and numbers, no spaces)</label>
          <input type="text" value={r.name} onChange={(e) => p.setRecipe({ ...r, name: e.target.value.replace(/\s/g, "") })} style={{ maxWidth: 320 }} />
        </div>
        {exists && !forged && <div className="notice bad">A UI called <b>{r.name}</b> already exists and wasn't made by EQL Forge. Pick another name so it isn't replaced.</div>}
        {forged && <div className="notice">This replaces the <b>{r.name}</b> you built before.</div>}
        {problems.map((x) => <div className="notice bad" key={x}>{x}</div>)}
        <div className="row" style={{ marginTop: 14 }}>
          <button className="btn primary big" disabled={!!progress || problems.length > 0 || (exists && !forged)} onClick={build}>
            {progress ? "Building…" : forged ? "Rebuild my UI" : "Build my UI"}
          </button>
        </div>
        {progress && (
          <div style={{ marginTop: 14 }}>
            <div className="progress"><div style={{ width: `${Math.round(progress.fraction * 100)}%` }} /></div>
            <div className="small muted" style={{ marginTop: 6 }}>{progress.message}…</div>
          </div>
        )}
        {error && <div className="notice bad">{error}</div>}
      </div>

      <div className="card">
        <h3>Share</h3>
        <div className="row" style={{ alignItems: "flex-start" }}>
          <div className="grow">
            <button className="btn" onClick={shareRecipe}>Share recipe…</button>
            <p className="small muted">A small <code>.eqlforge</code> file with your settings and images. Friends with EQL Forge double-click it, and it's built from their own game files, so it keeps working after patches. Best way to share.</p>
          </div>
          <div className="grow">
            <button className="btn" disabled={!!zipProgress || problems.length > 0} onClick={exportZip}>Export UI zip…</button>
            <p className="small muted">The finished UI in a zip, for players without EQL Forge: they extract it into <code>uifiles</code>. It's a snapshot of today's game files, so it can go out of date after a patch. Your recipe is inside, so EQL Forge users can rebuild it.</p>
          </div>
        </div>
        {zipProgress && (
          <div style={{ marginTop: 10 }}>
            <div className="progress"><div style={{ width: `${Math.round(zipProgress.fraction * 100)}%` }} /></div>
            <div className="small muted" style={{ marginTop: 6 }}>{zipProgress.message}…</div>
          </div>
        )}
        {shareMsg && <div className={`notice small ${shareMsg.kind}`}>{shareMsg.text}</div>}
      </div>

      {report && (
        <div className="card">
          <h3>Done!</h3>
          <div className="notice ok">Wrote {report.files} files to <span className="mono small">{report.folder}</span>.</div>
          {report.warnings.map((w) => <div className="notice warn small" key={w}>{w}</div>)}
          <p><b>To use it in game</b>, type:</p>
          <p><code>/loadskin {r.name} 1</code> &nbsp;<span className="muted small">keeps your window positions</span></p>
          {r.hudLayouts && <p><code>/loadskin {r.name} 0</code> &nbsp;<span className="muted small">uses EQL Forge's designed layout (resets window positions)</span></p>}
          <div className="notice small">If chat windows go missing after loading a UI, camp to the character screen and log back in instead of using <code>/loadskin</code> again.</div>
          <div className="row">
            <button className="btn" onClick={() => openPath(report.folder)}>Open the folder</button>
          </div>
          <details style={{ marginTop: 10 }}>
            <summary className="small muted">Build details</summary>
            <pre className="small mono muted" style={{ whiteSpace: "pre-wrap" }}>{report.log.join("\n")}</pre>
          </details>
        </div>
      )}
    </>
  );
}
