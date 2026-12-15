import { Recipe, BuffWin } from "../../api";
import { Check } from "../../widgets";

export const BW_DEFAULT: BuffWin = {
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

export const sameBuffWin = (a: BuffWin, b: BuffWin) => (Object.keys(BW_DEFAULT) as (keyof BuffWin)[]).every((k) => a[k] === b[k]);

/** The buff or song window's design; older recipes picked one of three fixed layouts (as the engine reads them). */
export function buffWin(pw: Recipe["playerWindow"], song: boolean): BuffWin {
  const w = { ...BW_DEFAULT, ...(song ? pw.songWindow : pw.buffWindow) };
  if (w.style !== "stock") return w;
  // the game's own layouts stay as they are; only a frame can be added
  if (w.frame) return { ...BW_DEFAULT, frame: true };
  const old = (song ? pw.songLayout : pw.buffLayout) ?? "stock";
  if (old === "right" || old === "left") return { ...BW_DEFAULT, style: "names", iconSide: old, icon: 18 };
  if (old === "strip") return { ...BW_DEFAULT, style: "icons", direction: "across", lines: 2 };
  return BW_DEFAULT;
}

export const buffWinsChanged = (pw: Recipe["playerWindow"]) => [false, true].some((s) => !sameBuffWin(buffWin(pw, s), BW_DEFAULT));

export function BuffWinCard(p: { title: string; slots: number; w: BuffWin; set: (w: BuffWin) => void }) {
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
