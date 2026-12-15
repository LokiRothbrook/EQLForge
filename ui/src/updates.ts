// Update check: looks at the newest GitHub release and tells the player when it is newer than
// this build. Installing is done by the Tauri updater (UpdateDialog); copies that can't update
// themselves (.deb / .rpm installs) get the download page instead.
import { openUrl } from "@tauri-apps/plugin-opener";

export const REPO = "LokiRothbrook/EQLForge";
export const REPO_URL = `https://github.com/${REPO}`;
/** Where players report bugs. */
export const ISSUES_URL = `${REPO_URL}/issues`;
export const RELEASES_URL = `${REPO_URL}/releases`;
export const WEBSITE_URL = "https://eqlforge.lokisoft.xyz";

/** Donation page (Ko-fi / Buy Me a Coffee). The support buttons stay hidden while this is empty. */
export const DONATE_URL = "https://ko-fi.com/lokisoft";

let selfUpdate = false;
/** Whether this copy can install updates itself (set from app_info at startup). */
export const canSelfUpdate = () => selfUpdate;
export const setSelfUpdate = (on: boolean) => {
  selfUpdate = on;
};

export interface Release {
  version: string;
  url: string;
  notes: string;
  published: string;
}

const KEY_CHECK = "eqlf.checkUpdates";
const KEY_SKIP = "eqlf.skippedVersion";

/** Check for updates when EQL Forge starts (on unless turned off in About). */
export const checkOnStart = () => localStorage.getItem(KEY_CHECK) !== "off";
export const setCheckOnStart = (on: boolean) => localStorage.setItem(KEY_CHECK, on ? "on" : "off");
export const skippedVersion = () => localStorage.getItem(KEY_SKIP);
export const skipVersion = (v: string) => localStorage.setItem(KEY_SKIP, v);

/** "v1.2.3" / "1.2.3-beta" -> [1, 2, 3]. */
function parts(v: string): number[] {
  return v
    .replace(/^v/i, "")
    .split(/[.+-]/)
    .slice(0, 3)
    .map((x) => parseInt(x, 10) || 0);
}

export function isNewer(latest: string, current: string): boolean {
  const a = parts(latest);
  const b = parts(current);
  for (let i = 0; i < 3; i++) {
    if ((a[i] ?? 0) !== (b[i] ?? 0)) return (a[i] ?? 0) > (b[i] ?? 0);
  }
  return false;
}

/** The newest published release, or null when there is none (or no connection). */
export async function latestRelease(): Promise<Release | null> {
  try {
    const r = await fetch(`https://api.github.com/repos/${REPO}/releases/latest`, { headers: { Accept: "application/vnd.github+json" } });
    if (!r.ok) return null;
    const j = await r.json();
    if (!j?.tag_name) return null;
    return {
      version: String(j.tag_name).replace(/^v/i, ""),
      url: typeof j.html_url === "string" && j.html_url.startsWith(`${REPO_URL}/`) ? j.html_url : RELEASES_URL,
      notes: j.body ?? "",
      published: j.published_at ?? "",
    };
  } catch {
    return null;
  }
}

/** A newer release than `current`, or null. */
export async function findUpdate(current: string): Promise<Release | null> {
  const rel = await latestRelease();
  return rel && isNewer(rel.version, current) ? rel : null;
}

export async function openLink(url: string) {
  // only web pages, never local files or other programs
  if (!/^https:\/\//i.test(url)) return;
  try {
    await openUrl(url);
  } catch {
    window.open(url, "_blank");
  }
}
