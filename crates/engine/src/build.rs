//! The build pipeline: recipe + stock skin -> new skin.

use crate::anims::{self, Anim, Frame};
use crate::color::Remap;
use crate::features;
use crate::img::ops;
use crate::recipe::Recipe;
use crate::skin::SkinFs;
use anyhow::{bail, Result};
use image::RgbaImage;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;
#[cfg(target_arch = "wasm32")]
use web_time::Instant;

/// Progress callback: (fraction 0..1, message).
pub type Progress<'a> = &'a mut dyn FnMut(f32, &str);

pub struct Builder {
    pub fs: SkinFs,
    pub anims: HashMap<String, Anim>,
    pub recipe: Recipe,
    pub remap: Remap,
    /// Part remaps for advanced mode; index 0 is the global palette.
    pub part_remaps: Vec<Remap>,
    pub part_ids: Vec<String>,
    /// Part painted pixels belong to while a feature runs.
    pub current_part: u8,
    /// Heraldry metal/gem/material, painted once per build when needed.
    pub trim: Option<std::sync::Arc<crate::paint::heraldry::Trim>>,
    claimed: HashSet<(String, u32, u32, u32, u32)>,
    pub log: Vec<String>,
    pub warnings: Vec<String>,
    /// Options that couldn't be applied: they found nothing to change (the game
    /// windows they work on have changed or are missing) or ran into an error.
    pub skipped: Vec<String>,
    /// Changes a step made that the edit counts can't see (see `changed`).
    other_changes: usize,
    /// Cache for expensive generated images shared between features.
    pub cache: HashMap<String, RgbaImage>,
    /// Preview time in ms: animations show the frame for this moment
    /// (None: always their first frame).
    pub clock: Option<u32>,
    /// Animations drawn while `clock` was set: (loop length, shortest frame) in ms.
    pub clock_seen: Vec<(u32, u32)>,
}

impl Builder {
    pub fn new(stock: &Path, recipe: Recipe) -> Result<Builder> {
        let problems = recipe.validate_core();
        if !problems.is_empty() {
            bail!(problems.join("\n"));
        }
        let fs = SkinFs::open(stock)?;
        let remap = recipe.palette.remap();
        let mut b = Builder {
            fs,
            anims: HashMap::new(),
            remap: remap.clone(),
            part_remaps: vec![remap],
            part_ids: vec!["*".into()],
            trim: None,
            current_part: 0,
            recipe,
            claimed: HashSet::new(),
            log: vec![],
            warnings: vec![],
            skipped: vec![],
            other_changes: 0,
            cache: HashMap::new(),
            clock: None,
            clock_seen: vec![],
        };
        b.anims = anims::parse(&mut b.fs);
        b.setup_parts();
        Ok(b)
    }

    fn setup_parts(&mut self) {
        // "exact": art painted in its final colors (Heraldry metal and gems)
        self.part_ids.push("exact".into());
        self.part_remaps.push(Remap::identity());
        // "controls": title bar buttons and scroll arrows, in the accent color so they stay
        // visible on dark main colors (see features::neon_base::accent_controls)
        let mut ctl = self.recipe.palette.clone();
        ctl.main = self.button_color();
        ctl.accent = ctl.main.clone();
        ctl.preset = "custom".into();
        self.part_ids.push("controls".into());
        self.part_remaps.push(ctl.remap());
        let mut parts = self.recipe.parts.clone();
        // "use my own border color" = the frames part's main color
        if let Some(bc) = self.recipe.frames.border_color.clone() {
            let e = parts.entry("frames".into()).or_default();
            if e.main.is_none() {
                e.main = Some(bc);
            }
        }
        // "Game's own, custom color" title bars = the titles part's accent;
        // with no color picked they match the borders (border color, else main)
        if self.recipe.look.titles == "tinted" {
            let tc =
                self.recipe.title_bars.color.clone().or_else(|| self.recipe.frames.border_color.clone()).unwrap_or_else(|| self.recipe.palette.main.clone());
            let e = parts.entry("titles".into()).or_default();
            if e.accent.is_none() {
                e.accent = Some(tc);
            }
        }
        // rounded scrollbars with no color picked: the arrows, thumb and line (and the
        // dropdown and hotbar arrows that share their art) in the theme accent, the same
        // way a picked scrollbar color paints them
        if self.recipe.look.scrollbars == "neon" {
            let e = parts.entry("scrollbars".into()).or_default();
            if e.main.is_none() && e.accent.is_none() {
                e.main = Some(self.recipe.palette.accent.clone());
                e.accent = Some(self.recipe.palette.accent.clone());
            }
        }
        for (id, ov) in parts {
            if ov.main.is_none() && ov.accent.is_none() {
                continue;
            }
            let mut p = self.recipe.palette.clone();
            if let Some(m) = ov.main {
                p.main = m;
            }
            if let Some(a) = ov.accent {
                p.accent = a;
            }
            p.preset = "custom".into();
            self.part_ids.push(id);
            self.part_remaps.push(p.remap());
        }
    }

