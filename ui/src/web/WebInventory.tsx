import { useEffect, useState } from "react";
import { api, errText, OutputFile } from "../api";
import { askForFile, readOutputFile } from "./backend";

/** Bag sizes from the game's inventory file, which the player picks (the app finds it by itself). */
export default function WebInventory({ onPick }: { onPick: (inv: number[], bank: number[]) => void }) {
  const [files, setFiles] = useState<OutputFile[]>([]);
  const [used, setUsed] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  // found already when the whole game folder was picked
  useEffect(() => {
    api
      .findOutputfiles("")
      .then(setFiles)
      .catch(() => {});
  }, []);
  const choose = (o: OutputFile) => {
    onPick(o.inventory, o.bank);
    setUsed(o.file);
  };
  const pick = async () => {
    const f = await askForFile(["txt"]);
    if (!f) return;
    setError(null);
    try {
      const o = await readOutputFile(f);
      setFiles((all) => [o, ...all.filter((x) => x.file !== o.file)]);
      choose(o);
    } catch (e) {
      setError(errText(e));
    }
  };
  return (
    <div className="notice small" style={{ marginTop: 12 }}>
      <div className="row">
        <span className="grow">
          Let EQL Forge read your bag sizes: in game, type <code>/outputfile inventory</code>, then pick the file it made. It's in your game folder and its name
          ends in <code>-Inventory.txt</code>.
        </span>
        <button className="btn small" onClick={pick}>
          Choose the file…
        </button>
      </div>
      {error && (
        <div className="warnc" style={{ marginTop: 6 }}>
          {error}
        </div>
      )}
      {files.length > 0 && (
        <div className="list" style={{ marginTop: 8 }}>
          {files.map((f) => (
            <div className="item" key={f.file}>
              <div className="grow">
                <div>{f.character}</div>
                <div className="faint small">
                  Saved {f.modified} · bags {f.inventory.filter((n) => n > 0).length} · bank bags {f.bank.filter((n) => n > 0).length}
                </div>
              </div>
              <button className="btn small" onClick={() => choose(f)}>
                {used === f.file ? "Used ✓" : "Use these sizes"}
              </button>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
