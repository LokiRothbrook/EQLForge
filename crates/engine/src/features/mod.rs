//! Features: each is a step that edits the skin. `pipeline` picks the steps
//! a recipe needs, in a safe order.

use crate::build::Builder;
use crate::recipe::{Recipe, Style};
use anyhow::Result;

pub mod cursors;
pub mod liquid;
pub mod materials;
pub mod neon_base;
pub mod neon_extras;
pub mod ring;
pub mod tints;
pub mod xml_colors;

pub struct Step {
    pub label: &'static str,
    pub run: fn(&mut Builder) -> Result<()>,
}

fn step(label: &'static str, run: fn(&mut Builder) -> Result<()>) -> Step {
    Step { label, run }
}

pub fn pipeline(r: &Recipe) -> Vec<Step> {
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
            if r.frames.pulse {
                s.push(step("Breathing borders", neon_extras::pulse_borders));
            }
            s.push(step("Background sizes", neon_extras::bg_texture_info));
            s.push(step("Gauge colors", tints::remap_tints));
            s.push(step("Pet health bars", tints::hp_gauge_types));
            s.push(step("Readable labels", tints::label_colors));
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
    // window features (bags, compass, player window...) are added here as they are ported
}

/// Recipe options the engine can build today (the app greys out the rest
/// while features are being ported).
pub fn implemented() -> Vec<&'static str> {
    vec!["style", "palette", "background", "gauges.colors", "parts", "frames", "gauges.liquid", "cursors", "targetRing"]
}
