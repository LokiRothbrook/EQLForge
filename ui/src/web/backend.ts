// Answers the same commands as the desktop app, using the engine in web workers.
// Nothing here talks to a server: the engine is downloaded once with the page
// and everything else happens on the player's computer.
import wasmUrl from "./engine/eqlforge_web_bg.wasm?url";
import type { BuildReport, InstallInfo, OutputFile, PalettePreset, Recipe, SharedFile } from "../api";
import type { WebPlatform } from "../platform";
import type { GameFiles } from "./folder";

/** quick = instant answers for the controls; draw = the preview and builds; tiles = close-ups and picture tiles. */
type Lane = "quick" | "draw" | "tiles";
const LANES: Lane[] = ["quick", "draw", "tiles"];
const LANE: Record<string, Lane> = {
  preview: "draw",
  build: "draw",
  share_file: "draw",
  closeup: "tiles",
  fantasy_tiles: "tiles",
  background_tiles: "tiles",
  ring_preview: "tiles",
  cursor_preview: "tiles",
};
/** Only the newest of these matters: while one waits its turn, a newer one takes its place. */
const NEWEST_ONLY = new Set(["preview", "closeup", "fantasy_tiles", "background_tiles", "ring_preview", "cursor_preview"]);

interface Job {
  op: string;
  args: any;
  key: string | null;
  done: { ok: (v: any) => void; fail: (e: unknown) => void }[];
  transfer?: Transferable[];
}

let engine: Promise<WebAssembly.Module> | null = null;
/** Download the engine (once). */
export function loadEngine(): Promise<WebAssembly.Module> {
  engine ??= (async () => {
    const r = await fetch(wasmUrl);
    if (!r.ok) throw new Error(`The page couldn't load its engine (${r.status}). Check your connection and reload the page.`);
    return WebAssembly.compile(await r.arrayBuffer());
  })().catch((e) => {
    engine = null;
    throw e;
  });
  return engine;
}

let mounted: [string, File][] = [];
/** Images the player added, by the path the engine knows them by. */
const images = new Map<string, { name: string; data: Uint8Array }>();
const listeners = new Map<string, Set<(e: { payload: any }) => void>>();
const emit = (event: string, payload: unknown) => listeners.get(event)?.forEach((cb) => cb({ payload }));

class EngineWorker {
  private worker: Worker | null = null;
  private queue: Job[] = [];
  private current: Job | null = null;
  private starting = false;

  run<T>(op: string, args: any = {}, key: string | null = null): Promise<T> {
    return new Promise<T>((ok, fail) => {
      const waiting = key ? this.queue.find((j) => j.key === key) : undefined;
      if (waiting) {
        waiting.args = args;
        waiting.done.push({ ok, fail });
      } else this.queue.push({ op, args, key, done: [{ ok, fail }] });
      this.next();
    });
  }

  /** Throw the engine's memory away; the next job starts a fresh one. */
  stop() {
    this.worker?.terminate();
    this.worker = null;
    const j = this.current;
    this.current = null;
    j?.done.forEach((d) => d.fail("Stopped."));
  }

  private async start(): Promise<Worker> {
    const module = await loadEngine();
    const w = new Worker(new URL("./worker.ts", import.meta.url), { type: "module" });
    w.onmessage = (e) => {
      const m = e.data;
      if (m.progress) return emit("build-progress", m.progress);
      if (m.id === 0) return; // start-up work
      const j = this.current;
      this.current = null;
      // a build uses a lot of memory, which only a new engine gives back
      if (m.fatal || j?.op === "build") this.stop();
      if (m.error !== undefined) j?.done.forEach((d) => d.fail(m.error));
      else j?.done.forEach((d) => d.ok(m.value));
      this.next();
    };
    w.onerror = (e) => {
      e.preventDefault();
      const j = this.current;
      this.current = null;
      this.stop();
      j?.done.forEach((d) => d.fail("The engine stopped. Reload the page and try again."));
      this.next();
    };
    w.postMessage({ id: 0, op: "init", args: { module } });
    if (mounted.length) w.postMessage({ id: 0, op: "mount", args: { files: mounted } });
    for (const i of images.values()) w.postMessage({ id: 0, op: "import_image", args: i });
    return w;
  }

  private async next() {
    if (this.current || this.starting || !this.queue.length) return;
    if (!this.worker) {
      this.starting = true;
      try {
        this.worker = await this.start();
      } catch (e) {
        this.queue.splice(0).forEach((j) => j.done.forEach((d) => d.fail(e)));
        return;
      } finally {
        this.starting = false;
      }
    }
    const j = (this.current = this.queue.shift()!);
    this.worker.postMessage({ id: 1, op: j.op, args: j.args });
  }

  /** Tell a running engine about something new (it's also given to engines started later). */
  tell(op: string, args: any) {
    this.worker?.postMessage({ id: 0, op, args });
  }
}

const workers: Record<Lane, EngineWorker> = { quick: new EngineWorker(), draw: new EngineWorker(), tiles: new EngineWorker() };
const send = <T>(op: string, args?: any): Promise<T> =>
  workers[LANE[op] ?? "quick"].run<T>(op, args, NEWEST_ONLY.has(op) ? `${op}:${args?.kind ?? args?.style ?? ""}` : null);

