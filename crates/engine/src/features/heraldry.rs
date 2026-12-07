//! Heraldry trim on the game's windows: metal title bars with a scrollwork
//! panel and a slowly pulsing gem (from the Heraldry skin).

use crate::build::Builder;
use crate::img::ops;
use crate::paint::heraldry::{self as H, Cap, TitleStyle};
use anyhow::Result;
use image::RgbaImage;

const TITLE_FRAMES: u32 = 24;
const TITLE_MS: u32 = 120; // the gem pulses once every ~2.9 s

/// A dark piece of the window material for the title panel. Uses your
/// fantasy background when you have one, otherwise the texture your colors
/// suggest.
fn panel(b: &Builder) -> RgbaImage {
    use crate::paint::fantasy as Fz;
    let r = &b.recipe;
    let seed = if r.background.material == "fantasy" { r.background.seed } else { 7 };
    let rgb = Fz::paint(&r.background.texture, &r.texture_colors(), 1024, seed);
    let tile = Fz::background(&rgb, 1024, 0, 1.0);
    let mut p = ops::crop(&tile, 37, 211, 256, 16);
    for q in p.pixels_mut() {
        for c in 0..3 {
            q[c] = (q[c] as f32 * 0.55 + 0.5) as u8;
        }
    }
    p
}

pub fn metal_titles(b: &mut Builder) -> Result<()> {
    const T: &str = "eqlf_metal_titles.tga";
    let metal_id = b.recipe.trim_metal();
    let gem = crate::color::parse_hex(&b.recipe.palette.accent).unwrap_or((220, 36, 36));
    let pan = panel(b);
    let st = TitleStyle { metal: H::metal(&metal_id), gem: [gem.0 as f32, gem.1 as f32, gem.2 as f32], panel: &pan };
    let mut tex = RgbaImage::new(512, 256);
    let band = H::title_band(256, Cap::Middle, 1.0, &st);
    ops::blit(&mut tex, &band, 0, 0);
    ops::blit(&mut tex, &band, 256, 0);
    let mut pos: Vec<(u32, Vec<(u32, u32)>)> = vec![];
    for (cw, y0) in [(14u32, 16u32), (13, 112)] {
        let per_row = 512 / cw;
        let caps: Vec<RgbaImage> = {
            use rayon::prelude::*;
            (0..TITLE_FRAMES)
                .into_par_iter()
                .map(|i| {
                    let g = 0.82 + 0.36 * (0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / TITLE_FRAMES as f32).cos());
                    H::title_band(cw, Cap::Left, g, &st)
                })
                .collect()
        };
        let mut v = vec![];
        for (i, cap) in caps.iter().enumerate() {
            let (x, y) = ((i as u32 % per_row) * cw, y0 + (i as u32 / per_row) * 16);
            ops::blit(&mut tex, cap, x as i64, y as i64);
            v.push((x, y));
        }
        pos.push((cw, v));
    }
    ops::blit(&mut tex, &H::title_band(14, Cap::Right, 1.0, &st), 0, 208);
    ops::blit(&mut tex, &H::title_band(13, Cap::Right, 1.0, &st), 16, 208);
    // exact colors: the metal and gem are already what you picked
    b.in_part("titles", |b| b.register_texture(T, tex, false))?;
    let t = T.to_string();
    b.retarget("A_RoundedFrameTitleMiddle", &[(t.clone(), 0, 0, 256, 16, 1000)]);
    b.retarget("A_WindowTitleMiddle", &[(t.clone(), 0, 0, 256, 16, 1000)]);
    for (name, (cw, p)) in ["A_RoundedFrameTitleLeft", "A_WindowTitleLeft"].iter().zip(&pos) {
        b.retarget(name, &p.iter().map(|(x, y)| (t.clone(), *x, *y, *cw, 16, TITLE_MS)).collect::<Vec<_>>());
    }
    b.retarget("A_RoundedFrameTitleRight", &[(t.clone(), 0, 208, 14, 16, 1000)]);
    b.retarget("A_WindowTitleRight", &[(t.clone(), 16, 208, 13, 16, 1000)]);
    b.say(format!("metal title bars: {metal_id} rims, scrollwork panel, pulsing gem ({TITLE_FRAMES} frames)"));
    Ok(())
}
