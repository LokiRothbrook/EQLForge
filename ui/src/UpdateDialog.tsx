import { createPortal } from "react-dom";
import { useState } from "react";
import { check } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import { canSelfUpdate, openLink, Release, skipVersion } from "./updates";

type Stage = { kind: "ask" } | { kind: "downloading"; pct: number | null } | { kind: "installing" } | { kind: "failed"; why: string };

/** A newer EQL Forge is out. Copies that can update themselves (Windows and macOS installers,
 *  the Linux AppImage) download, install and restart; the rest open the download page. */
export default function UpdateDialog(p: { release: Release; current: string; onClose: () => void }) {
  const notes = p.release.notes
    .trim()
    .split(/\r?\n/)
    .filter((l) => l.trim())
    .slice(0, 8);
  const [stage, setStage] = useState<Stage>({ kind: "ask" });
  const busy = stage.kind === "downloading" || stage.kind === "installing";
  const download = () => {
    openLink(p.release.url);
    p.onClose();
  };
  const updateNow = async () => {
    setStage({ kind: "downloading", pct: null });
    try {
      const u = await check();
      if (!u) {
        // this release has no self-update files (or they aren't up yet): fall back to the page
        download();
        return;
      }
      let total = 0;
      let got = 0;
      await u.downloadAndInstall((e) => {
        if (e.event === "Started") total = e.data.contentLength ?? 0;
        else if (e.event === "Progress") {
          got += e.data.chunkLength;
          setStage({ kind: "downloading", pct: total ? Math.min(100, Math.round((got / total) * 100)) : null });
        } else if (e.event === "Finished") setStage({ kind: "installing" });
      });
      await relaunch();
    } catch (e) {
      setStage({ kind: "failed", why: String(e) });
    }
  };
  return createPortal(
    <div className="modal-back" onClick={busy ? undefined : p.onClose}>
      <div className="modal card" onClick={(e) => e.stopPropagation()}>
        <h3>A new version of EQL Forge is available</h3>
        <p className="small">
          Version <b>{p.release.version}</b> is out. You have {p.current}. Your saved UIs and settings stay as they are when you update.
        </p>
        {notes.length > 0 && (
          <div className="notice small" style={{ maxHeight: 160, overflow: "auto", whiteSpace: "pre-wrap" }}>
            {notes.join("\n")}
          </div>
        )}
        {stage.kind === "downloading" && (
          <div style={{ marginTop: 10 }}>
            <div className="small muted">Downloading{stage.pct !== null ? ` ${stage.pct}%` : "…"}</div>
            <div className="progress">
              <div style={{ width: `${stage.pct ?? 5}%` }} />
            </div>
          </div>
        )}
        {stage.kind === "installing" && (
          <p className="small muted" style={{ marginTop: 10 }}>
            Installing. EQL Forge will restart on its own.
          </p>
        )}
        {stage.kind === "failed" && (
          <p className="small warnc" style={{ marginTop: 10 }}>
            The update couldn't be installed ({stage.why}). You can download it from the release page instead.
          </p>
        )}
        <div className="row" style={{ marginTop: 12 }}>
          {canSelfUpdate() && stage.kind !== "failed" ? (
            <button className="btn primary" disabled={busy} onClick={updateNow}>
              {busy ? "Updating…" : "Update now"}
            </button>
          ) : (
            <button className="btn primary" onClick={download}>
              Download
            </button>
          )}
          <button
            className="btn"
            disabled={busy}
            onClick={() => {
              skipVersion(p.release.version);
              p.onClose();
            }}
          >
            Skip this version
          </button>
          <button className="btn" disabled={busy} onClick={p.onClose}>
            Later
          </button>
        </div>
      </div>
    </div>,
    document.body,
  );
}
