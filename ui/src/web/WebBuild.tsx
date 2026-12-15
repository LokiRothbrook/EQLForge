import { useEffect, useRef, useState } from "react";
import { api, BuildReport, errText, Recipe } from "../api";
import { skippedText } from "../buildNotes";
import { listen } from "../platform";
import { buildZip, download, recipeFile } from "./backend";
import { ErrorNotice } from "../widgets";

const size = (b: Blob) => (b.size < 1 << 20 ? `${Math.max(1, Math.round(b.size / 1024))} KB` : `${(b.size / (1 << 20)).toFixed(1)} MB`);

interface Result {
  recipe: string;
  name: string;
  hud: boolean;
  zip: Blob;
  file: Blob;
  report: BuildReport;
}

/** Step 3 in the browser: make the zip and the recipe file, and say what to do with them. */
export default function WebBuild({ recipe: r, autoBuild, nameProblems }: { recipe: Recipe; autoBuild: number; nameProblems: string[] }) {
  const [problems, setProblems] = useState<string[]>([]);
  const [progress, setProgress] = useState<{ fraction: number; message: string } | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [done, setDone] = useState<Result | null>(null);
  const [got, setGot] = useState<{ zip?: boolean; file?: boolean }>({});
  const busy = useRef(false);
  const doneCard = useRef<HTMLDivElement>(null);
  const key = JSON.stringify(r);

  useEffect(() => {
    api
      .validateRecipe(r)
      .then(setProblems)
      .catch(() => {});
  }, [key]); // eslint-disable-line react-hooks/exhaustive-deps
  useEffect(() => {
    const un = listen<{ fraction: number; message: string }>("build-progress", (e) => {
      if (busy.current) setProgress(e.payload);
    });
    return () => {
      un.then((f) => f());
    };
  }, []);
  // the missing image has its own message at the top of the page
  const missing = problems.some((x) => x.startsWith("Your background image"));
  const all = [...new Set([...nameProblems, ...problems.filter((x) => !x.startsWith("Your background image"))])];
  const blocked = missing || all.length > 0;

  const build = async () => {
    if (busy.current) return;
    busy.current = true;
    setError(null);
    setDone(null);
    setGot({});
    setProgress({ fraction: 0, message: "Starting" });
    try {
      const { zip, report } = await buildZip(r);
      setProgress({ fraction: 1, message: "Making your recipe file" });
      setDone({ recipe: key, name: r.name, hud: !!r.hudLayouts, zip, file: await recipeFile(r), report });
    } catch (e) {
      setError(errText(e));
    } finally {
      busy.current = false;
      setProgress(null);
    }
  };
  useEffect(() => {
    if (done) doneCard.current?.scrollIntoView({ block: "nearest", behavior: "smooth" });
  }, [done]);

  // the Build button in the editing box: start once the checks are in
  const autoRan = useRef(0);
  useEffect(() => {
    if (!autoBuild || autoRan.current === autoBuild) return;
    const t = setTimeout(() => {
      autoRan.current = autoBuild;
      if (!blocked) build();
    }, 300);
    return () => clearTimeout(t);
  }, [autoBuild, problems]); // eslint-disable-line react-hooks/exhaustive-deps

  return (
    <>
      <h2>Build &amp; download</h2>
      <p className="lead">Your UI is made right here on your computer, from your own game files. Nothing is uploaded.</p>
      <div className="card">
        <p>
          Building <b>{r.name}</b> <span className="small faint">(rename it on the Starting look page)</span>
        </p>
        {all.map((x) => (
          <div className="notice bad" key={x}>
            {x}
          </div>
        ))}
        <div className="row" style={{ marginTop: 14 }}>
          <button className="btn primary big" disabled={!!progress || blocked} onClick={build}>
            {progress ? "Building…" : done ? "Build again" : "Build my UI"}
          </button>
          {progress && <span className="hint">This can take a minute on an older computer. Keep this page open.</span>}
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
        {error && <ErrorNotice text={error} />}
      </div>

      {done && (
        <div className="card" ref={doneCard}>
          <h3>{done.name} is ready</h3>
          {done.recipe !== key && (
            <div className="notice warn small">
              You've changed your UI since this was built. Press <b>Build again</b> to include your changes.
            </div>
          )}
          {done.report.skipped.length > 0 && <div className="notice warn small">{skippedText(done.report.skipped)}</div>}
          {done.report.warnings
            .filter((w) => !done.report.skipped.some((s) => w.startsWith(`${s} skipped:`)))
            .map((w) => (
              <div className="notice warn small" key={w}>
                {w}
              </div>
            ))}
          <div className="webfiles">
            <div>
              <button
                className="btn primary big"
                onClick={() => {
                  download(done.zip, `${done.name}.zip`);
                  setGot((g) => ({ ...g, zip: true }));
                }}
              >
                {got.zip ? "Downloaded ✓" : "Download your UI"}
              </button>
              <p className="small muted">
                <b>{done.name}.zip</b> · {size(done.zip)}
                <br />
                Your finished UI, with instructions inside.
              </p>
            </div>
            <div>
              <button
                className="btn big"
                onClick={() => {
                  download(done.file, `${done.name}.eqlforge`);
                  setGot((g) => ({ ...g, file: true }));
                }}
              >
                {got.file ? "Downloaded ✓" : "Download your recipe"}
              </button>
              <p className="small muted">
                <b>{done.name}.eqlforge</b> · {size(done.file)}
                <br />
                All your choices. Keep it: import it here or in the EQL Forge app to change or rebuild your UI later.
              </p>
            </div>
          </div>
          <h3 style={{ marginTop: 16 }}>Put it in your game</h3>
          <ol className="webhow">
            <li>
              Open <b>{done.name}.zip</b> and extract the <b>{done.name}</b> folder into the <code>uifiles</code> folder inside your EverQuest Legends folder.
              You should end up with <code>uifiles\{done.name}</code>, with the UI's files directly inside it.
            </li>
            <li>
              In game, type <code>/loadskin {done.name} 1</code>
              {done.hud && (
                <>
                  , or <code>/loadskin {done.name} 0</code> to also use EQL Forge's window layout (this moves your windows)
                </>
              )}
              .
            </li>
            <li>
              To go back to the game's own UI, type <code>/loadskin default_modern 1</code>.
            </li>
          </ol>
          <div className="notice small">
            If chat windows go missing after loading a UI, camp to the character screen and log back in. If a game patch changes the UI, come back here, import
            your recipe and build it again.
          </div>
          <details style={{ marginTop: 10 }}>
            <summary className="small muted">Build details</summary>
            <pre className="small mono muted" style={{ whiteSpace: "pre-wrap" }}>
              {done.report.log.join("\n")}
            </pre>
          </details>
        </div>
      )}
    </>
  );
}
