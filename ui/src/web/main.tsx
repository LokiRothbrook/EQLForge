import React from "react";
import ReactDOM from "react-dom/client";
import "@fontsource/cinzel/600.css";
import "@fontsource/cinzel/700.css";
import "../styles.css";
import "./web.css";
import { setWebPlatform } from "../platform";
import { loadEngine, webBackend } from "./backend";
import WebApp from "./WebApp";
import WebBuild from "./WebBuild";
import WebInventory from "./WebInventory";

setWebPlatform({ ...webBackend, Build: WebBuild, Inventory: WebInventory });
// start the download while the player reads the first page
loadEngine().catch(() => {});

ReactDOM.createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <WebApp />
  </React.StrictMode>,
);
