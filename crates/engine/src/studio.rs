//! What the Customize pages show next to the choices: picture tiles, swatches
//! and small previews. Shared by the app and the browser version, which both
//! pass these straight to the page.

use crate::color::to_hex;
use crate::recipe::{self, Recipe};
use base64::Engine as _;
use image::RgbaImage;
use rayon::prelude::*;
use serde::Serialize;

pub fn png_data_url(png: &[u8]) -> String {
    format!("data:image/png;base64,{}", base64::engine::general_purpose::STANDARD.encode(png))
}

fn image_url(img: RgbaImage) -> String {
    let mut out = std::io::Cursor::new(Vec::new());
    let _ = image::DynamicImage::ImageRgba8(img).write_to(&mut out, image::ImageFormat::Png);
    png_data_url(&out.into_inner())
}

fn thumb(img: &RgbaImage) -> String {
    image_url(image::imageops::resize(img, 132, 132, image::imageops::FilterType::Triangle))
}

/// Apply a starting look from step 1 ("default", "classic", "neon", "fantasy").
pub fn starting_look(mut r: Recipe, kind: &str, preset: Option<&str>, texture: Option<String>) -> Recipe {
    let p = preset.and_then(|id| recipe::palette_presets().into_iter().find(|p| p.id == id));
    r.starting_look(kind, p.as_ref());
    if let Some(t) = texture {
        r.background.texture = t;
    }
    r
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TextureTile {
    pub id: String,
    pub label: String,
    pub desc: String,
    pub detail_name: String,
    pub has_detail2: bool,
    pub natural: bool,
    /// Fantasy color sets that look best on this texture.
    pub best: Vec<String>,
    pub thumb: String,
}

/// Picture tiles for the fantasy textures, in the recipe's colors.
pub fn fantasy_tiles(recipe: &Recipe) -> Vec<TextureTile> {
    use crate::paint::fantasy as Fz;
    Fz::TEXTURES
        .par_iter()
        .map(|t| {
            let mut r = recipe.clone();
            r.background.texture = t.id.into();
            if recipe.background.texture != t.id {
                r.background.colors = None;
                r.background.color_mode = String::new();
                r.background.detail_amount = None;
            }
            let rgb = Fz::paint(t.id, &r.texture_colors(), 256, 7);
            let img = Fz::background(&rgb, 256, 0, recipe.background.brightness.clamp(0.3, 2.0));
            TextureTile {
                id: t.id.into(),
                label: t.label.into(),
                desc: t.desc.into(),
                detail_name: t.detail_name.into(),
                has_detail2: t.has_detail2,
                natural: t.natural,
                best: Fz::best_sets(t.id).iter().map(|c| format!("fantasy-{c}")).collect(),
                thumb: thumb(&img),
            }
        })
        .collect()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TextureColorsOut {
    pub base: String,
    pub dark: String,
    pub detail: String,
    pub detail2: String,
    pub detail_amount: f32,
}

/// The colors the current fantasy texture is painted with (for the pickers).
pub fn texture_colors(recipe: &Recipe) -> TextureColorsOut {
    let c = recipe.texture_colors();
    TextureColorsOut { base: to_hex(c.base), dark: to_hex(c.dark), detail: to_hex(c.detail), detail2: to_hex(c.detail2), detail_amount: c.detail_amount }
}

/// The casting, experience and AA bar colors when none is picked, for the swatches.
pub fn bar_defaults(recipe: &Recipe) -> Vec<String> {
    crate::features::tints::default_bar_colors(recipe).into_iter().map(to_hex).collect()
}

/// The four tones (dark to highlight) of each metal choice, for swatches.
pub fn metal_tones(recipe: &Recipe, choices: &[String]) -> Vec<Vec<String>> {
    choices.iter().map(|c| recipe.metal_tones(c).iter().map(|t| to_hex((t[0].round() as u8, t[1].round() as u8, t[2].round() as u8))).collect()).collect()
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackgroundTile {
    pub id: String,
    pub label: String,
    pub desc: String,
    pub seed: u64,
    pub thumb: String,
}

/// Picture tiles for the background choices, in the recipe's colors.
pub fn background_tiles(recipe: &Recipe) -> Vec<BackgroundTile> {
    use crate::paint::neon as N;
    let remap = recipe.palette.remap();
    let bright = recipe.background.brightness.clamp(0.3, 2.0);
    let tile = |mut img: RgbaImage| {
        remap.grey_background(&mut img);
        remap.remap_image(&mut img, |_, _| true);
        thumb(&img)
    };
    let mut v = vec![BackgroundTile {
        id: "plain".into(),
        label: "Plain".into(),
        desc: "A flat color that matches your palette".into(),
        seed: 0,
        thumb: tile(N::paint_plain(0, bright)),
    }];
    let presets = N::nebula_presets();
    let imgs: Vec<RgbaImage> = presets.par_iter().map(|p| N::paint_background(1024, 0, p.seed, bright, &p.look)).collect();
    for (p, img) in presets.iter().zip(imgs) {
        v.push(BackgroundTile { id: p.id.into(), label: p.label.into(), desc: p.desc.into(), seed: p.seed, thumb: tile(img) });
    }
    v
}

/// The cursor set a recipe would build ("" = the game's own).
pub fn cursor_preview(recipe: &Recipe) -> String {
    use crate::features::cursors as C;
    C::recipe_cursors(recipe).map(|all| image_url(C::sheet_of(&all))).unwrap_or_default()
}

#[derive(Serialize)]
pub struct RingInfo {
    pub id: String,
    pub label: String,
}

pub fn ring_list() -> Vec<RingInfo> {
    let mut v = vec![
        RingInfo { id: "stock".into(), label: "Game's own".into() },
        RingInfo { id: "plasma".into(), label: "Neon plasma (con colored)".into() },
        RingInfo { id: "halo".into(), label: "Halo (con-colored disc, beaded rim)".into() },
    ];
    for (k, l, _, _) in crate::features::ring::CLASS_RINGS {
        v.push(RingInfo { id: format!("class:{k}"), label: l.into() });
    }
    v
}

/// On-the-ground look of a ring (tinted yellow like a "difficult" con); a
/// class ring as an animated PNG of its whole loop.
pub fn ring_preview(style: &str) -> Option<String> {
    use crate::features::ring as R;
    if style == "halo" {
        return Some(image_url(R::ring_preview_in(&R::halo_frame(), 160, (255, 214, 40), R::DISC)));
    }
    if let Some(k) = style.strip_prefix("class:") {
        // the whole loop, moving the way it does in game
        let frames: Vec<RgbaImage> = R::class_ring_frames(k, None).par_iter().map(|t| R::ring_preview(t, 160, (255, 214, 40))).collect();
        if frames.is_empty() {
            return None;
        }
        return Some(png_data_url(&crate::preview::apng(&frames, R::FRAME_MS)));
    }
    let tex = if style == "plasma" {
        R::plasma_frame(0, 1)
    } else {
        return None;
    };
    Some(image_url(R::ring_preview(&tex, 160, (255, 214, 40))))
}
