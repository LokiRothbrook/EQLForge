//! Features: each is a step that edits the skin. `pipeline` picks the steps
//! a recipe needs, in a safe order.

use crate::build::Builder;
use crate::recipe::Recipe;
use anyhow::Result;

pub mod bags;
pub mod buff_layouts;
pub mod cursors;
pub mod group;
pub mod heraldry;
pub mod layouts;
pub mod liquid;
pub mod materials;
pub mod neon_base;
pub mod neon_extras;
pub mod neon_ui;
pub mod orb;
pub mod ornate;
pub mod player_layouts;
pub mod ring;
pub mod spellbar;
pub mod spellbar_motifs;
pub mod spellbook;
pub mod tinted;
pub mod tints;
pub mod title_join;
pub mod window_looks;
pub mod windows;
pub mod xml_colors;

pub struct Step {
    pub label: &'static str,
    pub run: fn(&mut Builder) -> Result<()>,
}

fn step(label: &'static str, run: fn(&mut Builder) -> Result<()>) -> Step {
    Step { label, run }
}

pub fn pipeline(r: &Recipe) -> Vec<Step> {
    full_pipeline(r)
}

/// Steps that change what the preview scene shows (skips windows the
/// preview doesn't draw: bags, spellbook, layouts, menu art...).
pub fn preview_pipeline(r: &Recipe) -> Vec<Step> {
    const SKIP: &[&str] = &[
        "Inventory layout names",
        "Bag colors",
        "Inventory bag view",
        "Bank windows",
        "Compass",
        "Pet window width",
        "% labels",
        "Pet HP numbers",
        "Player window stats layouts",
        "Galaxy spellbook",
        "Grimoire spellbook",
        "OG spellbook",
        "Spellbook page arrows",
        "Checkboxes",
        "Menu bar buttons",
        "Difficulty selector",
        "Breathing borders",
        "Text colors",
        "Pet health bars",
        "Readable labels",
        "HUD layouts",
        "Gauge colors",
        "Pressed button text",
        "Hotbutton text",
        "Ornate window borders",
        "Attack On label",
        "Spell bar",
        "Buff window layouts",
        "Group window",
        "AA window panel",
        "Cursors",
        "Target ring",
        "Liquid gauge bars",
        "Toolbar icons",
        "Slider bars",
    ];
    let mut steps: Vec<Step> = full_pipeline(r).into_iter().filter(|s| !SKIP.contains(&s.label)).collect();
    if r.gauges.liquid {
        steps.push(step("Liquid bars (still)", liquid::gauge_liquid_still));
    }
    steps
}

/// The steps a section close-up needs: icons alone, or the preview steps
/// (plus checkboxes for the window art close-up).
pub fn closeup_pipeline(r: &Recipe, kind: &str) -> Vec<Step> {
    const ICONS: &[&str] = &["Slider bars", "Toolbar icons", "Menu bar buttons", "Difficulty selector", "Metal icons"];
    if kind == "windows" {
        return vec![];
    }
    if kind == "titles" || kind == "overview" {
        return preview_pipeline(r);
    }
    // windows drawn from the built files: the whole build but the art no
    // window here shows
    if ["player", "target", "pet", "bags", "compass", "layout"].contains(&kind) {
        const OTHER: &[&str] =
            &["Galaxy spellbook", "Grimoire spellbook", "OG spellbook", "Spell bar", "Cursors", "Target ring", "HUD layouts", "AA window panel"];
        return full_pipeline(r).into_iter().filter(|s| !OTHER.contains(&s.label)).collect();
    }
    if kind == "spellbook" && r.spellbook.style == "stock" {
        // the game's own spellbook wears the rest of the look: the preview steps
        return preview_pipeline(r);
    }
    if kind == "spellbook" && r.spellbook.style == "og" {
        // the game's book with the look's slots and buttons
        let mut steps = preview_pipeline(r);
        steps.extend(full_pipeline(r).into_iter().filter(|s| s.label == "OG spellbook" || s.label == "Spellbook page arrows"));
        return steps;
    }
    if kind == "spellbook" {
        const BOOK: &[&str] = &["Galaxy spellbook", "Grimoire spellbook"];
        return full_pipeline(r).into_iter().filter(|s| BOOK.contains(&s.label)).collect();
    }
    if kind == "icons" {
        return full_pipeline(r).into_iter().filter(|s| ICONS.contains(&s.label)).collect();
    }
    let mut keep: Vec<Step> = preview_pipeline(r);
    if kind == "buffs" || kind == "group" {
        return vec![];
    }
    if kind == "spellbar" {
        keep.extend(full_pipeline(r).into_iter().filter(|s| s.label == "Spell bar"));
    }
    if kind == "art" {
        keep.extend(full_pipeline(r).into_iter().filter(|s| s.label == "Checkboxes" || s.label == "Slider bars" || s.label == "Metal icons"));
    }
    keep
}

