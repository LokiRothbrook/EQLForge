import { useEffect, useState } from "react";
import { isWeb, pickFile } from "../../platform";
import { api, PalettePreset, Recipe, errText } from "../../api";
import { ColorInput } from "../../widgets";
import type { Props } from "./types";

export function FantasyTextures(p: Props) {
  const r = p.recipe;
  const bg = r.background;
  const set = (patch: Partial<Recipe["background"]>) => p.setRecipe({ ...r, background: { ...bg, ...patch } });
  const [tiles, setTiles] = useState<import("../../api").TextureTile[]>([]);
  const [resolved, setResolved] = useState<(import("../../api").TextureColors & { detailAmount: number }) | null>(null);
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
  const setColor = (k: keyof import("../../api").TextureColors, v: string) => {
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

export function BackgroundTiles(p: Props) {
  const r = p.recipe;
  const bg = r.background;
  const set = (patch: Partial<Recipe["background"]>) => p.setRecipe({ ...r, background: { ...bg, ...patch } });
  const [tiles, setTiles] = useState<import("../../api").BackgroundTile[]>([]);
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

export function BackgroundSection(p: Props) {
  const r = p.recipe;
  const set = (patch: Partial<Recipe["background"]>) => p.setRecipe({ ...r, background: { ...r.background, ...patch } });
  const [report, setReport] = useState<import("../../api").ImageReport | null>(null);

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

export function FantasyCard(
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
  const [tiles, setTiles] = useState<import("../../api").TextureTile[]>([]);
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
            {(tiles.length ? tiles : [{ id: "leather", label: "Worn leather" } as import("../../api").TextureTile]).map((t) => (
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

export const NEBULAS: [string, string][] = [
  ["original", "Original nebula"],
  ["void", "Deep void"],
  ["dense", "Dense nebula"],
  ["starfield", "Starfield"],
  ["lanes", "Dust lanes"],
  ["haze", "Soft haze"],
];

export const TEXTURES: [string, string][] = [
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
