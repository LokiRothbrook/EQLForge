import { useEffect, useRef, useState } from "react";
import { readText, writeText } from "@tauri-apps/plugin-clipboard-manager";

/**
 * The app's own right-click menu. The web view's built-in one (Reload, Back,
 * Forward, Inspect...) is blocked everywhere; text boxes and selected text get
 * Cut / Copy / Paste / Select all instead. Browser keys that would reload or
 * leave the page (and lose unsaved edits) are blocked too.
 */

type Field = HTMLInputElement | HTMLTextAreaElement;
interface Menu {
  x: number;
  y: number;
  field: Field | null;
  selection: string;
}

const TEXT_TYPES = new Set(["text", "search", "url", "email", "number", "tel", ""]);

function editableField(t: EventTarget | null): Field | null {
  if (t instanceof HTMLTextAreaElement) return t;
  if (t instanceof HTMLInputElement && TEXT_TYPES.has(t.type)) return t;
  return null;
}

const inTauri = () => "__TAURI_INTERNALS__" in window;

/** Copy text to the clipboard (the app's own clipboard in the desktop app). */
export async function copy(text: string) {
  if (!text) return;
  try {
    if (inTauri()) await writeText(text);
    else await navigator.clipboard.writeText(text);
  } catch {
    /* nothing to do */
  }
}

async function paste(): Promise<string> {
  try {
    return (inTauri() ? await readText() : await navigator.clipboard.readText()) ?? "";
  } catch {
    return "";
  }
}

/** Put text into a React-controlled field so its onChange runs. */
function insert(field: Field, text: string) {
  field.focus();
  const start = field.selectionStart ?? field.value.length;
  const end = field.selectionEnd ?? field.value.length;
  const value = field.value.slice(0, start) + text + field.value.slice(end);
  const proto = field instanceof HTMLTextAreaElement ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
  Object.getOwnPropertyDescriptor(proto, "value")?.set?.call(field, value);
  field.dispatchEvent(new Event("input", { bubbles: true }));
  try {
    field.setSelectionRange(start + text.length, start + text.length);
  } catch {
    /* number inputs don't have a selection */
  }
}

function selectedIn(field: Field): string {
  try {
    const s = field.selectionStart ?? 0,
      e = field.selectionEnd ?? 0;
    return field.value.slice(s, e);
  } catch {
    return "";
  }
}

/** Keys that reload, print, view source or go back in a browser. */
function blockedKey(e: KeyboardEvent): boolean {
  const k = e.key.toLowerCase();
  const mod = e.ctrlKey || e.metaKey;
  if (k === "f5" || k === "f7" || k === "browserback" || k === "browserforward" || k === "browserrefresh") return true;
  if (mod && (k === "r" || k === "p" || k === "u" || k === "g" || k === "j")) return true;
  if (e.altKey && (k === "arrowleft" || k === "arrowright")) return true;
  return false;
}

export default function ContextMenu() {
  const [menu, setMenu] = useState<Menu | null>(null);
  const box = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const onMenu = (e: MouseEvent) => {
      e.preventDefault();
      const field = editableField(e.target);
      const selection = field ? selectedIn(field) : (window.getSelection()?.toString() ?? "");
      if (!field && !selection) {
        setMenu(null);
        return;
      }
      setMenu({ x: e.clientX, y: e.clientY, field, selection });
    };
    const onKey = (e: KeyboardEvent) => {
      if (blockedKey(e)) e.preventDefault();
      if (e.key === "Escape") setMenu(null);
    };
    const close = (e: MouseEvent) => {
      if (box.current && !box.current.contains(e.target as Node)) setMenu(null);
    };
    // mouse back/forward buttons
    const onMouseButton = (e: MouseEvent) => {
      if (e.button === 3 || e.button === 4) e.preventDefault();
    };
    const onBlur = () => setMenu(null);
    window.addEventListener("contextmenu", onMenu);
    window.addEventListener("keydown", onKey, true);
    window.addEventListener("mousedown", close, true);
    window.addEventListener("mousedown", onMouseButton, true);
    window.addEventListener("mouseup", onMouseButton, true);
    window.addEventListener("blur", onBlur);
    return () => {
      window.removeEventListener("contextmenu", onMenu);
      window.removeEventListener("keydown", onKey, true);
      window.removeEventListener("mousedown", close, true);
      window.removeEventListener("mousedown", onMouseButton, true);
      window.removeEventListener("mouseup", onMouseButton, true);
      window.removeEventListener("blur", onBlur);
    };
  }, []);

  // keep the menu on screen
  useEffect(() => {
    const el = box.current;
    if (!menu || !el) return;
    const r = el.getBoundingClientRect();
    const x = Math.min(menu.x, window.innerWidth - r.width - 4);
    const y = Math.min(menu.y, window.innerHeight - r.height - 4);
    el.style.left = `${Math.max(4, x)}px`;
    el.style.top = `${Math.max(4, y)}px`;
  }, [menu]);

  if (!menu) return null;
  const f = menu.field;
  const editable = !!f && !f.readOnly && !f.disabled;
  const run = (fn: () => void | Promise<void>) => async () => {
    setMenu(null);
    await fn();
  };
  const items: [string, boolean, () => void | Promise<void>][] = f
    ? [
        [
          "Cut",
          editable && !!menu.selection,
          async () => {
            await copy(menu.selection);
            insert(f, "");
          },
        ],
        ["Copy", !!menu.selection, () => copy(menu.selection)],
        [
          "Paste",
          editable,
          async () => {
            const t = await paste();
            if (t) insert(f, t);
          },
        ],
        [
          "Select all",
          !!f.value,
          () => {
            f.focus();
            f.select();
          },
        ],
      ]
    : [["Copy", true, () => copy(menu.selection)]];

  return (
    <div ref={box} className="ctxmenu" role="menu" style={{ left: menu.x, top: menu.y }} onContextMenu={(e) => e.preventDefault()}>
      {items.map(([label, enabled, fn]) => (
        <button key={label} role="menuitem" disabled={!enabled} onMouseDown={(e) => e.preventDefault()} onClick={run(fn)}>
          {label}
        </button>
      ))}
    </div>
  );
}
