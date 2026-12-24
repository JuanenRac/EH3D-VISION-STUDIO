// =============================================================================
// EH3D-VISION-STUDIO - src/camcli.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// EH3D-VISION-STUDIO - the commands of the camera of vision.cfg: list the cameras, take a picture, and the guided calibration.

use crate::cli_args::{finish, flag, num, switch};
use eh3d_vision_studio::capture::source::{picture, source};
use eh3d_vision_studio::charuco::guide;
use eh3d_vision_studio::charuco::solve::Settings;
use eh3d_vision_studio::config::Config;
use eh3d_vision_studio::image::Gray;
use eh3d_vision_studio::lang::{Lang, Msg};
use eh3d_vision_studio::limit::{write_bytes, write_text};
use eh3d_vision_studio::sim::to_pgm;
use std::path::Path;

/// `--lang`, or else `language` of the configuration file.
fn language(args: &mut Vec<String>, cfg: &Config) -> Result<Lang, String> {
    match flag(args, "--lang")? {
        Some(code) => Lang::from_code(&code)
            .ok_or_else(|| format!("--lang '{code}' is not one of en, es, de, fr, it, ja, zh, pt")),
        None => Ok(Lang::from_setting(&cfg.language)),
    }
}

/// One picture of the camera of the configuration; where it comes from is said on the error output, so that what is printed stays the same as for a file.
pub fn frame(cfg: &Config) -> Result<Gray, String> {
    let (frame, name, backend, evidence) = picture(cfg)?;
    eprintln!(
        "{}",
        Msg::CamFrame.with(
            Lang::from_setting(&cfg.language),
            &[name.as_str(), backend, evidence]
        )
    );
    Ok(frame.luma)
}

/// `camera list` and `camera grab --output FILE.pgm`.
pub fn camera(args: &mut Vec<String>, cfg: &Config) -> Result<(), String> {
    let lang = language(args, cfg)?;
    let replace = switch(args, "--replace") || cfg.replace_output;
    let output = flag(args, "--output")?;
    if args.is_empty() {
        return Err("camera needs list or grab".into());
    }
    match args.remove(0).as_str() {
        "list" => {
            finish(args, 0)?;
            let mut src = source(cfg)?;
            let cameras = src.backend.enumerate()?;
            println!(
                "{}",
                Msg::CamList.with(
                    lang,
                    &[
                        cameras.len().to_string().as_str(),
                        src.backend.name(),
                        src.backend.evidence()
                    ]
                )
            );
            for c in cameras {
                println!("{}  {}", c.id.key(), c.name);
            }
            Ok(())
        }
        "grab" => {
            finish(args, 0)?;
            let path = output.ok_or("camera grab needs --output FILE.pgm")?;
            let img = frame(cfg)?;
            write_bytes(Path::new(&path), &to_pgm(&img), replace)?;
            println!("{}", Msg::CamSaved.with(lang, &[path.as_str()]));
            Ok(())
        }
        other => Err(format!("camera {other}: unknown command (see help)")),
    }
}

/// `charuco guide`: the calibration step by step.
pub fn guided(
    args: &mut Vec<String>,
    cfg: &Config,
    output: Option<String>,
    replace: bool,
) -> Result<(), String> {
    let lang = language(args, cfg)?;
    let mut settings: Settings = cfg.calib_settings();
    if let Some(v) = flag(args, "--check-mm")? {
        settings.check_mm = num(&v, "--check-mm")?;
    }
    if switch(args, "--allow-unchecked") {
        settings.allow_unchecked = true;
    }
    finish(args, 0)?;
    let cal = guide::run(cfg, &settings, lang, &mut |line| println!("{line}"))
        .map_err(|e| format!("{e} ({})", e.text(lang)))?;
    match output {
        Some(path) => {
            write_text(Path::new(&path), &cal.to_text(), replace)?;
            println!("{}", Msg::GuideSaved.with(lang, &[path.as_str()]));
        }
        None => println!("{}", Msg::GuideNotSaved.tr(lang)),
    }
    Ok(())
}
