// =============================================================================
// EH3D-VISION-STUDIO - tests/exit_codes.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! A picture in which nothing is found is not a good one: the search is a check that was not passed, and it ends with 1.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("eh3d_vision_exit_{}_{tag}", std::process::id()));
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

/// A picture of 64 by 48 pixels of one grey: nothing is in it.
fn flat(dir: &Path, name: &str) {
    let mut bytes = b"P5\n64 48\n255\n".to_vec();
    bytes.extend(vec![120u8; 64 * 48]);
    fs::write(dir.join(name), bytes).unwrap();
}

#[test]
fn a_search_that_finds_nothing_is_a_check_that_was_not_passed() {
    let dir = scratch("search");
    flat(&dir, "flat.pgm");
    for command in ["find", "rings", "squares", "crosses"] {
        let o = run(&dir, &[command, "flat.pgm"]);
        assert_eq!(o.status.code(), Some(1), "{command}: {o:?}");
        // the mark in front of the message inside the program never reaches the output
        assert!(
            String::from_utf8_lossy(&o.stderr).starts_with("error: no "),
            "{command}: {o:?}"
        );
    }
    let o = run(&dir, &["crosses", "flat.pgm", "--turned"]);
    assert_eq!(o.status.code(), Some(1), "{o:?}");
}

#[test]
fn a_folder_with_no_mark_in_any_picture_is_a_check_that_was_not_passed() {
    let dir = scratch("batch");
    let pictures = dir.join("pictures");
    fs::create_dir_all(&pictures).unwrap();
    flat(&pictures, "a.pgm");
    flat(&pictures, "b.pgm");
    let o = run(&dir, &["batch", "pictures", "--report", "r.csv"]);
    assert_eq!(o.status.code(), Some(1), "{o:?}");
    // the report is written all the same
    assert!(dir.join("r.csv").exists());
}
