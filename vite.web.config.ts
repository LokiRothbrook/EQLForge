import { defineConfig, type Plugin } from "vite";
import react from "@vitejs/plugin-react";

// The browser version, made with scripts/build-web.sh for the website's
// /create/ folder. The desktop app uses vite.config.ts.

// The page may only load from and talk to its own site, so the player's files
// can't be sent anywhere else even by mistake.
const CSP = "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self' 'unsafe-inline'; img-src 'self' data: blob:; font-src 'self' data:; connect-src 'self'; worker-src 'self' blob:; object-src 'none'; form-action 'none'; base-uri 'none'";

const page = (): Plugin => ({
  name: "web-page",
  apply: "build",
  transformIndexHtml: () => [{ tag: "meta", attrs: { "http-equiv": "Content-Security-Policy", content: CSP }, injectTo: "head-prepend" }],
});

export default defineConfig({
  root: "ui",
  base: "./",
  plugins: [react(), page()],
  clearScreen: false,
  server: { port: 1421, strictPort: true },
  worker: { format: "es" },
  build: {
    outDir: "dist-web",
    emptyOutDir: true,
    // Chrome 109 and Firefox 115 are the last ones for Windows 7 and 8
    target: ["chrome109", "edge109", "firefox115", "safari16.4"],
    rollupOptions: { input: "ui/web.html" },
  },
});
