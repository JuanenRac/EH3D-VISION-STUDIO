// =============================================================================
// EH3D-VISION-STUDIO - tests/config_applies.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The search keys of `vision.cfg` are used by the command line as the window uses them.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn scratch(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("eh3d_vision_config_{}_{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Runs the command line in `dir` and gives what it printed; the command must end well.
fn run(dir: &Path, args: &[&str]) -> String {
    let o = Command::new(env!("CARGO_BIN_EXE_eh3d-vision"))
        .args(args)
        .current_dir(dir)
        .env_remove("EH3D_VISION_CONFIG")
        .output()
        .expect("the program starts");
    assert!(
        o.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8_lossy(&o.stdout).replace('\r', "")
}

/// One light disc of 30 pixels of diameter, of grey `disc`, on a ground of grey 30.
fn light_disc(dir: &Path, disc: u8) {
    let (w, h) = (90usize, 70usize);
    let mut bytes = format!("P5\n{w} {h}\n255\n").into_bytes();
    for y in 0..h {
        for x in 0..w {
            let d = (x as f64 - 40.0).hypot(y as f64 - 35.0);
            bytes.push(if d <= 15.0 { disc } else { 30 });
        }
    }
    fs::write(dir.join("disc.pgm"), bytes).unwrap();
}

fn config(dir: &Path, text: &str) {
    fs::write(dir.join("vision.cfg"), text).unwrap();
}

#[test]
fn find_uses_the_polarity_the_range_and_the_threshold_of_the_file() {
    let dir = scratch("find");
    light_disc(&dir, 220);
    // dark marks by default: the light disc is not one
    assert!(run(&dir, &["find", "disc.pgm"]).contains("no marks found"));
    config(&dir, "polarity = light\n");
    assert!(run(&dir, &["find", "disc.pgm"]).starts_with("1: ("));
    config(&dir, "polarity = light\nmin_diameter = 40\n");
    assert!(run(&dir, &["find", "disc.pgm"]).contains("no marks found"));
    // an option still comes before the file
    assert!(run(&dir, &["find", "disc.pgm", "--min-diam", "8"]).starts_with("1: ("));
    config(&dir, "polarity = light\nthreshold = 240\n");
    assert!(run(&dir, &["find", "disc.pgm"]).contains("no marks found"));
    fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn measure_takes_the_polarity_of_the_file() {
    let dir = scratch("measure");
    light_disc(&dir, 220);
    config(&dir, "polarity = light\nmm_per_px = 0.1\n");
    let from_file = run(&dir, &["measure", "disc.pgm"]);
    config(&dir, "mm_per_px = 0.1\n");
    let from_option = run(&dir, &["measure", "disc.pgm", "--light"]);
    assert_eq!(from_file, from_option);
    fs::remove_dir_all(&dir).unwrap();
}
