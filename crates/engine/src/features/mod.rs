//! Features: each is a step that edits the skin. `pipeline` picks the steps
//! a recipe needs, in a safe order.

use crate::build::Builder;
use crate::recipe::{Recipe, Style};
use anyhow::Result;

pub mod bags;
pub mod cursors;
pub mod layouts;
pub mod liquid;
pub mod materials;
pub mod neon_base;
pub mod neon_extras;
pub mod neon_ui;
pub mod ring;
pub mod spellbook;
pub mod tints;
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
        "Inventory layout names", "Bag colors", "Inventory bag view", "Bank windows", "Compass", "Pet window width",
        "% labels", "Pet HP numbers", "Galaxy spellbook", "Spellbook page arrows", "Checkboxes", "Menu bar buttons",
        "Difficulty selector", "Breathing borders", "Text colors", "Pet health bars", "Readable labels", "HUD layouts",
        "Cursors", "Target ring", "Liquid gauge bars", "Toolbar icons", "Slider bars",
    ];
    full_pipeline(r).into_iter().filter(|s| !SKIP.contains(&s.label)).collect()
}

fn full_pipeline(r: &Recipe) -> Vec<Step> {
    let mut s = vec![];
    match r.style {
        Style::Neon => {
            s.push(step("Recoloring the window chrome", neon_base::recolor_pass));
            s.push(step("Painting backgrounds", neon_base::backgrounds));
            s.push(step("Painting frames and title bars", neon_base::frame));
            s.push(step("Painting inner frames", neon_base::inner_frames));
            s.push(step("Painting buttons", neon_base::buttons));
            s.push(step("Painting scrollbars", neon_base::scrollbars));
            s.push(step("Painting gauges", neon_base::gauges));
            if r.frames.rounded_glow {
                s.push(step("Rounded frames with glow", neon_extras::rounded_frames));
                s.push(step("Drifting title bars", neon_extras::titles));
            }
            s.push(step("Item slots, spell gems, hotbuttons", neon_extras::slots));
            s.push(step("Slider bars", neon_extras::slider_fill));
            s.push(step("Toolbar icons", neon_extras::toolbar));
            common(r, &mut s);
            if r.spellbook.style == "galaxy" {
                s.push(step("Galaxy spellbook", spellbook::galaxy));
                s.push(step("Spellbook page arrows", spellbook::page_arrows));
            }
            s.push(step("Checkboxes", neon_ui::checkboxes));
            s.push(step("Menu bar buttons", neon_ui::menu_buttons));
            s.push(step("Difficulty selector", neon_ui::difficulty));
            if r.frames.pulse {
                s.push(step("Breathing borders", neon_extras::pulse_borders));
            }
            s.push(step("Background sizes", neon_extras::bg_texture_info));
            s.push(step("Text colors", neon_ui::text_colors));
            s.push(step("Gauge colors", tints::remap_tints));
            s.push(step("Pet health bars", tints::hp_gauge_types));
            s.push(step("Readable labels", tints::label_colors));
            if r.hud_layouts {
                s.push(step("HUD layouts", layouts::write_layouts));
            }
        }
        Style::Stock => {
            if r.background.material == "custom" {
                s.push(step("Window backgrounds", neon_base::backgrounds));
                s.push(step("Background sizes", neon_extras::bg_texture_info));
            }
            common(r, &mut s);
            s.push(step("Gauge colors", |b| {
                tints::user_gauge_colors(b, true);
                Ok(())
            }));
            if r.hud_layouts {
                s.push(step("HUD layouts", layouts::write_layouts));
            }
        }
    }
    s
}

/// Features that work on any style.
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
    if r.bags.mode == "views" {
        s.push(step("Inventory layout names", bags::layout_names));
        s.push(step("Bag colors", bags::assets));
        s.push(step("Inventory bag view", bags::inventory));
        s.push(step("Bank windows", bags::banks));
    }
    if r.compass.mode != "stock" {
        s.push(step("Compass", windows::compass));
    }
    if r.player_window.wide_pet_window {
        s.push(step("Pet window width", windows::pet_window_width));
    }
    if r.player_window.percent_labels {
        s.push(step("% labels", windows::percent_suffixes));
    }
    if r.player_window.pet_hp_numbers {
        s.push(step("Pet HP numbers", windows::pet_hp_numbers));
    }
}

/// Recipe options the engine can build today (the app greys out the rest
/// while features are being ported).
pub fn implemented() -> Vec<&'static str> {
    vec!["style", "palette", "background", "gauges.colors", "parts", "frames", "gauges.liquid", "cursors", "targetRing", "bags", "compass", "playerWindow", "spellbook", "hudLayouts"]
}
