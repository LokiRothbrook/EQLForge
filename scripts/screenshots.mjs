// README screenshots: drives the browser build of the interface (pnpm dev, mock data)
// in headless Chrome and saves full-size PNGs. Real renders made with the CLI
// (`eqlforge preview` / `eqlforge closeup`) are handed to the mock so the previews
// show actual skin art instead of the placeholder.
//
//   node scripts/screenshots.mjs <renders-dir> <out-dir> [chrome-binary]
//
// <renders-dir> holds preview.png, closeup-<kind>.png (icons, slots, art, spellbook),
// tile-<texture>.png (fantasy textures) and bg-<id>.png (backgrounds).
import { spawn } from "node:child_process";
import { existsSync, mkdirSync, readFileSync, writeFileSync, mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const [renders, out, chromeBin = "google-chrome-stable"] = process.argv.slice(2);
if (!renders || !out) throw new Error("usage: node scripts/screenshots.mjs <renders-dir> <out-dir> [chrome]");
mkdirSync(out, { recursive: true });
const APP = "http://localhost:1420/";
const W = 1440, H = 900, PORT = 9333;

const dataUrl = (f) => (existsSync(f) ? `data:image/png;base64,${readFileSync(f).toString("base64")}` : undefined);
const mock = {
  preview: dataUrl(join(renders, "preview.png")),
  closeup: Object.fromEntries(["icons", "slots", "art", "spellbook"].map((k) => [k, dataUrl(join(renders, `closeup-${k}.png`))])),
  tiles: Object.fromEntries(["leather", "marble", "plate", "stone", "bark", "wood", "damask", "hide", "starchart", "fur"].map((k) => [k, dataUrl(join(renders, `tile-${k}.png`))])),
  bg: Object.fromEntries(["plain", "original", "void", "dense", "starfield", "lanes", "haze"].map((k) => [k, dataUrl(join(renders, `bg-${k}.png`))])),
};

const chrome = spawn(chromeBin, [
  "--headless=new", `--remote-debugging-port=${PORT}`, `--user-data-dir=${mkdtempSync(join(tmpdir(), "eqlf-shots-"))}`,
  "--hide-scrollbars", "--no-first-run", "--no-default-browser-check", "about:blank",
], { stdio: "ignore" });
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

let target;
for (let i = 0; i < 50 && !target; i++) {
  await sleep(200);
  target = await fetch(`http://127.0.0.1:${PORT}/json/list`).then((r) => r.json()).then((l) => l.find((t) => t.type === "page")).catch(() => null);
}
const ws = new WebSocket(target.webSocketDebuggerUrl);
await new Promise((r) => ws.addEventListener("open", r, { once: true }));
let id = 0;
const waiting = new Map();
ws.addEventListener("message", (e) => {
  const m = JSON.parse(e.data);
  if (m.id && waiting.has(m.id)) {
    waiting.get(m.id)(m);
    waiting.delete(m.id);
  }
});
const send = (method, params = {}) => new Promise((res, rej) => {
  const n = ++id;
  waiting.set(n, (m) => (m.error ? rej(new Error(`${method}: ${m.error.message}`)) : res(m.result)));
  ws.send(JSON.stringify({ id: n, method, params }));
});
const js = async (expr) => (await send("Runtime.evaluate", { expression: `(async()=>{${expr}})()`, awaitPromise: true, returnByValue: true })).result.value;

await send("Page.enable");
await send("Emulation.setDeviceMetricsOverride", { width: W, height: H, deviceScaleFactor: 1, mobile: false });
await send("Page.addScriptToEvaluateOnNewDocument", { source: `window.__eqlfMock = ${JSON.stringify(mock)}; localStorage.setItem("eqlf.checkUpdates","off");` });

const go = async (url = APP) => {
  await send("Page.navigate", { url });
  await sleep(2500);
};
// Finds a button whose text is (or starts with) `text`, else the innermost element that is.
const FIND = (text) => `(()=>{const t=${JSON.stringify(text)};
  const bs=[...document.querySelectorAll("button")];
  const b=bs.find(x=>x.innerText.trim()===t)||bs.find(x=>x.innerText.trim().startsWith(t));
  if(b)return b;
  const all=[...document.querySelectorAll("body *")].filter(x=>x.innerText&&x.innerText.trim()===t);
  return all[all.length-1]||null;})()`;
const click = async (text) => {
  const ok = await js(`const el=${FIND(text)};if(!el)return false;el.scrollIntoView({block:"center"});el.click();return true;`);
  if (!ok) throw new Error(`no "${text}" to click`);
  await sleep(900);
};
/** Scroll the page so `text` sits near the top of its scrolling panel. */
const scrollTo = async (text) => {
  await js(`const el=${FIND(text)};if(el)el.scrollIntoView({block:"start"});`);
  await sleep(1200);
};
const top = () => js(`document.querySelectorAll('*').forEach(e=>{if(e.scrollTop)e.scrollTop=0});`);
const shot = async (name) => {
  await sleep(400);
  const { data } = await send("Page.captureScreenshot", { format: "png" });
  writeFileSync(join(out, `${name}.png`), Buffer.from(data, "base64"));
  console.log("saved", name);
};

try {
  await go();
  await shot("my-uis");

  await click("Edit");
  await sleep(1500);
  await click("Starting look");
  await top();
  await shot("forge-start");
  await scrollTo("Fantasy");
  await shot("forge-fantasy");

  await click("Customize");
  await click("Colors");
  await top();
  await scrollTo("Presets");
  await shot("forge-colors");

  await click("Backgrounds");
  await click("Plain or nebula");
  await top();
  await shot("forge-backgrounds");

  await click("Buttons & icons");
  for (const o of ["Glass buttons", "Rounded", "Neon line icons"]) await click(o);
  await scrollTo("Icons close-up");
  await shot("forge-icons");

  await click("Bags & bank");
  await top();
  await shot("forge-bags");

  await click("Player & pet windows");
  await click("Large, below");
  await click("Centered");
  await top();
  await scrollTo("Stats panel");
  await shot("forge-player");

  await click("Settings & Backups");
  await shot("settings-backups");
  await click("About");
  await shot("settings-about");
} finally {
  ws.close();
  chrome.kill();
}
