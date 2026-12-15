import type { Props } from "./types";

/** One part's art choice as a set of radio rows. */
export const ORNATE_DECOS: [string, string][] = [
  ["rivets", "Rivets"],
  ["chain", "Chain"],
  ["scroll", "Scrollwork"],
  ["runes", "Glowing runes"],
  ["vines", "Vines"],
  ["beads", "Beads"],
  ["gems", "Set gems"],
];

export const ORNATE_CORNERS: [string, string][] = [
  ["boss", "Round boss"],
  ["star", "Star"],
  ["diamond", "Diamond"],
  ["knot", "Knot"],
];

// each Fantasy class's own decoration and corner (paint/ornate.rs class_style)
export const CLASS_ORNATE: Record<string, [string, string]> = {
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

export function OrnateChoices(p: Props) {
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