function keepImage(path: string, name: string, data: Uint8Array) {
  images.set(path, { name, data });
  // the quick engine read it already
  for (const l of LANES) if (l !== "quick") workers[l].tell("import_image", { name, data });
}

let game: GameFiles | null = null;

/** Use the folder the player picked. */
export async function openGame(g: GameFiles): Promise<InstallInfo> {
  mounted = g.files;
  game = g;
  for (const l of LANES) workers[l].tell("mount", { files: mounted });
  return send<InstallInfo>("inspect_install");
}

/** Read a recipe, a share file or a UI zip. */
export async function readRecipeFile(f: File): Promise<SharedFile> {
  const data = new Uint8Array(await f.arrayBuffer());
  const { share, image } = await send<{ share: SharedFile; image?: Uint8Array }>("read_share", { name: f.name, data });
  const path = share.recipe.background.image;
  if (path && image) keepImage(path, path.split("/").pop()!, image);
  return share;
}

/** Bag sizes from an inventory file the player picked. */
export async function readOutputFile(f: File): Promise<OutputFile> {
  const d = new Date(f.lastModified);
  const p = (n: number) => String(n).padStart(2, "0");
  const o = await send<OutputFile>("read_outputfile", { name: f.name, data: new Uint8Array(await f.arrayBuffer()) });
  return { ...o, modified: `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}` };
}

export async function buildZip(recipe: Recipe): Promise<{ zip: Blob; report: BuildReport }> {
  const { zip, report } = await send<{ zip: Uint8Array<ArrayBuffer>; report: BuildReport }>("build", { recipe });
  return { zip: new Blob([zip], { type: "application/zip" }), report };
}

export async function recipeFile(recipe: Recipe): Promise<Blob> {
  return new Blob([await send<Uint8Array<ArrayBuffer>>("share_file", { recipe })], { type: "application/octet-stream" });
}

// ---------------------------------------------------- files and saved colors

/** Show the browser's file picker. Must be called from a click. */
export function askForFile(accept: string[]): Promise<File | null> {
  return new Promise((resolve) => {
    const i = document.createElement("input");
    i.type = "file";
    i.accept = accept.map((x) => `.${x}`).join(",");
    i.style.display = "none";
    const done = (f: File | null) => {
      i.remove();
      resolve(f);
    };
    i.onchange = () => done(i.files?.[0] ?? null);
    i.addEventListener("cancel", () => done(null));
    document.body.append(i);
    i.click();
  });
}

export function download(data: Blob, name: string) {
  const a = document.createElement("a");
  a.href = URL.createObjectURL(data);
  a.download = name;
  document.body.append(a);
  a.click();
  a.remove();
  setTimeout(() => URL.revokeObjectURL(a.href), 60_000);
}

const PRESETS = "eqlforge.web.presets";
const myPresets = (): PalettePreset[] => {
  try {
    const v = JSON.parse(localStorage.getItem(PRESETS) ?? "[]");
    return Array.isArray(v) ? v : [];
  } catch {
    return [];
  }
};

/** The image picked last: `pickFile` hands it out, the next commands use it. */
let pickedImage: { token: string; file: File; read?: Promise<{ path: string; report: unknown }> } | null = null;
const readPicked = (token: string) => {
  const p = pickedImage;
  if (!p || p.token !== token) throw "Pick the image again.";
  p.read ??= (async () => {
    const data = new Uint8Array(await p.file.arrayBuffer());
    const r = await send<{ path: string; report: unknown }>("import_image", { name: p.file.name, data });
    keepImage(r.path, p.file.name, data);
    return r;
  })();
  return p.read;
};

export const webBackend: Pick<WebPlatform, "invoke" | "pickFile" | "listen"> = {
  async invoke(cmd, args: any = {}) {
    switch (cmd) {
      case "list_my_presets":
        return myPresets();
      case "save_my_preset": {
        const name = String(args.name).trim();
        if (!name) throw "Give your preset a name.";
        const id = `mine-${name.toLowerCase().replace(/[^a-z0-9]/g, "-")}`;
        const p = await send<PalettePreset>("custom_preset", { ...args, id, name });
        localStorage.setItem(PRESETS, JSON.stringify([...myPresets().filter((x) => x.id !== id), p]));
        return p;
      }
      case "delete_my_preset":
        localStorage.setItem(PRESETS, JSON.stringify(myPresets().filter((x) => x.id !== args.id)));
        return null;
      case "analyze_image":
        return (await readPicked(args.path)).report;
      case "import_image":
        return (await readPicked(args.path)).path;
      case "find_outputfiles": {
        const all = await Promise.all((game?.inventories ?? []).map((f) => readOutputFile(f).catch(() => null)));
        return all.filter((o): o is OutputFile => !!o).sort((a, b) => b.modified.localeCompare(a.modified));
      }
      default:
        return send(cmd, args);
    }
  },
  async pickFile(extensions) {
    const file = await askForFile(extensions);
    if (!file) return null;
    pickedImage = { token: `${Date.now()}/${file.name}`, file };
    return pickedImage.token;
  },
  listen(event, cb) {
    const set = listeners.get(event) ?? new Set();
    listeners.set(event, set);
    set.add(cb);
    return () => {
      set.delete(cb);
    };
  },
};
