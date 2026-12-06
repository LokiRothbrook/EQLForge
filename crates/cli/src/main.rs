//! eqlforge — command line front end for the engine.
//!
//!   eqlforge detect
//!   eqlforge build <game folder> [recipe.json] [--out DIR] [--palette ID] [--name NAME]
//!   eqlforge recipe                      (print the default recipe)
//!   eqlforge presets                     (list palette presets)
//!   eqlforge backup <game folder> [label]
//!   eqlforge backups <game folder>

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
                        r.palette = recipe::Palette { preset: p.id, main: p.main, accent: p.accent, light_background: p.light_background };
                        i += 1;
                    }
                    "--name" => {
                        r.name = args[i + 1].clone();
                        i += 1;
                    }
                    "--style" => {
                        r.style = serde_json::from_str(&format!("\"{}\"", args[i + 1]))?;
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
            println!("wrote {} files to {}", rep.files, rep.folder.display());
        }
        "preview" => {
            let game = PathBuf::from(args.get(1).context("give the game folder")?);
            let out = args.get(2).context("give an output .png")?;
            let mut r = Recipe::default();
            if let Some(p) = args.get(3) {
                if p.ends_with(".json") {
                    r = Recipe::from_json(&std::fs::read_to_string(p)?)?;
                } else if let Some(pr) = recipe::palette_presets().into_iter().find(|x| &x.id == p) {
                    r.palette = recipe::Palette { preset: pr.id, main: pr.main, accent: pr.accent, light_background: pr.light_background };
                } else if p == "stock" {
                    r.style = recipe::Style::Stock;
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
            let frames = ring::class_ring_frames(key, None);
            eprintln!("{} frames in {} ms", frames.len(), t.elapsed().as_millis());
            let pv = ring::ring_preview(&frames[0], 256, (255, 220, 40));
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
        _ => println!("usage: eqlforge detect | recipe | presets | build <game> [recipe.json] [--out DIR] [--palette ID] [--name N] [--style neon|stock] | backup <game> [label] | backups <game>"),
    }
    Ok(())
}
