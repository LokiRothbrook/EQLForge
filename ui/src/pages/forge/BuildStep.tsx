import { useEffect, useRef, useState } from "react";
import { save } from "@tauri-apps/plugin-dialog";
import { revealItemInDir } from "@tauri-apps/plugin-opener";
import { listen } from "../../platform";
import { api, BuildReport, errText } from "../../api";
import { skippedText } from "../../buildNotes";
import { buffWinsChanged } from "./Buffs";
import { WindowSizes } from "./Experimental";
import type { Props } from "./types";
import { ErrorNotice, Notice } from "../../widgets";

export function BuildStep(p: Props & { autoBuild: number }) {
  const r = p.recipe;
  const [problems, setProblems] = useState<string[]>([]);
  const [progress, setProgress] = useState<{ fraction: number; message: string } | null>(null);
  const [report, setReport] = useState<BuildReport | null>(null);
  const [error, setError] = useState<string | null>(null);
  const exists = p.install?.skins.some((s) => s.toLowerCase() === r.name.toLowerCase());
  const forged = p.install?.forged.some((s) => s.toLowerCase() === r.name.toLowerCase());

  useEffect(() => {
    api
      .validateRecipe(r)
      .then((v) =>
        setProblems(
          p.uiNames.some((n) => n.toLowerCase() === r.name.toLowerCase())
            ? [...v, `You already have a UI called ${r.name}. Rename this one on the Starting look page.`]
            : v,
        ),
      )
      .catch(() => {});
  }, [r]); // eslint-disable-line react-hooks/exhaustive-deps

  useEffect(() => {
    const un = listen<{ fraction: number; message: string }>("build-progress", (e) => setProgress(e.payload));
    return () => {
      un.then((f) => f());
    };
  }, []);

  const build = async () => {
    if (!p.game) return;
    if ((p.dirty || !p.savedId) && !(await p.save())) return;
    setError(null);
    setReport(null);
    setProgress({ fraction: 0, message: "Starting" });
    try {
      setReport(await api.buildSkin(p.game, r));
      await p.markBuilt();
      await p.refreshInstall();
    } catch (e) {
      setError(errText(e));
    } finally {
      setProgress(null);
    }
  };

  // the Build button in the editing box: start once the checks are in
  const autoRan = useRef(0);
  useEffect(() => {
    if (!p.autoBuild || autoRan.current === p.autoBuild || progress) return;
    const t = setTimeout(() => {
      autoRan.current = p.autoBuild;
      if (problems.length === 0 && !(exists && !forged)) build();
    }, 300);
    return () => clearTimeout(t);
  }, [p.autoBuild, problems]); // eslint-disable-line react-hooks/exhaustive-deps

  const [shareMsg, setShareMsg] = useState<{ kind: string; text: string } | null>(null);
  const [zipProgress, setZipProgress] = useState<{ fraction: number; message: string } | null>(null);
  useEffect(() => {
    const un = listen<{ fraction: number; message: string }>("export-progress", (e) => setZipProgress(e.payload));
    return () => {
      un.then((f) => f());
    };
  }, []);
  const shareRecipe = async () => {
    const f = await save({ defaultPath: `${r.name}.eqlforge`, filters: [{ name: "EQL Forge recipe", extensions: ["eqlforge"] }] });
    if (!f) return;
    try {
      await api.exportShare(p.game, r, f);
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
      setShareMsg({
        kind: "ok",
        text: `Saved ${f} (${rep.kept} files; ${rep.skipped} unchanged game files left out). Players extract it into uifiles; no app needed.`,
      });
    } catch (e) {
      setShareMsg({ kind: "bad", text: errText(e) });
    } finally {
      setZipProgress(null);
    }
  };

  return (
    <>
      <h2>Build &amp; install</h2>
      <p className="lead">
        Your UI is written as a new folder in the game's <code>uifiles</code> folder. The game's own UI files are never changed.
      </p>
      <div className="card">
        <p>
          Building <b>{r.name}</b> <span className="small faint">(rename it on the Starting look page)</span>. It's saved to My UIs first.
        </p>
        {exists && !forged && (
          <div className="notice bad">
            A UI called <b>{r.name}</b> already exists and wasn't made by EQL Forge. Pick another name so it isn't replaced.
          </div>
        )}
        {forged && (
          <div className="notice">
            This replaces the <b>{r.name}</b> you built before.
          </div>
        )}
        {problems.map((x) => (
          <div className="notice bad" key={x}>
            {x}
          </div>
        ))}
        <div className="row" style={{ marginTop: 14 }}>
          <button className="btn primary big" disabled={!!progress || problems.length > 0 || (exists && !forged)} onClick={build}>
            {progress ? "Building…" : forged ? "Rebuild my UI" : "Build my UI"}
          </button>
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

      {(r.playerWindow.statsLayout || buffWinsChanged(r.playerWindow)) && p.game && <WindowSizes game={p.game} skin={r.name} />}

      <div className="card">
        <h3>Share</h3>
        <div className="row" style={{ alignItems: "flex-start" }}>
          <div className="grow">
            <button className="btn" onClick={shareRecipe}>
              Share recipe…
            </button>
            <p className="small muted">
              A small <code>.eqlforge</code> file with your settings and images. Friends with EQL Forge double-click it, and it's built from their own game
              files, so it keeps working after patches. Best way to share.
            </p>
          </div>
          <div className="grow">
            <button className="btn" disabled={!!zipProgress || problems.length > 0} onClick={exportZip}>
              Export UI zip…
            </button>
            <p className="small muted">
              The finished UI in a zip, for players without EQL Forge: they extract it into <code>uifiles</code>. It's a snapshot of today's game files, so it
              can go out of date after a patch. Your recipe is inside, so EQL Forge users can rebuild it.
            </p>
          </div>
        </div>
        {zipProgress && (
          <div style={{ marginTop: 10 }}>
            <div className="progress">
              <div style={{ width: `${Math.round(zipProgress.fraction * 100)}%` }} />
            </div>
            <div className="small muted" style={{ marginTop: 6 }}>
              {zipProgress.message}…
            </div>
          </div>
        )}
        {shareMsg && <Notice kind={shareMsg.kind} text={shareMsg.text} small />}
      </div>

      {report && (
        <div className="card">
          <h3>Done!</h3>
          <div className="notice ok">
            Wrote {report.files} files to <span className="mono small">{report.folder}</span>.
          </div>
          {report.skipped.length > 0 && <div className="notice warn small">{skippedText(report.skipped)}</div>}
          {report.warnings
            .filter((w) => !report.skipped.some((s) => w.startsWith(`${s} skipped:`)))
            .map((w) => (
              <div className="notice warn small" key={w}>
                {w}
              </div>
            ))}
          <p>
            <b>To use it in game</b>, type:
          </p>
          <p>
            <code>/loadskin {r.name} 1</code> &nbsp;<span className="muted small">keeps your window positions</span>
          </p>
          {r.hudLayouts && (
            <p>
              <code>/loadskin {r.name} 0</code> &nbsp;<span className="muted small">uses EQL Forge's designed layout (resets window positions)</span>
            </p>
          )}
          <div className="notice small">
            If chat windows go missing after loading a UI, camp to the character screen and log back in instead of using <code>/loadskin</code> again.
          </div>
          <div className="row">
            <button className="btn" onClick={() => revealItemInDir(report.folder).catch(() => {})}>
              Open the folder
            </button>
          </div>
          <details style={{ marginTop: 10 }}>
            <summary className="small muted">Build details</summary>
            <pre className="small mono muted" style={{ whiteSpace: "pre-wrap" }}>
              {report.log.join("\n")}
            </pre>
          </details>
        </div>
      )}
    </>
  );
}
