// Typed wrappers around the Tauri commands in src-tauri/src/lib.rs.
import { invoke as tauriInvoke } from "@tauri-apps/api/core";
import { mockInvoke } from "./mock";
import { webPlatform } from "./platform";

const inTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
const invoke = <T>(cmd: string, args?: Record<string, unknown>): Promise<T> =>
  inTauri ? tauriInvoke<T>(cmd, args) : ((webPlatform()?.invoke(cmd, args) ?? mockInvoke(cmd, args)) as Promise<T>);

/** Art per part: "stock" = the game's own, "line" (borders only), "tinted" (window art only), "neon". */
export interface Look {
  frames: string;
  titles: string;
  buttons: string;
  scrollbars: string;
  icons: string;
  slots: string;
  gauges: string;
  chrome: string;
  text: string;
  tintStrength: number;
}

export interface Palette {
  preset: string;
  main: string;
  accent: string;
  lightBackground: boolean;
}
export interface TextureColors {
  base: string;
  dark: string;
  detail: string;
  detail2: string;
}
export interface Background {
  material: string;
  preset: string;
  texture: string;
  colorMode?: string;
  colors: TextureColors | null;
  detailAmount: number | null;
  image: string | null;
  brightness: number;
  seed: number;
}
export interface TitleBars {
  color: string | null;
  brightness: number;
  buttonColor?: string | null;
}
export interface Frames {
  borderColor: string | null;
  pulse: boolean;
  metal: string;
  ornateDeco: string;
  ornateCorner: string;
}
/** The target window's bars: the player window's colors, or custom ones (unset = the player window's). */
export interface TargetBars {
  colors: "player" | "custom";
  hp?: string | null;
  mana?: string | null;
  endurance?: string | null;
  tot?: string | null;
  casting?: string | null;
}
export interface GroupBars {
  colors: "player" | "custom";
  hp?: string | null;
  mana?: string | null;
  endurance?: string | null;
  pet?: string | null;
}
export interface Gauges {
  liquid: boolean;
  hp: string;
  mana: string;
  endurance: string;
  casting?: string | null;
  exp?: string | null;
  aa?: string | null;
  target?: TargetBars;
  group?: GroupBars;
}
export interface Cursors {
  set: string;
  weapon?: string;
  fill: string | null;
  border: string | null;
  glow: string | null;
  glowOn: boolean;
  metal?: string;
  gem?: string;
}
export interface TargetRing {
  style: string;
}
export interface Bags {
  mode: string;
  bankMode?: string;
  inventory: number[];
  bank: number[];
  colors: string[];
  bankColors: string[];
  bankPreview: boolean;
  slotStyle?: string;
}
export interface Compass {
  mode: string;
  showLocation: boolean;
  showZone: boolean;
  showNorrathTime: boolean;
  showLocalTime: boolean;
}
/** How the buff or song window looks (see the engine's `BuffWin`). */
export interface BuffWin {
  style: string;
  iconSide: string;
  direction: string;
  lines: number;
  shown: number;
  icon: number;
  gap: number;
  nameWidth: number;
  start: string;
  timer: string;
  timerFont: number;
  titlebar: string;
  frame: boolean;
}
export interface PlayerWindow {
  percentLabels: boolean;
  petHpNumbers: boolean;
  widePetWindow: boolean;
  statsLayout: boolean;
  stats: string[];
  weaponSlots: boolean;
  statsPanel?: string;
  buffs?: string;
  targetBuffs?: string;
  targetConBorder?: boolean;
  petBuffs?: string;
  slots?: number[];
  slotSize?: number;
  slotAlign?: string;
  slotsAbove?: boolean;
  targetBuffSize?: number;
  playerBuffSize?: number;
  largeConBorder?: boolean;
  largeAttackBorder?: boolean;
  conBorderSize?: number;
  attackBorderSize?: number;
  attackLabel?: boolean;
  attackStyle?: string;
  petBuffSize?: number;
  buffLayout?: string;
  songLayout?: string;
  buffWindow?: Partial<BuffWin>;
  songWindow?: Partial<BuffWin>;
  orb?: boolean;
  hidePetBar?: boolean;
  petBarColor?: string | null;
  targetLayout?: boolean | null;
  petLayout?: boolean | null;
  targetPercent?: boolean | null;
  petPercent?: boolean | null;
  groupPercent?: boolean | null;
}
export interface Spellbook {
  style: string;
  sigil: string;
}
export interface Group {
  slots: number;
  fKeys: boolean;
  you: boolean;
  sidePanel?: boolean;
  order?: string[];
  youStats: boolean;
  statsMode?: "all" | "picked";
  style: string;
  stats?: string[] | null;
  sections?: string[] | null;
  equipment?: boolean;
  equipSlots?: number[] | null;
  bags?: boolean;
  bagSlots?: number[] | null;
  slotSize?: number;
}
export interface SpellBar {
  shape: string;
  size: string;
  gems: string;
  colors: string;
  book?: string;
  orientation?: string;
  columns?: number;
  decor?: string;
}
export interface WindowLook {
  material: string;
  preset: string;
  texture: string;
  main: string;
  accent: string;
  brightness: number;
  seed: number;
}
export interface PartOverride {
  main?: string | null;
  accent?: string | null;
}

