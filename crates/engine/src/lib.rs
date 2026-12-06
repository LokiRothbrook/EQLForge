//! EQL Forge engine.
//!
//! Turns the player's own `uifiles/default_modern` into a custom skin from a
//! [`recipe::Recipe`]. Nothing from the game is shipped with EQL Forge: the
//! stock files are read from the player's install at build time.

pub mod anims;
pub mod build;
pub mod color;
pub mod features;
pub mod img;
pub mod install;
pub mod paint;
pub mod preview;
pub mod recipe;
pub mod settings;
pub mod share;
pub mod skin;
pub mod xml;

pub use build::{build, BuildReport, Builder};
pub use recipe::Recipe;

/// Build a recipe in memory and render the preview scene (PNG bytes).
pub fn preview_png(game: &std::path::Path, recipe: &Recipe) -> anyhow::Result<Vec<u8>> {
    let stock = install::find_skin(game, &recipe.base)?;
    let mut b = Builder::new(&stock, recipe.clone())?;
    b.run_preview()?;
    Ok(preview::render_png(&mut b))
}
