import { useEffect, useState } from "react";
import { api, GroupBars, TargetBars } from "../../api";
import { ColorInput } from "../../widgets";
import type { Props } from "./types";

export function BarColors(p: Props) {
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
