import { createPortal } from "react-dom";
import { useEffect, useRef, useState, type CSSProperties } from "react";
import { api } from "./api";
import { copy } from "./ContextMenu";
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

type Question = { message: string; title: string; okLabel: string; cancelLabel: string; resolve: (v: boolean) => void };
let showQuestion: ((q: Question) => void) | null = null;

/** Yes/no question in the app's own themed dialog. */
/** A question with OK and cancel buttons (no cancel button when cancelLabel is ""). */
export function askUser(message: string, title: string, okLabel: string, cancelLabel = "Cancel"): Promise<boolean> {
  return new Promise((resolve) => {
    if (!showQuestion) return resolve(window.confirm(message));
    showQuestion({ message, title, okLabel, cancelLabel, resolve });
  });
}

/** Mount once: draws the dialogs askUser opens. */
export function DialogHost() {
  const [q, setQ] = useState<Question | null>(null);
  useEffect(() => {
    showQuestion = setQ;
    return () => {
      showQuestion = null;
    };
  }, []);
  useEffect(() => {
    if (!q) return;
    const key = (e: KeyboardEvent) => {
      if (e.key === "Escape") done(false);
    };
    window.addEventListener("keydown", key);
    return () => window.removeEventListener("keydown", key);
  });
  if (!q) return null;
  const done = (v: boolean) => {
    q.resolve(v);
    setQ(null);
  };
  return createPortal(
    <div className="modal-back question" onClick={() => done(false)}>
      <div className="modal card" onClick={(e) => e.stopPropagation()}>
        <h3>{q.title}</h3>
        {q.message.split("\n\n").map((para, i) => (
          <p key={i} className="small" style={{ whiteSpace: "pre-line" }}>
            {para}
          </p>
        ))}
        <div className="row" style={{ marginTop: 12 }}>
          <button className={`btn ${/delete|remove/i.test(q.okLabel) ? "danger" : "primary"}`} autoFocus onClick={() => done(true)}>
            {q.okLabel}
          </button>
          {q.cancelLabel && (
            <button className="btn" onClick={() => done(false)}>
              {q.cancelLabel}
            </button>
          )}
        </div>
      </div>
    </div>,
    document.body,
  );
}

/** Mount once: every title="..." in the app shows as a themed tooltip
 *  instead of the system one. */
export function TooltipHost() {
  const [tip, setTip] = useState<{ text: string; x: number; y: number } | null>(null);
  const el = useRef<HTMLElement | null>(null);
  const timer = useRef<number | undefined>(undefined);
  useEffect(() => {
    const restore = () => {
      if (el.current?.dataset.tip !== undefined) {
        el.current.setAttribute("title", el.current.dataset.tip);
        delete el.current.dataset.tip;
      }
      el.current = null;
      clearTimeout(timer.current);
      setTip(null);
    };
    const over = (e: MouseEvent) => {
      const t = (e.target as HTMLElement | null)?.closest?.("[title]") as HTMLElement | null;
      if (!t || t === el.current) return;
      restore();
      const text = t.getAttribute("title") ?? "";
      if (!text.trim()) return;
      t.dataset.tip = text;
      t.removeAttribute("title");
      el.current = t;
      timer.current = window.setTimeout(() => {
        const r = t.getBoundingClientRect();
        setTip({ text, x: r.left + r.width / 2, y: r.bottom + 8 });
      }, 350);
    };
    const out = (e: MouseEvent) => {
      if (el.current && !el.current.contains(e.relatedTarget as Node | null)) restore();
    };
    document.addEventListener("mouseover", over);
    document.addEventListener("mouseout", out);
    document.addEventListener("mousedown", restore);
    window.addEventListener("scroll", restore, true);
    return () => {
      document.removeEventListener("mouseover", over);
      document.removeEventListener("mouseout", out);
      document.removeEventListener("mousedown", restore);
      window.removeEventListener("scroll", restore, true);
    };
  }, []);
  const box = useRef<HTMLDivElement>(null);
  const [pos, setPos] = useState<{ left: number; top: number } | null>(null);
  useEffect(() => {
    if (!tip || !box.current) return setPos(null);
    const b = box.current.getBoundingClientRect();
    const left = Math.min(Math.max(8, tip.x - b.width / 2), window.innerWidth - b.width - 8);
    let top = tip.y;
    if (top + b.height > window.innerHeight - 8) top = tip.y - b.height - 16 - (el.current?.getBoundingClientRect().height ?? 0);
    setPos({ left, top: Math.max(8, top) });
  }, [tip]);
  if (!tip) return null;
  return (
    <div ref={box} className="tooltip" style={{ left: pos?.left ?? -9999, top: pos?.top ?? -9999 }}>
      {tip.text}
    </div>
  );
}

/** What a bug report needs: the app version, the system and the error itself. */
async function errorDetails(text: string): Promise<string> {
  let version = "unknown";
  try {
    version = (await api.appInfo()).version;
  } catch {
    /* still worth copying the rest */
  }
  return [`EQL Forge ${version}`, `System: ${navigator.userAgent}`, `Error: ${text}`].join("\n");
}

/** An error message with a button that copies the details for a bug report. */
export function ErrorNotice(p: { text: string; small?: boolean; style?: CSSProperties }) {
  const [copied, setCopied] = useState(false);
  return (
    <div className={`notice bad${p.small ? " small" : ""}`} style={p.style}>
      {p.text}{" "}
      <button
        className="btn link small"
        title="Copies the app version, your system and this message, to paste into a bug report"
        onClick={async () => {
          await copy(await errorDetails(p.text));
          setCopied(true);
        }}
      >
        {copied ? "Copied" : "Copy details"}
      </button>
    </div>
  );
}

/** A message from an action: errors get the Copy details button. */
export function Notice(p: { kind: string; text: string; small?: boolean }) {
  if (p.kind === "bad") return <ErrorNotice text={p.text} small={p.small} />;
  return <div className={`notice ${p.kind}${p.small ? " small" : ""}`}>{p.text}</div>;
}
