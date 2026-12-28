// =============================================================================
// EH3D-VISION-STUDIO - src/charuco/guide.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The calibration of the camera step by step, in the language asked for: the board, the camera of `vision.cfg`, a picture, the corners and the fit. With the simulated camera
//! (`capture_backend = sim`) the board is put in front of it, so the whole path can be walked with no camera and no paper; what comes out then has the evidence `simulator` and is refused for
//! a real camera. It asks nothing and waits for nothing: a step that fails ends the guide with its error, and the person runs it again once it is put right.

use super::detect::detect;
use super::solve::{calibrate, Calibration, Settings};
use super::{render, view_flat, BoardSpec, Dictionary};
use crate::capture::sim::Scene;
use crate::capture::source::{open, source, take};
use crate::capture::{CapError, Code};
use crate::config::Config;
use crate::image::Gray;
use crate::lang::{Lang, Msg};

/// The share of the picture of the simulated camera that its board takes.
const SIM_SHARE: f64 = 0.75;

fn bad_board(why: String) -> CapError {
    CapError::with_key(Code::CalibFewCorners, "calib_squares_x", why)
}

/// The camera that gave a picture of the board and the picture.
pub struct Shot {
    pub gray: Gray,
    pub camera: String,
    pub backend: &'static str,
    /// `camera` or `simulator`.
    pub evidence: &'static str,
}

/// One picture from the camera of `vision.cfg`; the simulated camera has its board put in front of it. `opened` is told the camera before the picture is asked for.
pub fn take_picture(
    cfg: &Config,
    opened: &mut dyn FnMut(&str, &str, &str),
) -> Result<Shot, CapError> {
    let spec: BoardSpec = cfg.board_spec();
    let dict = Dictionary::for_board(&spec).map_err(bad_board)?;
    let mut src = source(cfg)?;
    let backend = src.backend.name();
    let mut cam = open(cfg, src.backend.as_mut())?;
    let evidence = cam.evidence();
    let camera = cam.info().name.clone();
    opened(&camera, backend, evidence);
    if let Some(world) = &src.world {
        let (w, h) = (cam.format().width as usize, cam.format().height as usize);
        let (bw, bh) = spec.size_mm();
        let px_per_mm = SIM_SHARE * (w as f64 / bw).min(h as f64 / bh);
        let view = view_flat(&spec, px_per_mm, 3.0, w as f64 / 2.0, h as f64 / 2.0);
        let board = render(&spec, &dict, &view, w, h, 0, 1).map_err(bad_board)?;
        world.lock().unwrap_or_else(|e| e.into_inner()).scene = Scene::Picture(board);
    }
    let frame = take(cfg, backend, cam.as_mut());
    cam.close();
    Ok(Shot {
        gray: frame?.luma,
        camera,
        backend,
        evidence,
    })
}

/// Walks the steps and gives the calibration; every step says itself through `say`.
pub fn run(
    cfg: &Config,
    settings: &Settings,
    lang: Lang,
    say: &mut dyn FnMut(&str),
) -> Result<Calibration, CapError> {
    let spec: BoardSpec = cfg.board_spec();
    let dict = Dictionary::for_board(&spec).map_err(bad_board)?;
    say(&Msg::GuideBoard.with(
        lang,
        &[
            &spec.cols.to_string(),
            &spec.rows.to_string(),
            &spec.square_mm.to_string(),
        ],
    ));

    let shot = take_picture(cfg, &mut |camera, backend, evidence| {
        say(&Msg::GuideCamera.with(lang, &[camera, backend, evidence]));
    })?;
    let evidence = shot.evidence;
    say(&Msg::GuidePicture.with(lang, &[&shot.gray.w.to_string(), &shot.gray.h.to_string()]));

    let found = detect(&shot.gray, &spec, &dict)?;
    say(&Msg::GuideCorners.with(lang, &[&found.corners.len().to_string()]));

    let cal = calibrate(&found, &spec, settings)
        .inspect_err(|e| {
            if e.code == Code::CalibUnverified {
                let row = (spec.cols.saturating_sub(2)) as f64 * spec.square_mm;
                say(&Msg::GuideMeasure.with(lang, &[&row.to_string()]));
            }
        })?
        .with_evidence(evidence)?;
    say(&Msg::GuideFit.with(
        lang,
        &[
            &format!("{:.5}", cal.mm_per_px),
            &format!("{:.3}", cal.rms_px),
        ],
    ));
    if evidence != "camera" {
        say(Msg::GuideNotACamera.tr(lang));
    }
    Ok(cal)
}
