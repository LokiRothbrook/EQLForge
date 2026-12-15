import { AppInfo, InstallInfo, PalettePreset, Recipe } from "../../api";

export type Step = "look" | "customize" | "build";

export type Section =
  | "colors"
  | "background"
  | "frames"
  | "titles"
  | "buttons"
  | "slots"
  | "spellbar"
  | "gauges"
  | "cursors"
  | "ring"
  | "bags"
  | "compass"
  | "player"
  | "target"
  | "pet"
  | "buffs"
  | "group"
  | "spellbook"
  | "layout"
  | "experimental";

export const SECTIONS: { id: Section; label: string; key: string }[] = [
  { id: "colors", label: "Colors", key: "palette" },
  { id: "background", label: "Backgrounds", key: "background" },
  { id: "frames", label: "Borders", key: "frames" },
  { id: "titles", label: "Title bars", key: "titles" },
  { id: "buttons", label: "Buttons, icons & text", key: "buttons" },
  { id: "slots", label: "Item slots & hotbuttons", key: "slots" },
  { id: "spellbar", label: "Spell bar", key: "slots" },
  { id: "gauges", label: "Health & mana bars", key: "gauges" },
  { id: "cursors", label: "Cursors", key: "cursors" },
  { id: "ring", label: "Target ring", key: "targetRing" },
  { id: "bags", label: "Bags & bank", key: "bags" },
  { id: "compass", label: "Compass & clock", key: "compass" },
  { id: "player", label: "Player window", key: "playerWindow" },
  { id: "target", label: "Target window", key: "playerWindow" },
  { id: "pet", label: "Pet window", key: "playerWindow" },
  { id: "buffs", label: "Buff & song windows", key: "playerWindow" },
  { id: "group", label: "Group window", key: "group" },
  { id: "spellbook", label: "Spellbook", key: "spellbook" },
  { id: "layout", label: "Window layout", key: "hudLayouts" },
  { id: "experimental", label: "Experimental", key: "windows" },
];

export interface Props {
  info: AppInfo;
  presets: PalettePreset[];
  game: string | null;
  install: InstallInfo | null;
  recipe: Recipe;
  setRecipe: (r: Recipe) => void;
  refreshInstall: () => Promise<unknown>;
  /** Saved UI id (null = new, not saved yet). */
  savedId: string | null;
  /** Edits not saved yet. */
  dirty: boolean;
  /** Saved, but the saved version isn't built yet. */
  notBuilt: boolean;
  neverBuilt: boolean;
  /** Names of the player's other UIs (names must be unique). */
  uiNames: string[];
  /** Its own folder in the game (the name it was last built under), if built. */
  ownFolder?: string | null;
  /** Save the UI; false if it couldn't be saved. */
  save: () => Promise<boolean>;
  /** The current recipe was just built: save it as built. */
  markBuilt: () => Promise<boolean>;
  /** Leave the Forge for My UIs (asks first about unsaved edits). */
  done?: () => void;
  myPresets?: PalettePreset[];
  reloadMyPresets?: () => void;
  missing?: string[];
}