    /// The title bar buttons' color: the user's pick, else the accent, moved away from the
    /// title bar color when the two are too alike to tell apart.
    fn button_color(&self) -> String {
        use crate::color::parse_hex;
        let r = &self.recipe;
        if let Some(c) = r.title_bars.button_color.clone().filter(|c| parse_hex(c).is_some()) {
            return c;
        }
        let accent = parse_hex(&r.palette.accent).unwrap_or(crate::color::DESIGN_ACCENT);
        // the bar: its own color for "Game's own, custom color", else the main color
        let bar_hex = if r.look.titles == "tinted" {
            r.title_bars.color.clone().or_else(|| r.frames.border_color.clone()).unwrap_or_else(|| r.palette.main.clone())
        } else {
            r.palette.main.clone()
        };
        let bar = parse_hex(&bar_hex).unwrap_or((0, 0, 0));
        let lum = |c: crate::img::ops::Rgb| (0.2126 * c.0 as f32 + 0.7152 * c.1 as f32 + 0.0722 * c.2 as f32) / 255.0;
        let toward = if lum(bar) > 0.55 { (0, 0, 0) } else { (255, 255, 255) };
        let mut c = accent;
        for i in 0..=10 {
            c = crate::img::ops::lerp_rgb(accent, toward, i as f32 * 0.08);
            if (lum(c) - lum(bar)).abs() >= 0.22 {
                break;
            }
        }
        format!("#{:02x}{:02x}{:02x}", c.0, c.1, c.2)
    }

    /// Run `f` with painted pixels attributed to part `id` (advanced mode).
    pub fn in_part<T>(&mut self, id: &str, f: impl FnOnce(&mut Builder) -> T) -> T {
        let prev = self.current_part;
        self.current_part = self.part_ids.iter().position(|p| p == id).unwrap_or(0) as u8;
        let r = f(self);
        self.current_part = prev;
        r
    }

    /// Remap for the part currently painting.
    pub fn part_remap(&self) -> &Remap {
        &self.part_remaps[self.current_part as usize]
    }

    pub fn say(&mut self, s: impl Into<String>) {
        self.log.push(s.into());
    }

    pub fn warn(&mut self, s: impl Into<String>) {
        self.warnings.push(s.into());
    }

    pub fn rect(&self, anim: &str) -> Option<Frame> {
        self.frame(anim, 0)
    }

    pub fn frame(&self, anim: &str, i: usize) -> Option<Frame> {
        self.anims.get(anim).and_then(|a| a.frames.get(i)).cloned()
    }

    /// Paint `img` into the atlas rectangle of `anim` (first paint wins).
    pub fn put_anim(&mut self, anim: &str, img: &RgbaImage) -> bool {
        self.put_anim_frame(anim, img, 0)
    }

