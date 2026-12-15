// Finds the game's UI files in whatever folder the player picked: the game
// folder, its uifiles folder, or default_modern itself.

export interface GameFiles {
  /** [path the engine uses, the player's file] */
  files: [string, File][];
  /** Inventory files made in game with /outputfile (only when the whole game folder was picked). */
  inventories: File[];
  /** The folder's name, to show. */
  label: string;
}

const STOCK = ["default", "default_modern", "default_light", "default_old"];
const MARKER = "eqlforge_recipe.json";

export const canPickFolders = () => "webkitdirectory" in document.createElement("input") && typeof Worker !== "undefined" && typeof WebAssembly !== "undefined";

/** Show the browser's folder picker. Must be called from a click. */
export function askForFolder(): Promise<File[] | null> {
  return new Promise((resolve) => {
    const i = document.createElement("input");
    i.type = "file";
    i.webkitdirectory = true;
    i.style.display = "none";
    const done = (f: File[] | null) => {
      i.remove();
      resolve(f);
    };
    i.onchange = () => done(i.files ? Array.from(i.files) : null);
    i.addEventListener("cancel", () => done(null));
    document.body.append(i);
    i.click();
  });
}

const NOT_HERE =
  "That folder doesn't have the game's UI files in it. Pick the uifiles folder inside your EverQuest Legends folder (the one that has default_modern in it).";

/** Sort the picked files out, or say what's wrong in plain words (throws a string). */
export function findGame(list: File[]): GameFiles {
  if (!list.length) throw "That folder is empty. Pick the uifiles folder inside your EverQuest Legends folder.";
  const all = list.map((f) => ({ f, path: (f.webkitRelativePath || f.name).split("/") }));
  const lower = all.map((x) => x.path.map((s) => s.toLowerCase()));

  // every default_modern folder with the game's main UI file in it
  const found: { uifiles: number; path: string[] }[] = [];
  lower.forEach((p) => {
    const n = p.length;
    if (n >= 2 && p[n - 1] === "equi.xml" && p[n - 2] === "default_modern") found.push({ uifiles: n - 2, path: p.slice(0, n - 2) });
  });
  if (!found.length) {
    if (lower.some((p) => p.includes("eqgame.exe")) && !lower.some((p) => p.includes("default_modern")))
      throw "This game folder has no default_modern UI, which EQL Forge builds from. Run the game's patcher and try again.";
    throw NOT_HERE;
  }
  // a parent folder can hold more than one game: take Legends, then the closest
  found.sort((a, b) => Number(/legend/.test(b.path.join("/"))) - Number(/legend/.test(a.path.join("/"))) || a.uifiles - b.uifiles);
  const { uifiles, path: base } = found[0];
  const inside = (p: string[]) => base.every((s, i) => p[i] === s);

  const files: [string, File][] = [];
  const seen = new Set<string>();
  const inventories: File[] = [];
  const root = uifiles - 1; // how deep the game folder itself is (-1 = not picked)
  all.forEach(({ f, path }, i) => {
    const low = lower[i];
    if (uifiles > 0 && path.length === uifiles && root >= 1 && low.slice(0, root).every((s, k) => base[k] === s) && /-Inventory\.txt$/.test(f.name))
      inventories.push(f);
    if (!inside(low) || path.length !== uifiles + 2) return;
    const skin = path[uifiles],
      name = path[uifiles + 1];
    const stock = STOCK.includes(low[uifiles]);
    // of other UIs only the name matters (and whether EQL Forge made it)
    if (stock ? name.includes(":") : seen.has(low[uifiles]) && name.toLowerCase() !== MARKER) return;
    seen.add(low[uifiles]);
    files.push([`/game/uifiles/${stock ? low[uifiles] : skin}/${name}`, f]);
  });
  return { files, inventories, label: all[0].path[0] };
}
