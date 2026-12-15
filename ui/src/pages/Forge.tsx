import { useEffect, useRef, useState } from "react";
import { webPlatform } from "../platform";
import { api, PalettePreset } from "../api";
import { BuildStep } from "./forge/BuildStep";
import { Customize } from "./forge/Customize";
import { LookStep, nameProblems } from "./forge/LookStep";
import { PANEL_VIEWS, Preview } from "./forge/common";
import { SECTIONS } from "./forge/types";
import type { Step, Section, Props } from "./forge/types";

export default function Forge(props: Props) {
  const [myPresets, setMyPresets] = useState<PalettePreset[]>([]);
  const [missing, setMissing] = useState<string[]>([]);
  const reloadMyPresets = () => {
    api
      .listMyPresets()
      .then(setMyPresets)
      .catch(() => {});
  };
  useEffect(reloadMyPresets, []);
  const imgKey = JSON.stringify(props.recipe.background);
  useEffect(() => {
    api
      .missingImages(props.recipe)
      .then(setMissing)
      .catch(() => setMissing([]));
  }, [imgKey]); // eslint-disable-line react-hooks/exhaustive-deps
  const p: Props = { ...props, myPresets, reloadMyPresets, missing };
  const [step, setStep] = useState<Step>(props.savedId ? "customize" : "look");
  const [autoBuild, setAutoBuild] = useState(0);
  // A new UI must have a starting look picked (and a good name) before moving on.
  const [lookPicked, setLookPicked] = useState(!!props.savedId);
  const picked = lookPicked || !!p.savedId;
  const nameBad = nameProblems(p).length > 0;
  const canGo = picked && !nameBad;
  const gateHint = !picked ? "Pick a starting look to continue. Default keeps the game's own look." : nameBad ? "Fix the name of your UI to continue." : "";
  const [saving, setSaving] = useState(false);
  const [section, setSection] = useState<Section>("colors");
  const scrollRef = useRef<HTMLDivElement>(null);
  useEffect(() => {
    scrollRef.current?.scrollTo({ top: 0 });
  }, [step, section]);
  const ready = !!p.install?.ok;
  const web = webPlatform();
  // a new UI counts as unsaved even before it's changed
  const unsaved = p.dirty || !p.savedId;
  const impl = (k: string) => p.info.implemented.includes(k);

  const go = (s: Step) => {
    if (!ready) return;
    if (s !== "look" && !canGo) return;
    setStep(s);
  };
  const [previewOpen, setPreviewOpen] = useState(() => localStorage.getItem("eqlforge.previewOpen") !== "0");
  // the panel shows what the page changes; "Overview" swaps to every main window
  const page = step === "customize" ? section : step;
  const [overviewOn, setOverviewOn] = useState<string | null>(null);
  const overview = overviewOn === page;
  const pageOverview = PANEL_VIEWS[page].views[0]?.[0] === "overview";
  const togglePreview = () => {
    localStorage.setItem("eqlforge.previewOpen", previewOpen ? "0" : "1");
    setPreviewOpen(!previewOpen);
  };

  return (
    <div className={`forge ${previewOpen ? "" : "nopreview"}`}>
      <aside className="steps">
        {/* pinned: the editing box never scrolls away; the steps below scroll on their own */}
        <div className="editing">
          <div className="faint small">Editing</div>
          <div className="ellipsis" title={p.recipe.name}>
            {p.recipe.name}
          </div>
          {web ? (
            <div className="small faint">Kept in this browser</div>
          ) : (
            <div className={`small ${unsaved ? "warnc" : "faint"}`}>{unsaved ? (p.savedId ? "● Unsaved changes" : "● New, not saved yet") : "Saved"}</div>
          )}
          {!web && !p.dirty && p.notBuilt && <div className="small warnc">● {p.neverBuilt ? "Not built yet" : "Saved changes not built yet"}</div>}
          {!web && !p.dirty && p.savedId && !p.notBuilt && <div className="small okc">● Built</div>}
          <div className="row" style={{ gap: 6, marginTop: 6 }}>
            {!web && (
              <button
                className="btn small"
                disabled={!unsaved || saving || nameBad}
                title={nameBad ? "Fix the name of your UI first" : undefined}
                onClick={async () => {
                  setSaving(true);
                  await p.save();
                  setSaving(false);
                }}
              >
                Save
              </button>
            )}
            <button
              className="btn small primary"
              disabled={!ready || saving || !canGo}
              title={!canGo ? gateHint : web ? "Build it and get your files" : "Save, then build it into the game folder"}
              onClick={async () => {
                setSaving(true);
                const ok = !unsaved || (await p.save());
                setSaving(false);
                if (ok) {
                  setStep("build");
                  setAutoBuild(Date.now());
                }
              }}
            >
              Build
            </button>
          </div>
        </div>
        <div className="steps-nav">
          <StepBtn n={1} label="Starting look" sub="Name and style" active={step === "look"} done={false} onClick={() => go("look")} />
          <StepBtn
            n={2}
            label="Customize"
            sub="Colors & features"
            active={step === "customize"}
            done={false}
            disabled={!canGo}
            onClick={() => go("customize")}
          />
          {step === "customize" && (
            <div className="substeps">
              {SECTIONS.map((s) => (
                <button key={s.id} className={`substep ${section === s.id ? "active" : ""}`} onClick={() => setSection(s.id)}>
                  {s.label}
                </button>
              ))}
            </div>
          )}
          <StepBtn
            n={3}
            label={web ? "Build & download" : "Build & install"}
            sub={web ? "Get your files" : "Write your UI"}
            active={step === "build"}
            done={false}
            disabled={!canGo}
            onClick={() => go("build")}
          />
        </div>
      </aside>

      <section className="content">
        <div className="content-scroll" ref={scrollRef}>
          <div className="section">
            {ready && missing.length > 0 && (
              <div className="notice bad">
                {web ? (
                  p.recipe.background.image ? (
                    "Your background image isn't kept when the page is closed. Choose it again, or pick another background, before you build."
                  ) : (
                    "You haven't chosen your background image yet. Choose one, or pick another background, before you build."
                  )
                ) : (
                  <>
                    Your custom background image is missing ({missing.join(", ")}). The preview uses the nebula instead, and building is blocked until you fix
                    it.
                  </>
                )}
                <div className="row" style={{ marginTop: 8 }}>
                  <button
                    className="btn small"
                    onClick={() => {
                      setStep("customize");
                      setSection("background");
                    }}
                  >
                    Fix it in Backgrounds
                  </button>
                </div>
              </div>
            )}
            {step === "look" && <LookStep {...p} picked={picked} onPicked={() => setLookPicked(true)} />}
            {step === "customize" && <Customize {...p} section={section} impl={impl} />}
            {step === "build" &&
              (web ? <web.Build recipe={p.recipe} autoBuild={autoBuild} nameProblems={nameProblems(p)} /> : <BuildStep {...p} autoBuild={autoBuild} />)}
          </div>
        </div>
        {(() => {
          const i = SECTIONS.findIndex((x) => x.id === section);
          const next = step === "customize" && i < SECTIONS.length - 1 ? SECTIONS[i + 1] : null;
          // Experimental is opt-in: the section before it goes straight to building
          const toBuild = step === "customize" && (!next || next.id === "experimental");
          const back =
            step === "build" ? () => setStep("customize") : step === "customize" ? () => (i > 0 ? setSection(SECTIONS[i - 1].id) : setStep("look")) : null;
          const backLabel =
            step === "build" ? "Back to Customize" : step === "customize" ? (i > 0 ? `Back to ${SECTIONS[i - 1].label}` : "Back to Starting look") : "";
          return (
            <div className="navbar">
              <button className="btn" disabled={!back} title={back ? backLabel : undefined} onClick={() => back?.()}>
                ‹ Back
              </button>
              <span className="hint grow center">
                {step === "look" && !canGo ? gateHint : step === "customize" ? `Section ${i + 1} of ${SECTIONS.length}` : ""}
              </span>
              {next?.id === "experimental" && (
                <button className="btn" title="Opt-in options that are still being tested" onClick={() => setSection("experimental")}>
                  Experimental
                </button>
              )}
              {step === "build" && p.done && (
                <button className="btn primary" title={web ? "Back to the first page" : "Back to My UIs"} onClick={() => p.done?.()}>
                  {web ? "Back to start" : "Done ✓"}
                </button>
              )}
              {step !== "build" && (
                <button
                  className="btn primary"
                  disabled={step === "look" && !canGo}
                  onClick={() => {
                    if (step === "look") {
                      setSection(SECTIONS[0].id);
                      setStep("customize");
                    } else if (toBuild) setStep("build");
                    else if (next) setSection(next.id);
                  }}
                >
                  {step === "look" ? "Next: customize" : toBuild ? (web ? "Next: build & download" : "Next: build & install") : `Next: ${next!.label}`} ›
                </button>
              )}
            </div>
          );
        })()}
      </section>

      {previewOpen ? (
        <aside className="previewcol">
          <div className="previewhead">
            <h3>
              Preview <span className="faint small">· {overview ? "Overview" : PANEL_VIEWS[page].title}</span>
            </h3>
            <div className="row" style={{ gap: 6 }}>
              {!pageOverview && (
                <button
                  className={`btn small${overview ? " primary" : ""}`}
                  title={overview ? `Back to the ${PANEL_VIEWS[page].title.toLowerCase()} preview` : "Show every main window together"}
                  onClick={() => setOverviewOn(overview ? null : page)}
                >
                  Overview
                </button>
              )}
              <button className="btn small" title="Hide the preview to make room" onClick={togglePreview}>
                Hide ›
              </button>
            </div>
          </div>
          <Preview game={ready ? p.game : null} recipe={p.recipe} page={page} overview={overview} />
          {(overview || PANEL_VIEWS[page].views.length > 0) && (
            <p className="hint">Drawn from your own game files the way the game puts windows together. Text and exact sizes in game may differ a little.</p>
          )}
        </aside>
      ) : (
        <button className="previewtab" title="Show the preview" onClick={togglePreview}>
          <span>‹ Preview</span>
        </button>
      )}
    </div>
  );
}

function StepBtn(p: { n: number; label: string; sub: string; active: boolean; done: boolean; disabled?: boolean; onClick: () => void }) {
  return (
    <button
      className={`step ${p.active ? "active" : ""} ${p.done ? "done" : ""}`}
      disabled={p.disabled}
      title={p.disabled ? "Pick a starting look and a good name first" : undefined}
      onClick={p.onClick}
    >
      <span className="num">{p.done ? "✓" : p.n}</span>
      <span>
        <div className="lbl">{p.label}</div>
        <div className="sub">{p.sub}</div>
      </span>
    </button>
  );
}
