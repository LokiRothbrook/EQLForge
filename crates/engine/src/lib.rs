//! EQL Forge engine.
//!
//! Turns the player's own `uifiles/default_modern` into a custom skin from a
//! [`recipe::Recipe`]. Nothing from the game is shipped with EQL Forge: the
//! stock files are read from the player's install at build time.

pub mod anims;
pub mod build;
pub mod color;
pub mod disk;
pub mod features;
pub mod img;
pub mod install;
pub mod launch;
pub mod library;
pub mod paint;
pub mod patches;
pub mod preview;
pub mod recipe;
pub mod screens;
pub mod settings;
pub mod share;
pub mod skin;
pub mod studio;
pub mod trash;
pub mod xml;

pub use build::{build, BuildReport, Builder};
pub use recipe::Recipe;

/// Build a recipe in memory and render the preview scene (PNG bytes).
/// A close-up preview for one Customize section: "icons", "slots" or "art".
pub fn closeup_png(game: &std::path::Path, recipe: &Recipe, kind: &str) -> anyhow::Result<Vec<u8>> {
    let stock = install::find_skin(game, &recipe.base)?;
    let mut b = Builder::new(&stock, recipe.clone())?;
    b.run_closeup(kind)?;
    Ok(preview::closeup_png(&mut b, kind))
}

/// Liquid bar animation frames (health, mana, endurance stacked), every
/// second frame of the in-game loop.
pub fn liquid_frames(recipe: &Recipe) -> Vec<Vec<u8>> {
    features::liquid::preview_frames(recipe)
        .into_iter()
        .map(|img| {
            let mut out = std::io::Cursor::new(Vec::new());
            image::DynamicImage::ImageRgba8(img).write_to(&mut out, image::ImageFormat::Png).ok();
            out.into_inner()
        })
        .collect()
}

pub fn preview_png(game: &std::path::Path, recipe: &Recipe) -> anyhow::Result<Vec<u8>> {
    let stock = install::find_skin(game, &recipe.base)?;
    let mut b = Builder::new(&stock, recipe.clone())?;
    b.run_preview()?;
    Ok(preview::render_png(&mut b))
}
