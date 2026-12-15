// Runs the engine off the page, so building never freezes it. Each worker has
// its own copy of the engine; the player's files are read here, one at a time,
// and never leave the computer.
import * as engine from "./engine/eqlforge_web.js";

declare const FileReaderSync: { new (): { readAsArrayBuffer(f: Blob): ArrayBuffer } };

type Job = { id: number; op: string; args: any };

let files = new Map<string, File>();
// small files are read over and over while editing: keep them
const cache = new Map<string, Uint8Array>();
let cached = 0;
const CACHE_LIMIT = 96 << 20;
let unreadable: string | null = null;
const reader = new FileReaderSync();

const g = globalThis as any;
g.eqlfReadFile = (path: string): Uint8Array | undefined => {
  const hit = cache.get(path);
  if (hit) return hit;
  const f = files.get(path);
  if (!f) return undefined;
  try {
    const data = new Uint8Array(reader.readAsArrayBuffer(f));
    if (data.length < 4 << 20 && cached + data.length < CACHE_LIMIT) {
      cache.set(path, data);
      cached += data.length;
    }
    return data;
  } catch {
    unreadable = path;
    return undefined;
  }
};
g.eqlfProgress = (fraction: number, message: string) => postMessage({ progress: { fraction, message } });

function run({ op, args }: Job): { value: unknown; transfer?: Transferable[] } {
  switch (op) {
    case "init":
      engine.initSync({ module: args.module });
      return { value: null };
    case "mount":
      files = new Map(args.files);
      cache.clear();
      cached = 0;
      engine.mount([...files.keys()]);
      return { value: null };
    case "import_image":
      return { value: JSON.parse(engine.import_image(args.name, args.data)) };
    case "read_share": {
      const share = JSON.parse(engine.read_share(args.name, args.data));
      const image = share.recipe.background.image;
      return { value: { share, image: image ? engine.kept_file(image) : undefined } };
    }
    case "read_outputfile":
      return { value: JSON.parse(engine.read_outputfile(args.name, args.data)) };
    case "share_file": {
      const data = engine.share_file(JSON.stringify(args.recipe), true);
      return { value: data, transfer: [data.buffer] };
    }
    case "build": {
      cache.clear(); // building needs the memory more
      cached = 0;
      const b = engine.build(JSON.stringify(args.recipe));
      const zip = b.take_zip();
      const report = JSON.parse(b.report);
      b.free();
      return { value: { zip, report }, transfer: [zip.buffer] };
    }
    default:
      return { value: JSON.parse(engine.call(op, JSON.stringify(args ?? {}))) };
  }
}

onmessage = (e: MessageEvent<Job>) => {
  const { id } = e.data;
  unreadable = null;
  try {
    const { value, transfer } = run(e.data);
    if (unreadable) throw "unreadable";
    (postMessage as (m: unknown, t?: Transferable[]) => void)({ id, value }, transfer);
  } catch (err) {
    // a crash leaves this copy of the engine unusable: the page starts a new one
    const fatal = err instanceof WebAssembly.RuntimeError || err instanceof RangeError;
    const error = unreadable
      ? `Couldn't read ${(unreadable as string).replace("/game/", "")}. If the game was updated or moved since you picked its folder, pick the folder again.`
      : fatal
        ? "That ran into a problem and stopped. Try again, or change the last option you picked."
        : typeof err === "string"
          ? err
          : String((err as Error)?.message ?? err);
    postMessage({ id, error, fatal });
  }
};