fn full_pipeline(r: &Recipe) -> Vec<Step> {
    let l = &r.look;
    let neon = |v: &str| v == "neon";
    let mut s = vec![];
    match l.chrome.as_str() {
        "neon" => s.push(step("Recoloring the window art", neon_base::recolor_pass)),
        "tinted" => s.push(step("Tinting the window art", tinted::tint_chrome)),
        _ => {}
    }
    if r.background.material != "stock" {
        s.push(step("Painting backgrounds", neon_base::backgrounds));
    }
    match l.frames.as_str() {
        "neon" => {
            s.push(step("Painting borders", neon_base::frame));
            s.push(step("Painting inner frames", neon_base::inner_frames));
            s.push(step("Rounded borders with glow", neon_extras::rounded_frames));
        }
        // ornate: metal trim on every frame first (panels, inner frames,
        // tooltips), the ornate frames go on the windows at the end
        "metal" | "ornate" => {
            s.push(step("Metal trim borders", heraldry::metal_frames));
        }
        "line" => {
            s.push(step("Painting borders", neon_base::frame_line));
            s.push(step("Painting inner frames", neon_base::inner_frames));
            s.push(step("Simple line borders", neon_extras::rounded_frames_line));
        }
        _ => {}
    }
    match l.titles.as_str() {
        "neon" => {
            s.push(step("Painting title bars", neon_base::title_pieces));
            s.push(step("Drifting title bars", neon_extras::titles));
        }
        "tinted" => s.push(step("Tinting title bars", tinted::tint_titles)),
        "metal" => s.push(step("Metal title bars", heraldry::metal_titles)),
        _ => {}
    }
    if neon(&l.buttons) {
        s.push(step("Painting buttons", neon_base::buttons));
        s.push(step("Checkboxes", neon_ui::checkboxes));
        s.push(step("Spellbook page arrows", spellbook::page_arrows));
    }
    let own = |id: &str| r.parts.get(id).map(|o| o.main.is_some() || o.accent.is_some()).unwrap_or(false);
    if neon(&l.scrollbars) {
        s.push(step("Painting scrollbars", neon_base::scrollbars));
    } else if own("scrollbars") {
        s.push(step("Tinting scrollbars", tinted::tint_scrollbars));
    }
    if neon(&l.gauges) {
        s.push(step("Painting gauges", neon_base::gauges));
    }
    match l.slots.as_str() {
        "neon" => s.push(step("Item slots, spell gems, hotbuttons", neon_extras::slots)),
        "metal" => s.push(step("Metal item slots and hotbuttons", heraldry::metal_slots)),
        _ if own("slots") => s.push(step("Tinting item slots", tinted::tint_slots)),
        _ => {}
    }
    match l.icons.as_str() {
        "neon" => {
            s.push(step("Toolbar icons", neon_extras::toolbar));
            s.push(step("Menu bar buttons", neon_ui::menu_buttons));
            s.push(step("Difficulty selector", neon_ui::difficulty));
        }
        "metal" => s.push(step("Metal icons", heraldry::metal_icons)),
        _ => {}
    }
    // slider fills in your colors (or the custom color) with "Sliders, bars & check boxes"
    // set to your colors; the neon icons also bring them
    if neon(&l.icons) || l.chrome != "stock" {
        s.push(step("Slider bars", neon_extras::slider_fill));
    }
    common(r, &mut s);
    if !r.windows.is_empty() {
        s.push(step("Own window backgrounds", window_looks::window_looks));
    }
    match r.spellbook.style.as_str() {
        "galaxy" => s.push(step("Galaxy spellbook", spellbook::galaxy)),
        "grimoire" => s.push(step("Grimoire spellbook", spellbook::grimoire)),
        "og" => s.push(step("OG spellbook", spellbook::og)),
        _ => {}
    }
    if neon(&l.frames) && r.frames.pulse {
        s.push(step("Breathing borders", neon_extras::pulse_borders));
    }
    if r.background.material != "stock" {
        s.push(step("Background sizes", neon_extras::bg_texture_info));
    }
    if neon(&l.text) {
        s.push(step("Text colors", neon_ui::text_colors));
        s.push(step("Readable labels", tints::label_colors));
    }
    if neon(&l.text) || neon(&l.buttons) {
        s.push(step("Pressed button text", neon_ui::pressed_like_hover));
    }
    if !l.is_stock() {
        s.push(step("Hotbutton text", neon_ui::hotbutton_text));
    }
    if neon(&l.gauges) {
        s.push(step("Gauge colors", tints::remap_tints));
        s.push(step("Pet health bars", tints::hp_gauge_types));
    }
    // after the gauge colors, which paint every pet bar in the health color
    if r.player_window.pet_bar_color.is_some() {
        s.push(step("Pet bar in the player window", player_layouts::pet_bar_stock));
    }
    if l.frames == "metal" || l.frames == "ornate" {
        s.push(step("Bars panel padding", ornate::pad_panels));
    }
    // only on the Forge player window: the game's own layouts place it wrong
    if r.player_window.attack_label && r.player_window.stats_layout {
        s.push(step("Auto attack sign", player_layouts::attack_label));
    }
    if l.frames != "stock" {
        s.push(step("Pet buff spacing", player_layouts::pet_buff_spacing));
        s.push(step("AA window panel", windows::aa_right_panel));
    }
    if l.frames == "ornate" {
        s.push(step("Ornate window borders", ornate::ornate_frames));
    }
    if r.hud_layouts {
        s.push(step("HUD layouts", layouts::write_layouts));
    }
    s
}

