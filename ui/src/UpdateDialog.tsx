import { openLink, Release, skipVersion } from "./updates";

/** A newer EQL Forge is out: show where to get it (works for every kind of install). */
export default function UpdateDialog(p: { release: Release; current: string; onClose: () => void }) {
  const notes = p.release.notes.trim().split(/\r?\n/).filter((l) => l.trim()).slice(0, 8);
  return (
    <div className="modal-back" onClick={p.onClose}>
      <div className="modal card" onClick={(e) => e.stopPropagation()}>
        <h3>A new version of EQL Forge is available</h3>
        <p className="small">Version <b>{p.release.version}</b> is out. You have {p.current}. Your saved UIs and settings stay as they are when you update.</p>
        {notes.length > 0 && (
          <div className="notice small" style={{ maxHeight: 160, overflow: "auto", whiteSpace: "pre-wrap" }}>{notes.join("\n")}</div>
        )}
        <div className="row" style={{ marginTop: 12 }}>
          <button className="btn primary" onClick={() => { openLink(p.release.url); p.onClose(); }}>Download</button>
          <button className="btn" onClick={() => { skipVersion(p.release.version); p.onClose(); }}>Skip this version</button>
          <button className="btn" onClick={p.onClose}>Later</button>
        </div>
      </div>
    </div>
  );
}
