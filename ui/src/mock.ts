// Browser-only stand-ins for the Tauri commands, so the interface can be
// checked in a normal browser (`pnpm dev`). Never used inside the app.
/* eslint-disable @typescript-eslint/no-explicit-any */
// the engine's full preset list (from `eqlforge presets --json`)
const presets = (
  [
    ["default", "Default", "Game", "#8787a6", "#e3c318"],
    ["neon-purple", "Neon Purple", "Neon", "#a855ff", "#ff46d6"],
    ["neon-cyan", "Neon Cyan", "Neon", "#55f0ff", "#468cff"],
    ["neon-toxic", "Neon Toxic", "Neon", "#6eff55", "#e2ff46"],
    ["neon-crimson", "Neon Crimson", "Neon", "#f24956", "#ffa046"],
    ["neon-gold", "Neon Gold", "Neon", "#ffc455", "#fff3be"],
    ["neon-frost", "Neon Frost", "Neon", "#66ceff", "#d1f5ff"],
    ["neon-black", "Neon Black", "Neon", "#9e9e9e", "#ffffff"],
    ["neon-white", "Neon White", "Neon", "#ffffff", "#d9d9d9", true],
    ["classic-leather", "Leather", "Classic", "#9e7a5d", "#e6c97e"],
    ["classic-stone", "Stone", "Classic", "#91979e", "#d9c997"],
    ["classic-iron", "Iron", "Classic", "#abb2b8", "#cce3f2"],
    ["classic-forest", "Forest", "Classic", "#619e68", "#c7e07b"],
    ["classic-deepsea", "Deep Sea", "Classic", "#5891b8", "#81e8eb"],
    ["classic-ember", "Ember", "Classic", "#d17454", "#ffd567"],
    ["classic-velvet", "Royal Velvet", "Classic", "#824599", "#f2da74"],
    ["classic-bone", "Bone", "Classic", "#dbd1be", "#f2d7ba"],
    ["fantasy-warrior", "Warrior", "Fantasy", "#905038", "#dc2424"],
    ["fantasy-cleric", "Cleric", "Fantasy", "#7882a6", "#d6b05c"],
    ["fantasy-paladin", "Paladin", "Fantasy", "#96a4c0", "#4696ff"],
    ["fantasy-ranger", "Ranger", "Fantasy", "#78824d", "#6ed246"],
    ["fantasy-shadowknight", "Shadow Knight", "Fantasy", "#5a4e5a", "#dc181e"],
    ["fantasy-druid", "Druid", "Fantasy", "#8c6a48", "#5a963c"],
    ["fantasy-monk", "Monk", "Fantasy", "#aa3428", "#ffb828"],
    ["fantasy-bard", "Bard", "Fantasy", "#a0284a", "#ff5a96"],
    ["fantasy-rogue", "Rogue", "Fantasy", "#60606c", "#96aac8"],
    ["fantasy-shaman", "Shaman", "Fantasy", "#ac7c50", "#289696"],
    ["fantasy-necromancer", "Necromancer", "Fantasy", "#5c625c", "#78ff46"],
    ["fantasy-wizard", "Wizard", "Fantasy", "#4060c8", "#96beff"],
    ["fantasy-magician", "Magician", "Fantasy", "#826254", "#ff781e"],
    ["fantasy-enchanter", "Enchanter", "Fantasy", "#783ab4", "#dc5aff"],
    ["fantasy-beastlord", "Beastlord", "Fantasy", "#a06e40", "#ffaa28"],
    ["fantasy-berserker", "Berserker", "Fantasy", "#967668", "#ff4614"],
  ] as [string, string, string, string, string, boolean?][]
).map(([id, name, group, main, accent, light]) => ({ id, name, group, main, accent, lightBackground: !!light }));

