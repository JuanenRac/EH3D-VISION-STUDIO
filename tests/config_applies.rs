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

/// Runs a search that finds nothing: it ends with the code of a check that was not passed, and gives what it printed.
fn nothing(dir: &Path, args: &[&str]) -> String {
    let o = Command::new(env!("CARGO_BIN_EXE_eh3d-vision"))
        .args(args)
        .current_dir(dir)
        .env_remove("EH3D_VISION_CONFIG")
        .output()
        .expect("the program starts");
    assert_eq!(
        o.status.code(),
        Some(2),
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
    assert!(nothing(&dir, &["find", "disc.pgm"]).contains("no marks found"));
    config(&dir, "polarity = light\n");
    assert!(run(&dir, &["find", "disc.pgm"]).starts_with("1: ("));
    config(&dir, "polarity = light\nmin_diameter = 40\n");
    assert!(nothing(&dir, &["find", "disc.pgm"]).contains("no marks found"));
    // an option still comes before the file
    assert!(run(&dir, &["find", "disc.pgm", "--min-diam", "8"]).starts_with("1: ("));
    config(&dir, "polarity = light\nthreshold = 240\n");
    assert!(nothing(&dir, &["find", "disc.pgm"]).contains("no marks found"));
    // the millimetres of a pixel of the file put the mark in millimetres from the centre; without them there are only pixels
    config(&dir, "polarity = light\n");
    assert!(!run(&dir, &["find", "disc.pgm"]).contains("mm from the centre"));
    config(&dir, "polarity = light\nmm_per_px = 0.5\n");
    assert!(run(&dir, &["find", "disc.pgm"]).contains("mm from the centre"));
    // the camera of the file: the simulated one looks at four dark marks of a board 80 by 50 mm at 0.25 mm per pixel
    config(&dir, "capture_backend = sim\nmm_per_px = 0.25\n");
    let seen = run(&dir, &["find", "--camera"]);
    assert_eq!(seen.matches("mm from the centre").count(), 4, "{seen}");
    assert!(seen.contains("(-40.0") && seen.contains("25.0"), "{seen}");
    assert!(run(&dir, &["camera", "list"]).contains("1234:5678:SIM0001@1-1"));
    run(&dir, &["camera", "grab", "--output", "frame.pgm"]);
    assert_eq!(
        run(&dir, &["find", "frame.pgm"]),
        seen,
        "the picture written is the one that was searched"
    );
    // a folder of pictures is a camera too, and none of its pictures is thrown away to settle
    fs::create_dir_all(dir.join("shots")).unwrap();
    fs::copy(dir.join("disc.pgm"), dir.join("shots").join("a.pgm")).unwrap();
    config(
        &dir,
        "polarity = light\ncapture_backend = files\ncapture_folder = shots\n",
    );
    assert!(run(&dir, &["find", "--camera"]).starts_with("1: ("));
    // with no camera backend built in, `auto` is refused: a simulated picture is never used unasked
    config(&dir, "");
    for (args, code) in [
        (&["find", "--camera"][..], 1),
        (&["camera", "list"][..], 1),
        (&["find", "--camera", "disc.pgm"][..], 2),
        (&["camera"][..], 2),
        (&["camera", "grab"][..], 2),
        (&["camera", "film"][..], 2),
        // a language that is not one of the eight is a wrong use, in every command that takes one
        (&["camera", "list", "--lang", "xx"][..], 2),
        (&["charuco", "guide", "--lang", "xx"][..], 2),
        (&["charuco", "card", "--lang", "xx"][..], 2),
        (&["calib-card", "--lang", "xx"][..], 2),
    ] {
        let o = Command::new(env!("CARGO_BIN_EXE_eh3d-vision"))
            .args(args)
            .current_dir(&dir)
            .env_remove("EH3D_VISION_CONFIG")
            .output()
            .expect("the program starts");
        // a program built with the cameras of the system would look for one: that is not tried here
        if !(cfg!(feature = "nokhwa") && code == 1) {
            assert_eq!(o.status.code(), Some(code), "{args:?}");
        }
    }
    // the calibration step by step, with the board in front of the simulated camera
    config(&dir, "capture_backend = sim\n");
    let guide = run(
        &dir,
        &[
            "charuco",
            "guide",
            "--check-mm",
            "30",
            "--output",
            "sim.cal",
            "--lang",
            "es",
        ],
    );
    for step in ["1/5", "2/5", "3/5", "4/5", "5/5", "no vale para una real"] {
        assert!(guide.contains(step), "{step}: {guide}");
    }
    let saved = fs::read_to_string(dir.join("sim.cal")).unwrap();
    assert!(saved.contains("evidence = simulator"), "{saved}");
    // without the distance of the ruler the fit is refused and the guide says what to measure
    let o = Command::new(env!("CARGO_BIN_EXE_eh3d-vision"))
        .args(["charuco", "guide", "--output", "no.cal", "--lang", "en"])
        .current_dir(&dir)
        .env_remove("EH3D_VISION_CONFIG")
        .output()
        .expect("the program starts");
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stdout).contains("about 30 mm"));
    assert!(String::from_utf8_lossy(&o.stderr).contains("calib_unverified"));
    assert!(!dir.join("no.cal").exists());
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