/// Features that work with any look.
fn common(r: &Recipe, s: &mut Vec<Step>) {
    if r.gauges.liquid {
        s.push(step("Liquid gauge bars", liquid::gauge_liquid));
    }
    if r.cursors.set != "stock" {
        s.push(step("Cursors", cursors::make_cursors));
    }
    if r.target_ring.style != "stock" {
        s.push(step("Target ring", ring::target_ring));
    }
    let (tabs, bank) = (r.bags.inventory_tabs(), r.bags.bank_views());
    if tabs {
        s.push(step("Inventory layout names", bags::layout_names));
    }
    if tabs || bank {
        s.push(step("Bag colors", bags::assets));
    }
    if tabs {
        s.push(step("Inventory bag view", bags::inventory));
    }
    if bank {
        s.push(step("Bank windows", bags::banks));
    }
    if r.compass.mode != "stock" {
        s.push(step("Compass", windows::compass));
    }
    let pw = &r.player_window;
    if pw.stats_layout || pw.forge_target() || pw.forge_pet() {
        s.push(step("Player, target and pet window layouts", player_layouts::own_layouts));
    }
    if r.group.changed() {
        s.push(step("Group window", group::group_window));
    }
    if buff_layouts::wanted(r) {
        s.push(step("Buff and song windows", buff_layouts::buff_layouts));
    }
    if r.player_window.wide_pet_window {
        s.push(step("Pet window width", windows::pet_window_width));
    }
    if r.player_window.any_percent() {
        s.push(step("% labels", windows::percent_suffixes));
    }
    if r.player_window.pet_hp_numbers {
        s.push(step("Pet HP numbers", windows::pet_hp_numbers));
    }
    if r.spell_bar.shape != "stock" || r.spell_bar.gems != "stock" {
        s.push(step("Spell bar", spellbar::spell_bar));
    }
    s.push(step("Window buttons and arrows in the accent color", neon_base::accent_controls));
}

/// Recipe options the engine can build today (the app greys out the rest
/// while features are being ported).
pub fn implemented() -> Vec<&'static str> {
    vec![
        "style",
        "palette",
        "background",
        "gauges.colors",
        "parts",
        "frames",
        "gauges.liquid",
        "cursors",
        "targetRing",
        "bags",
        "compass",
        "playerWindow",
        "spellbook",
        "hudLayouts",
        "windows",
    ]
}
