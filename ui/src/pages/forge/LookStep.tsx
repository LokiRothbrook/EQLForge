import { useMemo } from "react";
import { api, PalettePreset, Recipe } from "../../api";
import { FantasyCard } from "./Background";
import type { Props } from "./types";

// ------------------------------------------------------------------ step 1
// ------------------------------------------------------------------ step 2
export function LookStep(p: Props & { picked: boolean; onPicked: () => void }) {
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
export function nameProblems(p: Props): string[] {
  const name = p.recipe.name;
  const problems: string[] = [];
  if (!name) problems.push("Give your UI a name.");
  else if (!/^[A-Za-z0-9_]+$/.test(name)) problems.push("Use only letters, numbers and _ (no spaces).");
  if (["default", "default_modern", "default_light", "default_old"].includes(name.toLowerCase())) problems.push(`${name} is one of the game's own skins.`);
  if (p.uiNames.some((n) => n.toLowerCase() === name.toLowerCase())) problems.push(`You already have a UI called ${name}.`);
  const exists = p.install?.skins.some((s) => s.toLowerCase() === name.toLowerCase());
  const forged = p.install?.forged.some((s) => s.toLowerCase() === name.toLowerCase());
  const own = !!p.ownFolder && p.ownFolder.toLowerCase() === name.toLowerCase();
  if (exists && !forged) problems.push(`The game folder already has a UI called ${name} that wasn't made by EQL Forge.`);
  else if (forged && !own)
    problems.push(
      `Your game folder already has another UI called ${name} made with EQL Forge. Pick another name, or add that one to My UIs from the Found list.`,
    );
  return problems;
}

export function NameCard(p: Props) {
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
export function pickColors(p: Props, palette: Recipe["palette"]) {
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
