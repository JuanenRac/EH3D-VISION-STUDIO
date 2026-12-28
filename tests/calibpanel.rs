// =============================================================================
// EH3D-VISION-STUDIO - tests/calibpanel.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The calibration step by step of the window, without a screen and with the simulated camera: the steps in order, the refusals, the files and the lines in the eight languages.

use std::fs;
use std::path::PathBuf;

use eh3d_vision_studio::config::Config;
use eh3d_vision_studio::lang::{Lang, Msg};
use eh3d_vision_studio::window::{Status, Window};

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("eh3dv_calib_{name}_{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn window() -> Window {
    let mut cfg = Config::default();
    cfg.set("capture_backend", "sim").unwrap();
    Window::new(Lang::En, cfg, None)
}

fn type_distance(w: &mut Window, text: &str) {
    let index = w
        .fields
        .iter()
        .position(|f| f.key == "calib_check_mm")
        .unwrap();
    assert!(w.set_field(index, text.to_string()));
}

#[test]
fn the_steps_give_a_calibration_of_the_simulator_and_its_file() {
    let dir = folder("steps");
    let mut w = window();
    assert_eq!(w.calib_lines().len(), 1);
    assert!(!w.calib_find());
    assert!(!w.calib_fit());
    assert!(!w.calib_save(&dir.join("early.cal")));
    assert!(w.calib_take(), "{:?}", w.status);
    assert!(w.calib_find(), "{:?}", w.status);
    assert!(!w.calib_fit());
    assert!(w.calib.measure_asked, "{:?}", w.status);
    assert!(w.calib_lines().iter().any(|l| l.contains("type it above")));
    type_distance(&mut w, "30");
    assert!(w.calib_fit(), "{:?}", w.status);
    let lines = w.calib_lines();
    for step in [
        "1/5",
        "2/5",
        "3/5",
        "4/5",
        "5/5",
        "not valid for a real one",
    ] {
        assert!(lines.iter().any(|l| l.contains(step)), "{step}: {lines:?}");
    }
    let file = dir.join("sim.cal");
    assert!(w.calib_save(&file), "{:?}", w.status);
    assert!(fs::read_to_string(&file)
        .unwrap()
        .contains("evidence = simulator"));
    // a file that exists is left as it is unless `replace_output` says so
    assert!(!w.calib_save(&file));
    assert!(matches!(w.status, Status::Failed(_)));
    // another distance is another judgement, and another picture starts again
    type_distance(&mut w, "31");
    assert!(w.calib.result.is_none());
    assert!(w.calib_take());
    assert!(w.calib.found.is_none());
}

#[test]
fn a_fit_without_a_distance_is_accepted_only_when_the_person_says_so() {
    let mut w = window();
    assert!(w.calib_take() && w.calib_find());
    w.set_calib_unchecked(true);
    assert!(w.calib_fit(), "{:?}", w.status);
    assert!(w.calib.result.as_ref().is_some_and(|c| !c.verified));
    w.set_calib_unchecked(false);
    assert!(w.calib.result.is_none());
}

#[test]
fn the_open_picture_is_used_as_a_picture_and_the_card_is_written() {
    let dir = folder("open");
    let mut w = window();
    assert!(!w.calib_use_open());
    assert_eq!(w.status, Status::NeedImage);
    let card = dir.join("board.svg");
    assert!(w.calib_save_card(&card), "{:?}", w.status);
    assert!(fs::read_to_string(&card).unwrap().contains("<svg"));
    let flat = dir.join("flat.pgm");
    let mut bytes = b"P5\n64 48\n255\n".to_vec();
    bytes.extend(std::iter::repeat_n(200u8, 64 * 48));
    fs::write(&flat, bytes).unwrap();
    assert!(w.open_image(&flat));
    assert!(w.calib_use_open());
    assert_eq!(
        w.calib.picture.as_ref().map(|p| p.evidence),
        Some("picture")
    );
    assert!(!w.calib_find());
    assert!(matches!(w.status, Status::Failed(_)));
    // the open picture is never written over
    assert!(!w.calib_save_card(&flat));
    assert_eq!(w.status, Status::SameFile);
}

#[test]
fn a_configuration_that_could_not_be_read_stops_the_camera_and_the_files() {
    let dir = folder("config");
    let mut w = Window::new(Lang::En, Config::default(), Some("broken".into()));
    assert!(!w.calib_take());
    assert!(!w.calib_save_card(&dir.join("board.svg")));
    assert!(!dir.join("board.svg").exists());
}

#[test]
fn every_text_of_the_panel_is_in_the_eight_languages() {
    for m in [
        Msg::CalibTitle,
        Msg::CalibCard,
        Msg::CalibTake,
        Msg::CalibUseOpen,
        Msg::CalibFind,
        Msg::CalibFit,
        Msg::CalibSave,
        Msg::CalibCheck,
        Msg::CalibUnchecked,
        Msg::CalibMeasure,
    ] {
        for l in Lang::ALL {
            assert!(!m.tr(l).is_empty());
            if l != Lang::En {
                assert_ne!(m.tr(l), m.tr(Lang::En), "{m:?} in {}", l.code());
            }
        }
    }
}