export interface Recipe {
  version: number;
  name: string;
  base: string;
  look: Look;
  palette: Palette;
  background: Background;
  frames: Frames;
  titleBars: TitleBars;
  gauges: Gauges;
  cursors: Cursors;
  targetRing: TargetRing;
  bags: Bags;
  compass: Compass;
  playerWindow: PlayerWindow;
  spellbook: Spellbook;
  spellBar?: SpellBar;
  group?: Group;
  hudLayouts: boolean;
  windows: Record<string, WindowLook>;
  parts: Record<string, PartOverride>;
  /** The EQL Forge version that wrote it into a built UI or shared file. */
  madeWith?: string | null;
}

export interface PalettePreset {
  id: string;
  name: string;
  group: string;
  main: string;
  accent: string;
  lightBackground: boolean;
}

export interface InstallInfo {
  path: string;
  ok: boolean;
  problem: string | null;
  hasDefaultModern: boolean;
  hasEqgame: boolean;
  skins: string[];
  forged: string[];
  characters: string[];
}

/** `skipped`: options that couldn't be applied (the game windows they change have changed). */
export interface BuildReport {
  folder: string;
  files: number;
  log: string[];
  warnings: string[];
  skipped: string[];
  gameUi: string | null;
}
export interface Snapshot {
  id: string;
  label: string;
  created: string;
  game: string;
  files: string[];
  bytes: number;
  automatic: boolean;
}
export interface IniEntry {
  section: string;
  key: string;
  value: string;
}
export interface AppConfig {
  gamePath: string | null;
  recipe: Recipe | null;
  welcomed: boolean;
  baseline: Recipe | null;
  editingId: string | null;
  migrated: boolean;
}
export interface SavedUi {
  id: string;
  recipe: Recipe;
  created: string;
  modified: string;
  built: Recipe | null;
  builtAt: string | null;
}
export interface UiSummary extends SavedUi {
  name: string;
  needsBuild: boolean;
  preview: string | null;
  /** Its folder in the game (differs from `name` while a rename is waiting). */
  folder: string;
  hidden: boolean;
  /** Added from the game folder: built by another copy of EQL Forge. */
  builtElsewhere: boolean;
}
export interface TrashItem {
  id: string;
  name: string;
  deleted: string;
  deletedUnix: number;
  savedUi: boolean;
  folder: string | null;
  bytes: number;
}
export interface FoundUi {
  name: string;
  problem: string | null;
  madeWith: string | null;
}
export interface FoundState {
  seen: string[];
  hidden: string[];
}
export interface AppInfo {
  version: string;
  implemented: string[];
  backupFolder: string;
  selfUpdate: boolean;
}
export interface OutputFile {
  file: string;
  character: string;
  modified: string;
  inventory: number[];
  bank: number[];
  inventoryBags: string[];
  bankBags: string[];
}
export interface TextureTile {
  id: string;
  label: string;
  desc: string;
  detailName: string;
  hasDetail2: boolean;
  natural: boolean;
  best?: string[];
  thumb: string;
}
export interface BackgroundTile {
  id: string;
  label: string;
  desc: string;
  seed: number;
  thumb: string;
}
export interface ThemePack {
  id: string;
  name: string;
  group: string;
  desc: string;
  main: string;
  accent: string;
}
export interface SharedFile {
  recipe: Recipe;
  preview: string | null;
  kind: string;
  path: string;
}
export interface ZipReport {
  kept: number;
  skipped: number;
}
export interface ImageReport {
  width: number;
  height: number;
  square: boolean;
  powerOfTwo: boolean;
  brightness: number;
  busyness: number;
  seam: number;
  advice: string[];
}

