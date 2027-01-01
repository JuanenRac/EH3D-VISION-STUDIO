// =============================================================================
// EH3D-VISION-STUDIO - tests/two_scales.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! A measurement never takes its millimetres from a source that is not the one a person believes.

use eh3d_vision_studio::boardaim::{check, AimSettings};
use eh3d_vision_studio::config::Config;
use eh3d_vision_studio::lang::Lang;
use eh3d_vision_studio::window::Window;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn scratch(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("eh3d_vision_scales_{}_{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_eh3d-vision"))
        .args(args)
        .current_dir(dir)
        .env_remove("EH3D_VISION_CONFIG")
        .output()
        .expect("the program starts")
}

/// A light picture of 300 by 200 pixels with dark discs, each given as its centre and its radius.
fn discs(places: &[(i64, i64, i64)]) -> Vec<u8> {
    let (w, h) = (300i64, 200i64);
    let mut bytes = format!("P5\n{w} {h}\n255\n").into_bytes();
    for y in 0..h {
        for x in 0..w {
            let inside = places
                .iter()
                .any(|&(cx, cy, r)| (x - cx).pow(2) + (y - cy).pow(2) <= r * r);
            bytes.push(if inside { 20 } else { 220 });
        }
    }
    bytes
}

#[test]
fn find_refuses_a_known_size_when_the_marks_have_different_sizes() {
    let dir = scratch("known");
    fs::write(
        dir.join("mixed.pgm"),
        discs(&[(60, 60, 10), (200, 120, 18)]),
    )
    .unwrap();
    let o = run(&dir, &["find", "mixed.pgm", "--known-mm", "1"]);
    assert_eq!(o.status.code(), Some(1), "{o:?}");
    assert!(
        String::from_utf8_lossy(&o.stderr).contains("different diameters"),
        "{o:?}"
    );
    fs::write(dir.join("same.pgm"), discs(&[(60, 60, 10), (200, 120, 10)])).unwrap();
    let o = run(&dir, &["find", "same.pgm", "--known-mm", "1"]);
    assert!(o.status.success(), "{o:?}");
}

#[test]
fn the_window_says_when_the_field_and_the_scale_set_by_hand_differ() {
    let dir = scratch("window");
    fs::write(dir.join("one.pgm"), discs(&[(60, 60, 10)])).unwrap();
    let cfg = Config {
        mm_per_px: 0.5,
        known_mm: 2.0,
        ..Config::default()
    };
    let mut w = Window::new(Lang::En, cfg, None);
    assert!(w.open_image(&dir.join("one.pgm")));
    assert!(w.detect(), "{:?}", w.status);
    w.selected = Some(0);
    assert!(w.calibrate_selected(), "{:?}", w.status);
    let line = w.scale_line();
    assert!(
        line.contains("marks 0.") && line.contains("parts 0.5"),
        "{line}"
    );
}

#[test]
fn the_turns_of_an_alignment_have_a_limit_of_their_own() {
    let mut cfg = Config::default();
    assert_eq!(cfg.aim_settings().max_total_deg, 10.0);
    cfg.align_max_total_deg = 3.0;
    assert_eq!(cfg.aim_settings().max_total_deg, 3.0);
    for bad in [0.0, 181.0, f64::NAN] {
        let aim = AimSettings {
            max_total_deg: bad,
            ..AimSettings::default()
        };
        assert_eq!(check(&aim).unwrap_err().key, Some("align_max_total_deg"));
    }
}
