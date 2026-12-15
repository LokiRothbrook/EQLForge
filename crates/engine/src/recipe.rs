//! The recipe: everything a player chose, as a small JSON document.
//! `recipe + the player's own default_modern -> skin folder`.
//! Recipes are what players save, share and re-apply after game patches.

use crate::color::parse_hex;
use crate::color::{to_hex, Anchor, Remap, DESIGN_ACCENT, DESIGN_MAIN, MAGENTA, VIOLET};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const RECIPE_VERSION: u32 = 2;

/// The EQL Forge version this engine belongs to (written into shared and
/// built recipes as `madeWith`).
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

/// True when version `a` ("1.4.0") is newer than `b`.
pub fn version_newer(a: &str, b: &str) -> bool {
    let parts = |v: &str| -> Vec<u64> { v.trim().trim_start_matches(['v', 'V']).split(['.', '-']).take(3).map(|x| x.parse().unwrap_or(0)).collect() };
    parts(a) > parts(b)
}

/// Folder inside a built skin holding copies of the player's own images, so
/// the skin's recipe still works on another computer or a fresh install.
pub const ASSET_DIR: &str = "EQLForge_assets";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Recipe {
    pub version: u32,
    /// Skin folder name inside uifiles/ (letters and digits only).
    pub name: String,
    /// Stock skin we build from.
    pub base: String,
    /// Old (version 1) recipes: one style for everything. Read for
    /// migration only; `look` replaces it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,
    /// Which art each part of the interface uses.
    pub look: Look,
    pub palette: Palette,
    pub background: Background,
    pub frames: Frames,
    pub title_bars: TitleBars,
    pub gauges: Gauges,
    pub cursors: Cursors,
    pub target_ring: TargetRing,
    pub bags: Bags,
    pub compass: Compass,
    pub player_window: PlayerWindow,
    pub spellbook: Spellbook,
    pub spell_bar: SpellBar,
    pub group: Group,
    /// Designed HUD layouts (default*.ini) for 720p..4K.
    pub hud_layouts: bool,
    /// Experimental: a background of their own for groups of windows
    /// (see `features::window_looks::GROUPS`), keyed by group id.
    pub windows: BTreeMap<String, WindowLook>,
    /// Advanced mode: per-part overrides, keyed by part id (see `parts`).
    pub parts: BTreeMap<String, PartOverride>,
    /// The EQL Forge version that wrote this recipe into a built UI or a
    /// shared file. Saved UIs don't keep it (see `library::save`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub made_with: Option<String>,
}

impl Default for Recipe {
    fn default() -> Self {
        Recipe {
            version: RECIPE_VERSION,
            name: "MyForgedUI".into(),
            base: "default_modern".into(),
            style: None,
            look: Look::stock(),
            palette: Palette::default(),
            background: Background { material: "stock".into(), ..Background::default() },
            frames: Frames::default(),
            title_bars: TitleBars::default(),
            gauges: Gauges { liquid: false, ..Gauges::default() },
            cursors: Cursors { set: "stock".into(), ..Cursors::default() },
            target_ring: TargetRing { style: "stock".into() },
            bags: Bags { mode: "classic".into(), bank_mode: "classic".into(), ..Bags::default() },
            compass: Compass { mode: "stock".into(), ..Compass::default() },
            player_window: PlayerWindow {
                percent_labels: false,
                pet_hp_numbers: false,
                wide_pet_window: false,
                stats_layout: false,
                stats: default_stats(),
                weapon_slots: false,
                ..PlayerWindow::default()
            },
            spellbook: Spellbook { style: "stock".into(), ..Spellbook::default() },
            spell_bar: SpellBar::default(),
            group: Group::default(),
            hud_layouts: false,
            windows: BTreeMap::new(),
            parts: BTreeMap::new(),
            made_with: None,
        }
    }
}

/// Art choice per part of the interface: "stock" (the game's own),
/// "tinted" (the game's own shifted toward your colors) or "neon".
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Look {
    /// Window borders (frames): stock | line (clean border in your color) | neon (glow)
    pub frames: String,
    /// Title bars: stock | tinted (the game's own, in your title color) |
    /// metal (Heraldry metal rims, scrollwork and a gem) | neon
    pub titles: String,
    /// Buttons, close/minimize, checkboxes, page arrows: stock | neon
    pub buttons: String,
    /// Scrollbars: stock | neon
    pub scrollbars: String,
    /// Toolbar, menu bar, difficulty selector, slider bars: stock | neon
    pub icons: String,
    /// Item slots, spell gems, hotbuttons: stock | neon
    pub slots: String,
    /// Health / mana / other bar art: stock | neon (segmented)
    pub gauges: String,
    /// All other window art: stock | tinted | neon
    pub chrome: String,
    /// Text colors (selected tabs, hover, ticked boxes): stock | neon
    pub text: String,
    /// How strongly "tinted" parts take your colors (0..1).
    pub tint_strength: f32,
}

impl Default for Look {
    fn default() -> Self {
        Look::stock()
    }
}

impl Look {
    fn all(v: &str) -> Look {
        Look {
            frames: v.into(),
            titles: v.into(),
            buttons: v.into(),
            scrollbars: v.into(),
            icons: v.into(),
            slots: v.into(),
            gauges: v.into(),
            chrome: v.into(),
            text: v.into(),
            tint_strength: 0.5,
        }
    }

    /// The game's own interface.
    pub fn stock() -> Look {
        Look::all("stock")
    }

    /// Every part in NeonNorrath art.
    pub fn neon() -> Look {
        Look::all("neon")
    }

    pub fn is_stock(&self) -> bool {
        [&self.frames, &self.titles, &self.buttons, &self.scrollbars, &self.icons, &self.slots, &self.gauges, &self.chrome, &self.text]
            .iter()
            .all(|v| v.as_str() == "stock")
    }