export const api = {
  getConfig: () => invoke<AppConfig>("get_config"),
  setConfig: (config: AppConfig) => invoke<void>("set_config", { config }),
  appInfo: () => invoke<AppInfo>("app_info"),
  listUis: () => invoke<UiSummary[]>("list_uis"),
  /** Ids of UIs built from older game files than the game has now (patched since). */
  outdatedUis: (game: string) => invoke<string[]>("outdated_uis", { game }),
  saveUi: (game: string | null, id: string | null, recipe: Recipe, built: boolean) => invoke<SavedUi>("save_ui", { game, id, recipe, built }),
  uiNameProblem: (id: string | null, recipe: Recipe) => invoke<string | null>("ui_name_problem", { id, recipe }),
  deleteUi: (id: string, game: string | null) => invoke<TrashItem | null>("delete_ui", { id, game }),
  setUiHidden: (id: string, hidden: boolean) => invoke<void>("set_ui_hidden", { id, hidden }),
  renameBuiltUi: (game: string, id: string, files: string[]) => invoke<void>("rename_built_ui", { game, id, files }),
  keepOldFolder: (id: string) => invoke<void>("keep_old_folder", { id }),
  foundUis: (game: string) => invoke<FoundUi[]>("found_uis", { game }),
  adoptFoundUi: (game: string, skin: string, name: string) => invoke<SavedUi>("adopt_found_ui", { game, skin, name }),
  foundState: () => invoke<FoundState>("found_state"),
  hideFoundUis: (game: string, names: string[]) => invoke<number>("hide_found_uis", { game, names }),
  adoptHiddenFound: (game: string) => invoke<number>("adopt_hidden_found", { game }),
  markFound: (names: string[], hidden: boolean | null) => invoke<FoundState>("mark_found", { names, hidden }),
  trashList: () => invoke<TrashItem[]>("trash_list"),
  trashRestore: (id: string, game: string | null) => invoke<string>("trash_restore", { id, game }),
  trashDelete: (id: string) => invoke<void>("trash_delete", { id }),
  trashEmpty: () => invoke<number>("trash_empty"),
  trashCleanup: () => invoke<number>("trash_cleanup"),
  trashKeepDays: () => invoke<number | null>("trash_keep_days"),
  setTrashKeepDays: (days: number | null) => invoke<number>("set_trash_keep_days", { days }),
  trashExpired: (days: number | null) => invoke<TrashItem[]>("trash_expired", { days }),
  detectInstalls: () => invoke<InstallInfo[]>("detect_installs"),
  inspectInstall: (path: string) => invoke<InstallInfo>("inspect_install", { path }),
  palettePresets: () => invoke<PalettePreset[]>("palette_presets"),
  themePacks: () => invoke<ThemePack[]>("theme_packs"),
  themeRecipe: (id: string) => invoke<Recipe>("theme_recipe", { id }),
  defaultRecipe: () => invoke<Recipe>("default_recipe"),
  startingLook: (recipe: Recipe, kind: string, preset: string | null, texture?: string) =>
    invoke<Recipe>("starting_look", { recipe, kind, preset, texture: texture ?? null }),
  fantasyTiles: (recipe: Recipe) => invoke<TextureTile[]>("fantasy_tiles", { recipe }),
  /** Casting, experience and AA bar colors when none is picked. */
  barDefaults: (recipe: Recipe) => invoke<string[]>("bar_defaults", { recipe }),
  metalTones: (recipe: Recipe, choices: string[]) => invoke<string[][]>("metal_tones", { recipe, choices }),
  textureColors: (recipe: Recipe) => invoke<TextureColors & { detailAmount: number }>("texture_colors", { recipe }),
  backgroundTiles: (recipe: Recipe) => invoke<BackgroundTile[]>("background_tiles", { recipe }),
  validateRecipe: (recipe: Recipe) => invoke<string[]>("validate_recipe", { recipe }),
  loadForgedRecipe: (game: string, skin: string) => invoke<Recipe>("load_forged_recipe", { game, skin }),
  openSkinFolder: (path: string) => invoke<Recipe>("open_skin_folder", { path }),
  importImage: (path: string) => invoke<string>("import_image", { path }),
  missingImages: (recipe: Recipe) => invoke<string[]>("missing_images", { recipe }),
  listMyPresets: () => invoke<PalettePreset[]>("list_my_presets"),
  saveMyPreset: (name: string, main: string, accent: string, lightBackground: boolean) =>
    invoke<PalettePreset>("save_my_preset", { name, main, accent, lightBackground }),
  deleteMyPreset: (id: string) => invoke<void>("delete_my_preset", { id }),
  importRecipe: (path: string) => invoke<Recipe>("import_recipe", { path }),
  exportRecipe: (path: string, recipe: Recipe) => invoke<void>("export_recipe", { path, recipe }),
  preview: (game: string, recipe: Recipe) => invoke<string>("preview", { game, recipe }),
  closeup: (game: string, recipe: Recipe, kind: string) => invoke<string>("closeup", { game, recipe, kind }),
  liquidFrames: (recipe: Recipe) => invoke<string[]>("liquid_frames", { recipe }),
  buildSkin: (game: string, recipe: Recipe) => invoke<BuildReport>("build_skin", { game, recipe }),
  listSnapshots: (game: string) => invoke<Snapshot[]>("list_snapshots", { game }),
  backupLimit: () => invoke<number>("backup_limit"),
  setBackupLimit: (game: string | null, keep: number) => invoke<number>("set_backup_limit", { game, keep }),
  createSnapshot: (game: string, label: string) => invoke<Snapshot>("create_snapshot", { game, label }),
  restoreSnapshot: (game: string, id: string, only?: string[]) => invoke<number>("restore_snapshot", { game, id, only: only ?? null }),
  deleteSnapshot: (game: string, id: string) => invoke<void>("delete_snapshot", { game, id }),
  snapshotFile: (game: string, id: string, rel: string) => invoke<string>("snapshot_file", { game, id, rel }),
  configFiles: (game: string) => invoke<string[]>("config_files", { game }),
  readIni: (game: string, rel: string) => invoke<IniEntry[]>("read_ini", { game, rel }),
  editIni: (game: string, rel: string, changes: IniEntry[]) => invoke<Snapshot>("edit_ini", { game, rel, changes }),
  gameRunning: () => invoke<boolean>("game_running"),
  /** How the game can be started from this folder ("Lutris", "Steam", "LaunchPad"), or null. */
  gameLauncher: (game: string) => invoke<string | null>("game_launcher", { game }),
  launchGame: (game: string) => invoke<void>("launch_game", { game }),
  uiFiles: (game: string) => invoke<{ label: string; file: string }[]>("ui_files", { game }),
  skinUsers: (game: string, skin: string) => invoke<{ label: string; file: string }[]>("skin_users", { game, skin }),
  switchSkin: (game: string, files: string[], to: string) => invoke<number>("switch_skin", { game, files, to }),
  gameSkins: (game: string) => invoke<string[]>("game_skins", { game }),
  resetWindowLayouts: (game: string, skin: string, files: string[]) => invoke<number>("reset_window_layouts", { game, skin, files }),
  analyzeImage: (path: string) => invoke<ImageReport>("analyze_image", { path }),
  exportShare: (game: string | null, recipe: Recipe, path: string) => invoke<void>("export_share", { game, recipe, path }),
  exportShareSkin: (game: string, skin: string, path: string) => invoke<void>("export_share_skin", { game, skin, path }),
  readShare: (path: string) => invoke<SharedFile>("read_share", { path }),
  exportUiZip: (game: string, recipe: Recipe, path: string) => invoke<ZipReport>("export_ui_zip", { game, recipe, path }),
  zipExistingUi: (game: string, skin: string, path: string) => invoke<ZipReport>("zip_existing_ui", { game, skin, path }),
  startupFile: () => invoke<string | null>("startup_file"),
  findOutputfiles: (game: string) => invoke<OutputFile[]>("find_outputfiles", { game }),
  cursorPreview: (recipe: Recipe) => invoke<string>("cursor_preview", { recipe }),
  ringList: () => invoke<{ id: string; label: string }[]>("ring_list"),
  ringPreview: (style: string) => invoke<string | null>("ring_preview", { style }),
};

export function errText(e: unknown): string {
  return typeof e === "string" ? e : e instanceof Error ? e.message : JSON.stringify(e);
}
