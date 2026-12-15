// What the Customize pages need from where they run: the desktop app (Tauri)
// or the browser version on the website (src/web). The pages use these instead
// of Tauri directly, so both share the same pages.
import { open, type OpenDialogOptions } from "@tauri-apps/plugin-dialog";
import { listen as tauriListen } from "@tauri-apps/api/event";
import type { ComponentType } from "react";
import type { Recipe } from "./api";

export interface WebPlatform {
  invoke(cmd: string, args?: Record<string, any>): Promise<unknown>;
  /** Ask for a file; gives back a name `invoke` understands. */
  pickFile(extensions: string[]): Promise<string | null>;
  listen<T>(event: string, cb: (e: { payload: T }) => void): () => void;
  /** The browser's own versions of the last step and the bag size reader
   *  (handed over here so the app doesn't have to include them). */
  Build: ComponentType<{ recipe: Recipe; autoBuild: number; nameProblems: string[] }>;
  Inventory: ComponentType<{ onPick: (inv: number[], bank: number[]) => void }>;
}

let web: WebPlatform | null = null;
/** Called once before the browser version draws anything. */
export const setWebPlatform = (w: WebPlatform) => {
  web = w;
};
/** Running in the browser version? */
export const isWeb = () => web !== null;
export const webPlatform = () => web;

export async function pickFile(opts: OpenDialogOptions): Promise<string | null> {
  if (web) return web.pickFile((opts.filters ?? []).flatMap((f) => f.extensions));
  const f = await open(opts);
  return typeof f === "string" ? f : null;
}

export async function listen<T>(event: string, cb: (e: { payload: T }) => void): Promise<() => void> {
  return web ? web.listen(event, cb) : tauriListen<T>(event, cb);
}
