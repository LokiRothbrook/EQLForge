import { isWeb } from "../../platform";
import { Recipe } from "../../api";
import { Check, ColorInput } from "../../widgets";
import { BackgroundSection } from "./Background";
import { BagsSection } from "./Bags";
import { BarColors } from "./Bars";
import { RingSection, CursorPreview, SystemCursorNotice, CURSOR_WEAPONS, CLASS_WEAPON } from "./Cursors";
import { ExperimentalSection } from "./Experimental";
import { OrnateChoices } from "./Frames";
import { GroupSection } from "./Group";
import { pickColors } from "./LookStep";
import { PlayerSection } from "./Player";
import { SavePreset } from "./Presets";
import { SpellBarChoices } from "./SpellBar";
import { SpellbookSection } from "./Spellbook";
import { METALS, FollowColor, MetalPicker, PartColor, Closeup, PartChoice } from "./common";
import { SECTIONS } from "./types";
import type { Section, Props } from "./types";

// ------------------------------------------------------------------ step 3
export function Customize(p: Props & { section: Section; impl: (k: string) => boolean }) {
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
