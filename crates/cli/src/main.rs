//! eqlforge-cli — command line front end for the engine.
//!
//!   eqlforge-cli detect
//!   eqlforge-cli build <game folder> [recipe.json] [--out DIR] [--palette ID] [--name NAME]
//!   eqlforge-cli recipe                      (print the default recipe)
//!   eqlforge-cli presets                     (list palette presets)
//!   eqlforge-cli backup <game folder> [label]
//!   eqlforge-cli backups <game folder>

use anyhow::{bail, Context, Result};
use eqlforge_engine::{install, recipe, settings, Recipe};
use std::path::PathBuf;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(String::as_str).unwrap_or("help");
    match cmd {
        "detect" => {
            for i in install::detect() {
                println!("{}  ok={} skins={} forged={:?} chars={:?}", i.path.display(), i.ok, i.skins.len(), i.forged, i.characters);
            }
        }
        "recipe" => println!("{}", Recipe::default().to_json()),
        "presets" if args.get(1).is_some_and(|a| a == "--json") => println!("{}", serde_json::to_string_pretty(&recipe::palette_presets())?),
        "presets" => {
            for p in recipe::palette_presets() {
                println!("{:18} {:14} {:8} main {} accent {}", p.id, p.name, p.group, p.main, p.accent);
            }
        }
        "build" => {
            let game = PathBuf::from(args.get(1).context("give the game folder")?);
            let mut r = Recipe::default();
            let mut out = None;
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--out" => {
                        out = Some(PathBuf::from(&args[i + 1]));
                        i += 1;
                    }
                    "--palette" => {
                        let p = recipe::palette_presets().into_iter().find(|p| p.id == args[i + 1]).context("unknown palette")?;
                        let kind = match p.group.as_str() { "Neon" => "neon", "Fantasy" => "fantasy", _ => "classic" };
                        r.starting_look(kind, Some(&p));
                        if let Some(t) = recipe::class_texture(&p.id) {
                            r.background.texture = t.into();
                        }
                        i += 1;
                    }
                    "--name" => {
                        r.name = args[i + 1].clone();
                        i += 1;
                    }
                    "--look" => {
                        let pr = recipe::palette_presets().into_iter().find(|p| p.id == r.palette.preset);
                        r.starting_look(&args[i + 1], pr.as_ref());
                        i += 1;
                    }
                    f if f.ends_with(".json") => r = Recipe::from_json(&std::fs::read_to_string(f)?)?,
                    f => bail!("unknown argument {f}"),
                }
                i += 1;
            }
            let rep = eqlforge_engine::build(&game, &r, out, &mut |f, m| eprintln!("[{:3.0}%] {m}", f * 100.0))?;
            for l in &rep.log {
                eprintln!("  {l}");
            }
            for w in &rep.warnings {
                eprintln!("  WARNING: {w}");
            }
            for s in &rep.skipped {
                eprintln!("  NOT APPLIED: {s}");
            }
            println!("wrote {} files to {} (game UI {})", rep.files, rep.folder.display(), rep.game_ui.as_deref().unwrap_or("?"));
        }
        "theme" => {
            // a prebuilt theme's recipe, as Add a prebuilt theme makes it
            let id = args.get(1).context("give a theme id, e.g. neon-purple or fantasy-wizard")?;
            let r = eqlforge_engine::recipe::theme_recipe(id).context("no such theme")?;
            println!("{}", serde_json::to_string_pretty(&r)?);
        }
        "closeup" => {
            let game = PathBuf::from(args.get(1).context("give the game folder")?);
            let kind = args.get(2).context("give icons, slots or art")?;
            let out = args.get(3).context("give an output .png")?;
            let mut r = Recipe::default();
            if let Some(p) = args.get(4) {
                r = Recipe::from_json(&std::fs::read_to_string(p)?)?;
            }
            std::fs::write(out, eqlforge_engine::closeup_png(&game, &r, kind)?)?;
        }
        "launcher" => {
            let game = PathBuf::from(args.get(1).context("give the game folder")?);
            println!("{:?}", eqlforge_engine::launch::find(&game));
        }
        "preview" => {
            let game = PathBuf::from(args.get(1).context("give the game folder")?);
            let out = args.get(2).context("give an output .png")?;
            let mut r = Recipe::default();
            if let Some(p) = args.get(3) {
                if p.ends_with(".json") {
                    r = Recipe::from_json(&std::fs::read_to_string(p)?)?;
                } else if let Some(pr) = recipe::palette_presets().into_iter().find(|x| &x.id == p) {
                    let kind = match pr.group.as_str() { "Neon" => "neon", "Fantasy" => "fantasy", _ => "classic" };
                    r.starting_look(kind, Some(&pr));
                    if let Some(t) = recipe::class_texture(&pr.id) {
                        r.background.texture = t.into();
                    }
                } else {
                    r.starting_look(p, None);
                }
            }
            let t = std::time::Instant::now();
            std::fs::write(out, eqlforge_engine::preview_png(&game, &r)?)?;
            eprintln!("preview in {} ms", t.elapsed().as_millis());
        }
        "ring" => {
            use eqlforge_engine::features::ring;
            let key = args.get(1).context("give a class key")?;
            let out = args.get(2).context("give an output .png")?;
            let t = std::time::Instant::now();
            let frames = match key.as_str() {
                "halo" => vec![ring::halo_frame()],
                "plasma" => vec![ring::plasma_frame(0, 1)],
                k => ring::class_ring_frames(k, None),
            };
            eprintln!("{} frames in {} ms", frames.len(), t.elapsed().as_millis());
            let band = if key == "halo" { ring::DISC } else { ring::BAND };
            let pv = ring::ring_preview_in(&frames[0], 256, (255, 220, 40), band);
            let mut sheet = image::RgbaImage::new(512, 256);
            image::imageops::overlay(&mut sheet, &frames[0], 0, 0);
            image::imageops::overlay(&mut sheet, &pv, 256, 0);
            sheet.save(out)?;
        }
        "export-zip" | "share" | "import" => {
            use eqlforge_engine::share;
            let a = |i: usize| args.get(i).cloned().context("missing argument");
            if cmd == "import" {
                let i = share::import_any(std::path::Path::new(&a(1)?), &std::env::temp_dir().join("eqlf-cli-lib"))?;
                println!("{} '{}' preview={} image={:?}", i.kind, i.recipe.name, i.preview_png.is_some(), i.recipe.background.image);
                return Ok(());
            }
            let game = PathBuf::from(a(1)?);
            let r = Recipe::from_json(&std::fs::read_to_string(a(2)?)?)?;
            let out = PathBuf::from(a(3)?);
            if cmd == "share" {
                let pv = eqlforge_engine::preview_png(&game, &r).ok();
                share::export_share(&r, pv.as_deref(), &out)?;
            } else {
                let (k, s) = share::export_ui_zip(&game, &r, &out, &mut |_, _| {})?;
                println!("kept {k}, skipped {s}");
            }
            println!("wrote {} ({} KB)", out.display(), std::fs::metadata(&out)?.len() / 1024);
        }
        "fantasy" => {
            use eqlforge_engine::paint::fantasy as Fz;
            let out = args.get(1).context("give an output .png")?;
            let n: usize = args.get(2).and_then(|v| v.parse().ok()).unwrap_or(512);
            let mut sheet = image::RgbaImage::new(260 * 5, 260 * 2);
            for (i, t) in Fz::TEXTURES.iter().enumerate() {
                let tt = std::time::Instant::now();
                let rgb = Fz::paint(t.id, &t.original, n, 7);
                let img = Fz::background(&rgb, n, 0, 1.0);
                eprintln!("{} {} ms", t.id, tt.elapsed().as_millis());
                let crop = image::imageops::crop_imm(&img, 0, 0, 256.min(n as u32), 256.min(n as u32)).to_image();
                image::imageops::overlay(&mut sheet, &crop, 260 * (i as i64 % 5), 260 * (i as i64 / 5));
            }
            sheet.save(out)?;
        }
        "bgtiles" => {
            use eqlforge_engine::paint::neon as N;
            let out = args.get(1).context("give an output .png")?;
            let presets = N::nebula_presets();
            let mut sheet = image::RgbaImage::new(260 * (presets.len() as u32 + 1), 280);
            image::imageops::overlay(&mut sheet, &image::imageops::resize(&N::paint_plain(0, 1.0), 256, 256, image::imageops::FilterType::Nearest), 0, 0);
            for (i, p) in presets.iter().enumerate() {
                let img = N::paint_background(1024, 0, p.seed, 1.0, &p.look);
                let crop = image::imageops::crop_imm(&img, 0, 0, 512, 512).to_image();
                let small = image::imageops::resize(&crop, 256, 256, image::imageops::FilterType::Triangle);
                image::imageops::overlay(&mut sheet, &small, 260 * (i as i64 + 1), 0);
            }
            sheet.save(out)?;
        }
        "backup" => {
            let game = PathBuf::from(args.get(1).context("give the game folder")?);
            let s = settings::create_snapshot(&game, args.get(2).map(String::as_str).unwrap_or("Manual backup"), false)?;
            println!("snapshot {} ({} files, {} bytes)", s.id, s.files.len(), s.bytes);
        }
        "backups" => {
            let game = PathBuf::from(args.get(1).context("give the game folder")?);
            for s in settings::list_snapshots(&game)? {
                println!("{}  {}  {} files{}", s.id, s.label, s.files.len(), if s.automatic { "  (auto)" } else { "" });
            }
        }
        "retarget" => {
            // point a built UI folder at a new name, as renaming a UI does
            let dir = PathBuf::from(args.get(1).context("give the UI folder")?);
            let name = args.get(2).context("give the new name")?;
            eqlforge_engine::library::retarget_folder(&dir, name)?;
            println!("{} now says {name}", dir.display());
        }
        _ => println!("usage: eqlforge-cli detect | recipe | presets | build <game> [recipe.json] [--out DIR] [--palette ID] [--name N] [--look default|classic|fantasy|neon] | backup <game> [label] | backups <game> | retarget <ui folder> <name>"),
    }
    Ok(())
}