const recipe = {
  version: 2,
  name: "MyForgedUI",
  base: "default_modern",
  look: {
    frames: "stock",
    titles: "stock",
    buttons: "stock",
    scrollbars: "stock",
    icons: "stock",
    slots: "stock",
    gauges: "stock",
    chrome: "stock",
    text: "stock",
    tintStrength: 0.5,
  },
  palette: { preset: "neon-purple", main: "#a855ff", accent: "#ff46d6", lightBackground: false },
  background: { material: "stock", preset: "original", texture: "leather", colors: null, detailAmount: null, image: null, brightness: 1, seed: 1234 },
  frames: { borderColor: null, pulse: false, metal: "", ornateDeco: "", ornateCorner: "" },
  titleBars: { color: null, brightness: 0.4 },
  gauges: { liquid: true, hp: "#c82828", mana: "#1c76ec", endurance: "#e48a16", target: { colors: "player" } },
  cursors: { set: "neon", fill: null, border: null, glow: null, glowOn: true },
  targetRing: { style: "plasma" },
  bags: { mode: "views", inventory: [10, 10, 10, 10, 10, 10, 10, 10, 10, 10, 0, 0], bank: Array(16).fill(10), colors: [], bankColors: [], bankPreview: false },
  compass: { mode: "info", showLocation: false, showZone: false, showNorrathTime: false, showLocalTime: true },
  playerWindow: {
    percentLabels: true,
    petHpNumbers: true,
    widePetWindow: true,
    statsLayout: true,
    stats: ["ac", "atk", "haste", "hpRegen", "manaRegen", "weight"],
    weaponSlots: true,
  },
  spellbook: { style: "galaxy", sigil: "" },
  spellBar: { shape: "stock", size: "large", gems: "stock", colors: "rainbow", book: "left", orientation: "vertical", columns: 1, decor: "" },
  group: { slots: 0, fKeys: false, you: false, sidePanel: false, youStats: true, youSlots: true, style: "stock" },
  hudLayouts: true,
  windows: {},
  parts: {},
};
const myPresets: any[] = [];
const rebuiltAfterPatch = new Set<string>();
const uis: any[] = [];
const stamp = () => new Date().toISOString().slice(0, 19).replace("T", " ");
const install = {
  path: "/games/EverQuest-Legends",
  ok: true,
  problem: null,
  hasDefaultModern: true,
  hasEqgame: true,
  skins: ["default", "default_modern", "NeonNorrath"],
  forged: ["MyForgedUI", "FriendUI", "BrokenUI", "FutureUI"],
  characters: ["Xaelin (qeynos)"],
};
const snaps = [
  {
    id: "20261206-101010.000",
    label: "Before building MyForgedUI",
    created: "2026-12-06 10:10:10",
    game: install.path,
    files: ["eqclient.ini", "UI_Xaelin_qeynos.ini", "Xaelin_qeynos.ini", "userdata/AddressBook.txt"],
    bytes: 182000,
    automatic: true,
  },
];

const previewSvg = `data:image/svg+xml;utf8,${encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" width="360" height="606"><rect width="360" height="606" fill="#24302b"/><rect x="16" y="16" width="328" height="92" rx="6" fill="#120a1f" stroke="#9648fa"/><rect x="16" y="118" width="328" height="92" rx="6" fill="#120a1f" stroke="#9648fa"/><rect x="16" y="220" width="328" height="200" rx="6" fill="#120a1f" stroke="#9648fa"/><text x="180" y="238" fill="#eee" font-family="sans-serif" font-size="12" text-anchor="middle">Options (mock preview)</text><rect x="16" y="430" width="328" height="160" rx="6" fill="#120a1f" stroke="#9648fa"/></svg>')}`;

// Real renders can be handed in for screenshots (scripts/screenshots.mjs):
// window.__eqlfMock = { preview, closeup: { icons, ... }, tiles: { leather, ... }, bg: { plain, ... } } (data URLs)
const realShot = (key?: string, group: "closeup" | "tiles" | "bg" = "closeup"): string | undefined => {
  const m = (globalThis as any).__eqlfMock;
  return key ? m?.[group]?.[key] : m?.preview;
};

// the Trash: one UI deleted 10 days ago (from an older EQL Forge: its game folder only)
const trash: any[] = [
  {
    id: "t-old",
    name: "OldNeon",
    deleted: "2026-12-05 21:14:02",
    deletedUnix: Date.now() / 1000 - 10 * 86400,
    savedUi: false,
    folder: "OldNeon",
    bytes: 148e6,
    ui: null,
  },
];
let trashKeep: number | null = 30;
// ?oldhidden: FriendUI was hidden from the found list by an older version
const foundState: { seen: string[]; hidden: string[] } = location.search.includes("oldhidden")
  ? { seen: ["friendui"], hidden: ["friendui"] }
  : { seen: [], hidden: [] };

