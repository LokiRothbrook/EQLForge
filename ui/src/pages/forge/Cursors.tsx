import { useEffect, useState } from "react";
import { api, Recipe, errText } from "../../api";
import type { Props } from "./types";

/** The game ignores skin cursors while "use system cursor" is on. */
export function SystemCursorNotice({ game }: { game: string | null }) {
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

export function RingSection(p: Props) {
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

export function CursorPreview({ recipe }: { recipe: Recipe }) {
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

export const CURSOR_WEAPONS: [string, string][] = [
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

export const CLASS_WEAPON: Record<string, string> = {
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
