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
pub mod recipe;
pub mod settings;
pub mod skin;
pub mod xml;

pub use build::{build, BuildReport, Builder};
pub use recipe::Recipe;