    pub fn put_anim_frame(&mut self, anim: &str, img: &RgbaImage, frame: usize) -> bool {
        let Some(r) = self.frame(anim, frame) else { return false };
        if r.w == 0 || r.h == 0 {
            return false;
        }
        let key = (r.tex.to_ascii_lowercase(), r.x, r.y, r.w, r.h);
        if self.claimed.contains(&key) {
            return false;
        }
        let part = self.current_part;
        let img = if img.dimensions() != (r.w, r.h) { ops::resize(img, r.w, r.h) } else { img.clone() };
        let Some(t) = self.fs.texture(&r.tex) else { return false };
        self.claimed.insert(key);
        let (tw, th) = t.img.dimensions();
        if r.x >= tw || r.y >= th {
            return false;
        }
        ops::blit(&mut t.img, &img, r.x as i64, r.y as i64);
        if part != 0 {
            let parts = t.parts.get_or_insert_with(|| vec![0; (tw * th) as usize]);
            for y in r.y..(r.y + r.h).min(th) {
                for x in r.x..(r.x + r.w).min(tw) {
                    parts[(y * tw + x) as usize] = part;
                }
            }
        }
        t.touch();
        true
    }

    /// Mark a whole texture as belonging to the current part.
    pub fn tag_texture(&mut self, name: &str) {
        let part = self.current_part;
        if part == 0 {
            return;
        }
        if let Some(t) = self.fs.texture(name) {
            let (w, h) = t.img.dimensions();
            t.parts = Some(vec![part; (w * h) as usize]);
            self.other_changes += 1;
        }
    }

    /// Attribute a texture rectangle to the current part (advanced mode).
    pub fn tag_rect(&mut self, tex: &str, x: u32, y: u32, w: u32, h: u32) {
        let part = self.current_part;
        if part == 0 {
            return;
        }
        if let Some(t) = self.fs.texture(tex) {
            let (tw, th) = t.img.dimensions();
            let parts = t.parts.get_or_insert_with(|| vec![0; (tw * th) as usize]);
            for yy in y..(y + h).min(th) {
                for xx in x..(x + w).min(tw) {
                    parts[(yy * tw + xx) as usize] = part;
                }
            }
            self.other_changes += 1;
        }
    }

    /// Register a brand-new texture and declare it in EQUI_Animations.xml.
    pub fn register_texture(&mut self, name: &str, img: RgbaImage, themed: bool) -> Result<()> {
        let mut img = img;
        if themed {
            self.part_remap().clone().remap_image(&mut img, |_, _| true);
        }
        let (w, h) = img.dimensions();
        self.fs.add_texture(name, img);
        // themed new textures are already remapped: keep finalize() off them
        if let Some(Some(t)) = self.fs.tex.get_mut(&name.to_ascii_lowercase()) {
            t.orig = t.img.clone();
        }
        let x = self.fs.xml("EQUI_Animations.xml")?;
        if x.contains(&format!("TextureInfo item=\"{name}\"")) {
            return Ok(());
        }
        let nl = x.nl;
        let snippet =
            format!("\t<TextureInfo item=\"{name}\">{nl}\t\t<Size>{nl}\t\t\t<CX>{w}</CX>{nl}\t\t\t<CY>{h}</CY>{nl}\t\t</Size>{nl}\t</TextureInfo>{nl}");
        let m = x.masked();
        let pos = crate::xml::find(&m, b"<TextureInfo item=").unwrap_or(0);
        let ls = x.t[..pos].iter().rposition(|&c| c == b'\n').map(|i| i + 1).unwrap_or(0);
        x.splice(ls, ls, snippet.as_bytes());
        Ok(())
    }

    /// Point animation `name` at new frames (texture, x, y, w, h, ms).
    pub fn retarget(&mut self, name: &str, frames: &[(String, u32, u32, u32, u32, u32)]) -> bool {
        let Some(a) = self.anims.get(name).cloned() else { return false };
        let Ok(x) = self.fs.xml(&a.file) else { return false };
        let nl = x.nl;
        let body = format!("{nl}\t\t<Cycle>true</Cycle>{nl}{}{nl}\t", frames_xml(frames, nl));
        if !x.put_body(name, &body) {
            return false;
        }
        self.anims.get_mut(name).unwrap().frames =
            frames.iter().map(|(t, x, y, w, h, ms)| Frame { tex: t.clone(), x: *x, y: *y, w: *w, h: *h, ms: *ms }).collect();
        true
    }

