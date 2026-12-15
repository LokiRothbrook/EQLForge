import { useState } from "react";
import icon from "../icon.png";
import { checkOnStart, DONATE_URL, findUpdate, openLink, RELEASES_URL, REPO_URL, setCheckOnStart, WEBSITE_URL } from "../updates";
import CoffeeIcon from "../CoffeeIcon";
import UpdateDialog from "../UpdateDialog";
import type { Release } from "../updates";

/** Settings > About: version, maker, links, license and the update check. */
export default function About({ version }: { version: string }) {
  const [auto, setAuto] = useState(checkOnStart());
  const [state, setState] = useState<"idle" | "checking" | "latest" | "offline">("idle");
  const [rel, setRel] = useState<Release | null>(null);
  const check = async () => {
    setState("checking");
    const r = await findUpdate(version).catch(() => null);
    if (r) {
      setRel(r);
      setState("idle");
    } else {
      // tell "up to date" from "couldn't reach GitHub"
      const ok = await fetch("https://api.github.com/rate_limit")
        .then((x) => x.ok)
        .catch(() => false);
      setState(ok ? "latest" : "offline");
    }
  };
  return (
    <div className="about">
      <div className="card about-head">
        <img src={icon} alt="" />
        <div>
          <h2 style={{ margin: 0 }}>EQL Forge</h2>
          <div className="muted">Version {version}</div>
          <div className="small faint">by Lokisoft</div>
        </div>
      </div>
      <div className="card">
        <h3>Updates</h3>
        <label className="check">
          <input
            type="checkbox"
            checked={auto}
            onChange={(e) => {
              setAuto(e.target.checked);
              setCheckOnStart(e.target.checked);
            }}
          />
          Check for a new version when EQL Forge starts
        </label>
        <div className="row" style={{ marginTop: 8 }}>
          <button className="btn" disabled={state === "checking"} onClick={check}>
            {state === "checking" ? "Checking…" : "Check now"}
          </button>
          <button className="btn" onClick={() => openLink(RELEASES_URL)}>
            All releases
          </button>
          {state === "latest" && <span className="small okc">You have the newest version.</span>}
          {state === "offline" && <span className="small warnc">Couldn't reach GitHub. Check your connection and try again.</span>}
        </div>
        <p className="hint">
          EQL Forge tells you when a new version is out and installs it for you (copies installed with a .deb or .rpm package open the download page instead).
          Your saved UIs and settings stay as they are when you update.
        </p>
      </div>
      {DONATE_URL && (
        <div className="card">
          <h3>Support EQL Forge</h3>
          <p className="small">
            EQL Forge is free and always will be. If it made your UI better and you'd like to say thanks, you can buy me a coffee. Totally optional.
          </p>
          <button className="btn" style={{ marginTop: 8 }} onClick={() => openLink(DONATE_URL)}>
            <CoffeeIcon /> Buy me a coffee
          </button>
        </div>
      )}
      <div className="card">
        <h3>About</h3>
        <p className="small">
          EQL Forge builds your own EverQuest Legends UI from the game files already on your computer. Nothing from the game is shipped, downloaded or uploaded,
          and the game's own files are never changed.
        </p>
        <div className="row" style={{ marginTop: 8 }}>
          <button className="btn" title="eqlforge.lokisoft.xyz" onClick={() => openLink(WEBSITE_URL)}>
            Website
          </button>
          <button className="btn" onClick={() => openLink(REPO_URL)}>
            Source code on GitHub
          </button>
          <button className="btn" onClick={() => openLink(`${REPO_URL}/issues`)}>
            Report a problem
          </button>
        </div>
        <p className="small faint" style={{ marginTop: 10 }}>
          Free and open source under the MIT License. © 2026 Lokisoft.
          <br />
          EverQuest and EverQuest Legends are trademarks of Daybreak Game Company LLC. EQL Forge is a fan-made tool and is not made, endorsed or supported by
          Daybreak.
        </p>
      </div>
      {rel && <UpdateDialog release={rel} current={version} onClose={() => setRel(null)} />}
    </div>
  );
}