    pub fn any_neon(&self) -> bool {
        [&self.frames, &self.titles, &self.buttons, &self.scrollbars, &self.icons, &self.slots, &self.gauges, &self.chrome, &self.text]
            .iter()
            .any(|v| v.as_str() != "stock")
    }
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Style {
    /// The game's own look: no repainting (features like bags still apply).
    Stock,
    /// NeonNorrath: glowing frames, glass buttons, nebula backgrounds.
    Neon,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Palette {
    /// Preset id this palette came from ("custom" once edited).
    pub preset: String,
    pub main: String,
    pub accent: String,
    /// Light window backgrounds for greyscale palettes (White).
    pub light_background: bool,
}

impl Default for Palette {
    fn default() -> Self {
        Palette { preset: "neon-purple".into(), main: to_hex(DESIGN_MAIN), accent: to_hex(DESIGN_ACCENT), light_background: false }
    }
}

impl Palette {
    pub fn remap(&self) -> Remap {
        let main = parse_hex(&self.main).unwrap_or(DESIGN_MAIN);
        let accent = parse_hex(&self.accent).unwrap_or(DESIGN_ACCENT);
        let mut r = Remap::from_colors(main, accent, None);
        if self.light_background && r.greyscale() {
            r.light_bg = Some((112.0, 0.8));
        }
        // presets carry exact anchors (picked colors lose a little precision)
        if let Some(p) = palette_presets().into_iter().find(|p| p.id == self.preset) {
            if p.main == self.main && p.accent == self.accent {
                r.main = p.main_anchor;
                r.accent = p.accent_anchor;
            }
        }
        r
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Background {
    /// "stock" (the game's rock), "plain" (flat, tinted to your colors),
    /// "nebula" (generated, see `preset`) or "custom" (your image).
    pub material: String,
    /// Nebula look: original, void, dense, starfield, lanes, haze.
    pub preset: String,
    /// Fantasy texture (material "fantasy"): leather, marble, plate, stone,
    /// bark, wood, damask, hide, starchart, fur.
    pub texture: String,
    /// Where the fantasy texture's colors come from: "" = the texture's
    /// default (natural ones "natural", the rest "follow"), "natural",
    /// "follow" (your colors, with the texture's rules) or a Fantasy color
    /// set ("fantasy-druid"). `colors` overrides all of it.
    pub color_mode: String,
    /// Your own fantasy texture colors; None = from `color_mode`.
    pub colors: Option<TextureColors>,
    /// How strongly the texture's detail shows (veins, lines, moss...);
    /// None = the texture's default.
    pub detail_amount: Option<f32>,
    /// Custom image path (imported into the app's library).
    pub image: Option<String>,
    /// 0.5 .. 1.5 brightness multiplier.
    pub brightness: f32,
    pub seed: u64,
}

impl Default for Background {
    fn default() -> Self {
        Background {
            material: "nebula".into(),
            preset: "original".into(),
            texture: "leather".into(),
            color_mode: String::new(),
            colors: None,
            detail_amount: None,
            image: None,
            brightness: 1.0,
            seed: 1234,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct TextureColors {
    pub base: String,
    pub dark: String,
    pub detail: String,
    pub detail2: String,
}

impl Default for TextureColors {
    fn default() -> Self {
        TextureColors { base: "#48281c".into(), dark: "#1a0d09".into(), detail: "#6e422c".into(), detail2: "#96361e".into() }
    }
}

impl Recipe {
    /// The colors the fantasy texture is painted with.
    /// The trim metal in use, by name: your pick, else your Fantasy class's
    /// metal, else gold. "follow", "follow-accent" and "#rrggbb" are metals
    /// made from a color.
    pub fn trim_metal(&self) -> String {
        use crate::paint::heraldry as H;
        let m = &self.frames.metal;
        if H::METALS.iter().any(|x| x.0 == m) || m == "follow" || m == "follow-accent" || (m.starts_with('#') && parse_hex(m).is_some()) {
            return m.clone();
        }
        self.palette.preset.strip_prefix("fantasy-").and_then(H::class_metal).unwrap_or("gold").to_string()
    }

    /// The tones of a metal choice (see `trim_metal`) with this recipe's colors.
    pub fn metal_tones(&self, choice: &str) -> crate::paint::heraldry::Metal {
        use crate::paint::heraldry as H;
        let main = parse_hex(&self.palette.main).unwrap_or(DESIGN_MAIN);
        let accent = parse_hex(&self.palette.accent).unwrap_or(DESIGN_ACCENT);
        match choice {
            "follow" => H::metal_from(main),
            "follow-accent" => H::metal_from(accent),
            c if c.starts_with('#') => H::metal_from(parse_hex(c).unwrap_or(main)),
            c => H::metal(c),
        }
    }

    /// Where the texture's colors come from, with "" resolved.
    pub fn texture_color_mode(&self) -> String {
        use crate::paint::fantasy as Fz;
        let tex = Fz::texture(&self.background.texture).unwrap_or(&Fz::TEXTURES[0]);
        let m = &self.background.color_mode;
        let set_ok = m.starts_with("fantasy-") && fantasy_presets().iter().any(|p| &p.id == m);
        if m == "natural" || m == "follow" || set_ok {
            m.clone()
        } else if tex.natural {
            "natural".into()
        } else {
            "follow".into()
        }
    }

    /// The Fantasy attack cursor's weapon: the chosen one, else the class
    /// preset's, else a sword.
    pub fn cursor_weapon(&self) -> String {
        use crate::features::cursors as C;
        if C::WEAPONS.iter().any(|w| w.0 == self.cursors.weapon) {
            return self.cursors.weapon.clone();
        }
        self.palette.preset.strip_prefix("fantasy-").and_then(C::class_weapon).unwrap_or("sword").to_string()
    }

    /// The grimoire sigil: the chosen one, else the class preset's, else a star.
    pub fn spellbook_sigil(&self) -> String {
        use crate::paint::sigils as S;
        if S::SIGILS.iter().any(|m| m.0 == self.spellbook.sigil) {
            return self.spellbook.sigil.clone();
        }
        self.palette.preset.strip_prefix("fantasy-").and_then(S::class_sigil).unwrap_or("star").to_string()
    }

    pub fn texture_colors(&self) -> crate::paint::fantasy::TexColors {
        use crate::paint::fantasy as Fz;
        let tex = Fz::texture(&self.background.texture).unwrap_or(&Fz::TEXTURES[0]);
        let main = parse_hex(&self.palette.main).unwrap_or(DESIGN_MAIN);
        let accent = parse_hex(&self.palette.accent).unwrap_or(DESIGN_ACCENT);
        let mode = self.texture_color_mode();
        let mut c = match mode.as_str() {
            "natural" => Fz::natural_colors(tex),
            "follow" => Fz::colors_from_palette(tex, main, accent),
            set => {
                let p = fantasy_presets().into_iter().find(|p| p.id == set).expect("checked in texture_color_mode");
                Fz::colors_from_palette(tex, parse_hex(&p.main).unwrap_or(main), parse_hex(&p.accent).unwrap_or(accent))
            }
        };
        if let Some(o) = &self.background.colors {
            c.base = parse_hex(&o.base).unwrap_or(c.base);
            c.dark = parse_hex(&o.dark).unwrap_or(c.dark);
            c.detail = parse_hex(&o.detail).unwrap_or(c.detail);
            c.detail2 = parse_hex(&o.detail2).unwrap_or(c.detail2);
        }
        if let Some(a) = self.background.detail_amount {
            c.detail_amount = a.clamp(0.0, 2.0);
        }
        c
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Frames {
    /// Override border color (hex); None = palette.
    pub border_color: Option<String>,
    /// Slow pulse on window borders.
    pub pulse: bool,
    /// Trim metal for metal title bars ("" = match the Fantasy class, else gold).
    pub metal: String,
    /// Ornate borders: the decoration in the channel ("" = the class's own).
    pub ornate_deco: String,
    /// Ornate borders: the corner ornament ("" = the class's own).
    pub ornate_corner: String,
}

impl Default for Frames {
    fn default() -> Self {
        Frames { border_color: None, pulse: true, metal: String::new(), ornate_deco: String::new(), ornate_corner: String::new() }
    }
}

/// "Game's own, custom color" title bars.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct TitleBars {
    /// The bar color (hex); None = match the borders (border color, else main).
    pub color: Option<String>,
    /// How bright the bar is, 0.1..1 (1 = exactly the picked color).
    pub brightness: f32,
    /// Close, minimize and help buttons (and the game's scroll arrows), hex;
    /// None = the accent, lightened when it is too close to the bar color.
    pub button_color: Option<String>,
}

impl Default for TitleBars {
    fn default() -> Self {
        TitleBars { color: None, brightness: 0.4, button_color: None }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Gauges {
    /// Liquid fill with sloshing surface and rising bubbles.
    pub liquid: bool,
    pub hp: String,
    pub mana: String,
    pub endurance: String,
    /// Casting, experience and AA bars; None = the color they'd have anyway
    /// (the game's own, or the palette's with segmented bars).
    pub casting: Option<String>,
    pub exp: Option<String>,
    pub aa: Option<String>,
    /// The target window's bars.
    pub target: TargetBars,
    /// The group window's bars.
    pub group: GroupBars,
}

impl Default for Gauges {
    fn default() -> Self {
        Gauges {
            liquid: true,
            hp: "#c82828".into(),
            mana: "#1c76ec".into(),
            endurance: "#e48a16".into(),
            casting: None,
            exp: None,
            aa: None,
            target: TargetBars::default(),
            group: GroupBars::default(),
        }
    }
}

/// The target window's health, mana, endurance, target of target and casting bars.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct TargetBars {
    /// "player": the same colors as the player window; "custom": the ones below.
    pub colors: String,
    /// Custom colors; None = the one it would have with "player".
    pub hp: Option<String>,
    pub mana: Option<String>,
    pub endurance: Option<String>,
    pub tot: Option<String>,
    pub casting: Option<String>,
}

impl Default for TargetBars {
    fn default() -> Self {
        TargetBars { colors: "player".into(), hp: None, mana: None, endurance: None, tot: None, casting: None }
    }
}

impl TargetBars {
    pub fn custom(&self) -> bool {
        self.colors == "custom"
    }
}

/// The group window's health, mana, endurance and pet health bars.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct GroupBars {
    /// "player": the same colors as the player window; "custom": the ones below.
    pub colors: String,
    /// Custom colors; None = the one it would have with "player".
    pub hp: Option<String>,
    pub mana: Option<String>,
    pub endurance: Option<String>,
    pub pet: Option<String>,
}

impl Default for GroupBars {
    fn default() -> Self {
        GroupBars { colors: "player".into(), hp: None, mana: None, endurance: None, pet: None }
    }
}

impl GroupBars {
    pub fn custom(&self) -> bool {
        self.colors == "custom"
    }
}

/// The spell gem bar. Written into every spell bar layout, locked to its size.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct SpellBar {
    /// "stock" (the game's layouts), "arch", "vine", "bones", "femurs", "holy",
    /// "lightning", "elemental", "galaxy",
    /// "cluster", "gems"
    /// (spaced gems) or "names" (gems with name plates).
    pub shape: String,
    /// "large" (40 px gems) or "small" (30 px).
    pub size: String,
    /// The gems: "stock", "jewel" (square-cut gems in claw settings) or "socket" (round sockets).
    pub gems: String,
    /// Gem colors: "rainbow" (a color per slot) or "accent".
    pub colors: String,
    /// Arch: the spellbook beside the lower "left" or "right" gem.
    pub book: String,
    /// Vine, bones, femurs, holy, lightning, elemental, galaxy and spaced gems: "vertical" (a column) or "horizontal" (a row).
    pub orientation: String,
    /// Gems with names: 1 or 2 columns.
    pub columns: u32,
    /// Bones and femurs: "skulls", "flames", "flaming" (flaming skulls) or
    /// "wisps" (soul wisps). Holy:
    /// "crosses" or "stars". Empty: the shape's first.
    pub decor: String,
}

impl Default for SpellBar {
    fn default() -> Self {
        SpellBar {
            shape: "stock".into(),
            size: "large".into(),
            gems: "stock".into(),
            colors: "rainbow".into(),
            book: "left".into(),
            orientation: "vertical".into(),
            columns: 1,
            decor: String::new(),
        }
    }
}

/// The group window.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Group {
    /// 0 = the game's (the window grows as members join); anything else =
    /// all 7 member rows always shown (older recipes saved 5 or 6).
    pub slots: u32,
    /// With all rows shown: F1 beside you, F2..F8 beside the members (the
    /// keys that target them).
    pub f_keys: bool,
    /// A row for yourself on top (health, mana, endurance).
    pub you: bool,
    /// With all rows shown: a panel beside the rows with your stats,
    /// equipment and bags, like the inventory window.
    pub side_panel: bool,
    /// The window's sections left to right: "group" (the member rows),
    /// "stats" and "items" (equipment and bags).
    pub order: Vec<String>,
    /// The panel shows stats.
    pub you_stats: bool,
    /// "all": every stat, in sections like the inventory window; "picked":
    /// the ones in `stats`.
    pub stats_mode: String,
    /// With all rows shown: "stock" or "medallion" (a metal medallion
    /// beside each row).
    pub style: String,
    /// The panel's own stat picks; None = the player window's.
    pub stats: Option<Vec<String>>,
    /// With every stat: the sections shown (Vitals, Combat, Regen,
    /// Progress, Stats, Resists, Mods); None = all of them.
    pub sections: Option<Vec<String>>,
    /// The panel shows your equipment slots.
    pub equipment: bool,
    /// The equipment slots shown (0-22); None = all of them.
    pub equip_slots: Option<Vec<u32>>,
    /// The panel shows your bag slots.
    pub bags: bool,
    /// The bag slots shown (23-34); None = all of them.
    pub bag_slots: Option<Vec<u32>>,
    /// The panel's slot size in px.
    pub slot_size: u32,
}

impl Default for Group {
    fn default() -> Self {
        Group {
            slots: 0,
            f_keys: false,
            you: false,
            side_panel: false,
            order: vec!["group".into(), "stats".into(), "items".into()],
            you_stats: true,
            stats_mode: "all".into(),
            style: "stock".into(),
            stats: None,
            sections: None,
            equipment: true,
            equip_slots: None,
            bags: true,
            bag_slots: None,
            slot_size: 26,
        }
    }
}

impl Group {
    pub fn changed(&self) -> bool {
        self.slots > 0 || self.you
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Cursors {
    /// "stock", "neon" or "fantasy" (raised metal). Old "custom" recipes load as "neon".
    pub set: String,
    /// Fantasy attack cursor weapon (see `cursors::WEAPONS`); "" = the class's.
    pub weapon: String,
    /// Neon colors: None/"" = the set's own, "main" / "accent" = the UI's colors, or "#rrggbb".
    pub fill: Option<String>,
    pub border: Option<String>,
    pub glow: Option<String>,
    /// Glow around Neon cursors.
    pub glow_on: bool,
    /// Fantasy metal: "" = the title bars' metal, else a `trim_metal` choice.
    pub metal: String,
    /// Fantasy gem: "" = accent, "main", or "#rrggbb".
    pub gem: String,
}

impl Default for Cursors {
    fn default() -> Self {
        Cursors { set: "neon".into(), weapon: String::new(), fill: None, border: None, glow: None, glow_on: true, metal: String::new(), gem: String::new() }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct TargetRing {
    /// "stock", "plasma" (Neon) or a ring id from the ring library.
    pub style: String,
}

impl Default for TargetRing {
    fn default() -> Self {
        TargetRing { style: "plasma".into() }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Bags {
    /// The inventory window: "views" (the game's default layout made wider, plus Bags and Bank
    /// tabs), "legacy" (the game's own window exactly as it is, plus the same tabs) or
    /// "classic" (the game's own window).
    pub mode: String,
    /// The bank windows: "views" (every bank bag on one screen) or "classic" (the game's own).
    /// Empty in older recipes: follows `mode`.
    #[serde(default)]
    pub bank_mode: String,
    /// Slots per inventory bag (10 pack slots + 2 perk slots).
    pub inventory: Vec<u8>,
    /// Slots per bank bag.
    pub bank: Vec<u8>,
    /// Colors per inventory bag (hex); empty = defaults.
    pub colors: Vec<String>,
    /// Colors per bank bag (hex, one per bank slot); empty = the inventory defaults in order.
    pub bank_colors: Vec<String>,
    /// Bank preview tab in the inventory window.
    pub bank_preview: bool,
    /// How item slots show their bag's color: "fill" (tinted inside, colored
    /// border), "border" (colored border, plain dark inside) or "plain" (no
    /// colors: the game's own boxes and frames).
    pub slot_style: String,
}

impl Bags {
    /// The inventory gets EQL Forge's Bags (and Bank) tabs.
    pub fn inventory_tabs(&self) -> bool {
        self.mode == "views" || self.mode == "legacy"
    }

    /// The bank windows show every bank bag on one screen.
    pub fn bank_views(&self) -> bool {
        match self.bank_mode.as_str() {
            "views" => true,
            "classic" => false,
            _ => self.inventory_tabs(),
        }
    }
}

impl Default for Bags {
    fn default() -> Self {
        Bags {
            mode: "views".into(),
            bank_mode: "views".into(),
            inventory: [vec![10; 10], vec![0; 2]].concat(),
            bank: vec![10; crate::features::bags::BANK_SLOTS],
            colors: vec![],
            bank_colors: vec![],
            bank_preview: false,
            slot_style: "fill".into(),
        }
    }
}

pub const MAX_BAG_SLOTS: u8 = 50;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Compass {
    /// "stock", "info" (strip + toggleable rows) or "clock" (big digital clock).
    pub mode: String,
    pub show_location: bool,
    pub show_zone: bool,
    pub show_norrath_time: bool,
    pub show_local_time: bool,
}

impl Default for Compass {
    fn default() -> Self {
        Compass { mode: "info".into(), show_location: false, show_zone: false, show_norrath_time: false, show_local_time: true }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct PlayerWindow {
    pub percent_labels: bool,
    pub pet_hp_numbers: bool,
    pub wide_pet_window: bool,
    /// EQL Forge's own right-click layouts for the player window: every slot
    /// is replaced (the game's own ones are gone), the first being the design
    /// below. All resizable.
    pub stats_layout: bool,
    /// EQL Forge target window layouts; None = follow `stats_layout` (older recipes).
    pub target_layout: Option<bool>,
    /// EQL Forge pet window layouts; None = follow `stats_layout` (older recipes).
    pub pet_layout: Option<bool>,
    /// '%' after the target (and target of target) window's numbers; None = follow `percent_labels`.
    pub target_percent: Option<bool>,
    /// '%' after the pet window's numbers; None = follow `percent_labels`.
    pub pet_percent: Option<bool>,
    /// '%' after the group window's numbers; None = follow `percent_labels`.
    pub group_percent: Option<bool>,
    /// Rows shown in the stats panel, in order (see `STAT_ROWS`).
    pub stats: Vec<String>,
    /// The stats panel also holds item slots (`slots`).
    pub weapon_slots: bool,
    /// Which slots, in order: equipment slot numbers 0-22 (13 primary, 14
    /// secondary, 11 range...) and 23-34 for the 12 bags.
    pub slots: Vec<u32>,
    /// Slot size in pixels (20..48).
    pub slot_size: u32,
    /// "left", "center" or "right" in the panel.
    pub slot_align: String,
    /// The slots sit above the stats in the panel instead of below them.
    pub slots_above: bool,
    /// Where the stats panel sits: "right", "left" (beside the bars),
    /// "below", "above" (a large panel) or "none".
    pub stats_panel: String,
    /// Player window buffs: "top", "bottom" or "off".
    pub buffs: String,
    /// Target window buffs: "top", "bottom" or "off".
    pub target_buffs: String,
    /// Target window border in the target's con color.
    pub target_con_border: bool,
    /// Target buff icon size in px; 0 = the game's (23). The buff area grows to fit.
    pub target_buff_size: u32,
    /// Player window buff icon size in px; 0 = the game's (23).
    pub player_buff_size: u32,
    /// Con border like the game's "Large Target Con Indicator" layouts (3 px) instead of the
    /// regular 1 px line.
    pub large_con_border: bool,
    /// Auto-attack border like the game's "Large Attack Indicator" layouts.
    pub large_attack_border: bool,
    /// Old recipes picked a thickness in px; anything above 3 now means large.
    #[serde(skip_serializing)]
    pub con_border_size: u32,
    #[serde(skip_serializing)]
    pub attack_border_size: u32,
    /// A red "Attack On" label next to the class name while auto attack is on
    /// (the window's height is locked on layouts that have it).
    pub attack_label: bool,
    /// How that sign looks: "text" ("Attack On"), "swords" (crossed red swords with gold
    /// hilts, about the size of the mail icon) or "swords_red" (all red).
    pub attack_style: String,
    /// Pet window buffs: "top", "bottom" or "off".
    pub pet_buffs: String,
    /// Pet buff icon size in px; 0 = the game's (23).
    pub pet_buff_size: u32,
    /// The buff window's first layout: "stock" (the game's), "right" or
    /// "left" (our compact list, icons on that side) or "strip" (our icon
    /// strip). With one of ours, the others are in its right-click menu.
    pub buff_layout: String,
    /// The song window's, the same way.
    pub song_layout: String,
    /// The buff window's own design (replaces `buff_layout`, which older
    /// recipes still read through `buff_win`).
    pub buff_window: BuffWin,
    /// The song window's.
    pub song_window: BuffWin,
    /// The first player window layout is health and mana orbs (the rest stay
    /// variations of the bars design).
    pub orb: bool,
    /// Hide the thin pet health bar in the player window.
    pub hide_pet_bar: bool,
    /// The player window's pet health bar color (hex); None = the game's.
    pub pet_bar_color: Option<String>,
}

/// How the buff or song window looks.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct BuffWin {
    /// "stock" (the game's layout), "names" (icons with spell names) or
    /// "icons" (icons only).
    pub style: String,
    /// With names: the icons on the "right" or "left" of the names.
    pub icon_side: String,
    /// "down" (fills a column, then the next) or "across" (fills a row,
    /// then the next).
    pub direction: String,
    /// Columns (down) or rows (across).
    pub lines: u32,
    /// Slots the window has room for; 0 = all of them (30 buffs, 15 songs).
    pub shown: u32,
    /// Icon size in px; 0 = 20 with names, 30 without.
    pub icon: u32,
    /// Gap between icons in px.
    pub gap: u32,
    /// Width of the names in px.
    pub name_width: u32,
    /// The corner the first slot is in: "top-left", "top-right",
    /// "bottom-left" or "bottom-right" (with names, only top or bottom
    /// counts: the names' side picks left or right).
    pub start: String,
    /// The countdown on each icon: "" (the game's), "accent" (the palette's
    /// accent) or a hex color.
    pub timer: String,
    /// Countdown font, 1-4; 0 = the game's (2).
    pub timer_font: u32,
    /// "show", or "locked" (hidden while the window is locked, as in the
    /// game's legacy buff layouts).
    pub titlebar: String,
    /// Draw a window frame. Off: an invisible frame that still resizes.
    pub frame: bool,
}

impl Default for BuffWin {
    fn default() -> Self {
        BuffWin {
            style: "stock".into(),
            icon_side: "right".into(),
            direction: "down".into(),
            lines: 1,
            shown: 0,
            icon: 0,
            gap: 1,
            name_width: 124,
            start: "top-left".into(),
            timer: String::new(),
            timer_font: 0,
            titlebar: "show".into(),
            frame: false,
        }
    }
}

impl BuffWin {
    /// Icon size in px.
    pub fn icon_px(&self) -> u32 {
        match self.icon {
            0 if self.style == "names" => 20,
            0 => 30,
            n => n.clamp(12, 64),
        }
    }
}

impl PlayerWindow {
    /// The buff (0) or song (1) window's design; recipes from before
    /// `buff_window` had one of three fixed layouts.
    pub fn buff_win(&self, song: bool) -> BuffWin {
        let (w, old) = if song { (&self.song_window, &self.song_layout) } else { (&self.buff_window, &self.buff_layout) };
        if w.style != "stock" {
            return w.clone();
        }
        // the game's own layouts stay as they are; only a frame can be added
        let own = BuffWin { frame: w.frame, ..BuffWin::default() };
        if own != BuffWin::default() {
            return own;
        }
        match old.as_str() {
            "right" | "left" => BuffWin { style: "names".into(), icon_side: old.clone(), lines: 1, icon: 18, ..BuffWin::default() },
            "strip" => BuffWin { style: "icons".into(), direction: "across".into(), lines: 2, ..BuffWin::default() },
            _ => own,
        }
    }

    pub fn forge_target(&self) -> bool {
        self.target_layout.unwrap_or(self.stats_layout)
    }
    pub fn forge_pet(&self) -> bool {
        self.pet_layout.unwrap_or(self.stats_layout)
    }
    pub fn pct_target(&self) -> bool {
        self.target_percent.unwrap_or(self.percent_labels)
    }
    pub fn pct_pet(&self) -> bool {
        self.pet_percent.unwrap_or(self.percent_labels)
    }
    pub fn pct_group(&self) -> bool {
        self.group_percent.unwrap_or(self.percent_labels)
    }
    pub fn any_percent(&self) -> bool {
        self.percent_labels || self.pct_target() || self.pct_pet() || self.pct_group()
    }
    /// The player window design with impossible combinations fixed: a panel
    /// below needs the buffs on top (or off), a panel above needs them below.
    pub fn design(&self) -> (String, String) {
        let panel = match self.stats_panel.as_str() {
            p @ ("right" | "left" | "below" | "above" | "none") => p,
            _ => "right",
        };
        let buffs = match self.buffs.as_str() {
            b @ ("top" | "bottom" | "off") => b,
            _ => "top",
        };
        let buffs = match (panel, buffs) {
            ("below", "bottom") => "top",
            ("above", "top") => "bottom",
            (_, b) => b,
        };
        (panel.to_string(), buffs.to_string())
    }
}

/// Stats panel rows: id, caption, EQType(s).
pub const STAT_ROWS: [(&str, &str, &[u32]); 36] = [
    ("ac", "AC", &[22]),
    ("atk", "ATK", &[23]),
    ("haste", "Haste", &[211]),
    ("hpRegen", "HP Reg", &[212]),
    ("manaRegen", "MP Reg", &[213]),
    ("endRegen", "EN Reg", &[214]),
    ("weight", "Wt", &[24, 25]),
    ("avoidance", "Avoid", &[403]),
    ("accuracy", "Accur", &[402]),
    ("luck", "Luck", &[416]),
    ("hp", "HP", &[17, 18]),
    ("mana", "MP", &[124, 125]),
    ("endurance", "EN", &[126, 127]),
    ("speed", "Speed", &[401]),
    ("exp", "Exp", &[26]),
    ("aaExp", "AA Exp", &[27]),
    // EQType 71: unspent AA points (found with an in-game probe; drops live as points are spent)
    ("aaUnspent", "AA Pts", &[71]),
    ("str", "STR", &[238]),
    ("sta", "STA", &[239]),
    ("agi", "AGI", &[241]),
    ("dex", "DEX", &[240]),
    ("wis", "WIS", &[242]),
    ("int", "INT", &[243]),
    ("cha", "CHA", &[244]),
    ("magic", "Magic", &[249]),
    ("fire", "Fire", &[247]),
    ("cold", "Cold", &[248]),
    ("disease", "Disease", &[246]),
    ("poison", "Poison", &[245]),
    ("corruption", "Corrupt", &[250]),
    ("heal", "Heal", &[225]),
    ("spellDamage", "Sp Dmg", &[226]),
    ("spellShield", "Sp Shld", &[215]),
    ("shielding", "Shield", &[217]),
    ("damageShield", "Dmg Shd", &[218]),
    ("strikethrough", "Strike", &[224]),
];

pub fn default_stats() -> Vec<String> {
    ["ac", "atk", "haste", "hpRegen", "manaRegen", "weight"].iter().map(|s| s.to_string()).collect()
}

impl Default for PlayerWindow {
    fn default() -> Self {
        PlayerWindow {
            target_layout: None,
            pet_layout: None,
            target_percent: None,
            pet_percent: None,
            group_percent: None,
            hide_pet_bar: false,
            pet_bar_color: None,
            percent_labels: true,
            pet_hp_numbers: true,
            wide_pet_window: true,
            stats_layout: true,
            stats: default_stats(),
            weapon_slots: true,
            slots: vec![13, 14, 11],
            slot_size: 28,
            slot_align: "left".into(),
            slots_above: false,
            stats_panel: "right".into(),
            buffs: "top".into(),
            target_buffs: "top".into(),
            target_con_border: true,
            target_buff_size: 0,
            player_buff_size: 0,
            large_con_border: false,
            large_attack_border: false,
            con_border_size: 3,
            attack_border_size: 3,
            attack_label: false,
            attack_style: "text".into(),
            pet_buffs: "top".into(),
            pet_buff_size: 0,
            buff_layout: "stock".into(),
            song_layout: "stock".into(),
            buff_window: BuffWin::default(),
            song_window: BuffWin::default(),
            orb: false,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Spellbook {
    /// "stock", "galaxy", "grimoire" or "og" (the game's classic painted book).
    pub style: String,
    /// Grimoire page sigil (see `paint::sigils::SIGILS`); "" = the class's.
    pub sigil: String,
}

impl Default for Spellbook {
    fn default() -> Self {
        Spellbook { style: "galaxy".into(), sigil: String::new() }
    }
}

/// One window group's own background.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct WindowLook {
    /// "nebula", "fantasy" or "plain".
    pub material: String,
    /// Nebula look (see `paint::neon::nebula_presets`).
    pub preset: String,
    /// Fantasy texture id.
    pub texture: String,
    pub main: String,
    pub accent: String,
    pub brightness: f32,
    pub seed: u64,
}

impl Default for WindowLook {
    fn default() -> Self {
        WindowLook {
            material: "nebula".into(),
            preset: "original".into(),
            texture: "leather".into(),
            main: "#22c55e".into(),
            accent: "#a3e635".into(),
            brightness: 1.0,
            seed: 1234,
        }
    }
}

/// Advanced mode override for one part (see `parts::PARTS`).
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct PartOverride {
    pub main: Option<String>,
    pub accent: Option<String>,
}

// ------------------------------------------------------------- presets ---

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PalettePreset {
    pub id: String,
    pub name: String,
    pub group: String,
    pub main: String,
    pub accent: String,
    pub light_background: bool,
    #[serde(skip, default = "Anchor::violet")]
    pub main_anchor: Anchor,
    #[serde(skip, default = "Anchor::magenta")]
    pub accent_anchor: Anchor,
}

impl PalettePreset {
    /// A player's own preset (colors as picked).
    pub fn custom(id: &str, name: &str, main: &str, accent: &str, light: bool) -> PalettePreset {
        PalettePreset {
            id: id.into(),
            name: name.into(),
            group: "Mine".into(),
            main: main.into(),
            accent: accent.into(),
            light_background: light,
            main_anchor: Anchor::violet(),
            accent_anchor: Anchor::magenta(),
        }
    }
}

fn preset(id: &str, name: &str, group: &str, m: (f32, f32, f32), a: (f32, f32, f32), light: bool) -> PalettePreset {
    let ma = Anchor { hue: m.0, sat: m.1, val: m.2 };
    let aa = Anchor { hue: a.0, sat: a.1, val: a.2 };
    PalettePreset {
        id: id.into(),
        name: name.into(),
        group: group.into(),
        main: to_hex(ma.apply_to(DESIGN_MAIN, VIOLET)),
        accent: to_hex(aa.apply_to(DESIGN_ACCENT, MAGENTA)),
        light_background: light,
        main_anchor: ma,
        accent_anchor: aa,
    }
}

/// The colors of the game's own default_modern: slate blue-gray steel
/// (the light edge of its borders and slots) with gold highlights.
pub const GAME_MAIN: Rgb8 = (135, 135, 166);
pub const GAME_ACCENT: Rgb8 = (227, 195, 24);

/// The game's own colors as a preset (what the Default starting look uses).
pub fn game_preset() -> PalettePreset {
    let mut p = PalettePreset::custom("default", "Default", &to_hex(GAME_MAIN), &to_hex(GAME_ACCENT), false);
    p.group = "Game".into();
    p.main_anchor = Anchor::from_pick(GAME_MAIN, DESIGN_MAIN, VIOLET);
    p.accent_anchor = Anchor::from_pick(GAME_ACCENT, DESIGN_ACCENT, MAGENTA);
    p
}

/// Built-in palettes. Neon ones are exactly NeonNorrath's eight themes.
pub fn palette_presets() -> Vec<PalettePreset> {
    std::iter::once(game_preset())
        .chain(vec![
            preset("neon-purple", "Neon Purple", "Neon", (270.0, 1.0, 1.0), (310.0, 1.0, 1.0), false),
            preset("neon-cyan", "Neon Cyan", "Neon", (186.0, 1.0, 1.0), (214.0, 1.0, 1.0), false),
            preset("neon-toxic", "Neon Toxic", "Neon", (112.0, 1.0, 1.0), (66.0, 1.0, 1.0), false),
            preset("neon-crimson", "Neon Crimson", "Neon", (356.0, 1.05, 0.95), (26.0, 1.0, 1.0), false),
            preset("neon-gold", "Neon Gold", "Neon", (40.0, 1.0, 1.0), (46.0, 0.35, 1.0), false),
            preset("neon-frost", "Neon Frost", "Neon", (200.0, 0.9, 1.0), (190.0, 0.25, 1.0), false),
            preset("neon-black", "Neon Black", "Neon", (0.0, 0.0, 0.62), (0.0, 0.0, 1.0), false),
            preset("neon-white", "Neon White", "Neon", (0.0, 0.0, 1.0), (0.0, 0.0, 0.85), true),
            preset("classic-leather", "Leather", "Classic", (28.0, 0.62, 0.62), (40.0, 0.62, 0.9), false),
            preset("classic-stone", "Stone", "Classic", (215.0, 0.12, 0.62), (42.0, 0.42, 0.85), false),
            preset("classic-iron", "Iron", "Classic", (210.0, 0.1, 0.72), (200.0, 0.22, 0.95), false),
            preset("classic-forest", "Forest", "Classic", (128.0, 0.58, 0.62), (72.0, 0.62, 0.88), false),
            preset("classic-deepsea", "Deep Sea", "Classic", (205.0, 0.78, 0.72), (178.0, 0.62, 0.92), false),
            preset("classic-ember", "Ember", "Classic", (16.0, 0.9, 0.82), (40.0, 0.82, 1.0), false),
            preset("classic-velvet", "Royal Velvet", "Classic", (284.0, 0.82, 0.6), (45.0, 0.72, 0.95), false),
            preset("classic-bone", "Bone", "Classic", (40.0, 0.2, 0.86), (28.0, 0.32, 0.95), false),
        ])
        .chain(fantasy_presets())
        .collect()
}

/// One color set per Heraldry / Mythos class: the main color is the class
/// material lifted, the accent its gem or vein color.
pub fn fantasy_presets() -> Vec<PalettePreset> {
    let list: [(&str, &str, Rgb8, Rgb8, &str); 16] = [
        ("warrior", "Warrior", (144, 80, 56), (220, 36, 36), "leather"),
        ("cleric", "Cleric", (120, 130, 166), (214, 176, 92), "marble"),
        ("paladin", "Paladin", (150, 164, 192), (70, 150, 255), "plate"),
        ("ranger", "Ranger", (120, 130, 77), (110, 210, 70), "leather"),
        ("shadowknight", "Shadow Knight", (90, 78, 90), (220, 24, 30), "stone"),
        ("druid", "Druid", (140, 106, 72), (90, 150, 60), "bark"),
        ("monk", "Monk", (170, 52, 40), (255, 184, 40), "wood"),
        ("bard", "Bard", (160, 40, 74), (255, 90, 150), "damask"),
        ("rogue", "Rogue", (96, 96, 108), (150, 170, 200), "leather"),
        ("shaman", "Shaman", (172, 124, 80), (40, 150, 150), "hide"),
        ("necromancer", "Necromancer", (92, 98, 92), (120, 255, 70), "stone"),
        ("wizard", "Wizard", (64, 96, 200), (150, 190, 255), "starchart"),
        ("magician", "Magician", (130, 98, 84), (255, 120, 30), "stone"),
        ("enchanter", "Enchanter", (120, 58, 180), (220, 90, 255), "damask"),
        ("beastlord", "Beastlord", (160, 110, 64), (255, 170, 40), "fur"),
        ("berserker", "Berserker", (150, 118, 104), (255, 70, 20), "plate"),
    ];
    list.iter()
        .map(|(id, name, m, a, _)| {
            let mut p = PalettePreset::custom(&format!("fantasy-{id}"), name, &to_hex(*m), &to_hex(*a), false);
            p.group = "Fantasy".into();
            p.main_anchor = Anchor::from_pick(*m, DESIGN_MAIN, VIOLET);
            p.accent_anchor = Anchor::from_pick(*a, DESIGN_ACCENT, MAGENTA);
            p
        })
        .collect()
}

/// A ready-made look the player can add to My UIs and then edit.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ThemePack {
    pub id: String,
    pub name: String,
    pub group: String,
    pub desc: String,
    pub main: String,
    pub accent: String,
}

/// Every prebuilt theme: one per class (Fantasy), the Neon colors and the
/// Classic colors. Ids are the palette preset ids.
pub fn theme_packs() -> Vec<ThemePack> {
    use crate::features::ring::CLASS_RINGS;
    let mut v = vec![];
    for p in palette_presets() {
        let desc = match p.group.as_str() {
            "Fantasy" => {
                let class = p.id.trim_start_matches("fantasy-");
                let tex = class_texture(&p.id).unwrap_or("stone");
                let ring = CLASS_RINGS.iter().find(|r| r.0 == class).map(|r| r.1.split(": ").nth(1).unwrap_or("class")).unwrap_or("class");
                let bar = match class_spell_bar(&p.id).map(|b| b.0) {
                    Some("holy") => "holy spell bar, ",
                    Some("vine") => "vine spell bar, ",
                    Some("bones") => "bone spell bar, ",
                    Some("femurs") => "femur spell bar, ",
                    Some("lightning") => "lightning spell bar, ",
                    Some("elemental") => "elemental spell bar, ",
                    Some("shields") => "shield spell bar, ",
                    Some("beads") => "prayer bead spell bar, ",
                    Some("lyre") => "lyre spell bar, ",
                    Some("daggers") => "dagger spell bar, ",
                    Some("feathers") => "feather spell bar, ",
                    Some("illusion") => "illusion spell bar, ",
                    Some("fangs") => "fang spell bar, ",
                    Some("axes") => "axe spell bar, ",
                    _ => "",
                };
                format!("{} texture, metal title bars and slots, grimoire spellbook, {bar}{} target ring.", capitalize(tex), ring)
            }
            "Neon" => "Glowing rounded frames, nebula backgrounds, liquid gauges, galaxy spellbook and spell bar, and the plasma target ring.".to_string(),
            _ if p.id == "default" => "The game's own interface, ready for you to change a part at a time.".to_string(),
            _ => "Calm colored frames and title bars on plain backgrounds, close to the game's own look.".to_string(),
        };
        let group = if p.id == "default" { "Classic".to_string() } else { p.group.clone() };
        v.push(ThemePack { id: p.id.clone(), name: p.name.clone(), group, desc, main: p.main.clone(), accent: p.accent.clone() });
    }
    v
}

fn capitalize(s: &str) -> String {
    let mut c = s.chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

/// The recipe for a prebuilt theme (named after it; the app makes the name unique).
pub fn theme_recipe(id: &str) -> Option<Recipe> {
    let p = palette_presets().into_iter().find(|p| p.id == id)?;
    let mut r = Recipe::default();
    let kind = match p.group.as_str() {
        "Fantasy" => "fantasy",
        "Neon" => "neon",
        _ if p.id == "default" => "default",
        _ => "classic",
    };
    r.starting_look(kind, Some(&p));
    if kind == "fantasy" {
        if let Some(t) = class_texture(&p.id) {
            r.background.texture = t.into();
        }
        r.target_ring.style = format!("class:{}", p.id.trim_start_matches("fantasy-"));
        if let Some((shape, decor)) = class_spell_bar(&p.id) {
            // round metal sockets in the class's accent color along it
            r.spell_bar = SpellBar { shape: shape.into(), decor: decor.into(), gems: "socket".into(), colors: "accent".into(), ..Default::default() };
        }
    }
    if kind == "neon" {
        // the galaxy bar, drawn in the theme's two colors
        r.spell_bar = SpellBar { shape: "galaxy".into(), ..Default::default() };
    }
    let stem: String = p.name.split_whitespace().map(capitalize).collect::<String>().chars().filter(|c| c.is_ascii_alphanumeric()).collect();
    r.name = match kind {
        "fantasy" | "neon" => stem,
        "default" => "GameDefault".into(),
        _ => format!("Classic{stem}"),
    };
    Some(r)
}

/// The spell bar shape (and what runs along it) that suits each class.
pub fn class_spell_bar(preset_id: &str) -> Option<(&'static str, &'static str)> {
    let m = [
        ("cleric", ("holy", "crosses")),
        ("paladin", ("holy", "stars")),
        ("ranger", ("vine", "")),
        ("druid", ("vine", "")),
        ("shadowknight", ("bones", "flaming")),
        ("necromancer", ("femurs", "wisps")),
        ("wizard", ("lightning", "")),
        ("magician", ("elemental", "")),
        ("warrior", ("shields", "")),
        ("monk", ("beads", "")),
        ("bard", ("lyre", "")),
        ("rogue", ("daggers", "")),
        ("shaman", ("feathers", "")),
        ("enchanter", ("illusion", "")),
        ("beastlord", ("fangs", "")),
        ("berserker", ("axes", "")),
    ];
    let id = preset_id.strip_prefix("fantasy-")?;
    m.iter().find(|(k, _)| *k == id).map(|(_, v)| *v)
}

/// The texture each class used in Heraldry / Mythos.
pub fn class_texture(preset_id: &str) -> Option<&'static str> {
    let m = [
        ("warrior", "leather"),
        ("cleric", "marble"),
        ("paladin", "plate"),
        ("ranger", "leather"),
        ("shadowknight", "stone"),
        ("druid", "bark"),
        ("monk", "wood"),
        ("bard", "damask"),
        ("rogue", "leather"),
        ("shaman", "hide"),
        ("necromancer", "stone"),
        ("wizard", "starchart"),
        ("magician", "stone"),
        ("enchanter", "damask"),
        ("beastlord", "fur"),
        ("berserker", "plate"),
    ];
    let id = preset_id.strip_prefix("fantasy-")?;
    m.iter().find(|(k, _)| *k == id).map(|(_, t)| *t)
}

type Rgb8 = (u8, u8, u8);

impl Recipe {
    pub fn from_json(s: &str) -> anyhow::Result<Recipe> {
        const DAMAGED: &str = "This recipe is damaged or wasn't made by EQL Forge";
        let v: serde_json::Value = serde_json::from_str(s).map_err(|e| anyhow::anyhow!("{DAMAGED} ({e}).", e = e))?;
        if !v.get("name").is_some_and(|n| n.is_string()) {
            anyhow::bail!("{DAMAGED} (it has no UI name).");
        }
        let old = v.get("version").and_then(|x| x.as_u64()).unwrap_or(1) < 2;
        let mut r: Recipe = serde_json::from_value(v.clone()).map_err(|e| anyhow::anyhow!("{DAMAGED} ({e}).", e = e))?;
        if old {
            // version 1: one style for everything
            r.look = if r.style == Some(Style::Stock) { Look::stock() } else { Look::neon() };
            let glow = v.pointer("/frames/roundedGlow").and_then(|x| x.as_bool()).unwrap_or(true);
            if !glow && r.look.frames == "neon" {
                r.look.frames = "stock".into();
                r.look.titles = "stock".into();
            }
            r.version = RECIPE_VERSION;
        }
        r.style = None;
        // older recipes had one choice for the inventory and the bank
        if r.bags.bank_mode.is_empty() {
            r.bags.bank_mode = if r.bags.bank_views() { "views" } else { "classic" }.into();
        }
        // Legends has 16 bank slots (older recipes had 24)
        r.bags.bank.truncate(crate::features::bags::BANK_SLOTS);
        r.bags.bank_colors.truncate(crate::features::bags::BANK_SLOTS);
        // "Build my own" cursors became Neon with the same colors
        if r.cursors.set == "custom" {
            r.cursors.set = "neon".into();
            r.cursors.fill.get_or_insert_with(|| "#1e0b38".into());
            r.cursors.border.get_or_insert_with(|| "#ce96ff".into());
            r.cursors.glow.get_or_insert_with(|| "#a855ff".into());
        }
        if r.look.frames == "tinted" {
            r.look.frames = "line".into();
        }
        Ok(r)
    }

    /// Starting looks offered in step 2.
    pub fn starting_look(&mut self, kind: &str, preset: Option<&PalettePreset>) {
        // Default starts from the game's own colors
        let game = game_preset();
        let preset = preset.or((kind == "default").then_some(&game));
        if let Some(p) = preset {
            self.palette = Palette { preset: p.id.clone(), main: p.main.clone(), accent: p.accent.clone(), light_background: p.light_background };
        }
        match kind {
            "default" => {
                self.look = Look::stock();
                self.background.material = "stock".into();
                self.gauges.liquid = false;
                self.cursors.set = "stock".into();
                self.target_ring.style = "stock".into();
                self.spellbook.style = "stock".into();
                self.frames.pulse = false;
            }
            "fantasy" => {
                self.look = Look::stock();
                self.look.frames = "line".into();
                self.look.chrome = "tinted".into();
                self.look.titles = "metal".into();
                self.look.icons = "metal".into();
                self.look.slots = "metal".into();
                self.frames.metal = String::new();
                self.background.material = "fantasy".into();
                self.background.seed = 7;
                self.background.colors = None;
                self.background.color_mode = String::new();
                self.background.detail_amount = None;
                self.gauges.liquid = false;
                self.cursors.set = "fantasy".into();
                self.target_ring.style = "stock".into();
                self.spellbook.style = "grimoire".into();
                self.spellbook.sigil = String::new();
                self.frames.pulse = false;
            }
            "classic" => {
                self.look = Look::neon();
                self.look.titles = "tinted".into();
                // title bars the same color as the borders; very light colors
                // are dimmed just enough for the white title text to read
                self.title_bars.color = None;
                let m = parse_hex(&self.palette.main).unwrap_or(DESIGN_MAIN);
                let lum = (0.2126 * m.0 as f32 + 0.7152 * m.1 as f32 + 0.0722 * m.2 as f32) / 255.0;
                self.title_bars.brightness = ((0.58 / lum.max(0.01)) * 20.0).round().clamp(8.0, 20.0) / 20.0;
                self.background.material = "plain".into();
                self.gauges.liquid = false;
                self.cursors.set = "stock".into();
                self.target_ring.style = "stock".into();
                self.spellbook.style = "stock".into();
                self.frames.pulse = false;
            }
            _ => {
                self.look = Look::neon();
                self.background.material = "nebula".into();
                self.gauges.liquid = true;
                self.cursors.set = "neon".into();
                self.target_ring.style = "plasma".into();
                self.spellbook.style = "galaxy".into();
                self.frames.pulse = true;
            }
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap()
    }

    /// Problems that stop a build (shown to the player in plain words).
    /// Everything that stops a build, including missing images.
    pub fn validate(&self) -> Vec<String> {
        let mut out = self.validate_core();
        for m in self.missing_images() {
            out.push(format!("Your background image can't be found ({m}). Choose it again or pick another background in Backgrounds."));
        }
        out
    }

    /// Problems that make the recipe unusable even for a preview.
    pub fn validate_core(&self) -> Vec<String> {
        let mut out = vec![];
        if !crate::skin::valid_skin_name(&self.name) {
            out.push("The skin name can only use letters, digits and _ (no spaces).".into());
        }
        let reserved = ["default", "default_modern", "default_light", "default_old"];
        if reserved.iter().any(|r| r.eq_ignore_ascii_case(&self.name)) {
            out.push(format!("'{}' is one of the game's own skins; pick another name.", self.name));
        }
        if self.bags.inventory.iter().chain(self.bags.bank.iter()).any(|&n| n > MAX_BAG_SLOTS) {
            out.push(format!("Bags hold at most {MAX_BAG_SLOTS} slots."));
        }
        for (what, c) in [("main color", &self.palette.main), ("accent color", &self.palette.accent)] {
            if parse_hex(c).is_none() {
                out.push(format!("The {what} '{c}' is not a #rrggbb color."));
            }
        }
        out
    }

    /// The player's own image files this recipe uses: (what, path).
    pub fn images(&self) -> Vec<(&'static str, String)> {
        let mut v = vec![];
        if self.background.material == "custom" {
            if let Some(p) = &self.background.image {
                v.push(("background", p.clone()));
            }
        }
        v
    }

    /// Images the recipe needs that aren't on disk.
    pub fn missing_images(&self) -> Vec<String> {
        let mut v: Vec<String> = self.images().into_iter().map(|(_, p)| p).filter(|p| !crate::disk::is_file(std::path::Path::new(p))).collect();
        if self.background.material == "custom" && self.background.image.is_none() {
            v.push("no image chosen".into());
        }
        v
    }

    /// Copy for the skin folder: image paths point into `EQLForge_assets/`.
    /// Returns the copy and the files to bundle as (path in skin, source).
    pub fn portable(&self) -> (Recipe, Vec<(String, std::path::PathBuf)>) {
        let mut r = self.clone();
        r.made_with = Some(APP_VERSION.to_string());
        let mut assets = vec![];
        if let Some(src) = self.images().into_iter().find(|(w, _)| *w == "background").map(|(_, p)| p) {
            let sp = std::path::PathBuf::from(&src);
            if crate::disk::is_file(&sp) {
                let ext = sp.extension().and_then(|e| e.to_str()).unwrap_or("png").to_ascii_lowercase();
                let rel = format!("{ASSET_DIR}/background.{ext}");
                assets.push((rel.clone(), sp));
                r.background.image = Some(rel);
            }
        }
        (r, assets)
    }

    /// Read the recipe inside a skin folder. Bundled images are copied into
    /// the app's image `library` and the recipe points there.
    pub fn from_skin_folder(skin: &std::path::Path, library: &std::path::Path) -> anyhow::Result<Recipe> {
        let p = skin.join(crate::skin::MARKER);
        let t = std::fs::read_to_string(&p).map_err(|_| anyhow::anyhow!("This folder has no EQL Forge recipe ({}).", crate::skin::MARKER))?;
        let mut r = Recipe::from_json(&t)?;
        // only an image inside the folder itself is used (never a path elsewhere on the computer)
        if let Some(img) = r.background.image.clone() {
            let full = skin.join(&img);
            if crate::skin::safe_rel(&img) && full.is_file() {
                r.background.image = Some(import_image(&full, library)?.to_string_lossy().to_string());
            }
        }
        r.keep_library_images(library);
        // a skin copied under another folder name keeps the folder's name
        if let Some(n) = skin.file_name().map(|n| n.to_string_lossy().to_string()) {
            if crate::skin::valid_skin_name(&n) {
                r.name = n;
            }
        }
        Ok(r)
    }

    /// Drop image paths that point outside the app's image library. A recipe
    /// someone shared could otherwise name any file on this computer, which
    /// would then be copied into the UI folder or into the next share file.
    pub fn keep_library_images(&mut self, library: &std::path::Path) {
        if let Some(p) = &self.background.image {
            let p = std::path::Path::new(p);
            // (`is_absolute` is never true in the browser; `library` itself is absolute)
            let inside = p.has_root() && p.components().all(|c| !matches!(c, std::path::Component::ParentDir)) && p.starts_with(library);
            if !inside {
                self.background.image = None;
            }
        }
    }
}

/// Copy an image into the app's library (named by its contents, so the same
/// image is stored once). Returns the library path.
pub fn import_image(src: &std::path::Path, library: &std::path::Path) -> anyhow::Result<std::path::PathBuf> {
    let data = std::fs::read(src)?;
    let ext = src.extension().and_then(|e| e.to_str()).unwrap_or("png");
    import_image_bytes(&data, ext, library)
}

/// Store image bytes in the app's library (checked to be a real image first).
pub fn import_image_bytes(data: &[u8], ext: &str, library: &std::path::Path) -> anyhow::Result<std::path::PathBuf> {
    use sha2::{Digest, Sha256};
    // by its extension: a TGA can't be told from its contents
    crate::img::io::decode_texture(data, &std::path::Path::new("image").with_extension(ext))
        .map_err(|e| anyhow::anyhow!("That file isn't an image EQL Forge can read: {e}"))?;
    let ext = ext.to_ascii_lowercase();
    let ext = if !ext.is_empty() && ext.len() <= 5 && ext.chars().all(|c| c.is_ascii_alphanumeric()) { ext } else { "png".into() };
    let dst = library.join(format!("{}.{ext}", hex::encode(&Sha256::digest(data)[..8])));
    if !crate::disk::is_file(&dst) {
        crate::disk::write(&dst, data)?;
    }
    Ok(dst)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_packs_build_valid_recipes() {
        let packs = theme_packs();
        assert!(packs.len() >= 30);
        for p in &packs {
            let r = theme_recipe(&p.id).unwrap();
            assert!(r.validate_core().is_empty(), "{}: {:?}", p.id, r.validate_core());
        }
        let sk = theme_recipe("fantasy-shadowknight").unwrap();
        assert_eq!(sk.name, "ShadowKnight");
        assert_eq!(sk.target_ring.style, "class:shadowknight");
        assert_eq!(sk.background.texture, "stone");
        assert_eq!(theme_recipe("neon-purple").unwrap().name, "NeonPurple");
        assert_eq!((sk.spell_bar.shape.as_str(), sk.spell_bar.decor.as_str(), sk.spell_bar.gems.as_str()), ("bones", "flaming", "socket"));
        assert_eq!(theme_recipe("neon-purple").unwrap().spell_bar.shape, "galaxy");
        for p in fantasy_presets() {
            assert!(class_spell_bar(&p.id).is_some(), "{} has no spell bar", p.id);
        }
    }

    #[test]
    fn default_look_uses_game_colors() {
        let mut r = Recipe::default();
        r.starting_look("default", None);
        assert_eq!(r.palette.preset, "default");
        assert_eq!(r.palette.main, to_hex(GAME_MAIN));
        assert_eq!(r.palette.accent, to_hex(GAME_ACCENT));
        assert_eq!(palette_presets()[0].id, "default");
    }

    #[test]
    fn default_roundtrip() {
        let r = Recipe::default();
        let back = Recipe::from_json(&r.to_json()).unwrap();
        assert_eq!(r, back);
        assert!(r.look.is_stock());
        assert!(r.validate().is_empty());
        assert!(r.palette.remap().is_identity());
    }

    #[test]
    fn shared_ui_keeps_its_image() {
        let tmp = std::env::temp_dir().join(format!("eqlf-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        std::fs::create_dir_all(&tmp).unwrap();
        let img = tmp.join("my bg.png");
        image::RgbaImage::from_pixel(8, 8, image::Rgba([10, 20, 30, 255])).save(&img).unwrap();
        let mut r = Recipe::default();
        r.background.material = "custom".into();
        r.background.image = Some(img.to_string_lossy().to_string());
        assert!(r.missing_images().is_empty());
        // build writes a portable recipe + the image into the skin folder
        let (portable, assets) = r.portable();
        let skin = tmp.join("SharedUI");
        std::fs::create_dir_all(skin.join(ASSET_DIR)).unwrap();
        std::fs::write(skin.join(crate::skin::MARKER), portable.to_json()).unwrap();
        for (rel, src) in assets {
            std::fs::copy(src, skin.join(rel)).unwrap();
        }
        // the original goes away (another computer / fresh install)
        std::fs::remove_file(&img).unwrap();
        assert_eq!(r.missing_images().len(), 1);
        let lib = tmp.join("library");
        let back = Recipe::from_skin_folder(&skin, &lib).unwrap();
        assert_eq!(back.name, "SharedUI");
        let p = back.background.image.clone().unwrap();
        assert!(p.starts_with(lib.to_string_lossy().as_ref()), "{p}");
        assert!(back.missing_images().is_empty());
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn bank_follows_old_bag_mode() {
        let r = Recipe::from_json(r#"{"version":2,"name":"T","bags":{"mode":"views"}}"#).unwrap();
        assert_eq!(r.bags.bank_mode, "views");
        let r = Recipe::from_json(r#"{"version":2,"name":"T","bags":{"mode":"classic"}}"#).unwrap();
        assert_eq!(r.bags.bank_mode, "classic");
        let r = Recipe::from_json(r#"{"version":2,"name":"T","bags":{"mode":"legacy","bankMode":"classic"}}"#).unwrap();
        assert!(r.bags.inventory_tabs() && !r.bags.bank_views());
    }

    #[test]
    fn partial_json_fills_defaults() {
        let r = Recipe::from_json(r#"{"name":"Test","style":"stock"}"#).unwrap();
        assert!(r.look.is_stock());
        let n = Recipe::from_json(r#"{"version":1,"name":"Test","style":"neon"}"#).unwrap();
        assert_eq!(n.look, Look::neon());
        assert_eq!(n.version, RECIPE_VERSION);
        assert_eq!(r.bags.inventory.len(), 12);
    }

    #[test]
    fn imports_tga_images() {
        let tmp = std::env::temp_dir().join(format!("eqlf-tga-{}", std::process::id()));
        let tga = crate::img::io::encode_tga(&image::RgbaImage::from_pixel(8, 8, image::Rgba([10, 20, 30, 255])));
        let p = import_image_bytes(&tga, "TGA", &tmp).unwrap();
        assert_eq!(p.extension().unwrap(), "tga");
        assert!(import_image_bytes(b"not an image", "tga", &tmp).is_err());
        assert!(import_image_bytes(b"not an image", "png", &tmp).is_err());
        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn damaged_recipes_say_so() {
        for bad in ["not json", r#"{"name": "X", "palette": {"#, "{}", r#"{"name": 5}"#, r#"{"name": "X", "palette": "red"}"#] {
            let e = Recipe::from_json(bad).unwrap_err().to_string();
            assert!(e.starts_with("This recipe is damaged or wasn't made by EQL Forge"), "{bad}: {e}");
        }
        assert!(version_newer("1.4.0", "1.3.1") && version_newer("v2.0", "1.9.9") && !version_newer("1.3.1", "1.3.1") && !version_newer("1.3.0", "1.3.1"));
        assert_eq!(Recipe::default().portable().0.made_with.as_deref(), Some(APP_VERSION));
    }
}