    /// Declare a new animation at the end of EQUI_Animations.xml.
    pub fn add_anim(&mut self, name: &str, frames: &[(String, u32, u32, u32, u32, u32)]) -> Result<()> {
        let x = self.fs.xml("EQUI_Animations.xml")?;
        let nl = x.nl;
        let block = format!("\t<Ui2DAnimation item=\"{name}\">{nl}\t\t<Cycle>true</Cycle>{nl}{}{nl}\t</Ui2DAnimation>{nl}", frames_xml(frames, nl));
        let pos = x.t.windows(6).rposition(|w| w == b"</XML>").unwrap_or(x.t.len());
        x.splice(pos, pos, block.as_bytes());
        let file = x.name.clone();
        self.anims.insert(
            name.to_string(),
            Anim { file, frames: frames.iter().map(|(t, x, y, w, h, ms)| Frame { tex: t.clone(), x: *x, y: *y, w: *w, h: *h, ms: *ms }).collect() },
        );
        Ok(())
    }

    /// Apply palettes to every pixel the build changed (stock pixels that
    /// were never painted keep their colors), like the Python `Atlas.save`.
    fn finalize_textures(&mut self) {
        let remaps = self.part_remaps.clone();
        let exclude = regex::Regex::new(r"(?i)^(neon_bagcol|eqlf_bagcol)").unwrap();
        for t in self.fs.tex.values_mut().flatten() {
            if !t.dirty || t.no_remap || exclude.is_match(&t.name) {
                continue;
            }
            let same = t.orig.dimensions() == t.img.dimensions();
            let (w, _) = t.img.dimensions();
            let orig = &t.orig;
            // a part map from before the image changed size would point at the wrong pixels
            let parts = t.parts.clone().filter(|v| v.len() == (w * t.img.height()) as usize);
            let mut img = std::mem::take(&mut t.img);
            for (x, y, p) in img.enumerate_pixels_mut() {
                if same && orig.get_pixel(x, y) == p {
                    continue;
                }
                if !same && orig.width() == 0 {
                    // new textures were remapped when registered
                    continue;
                }
                let idx = parts.as_ref().map(|v| v[(y * w + x) as usize] as usize).unwrap_or(0);
                let r = &remaps[idx.min(remaps.len() - 1)];
                if r.is_identity() {
                    continue;
                }
                let c = r.remap_rgb((p[0], p[1], p[2]), false);
                p[0] = c.0;
                p[1] = c.1;
                p[2] = c.2;
            }
            t.img = img;
        }
    }

    /// Run every feature the recipe asks for.
    pub fn run(&mut self, progress: Progress) -> Result<()> {
        let steps = features::pipeline(&self.recipe);
        self.run_steps(steps, progress)
    }

    /// Only what the preview scene shows.
    /// The steps a section close-up needs.
    pub fn run_closeup(&mut self, kind: &str) -> Result<()> {
        let steps = features::closeup_pipeline(&self.recipe, kind);
        self.run_steps(steps, &mut |_, _| {})
    }

    pub fn run_preview(&mut self) -> Result<()> {
        let steps = features::preview_pipeline(&self.recipe);
        self.run_steps(steps, &mut |_, _| {})
    }

    /// A count of everything a build step can change: edits to window layouts,
    /// art loaded or changed, new or removed files, animations and painted
    /// regions. If it's the same after a step, the step changed nothing.
    /// Record a change the edit counts can't see (e.g. which color part
    /// pixels belong to), so the step isn't reported as having done nothing.
    pub fn changed(&mut self) {
        self.other_changes += 1;
    }

    fn change_mark(&self) -> [usize; 9] {
        let fs = &self.fs;
        [
            fs.xml.values().map(|x| x.edits as usize).sum(),
            fs.xml.len(),
            fs.tex.values().filter(|t| t.is_some()).count(),
            fs.tex.values().flatten().map(|t| t.dirty as usize + t.edits as usize).sum(),
            fs.new_files.len() + fs.new_files.values().map(|(_, d)| d.len()).sum::<usize>(),
            fs.removed.len(),
            self.anims.len() + self.anims.values().map(|a| a.frames.len()).sum::<usize>(),
            self.claimed.len(),
            self.other_changes,
        ]
    }

