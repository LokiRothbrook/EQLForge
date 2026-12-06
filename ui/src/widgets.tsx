import { ask } from "@tauri-apps/plugin-dialog";
// Small shared controls.

export function Check(p: { label: string; checked: boolean; onChange: (v: boolean) => void; disabled?: boolean }) {
  return (
    <label className="check" style={{ margin: "6px 0", opacity: p.disabled ? 0.55 : 1 }}>
      <input type="checkbox" checked={p.checked} disabled={p.disabled} onChange={(e) => p.onChange(e.target.checked)} />
      {p.label}
    </label>
  );
}

export function ColorInput(p: { label: string; value: string; onChange: (v: string) => void }) {
  return (
    <label className="swatch-input" title={p.value}>
      <input type="color" value={p.value} onChange={(e) => p.onChange(e.target.value)} />
      {p.label && <span className="small muted">{p.label}</span>}
    </label>
  );
}

export function Soon() {
  return <span className="soon">soon</span>;
}

/** Yes/no question (native dialog in the app, confirm() in a browser). */
export async function askUser(message: string, title: string, okLabel: string): Promise<boolean> {
  if ("__TAURI_INTERNALS__" in window) {
    return ask(message, { title, kind: "warning", okLabel, cancelLabel: "Cancel" });
  }
  return window.confirm(message);
}
