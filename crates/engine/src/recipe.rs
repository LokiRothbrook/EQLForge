//! The recipe: everything a player chose, as a small JSON document.
//! `recipe + the player's own default_modern -> skin folder`.
//! Recipes are what players save, share and re-apply after game patches.

use crate::color::{to_hex, Anchor, Remap, DESIGN_ACCENT, DESIGN_MAIN, MAGENTA, VIOLET};
use crate::color::parse_hex;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const RECIPE_VERSION: u32 = 1;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Recipe {
    pub version: u32,
    /// Skin folder name inside uifiles/ (letters and digits only).
    pub name: String,
    /// Stock skin we build from.
    pub base: String,
    pub style: Style,
    pub palette: Palette,
    pub background: Background,
    pub frames: Frames,
    pub gauges: Gauges,
    pub cursors: Cursors,
    pub target_ring: TargetRing,
    pub bags: Bags,
    pub compass: Compass,
    pub player_window: PlayerWindow,
    pub spellbook: Spellbook,
    /// Designed HUD layouts (default*.ini) for 720p..4K.
    pub hud_layouts: bool,
    /// Advanced mode: per-part overrides, keyed by part id (see `parts`).
    pub parts: BTreeMap<String, PartOverride>,
}

impl Default for Recipe {
    fn default() -> Self {
        Recipe {
            version: RECIPE_VERSION,
            name: "MyForgedUI".into(),
            base: "default_modern".into(),
            style: Style::Neon,
            palette: Palette::default(),
            background: Background::default(),
            frames: Frames::default(),
            gauges: Gauges::default(),
            cursors: Cursors::default(),
            target_ring: TargetRing::default(),
            bags: Bags::default(),
            compass: Compass::default(),
            player_window: PlayerWindow::default(),
            spellbook: Spellbook::default(),
            hud_layouts: true,
            parts: BTreeMap::new(),
        }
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
    /// "nebula" (procedural), "stock" (the game's rock), or "custom".
    pub material: String,
    /// Custom image path (imported into the app's library).
    pub image: Option<String>,
    /// 0.5 .. 1.5 brightness multiplier.
    pub brightness: f32,
    pub seed: u64,
}

impl Default for Background {
    fn default() -> Self {
        Background { material: "nebula".into(), image: None, brightness: 1.0, seed: 1234 }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Frames {
    /// Rounded window frames with the outer glow + textured title bars.
    pub rounded_glow: bool,
    /// Override border color (hex); None = palette.
    pub border_color: Option<String>,
    /// Slow pulse on window borders.
    pub pulse: bool,
}

impl Default for Frames {
    fn default() -> Self {
        Frames { rounded_glow: true, border_color: None, pulse: true }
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
}

impl Default for Gauges {
    fn default() -> Self {
        Gauges { liquid: true, hp: "#c82828".into(), mana: "#1c76ec".into(), endurance: "#e48a16".into() }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Cursors {
    /// "stock", "neon" or "custom" (built from the colors below).
    pub set: String,
    pub fill: Option<String>,
    pub border: Option<String>,
    pub glow: Option<String>,
}

impl Default for Cursors {
    fn default() -> Self {
        Cursors { set: "neon".into(), fill: None, border: None, glow: None }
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
    /// "views" (one window, any bag size) or "classic" (the game's own windows).
    pub mode: String,
    /// Slots per inventory bag (10 pack slots + 2 perk slots).
    pub inventory: Vec<u8>,
    /// Slots per bank bag.
    pub bank: Vec<u8>,
    /// Colors per bag column (hex); empty = defaults.
    pub colors: Vec<String>,
    /// Bank preview tab in the inventory window.
    pub bank_preview: bool,
}

impl Default for Bags {
    fn default() -> Self {
        Bags {
            mode: "views".into(),
            inventory: [vec![10; 10], vec![0; 2]].concat(),
            bank: [vec![10; 16], vec![0; 8]].concat(),
            colors: vec![],
            bank_preview: false,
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
}

impl Default for PlayerWindow {
    fn default() -> Self {
        PlayerWindow { percent_labels: true, pet_hp_numbers: true, wide_pet_window: true }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Spellbook {
    /// "stock" or "galaxy".
    pub style: String,
}

impl Default for Spellbook {
    fn default() -> Self {
        Spellbook { style: "galaxy".into() }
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

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PalettePreset {
    pub id: String,
    pub name: String,
    pub group: String,
    pub main: String,
    pub accent: String,
    pub light_background: bool,
    #[serde(skip)]
    pub main_anchor: Anchor,
    #[serde(skip)]
    pub accent_anchor: Anchor,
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

/// Built-in palettes. Neon ones are exactly NeonNorrath's eight themes.
pub fn palette_presets() -> Vec<PalettePreset> {
    vec![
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
    ]
}

impl Recipe {
    pub fn from_json(s: &str) -> anyhow::Result<Recipe> {
        let r: Recipe = serde_json::from_str(s)?;
        Ok(r)
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap()
    }

    /// Problems that stop a build (shown to the player in plain words).
    pub fn validate(&self) -> Vec<String> {
        let mut out = vec![];
        if self.name.is_empty() || !self.name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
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
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_roundtrip() {
        let r = Recipe::default();
        let back = Recipe::from_json(&r.to_json()).unwrap();
        assert_eq!(r, back);
        assert!(r.validate().is_empty());
        assert!(r.palette.remap().is_identity());
    }

    #[test]
    fn partial_json_fills_defaults() {
        let r = Recipe::from_json(r#"{"name":"Test","style":"stock"}"#).unwrap();
        assert_eq!(r.style, Style::Stock);
        assert_eq!(r.bags.inventory.len(), 12);
    }
}