    fn run_steps(&mut self, steps: Vec<features::Step>, progress: Progress) -> Result<()> {
        let t0 = Instant::now();
        let n = steps.len() as f32;
        for (i, step) in steps.iter().enumerate() {
            progress(i as f32 / n, step.label);
            let t = Instant::now();
            let before = self.change_mark();
            // Every step in the pipeline is an option the player turned on, so
            // one that changes nothing couldn't find the windows it works on.
            match (step.run)(self) {
                Err(e) => {
                    self.warn(format!("{} skipped: {e:#}", step.label));
                    self.skipped.push(step.label.to_string());
                }
                Ok(()) if self.change_mark() == before => {
                    self.say(format!("{}: nothing to change (the game's windows may have changed)", step.label));
                    self.skipped.push(step.label.to_string());
                }
                Ok(()) => {}
            }
            self.say(format!("{} ({} ms)", step.label, t.elapsed().as_millis()));
        }
        progress(0.97, "Applying colors");
        self.finalize_textures();
        // copies finished pixels, so after the colors
        features::title_join::join(self);
        let l = &self.recipe.look;
        let neon_xml = l.text == "neon" || l.gauges == "neon";
        if neon_xml {
            features::xml_colors::apply_palette_xml(self);
        }
        // the player's own bar colors, used exactly (after the palette pass)
        let k = features::tints::user_gauge_colors(self, !neon_xml || self.recipe.look.gauges != "neon");
        if k > 0 {
            self.say(format!("{k} bar colors set from your picks"));
        }
        self.say(format!("built in {:.1} s", t0.elapsed().as_secs_f32()));
        progress(1.0, "Done");
        Ok(())
    }

    /// Write the skin with a portable copy of the recipe and the player's
    /// images bundled in EQLForge_assets/.
    pub fn write(&self, dst: &Path) -> Result<usize> {
        let (portable, assets) = self.recipe.portable();
        self.fs.write(dst, &portable.to_json(), &assets)
    }
}

pub fn frames_xml(frames: &[(String, u32, u32, u32, u32, u32)], nl: &str) -> String {
    frames
        .iter()
        .map(|(tex, x, y, w, h, dur)| {
            format!(
                "\t\t<Frames>{nl}\t\t\t<Texture>{tex}</Texture>{nl}\t\t\t<Location>{nl}\t\t\t\t<X>{x}</X>{nl}\t\t\t\t<Y>{y}</Y>{nl}\t\t\t</Location>{nl}\t\t\t<Size>{nl}\t\t\t\t<CX>{w}</CX>{nl}\t\t\t\t<CY>{h}</CY>{nl}\t\t\t</Size>{nl}\t\t\t<Hotspot>{nl}\t\t\t\t<X>0</X>{nl}\t\t\t\t<Y>0</Y>{nl}\t\t\t</Hotspot>{nl}\t\t\t<Duration>{dur}</Duration>{nl}\t\t</Frames>"
            )
        })
        .collect::<Vec<_>>()
        .join(nl)
}

/// Build a skin into `<game>/uifiles/<name>` (or `out`).
pub fn build(game: &Path, recipe: &Recipe, out: Option<PathBuf>, progress: Progress) -> Result<BuildReport> {
    let problems = recipe.validate();
    if !problems.is_empty() {
        bail!(problems.join("\n"));
    }
    let stock = crate::install::find_skin(game, &recipe.base)?;
    let mut b = Builder::new(&stock, recipe.clone())?;
    b.run(progress)?;
    let dst = out.unwrap_or_else(|| crate::install::uifiles(game).join(&recipe.name));
    let files = b.write(&dst)?;
    let game_ui = crate::patches::fingerprint(&stock).ok();
    Ok(BuildReport { folder: dst, files, log: b.log, warnings: b.warnings, skipped: b.skipped, game_ui })
}

#[derive(Debug, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BuildReport {
    pub folder: PathBuf,
    pub files: usize,
    pub log: Vec<String>,
    pub warnings: Vec<String>,
    /// Options that couldn't be applied (see `Builder::skipped`).
    pub skipped: Vec<String>,
    /// Fingerprint of the game's UI files this was built from.
    pub game_ui: Option<String>,
}