export async function mockInvoke(cmd: string, _args?: any): Promise<any> {
  // ?fail=build_skin (comma-separated) makes those commands fail, to test error messages
  const fail = new URLSearchParams(location.search).get("fail");
  if (fail?.split(",").includes(cmd)) throw `mock: ${cmd} failed (forced with ?fail=)`;
  await new Promise((r) => setTimeout(r, 60));
  switch (cmd) {
    case "get_config": {
      const w = new URLSearchParams(location.search).get("welcome") === "1";
      return {
        gamePath: w ? null : install.path,
        recipe: w ? null : { ...structuredClone(recipe), name: "MyFirstUI" },
        welcomed: !w,
        baseline: null,
        editingId: null,
        migrated: false,
      };
    }
    case "list_uis":
      return uis.map((u) => ({
        ...structuredClone(u),
        name: u.recipe.name,
        needsBuild: JSON.stringify(u.built) !== JSON.stringify(u.recipe),
        folder: u.built?.name ?? u.recipe.name,
        hidden: !!u.hidden,
        builtElsewhere: u.builtGameUi === "elsewhere",
        preview: realShot() ?? previewSvg,
      }));
    case "ui_name_problem":
      return uis.some((u) => u.id !== _args.id && u.recipe.name.toLowerCase() === _args.recipe.name.toLowerCase())
        ? `You already have a UI called ${_args.recipe.name}.`
        : null;
    case "save_ui": {
      if (uis.some((u) => u.id !== _args.id && u.recipe.name.toLowerCase() === _args.recipe.name.toLowerCase()))
        throw `You already have a UI called ${_args.recipe.name}. Pick another name on the Starting look page.`;
      let u = uis.find((x) => x.id === _args.id);
      if (!u) {
        u = { id: "ui" + Math.random().toString(16).slice(2, 8), created: stamp(), built: null, builtAt: null };
        uis.unshift(u);
      }
      u.recipe = structuredClone(_args.recipe);
      u.modified = stamp();
      // ?patched: the first UI starts out built before the pretend patch
      if (_args.built || (location.search.includes("patched") && !u.builtAt)) {
        u.built = structuredClone(_args.recipe);
        u.builtAt = stamp();
        u.builtGameUi = "mock";
      }
      return structuredClone(u);
    }
    case "delete_ui": {
      const [u] = uis.splice(
        uis.findIndex((x) => x.id === _args.id),
        1,
      );
      if (trashKeep === 0) return null;
      const it = {
        id: "t" + Math.random().toString(16).slice(2, 8),
        name: u.recipe.name,
        deleted: stamp(),
        deletedUnix: Date.now() / 1000,
        savedUi: true,
        folder: u.built ? u.built.name : null,
        bytes: u.built ? 150e6 : 20e3,
        ui: u,
      };
      trash.unshift(it);
      return it;
    }
    case "set_ui_hidden":
      uis.find((x) => x.id === _args.id).hidden = _args.hidden;
      return null;
    case "rename_built_ui": {
      const u = uis.find((x) => x.id === _args.id);
      if (u.built) {
        const i = install.forged.findIndex((f) => f.toLowerCase() === u.built.name.toLowerCase());
        if (i >= 0) install.forged[i] = u.recipe.name;
        u.built = { ...u.built, name: u.recipe.name };
      }
      return null;
    }
    case "keep_old_folder": {
      const u = uis.find((x) => x.id === _args.id);
      Object.assign(u, { built: null, builtAt: null, builtGameUi: null });
      return null;
    }
    case "found_uis":
      return install.forged.map((name) => ({
        name,
        problem: name === "BrokenUI" ? "This recipe is damaged or wasn't made by EQL Forge (EOF while parsing an object at line 1 column 31)." : null,
        madeWith: name === "FutureUI" ? "9.0.0" : null,
      }));
    case "hide_found_uis":
    case "adopt_hidden_found": {
      const names: string[] =
        cmd === "hide_found_uis" ? _args.names : install.forged.filter((f) => f !== "BrokenUI" && foundState.hidden.includes(f.toLowerCase()));
      let n = 0;
      for (const name of names) {
        const key = name.toLowerCase();
        if (uis.some((u) => u.recipe.name.toLowerCase() === key || (u.built?.name ?? "").toLowerCase() === key)) continue;
        if (!foundState.seen.includes(key)) foundState.seen.push(key);
        if (name === "BrokenUI") {
          if (!foundState.hidden.includes(key)) foundState.hidden.push(key);
          continue;
        }
        foundState.hidden = foundState.hidden.filter((h) => h !== key);
        const r = { ...structuredClone(recipe), name };
        uis.unshift({
          id: "ui" + Math.random().toString(16).slice(2, 8),
          created: stamp(),
          modified: stamp(),
          recipe: r,
          built: structuredClone(r),
          builtAt: stamp(),
          builtGameUi: "elsewhere",
          hidden: true,
        });
        n++;
      }
      return n;
    }
    case "adopt_found_ui": {
      const u = {
        id: "ui" + Math.random().toString(16).slice(2, 8),
        created: stamp(),
        modified: stamp(),
        recipe: { ...structuredClone(recipe), name: _args.name },
        built: { ...structuredClone(recipe), name: _args.name },
        builtAt: stamp(),
        builtGameUi: "elsewhere",
      };
      uis.unshift(u);
      return structuredClone(u);
    }
    case "found_state":
      return structuredClone(foundState);
    case "mark_found":
      for (const n of _args.names.map((x: string) => x.toLowerCase())) {
        if (!foundState.seen.includes(n)) foundState.seen.push(n);
        if (_args.hidden === true && !foundState.hidden.includes(n)) foundState.hidden.push(n);
        if (_args.hidden === false) foundState.hidden = foundState.hidden.filter((h) => h !== n);
      }
      return structuredClone(foundState);
    case "trash_list":
      return trash.map(({ ui, ...it }) => (void ui, it));
    case "trash_restore": {
      const i = trash.findIndex((x) => x.id === _args.id);
      const it = trash.splice(i, 1)[0];
      const taken = uis.map((u) => u.recipe.name.toLowerCase());
      let name = it.name;
      for (let n = 2; taken.includes(name.toLowerCase()); n++) name = it.name.replace(/\d+$/, "") + n;
      const u = it.ui ?? {
        id: "ui" + Math.random().toString(16).slice(2, 8),
        created: stamp(),
        modified: stamp(),
        recipe: structuredClone(recipe),
        built: null,
      };
      u.recipe = { ...u.recipe, name };
      if (u.built) u.built = { ...u.built, name };
      uis.unshift(u);
      return name;
    }
    case "trash_delete":
      trash.splice(
        trash.findIndex((x) => x.id === _args.id),
        1,
      );
      return null;
    case "trash_empty": {
      const n = trash.length;
      trash.length = 0;
      return n;
    }
    case "trash_cleanup":
      return 0;
    case "trash_keep_days":
      return trashKeep;
    case "trash_expired":
      return trash.filter((it) => _args.days !== null && (_args.days === 0 || it.deletedUnix < Date.now() / 1000 - _args.days * 86400));
    case "set_trash_keep_days": {
      trashKeep = _args.days;
      const gone = trash.filter((it) => trashKeep !== null && (trashKeep === 0 || it.deletedUnix < Date.now() / 1000 - trashKeep * 86400));
      for (const g of gone) trash.splice(trash.indexOf(g), 1);
      return gone.length;
    }
    // ?patched in the address pretends a game patch changed the UI (and the pet window)
    case "build_skin": {
      const patched = location.search.includes("patched");
      const u = uis.find((x) => x.recipe.name === _args.recipe.name);
      if (patched && u) rebuiltAfterPatch.add(u.id);
      return {
        folder: install.path + "/uifiles/" + _args.recipe.name,
        files: 1023,
        log: ["mock build"],
        warnings: [],
        skipped: patched ? ["Pet window width", "Pet HP numbers"] : [],
        gameUi: "mock",
      };
    }
    case "outdated_uis":
      return location.search.includes("patched") ? uis.filter((u) => u.built && !rebuiltAfterPatch.has(u.id)).map((u) => u.id) : [];
    case "list_my_presets":
      return myPresets;
    case "save_my_preset": {
      const p = {
        id: "mine-" + _args.name.toLowerCase(),
        name: _args.name,
        group: "Mine",
        main: _args.main,
        accent: _args.accent,
        lightBackground: _args.lightBackground,
      };
      myPresets.push(p);
      return p;
    }
    case "delete_my_preset":
      myPresets.splice(
        myPresets.findIndex((x) => x.id === _args.id),
        1,
      );
      return null;
    case "missing_images":
      return _args.recipe.background.material === "custom" && !_args.recipe.background.image ? ["no image chosen"] : [];
    case "load_forged_recipe":
    case "open_skin_folder":
      return { ...structuredClone(recipe), name: "SharedUI", palette: { preset: "custom", main: "#40c0a0", accent: "#ffcc44", lightBackground: false } };
    case "import_image":
      return _args.path;
    case "starting_look": {
      const r = structuredClone(_args.recipe);
      const all = (v: string) =>
        Object.fromEntries(["frames", "titles", "buttons", "scrollbars", "icons", "slots", "gauges", "chrome", "text"].map((k) => [k, v]));
      const pr = presets.find((x) => x.id === (_args.preset ?? (_args.kind === "default" ? "default" : null)));
      if (pr) r.palette = { preset: pr.id, main: pr.main, accent: pr.accent, lightBackground: false };
      r.look = { ...r.look, ...all(_args.kind === "default" ? "stock" : "neon") };
      if (_args.kind === "classic") {
        r.look.titles = "tinted";
        r.titleBars.color = null;
      }
      if (_args.kind === "fantasy") {
        r.look = { ...r.look, titles: "metal", icons: "metal", slots: "metal", frames: "line", chrome: "tinted" };
        r.frames.metal = "";
      }
      r.background.material = _args.kind === "default" ? "stock" : _args.kind === "classic" ? "plain" : _args.kind === "fantasy" ? "fantasy" : "nebula";
      if (_args.texture) r.background.texture = _args.texture;
      return r;
    }
    case "ui_files":
      return [
        { label: "Xaion (qeynos)", file: "UI_Xaion_qeynos.ini" },
        { label: "Alt (qeynos)", file: "UI_Alt_qeynos.ini" },
      ];
    case "reset_window_layouts":
      return (_args.files as string[]).length;
    case "bar_defaults":
      return ["#820082", "#dc9600", "#339633"];
    case "metal_tones":
      return (_args.choices as string[]).map((c) => {
        const h = c.startsWith("#") ? c : c === "follow-accent" ? _args.recipe.palette.accent : c === "follow" ? _args.recipe.palette.main : "#c89640";
        return ["#1a1208", h, h, "#fff4d0"];
      });
    case "fantasy_tiles":
      return (
        [
          ["leather", "Worn leather"],
          ["marble", "Veined marble"],
          ["plate", "Hammered plate"],
          ["stone", "Cracked stone"],
          ["bark", "Mossy bark"],
          ["wood", "Lacquered wood"],
          ["damask", "Damask cloth"],
          ["hide", "Painted hide"],
          ["starchart", "Star chart"],
          ["fur", "Striped fur"],
        ] as const
      ).map(([id, label]) => ({
        id,
        label,
        desc: "",
        detailName: "Detail",
        hasDetail2: id === "hide",
        natural: ["bark", "fur", "hide"].includes(id),
        best: id === "bark" ? ["fantasy-druid"] : id === "leather" ? ["fantasy-warrior", "fantasy-ranger", "fantasy-rogue"] : [],
        thumb: realShot(id, "tiles") ?? previewSvg,
      }));
    case "texture_colors":
      return { base: "#482a1c", dark: "#160c08", detail: "#dc2424", detail2: "#96361e", detailAmount: 1 };
    case "background_tiles":
      return (
        [
          ["plain", "Plain"],
          ["original", "Original nebula"],
          ["void", "Deep void"],
          ["dense", "Dense nebula"],
          ["starfield", "Starfield"],
          ["lanes", "Dust lanes"],
          ["haze", "Soft haze"],
        ] as const
      ).map(([id, label], i) => ({ id, label, desc: "", seed: 1000 + i, thumb: realShot(id, "bg") ?? previewSvg }));
    case "startup_file":
      return null;
    case "read_share":
      return {
        recipe: { ...structuredClone(recipe), name: "FriendsUI", palette: { preset: "custom", main: "#e05050", accent: "#ffd060", lightBackground: false } },
        preview: previewSvg,
        kind: "share",
        path: _args.path,
      };
    case "export_share":
    case "export_share_skin":
      return null;
    case "export_ui_zip":
    case "zip_existing_ui":
      return { kept: 412, skipped: 590 };
    case "set_config":
      return null;
    case "app_info":
      return {
        version: "0.1.0-mock",
        implemented: [
          "style",
          "palette",
          "background",
          "gauges.colors",
          "parts",
          "frames",
          "gauges.liquid",
          "cursors",
          "targetRing",
          "bags",
          "compass",
          "playerWindow",
          "spellbook",
          "hudLayouts",
          "windows",
        ],
        backupFolder: "~/.local/share/EQLForge/backups",
        selfUpdate: false,
      };
    case "detect_installs":
      return [install];
    case "inspect_install":
      return _args.path === install.path
        ? install
        : {
            ...install,
            path: _args.path,
            ok: false,
            problem: "No 'uifiles' folder here. Pick the EverQuest Legends folder itself (the one with eqgame.exe in it).",
          };
    case "palette_presets":
      return presets;
    case "theme_packs":
      return presets.map((x) => ({
        id: x.id,
        name: x.name,
        group: x.id === "default" ? "Classic" : x.group,
        desc:
          x.group === "Fantasy"
            ? "Class texture, metal title bars and slots, grimoire spellbook, class target ring."
            : x.group === "Neon"
              ? "Glowing rounded frames, nebula backgrounds, liquid gauges."
              : "Calm colored frames on plain backgrounds.",
        main: x.main,
        accent: x.accent,
      }));
    case "theme_recipe": {
      const x = presets.find((q) => q.id === _args.id)!;
      return {
        ...structuredClone(recipe),
        name: x.name.replace(/[^A-Za-z0-9]/g, ""),
        palette: { preset: x.id, main: x.main, accent: x.accent, lightBackground: false },
      };
    }
    case "default_recipe":
      return structuredClone(recipe);
    case "validate_recipe":
      return [];
    case "preview":
      return realShot() ?? previewSvg;
    case "closeup":
      return realShot(_args?.kind) ?? realShot() ?? previewSvg;
    case "liquid_frames":
      return [previewSvg];
    case "list_snapshots":
      return snaps;
    case "backup_limit":
      return 30;
    case "set_backup_limit":
      return 0;
    case "delete_snapshot": {
      const i = snaps.findIndex((s) => s.id === _args.id);
      if (i >= 0) snaps.splice(i, 1);
      return null;
    }
    case "config_files":
      return ["eqclient.ini", "UI_Xaelin_qeynos.ini", "Xaelin_qeynos.ini"];
    case "read_ini":
      return [
        { section: "Defaults", key: "ChatFontSize", value: "3" },
        { section: "Defaults", key: "UIScale", value: "0" },
        { section: "Defaults", key: "Sound", value: "1" },
      ];
    case "game_running":
      return false;
    case "game_launcher":
      return "Lutris";
    case "launch_game":
      return null;
    case "skin_users":
      // ?nousers: nobody uses any UI
      return location.search.includes("nousers") ? [] : [{ label: "Xaion (qeynos)", file: "UI_Xaion_qeynos.ini" }];
    case "switch_skin":
      return 1;
    case "game_skins":
      return ["Default", "default_light", "default_modern", "MyUI", "Crimson"];
    case "find_outputfiles":
      return [
        {
          file: "/games/EverQuest-Legends/Xaelin_qeynos-Inventory.txt",
          character: "Xaelin (qeynos)",
          modified: "2026-12-05 21:14",
          inventory: [10, 10, 10, 10, 10, 10, 10, 10, 0, 0, 0, 0],
          bank: [10, 10, 10, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8, 8],
          inventoryBags: [],
          bankBags: [],
        },
      ];
    case "cursor_preview":
      return previewSvg;
    case "ring_list":
      return [
        { id: "stock", label: "Game's own" },
        { id: "plasma", label: "Neon plasma (con colored)" },
        { id: "class:necromancer", label: "Necromancer: bones" },
      ];
    case "ring_preview":
      return null;
    default:
      throw `mock: ${cmd} not available in the browser`;
  }
}
