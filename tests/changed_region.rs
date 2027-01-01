// =============================================================================
// EH3D-VISION-STUDIO - tests/changed_region.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! `diff` and `refcheck` do not count two pictures as the same when one region of changes is as large as a square of `diff_fail_region_px` pixels (40 by 40
//! when nothing is set), however small a share of the picture it is. The pictures are drawn here.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const W: usize = 800;
const H: usize = 600;

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("eh3d-vision-region-{tag}-{}", std::process::id()));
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

fn err(o: &Output) -> String {
    String::from_utf8_lossy(&o.stderr).replace('\r', "")
}

/// A plain board of 800 by 600 pixels with one dark square of `side` pixels (none when 0): a part that is less than one percent of the picture.
fn board(dir: &Path, name: &str, side: usize) -> String {
    let mut data = vec![200u8; W * H];
    for y in 100..100 + side {
        for x in 100..100 + side {
            data[y * W + x] = 40;
        }
    }
    let mut bytes = format!("P5\n{W} {H}\n255\n").into_bytes();
    bytes.extend_from_slice(&data);
    fs::write(dir.join(name), bytes).unwrap();
    name.to_string()
}

#[test]
fn a_missing_part_of_40_by_40_pixels_is_not_the_same_board() {
    let dir = scratch("factory");
    let with = board(&dir, "with.pgm", 40);
    let without = board(&dir, "without.pgm", 0);
    for command in ["diff", "refcheck"] {
        let o = run(&dir, &[command, &with, &without]);
        assert_eq!(o.status.code(), Some(1), "{command}: {}", err(&o));
        assert!(err(&o).contains("1600"), "{command}: {}", err(&o));
    }
}

#[test]
fn a_region_just_under_the_limit_is_left_to_the_share() {
    let dir = scratch("under");
    let with = board(&dir, "with.pgm", 39);
    let without = board(&dir, "without.pgm", 0);
    for command in ["diff", "refcheck"] {
        let o = run(&dir, &[command, &with, &without]);
        assert!(o.status.success(), "{command}: {}", err(&o));
    }
}

#[test]
fn the_side_is_set_on_the_command_line_and_in_the_configuration_file() {
    let dir = scratch("set");
    let small = board(&dir, "small.pgm", 20);
    let large = board(&dir, "large.pgm", 40);
    let without = board(&dir, "without.pgm", 0);
    for command in ["diff", "refcheck"] {
        let o = run(&dir, &[command, &small, &without, "--fail-region", "20"]);
        assert_eq!(o.status.code(), Some(1), "{command}: {}", err(&o));
        // 0 switches the rule off
        let o = run(&dir, &[command, &large, &without, "--fail-region", "0"]);
        assert!(o.status.success(), "{command}: {}", err(&o));
    }
    fs::write(dir.join("vision.cfg"), "diff_fail_region_px = 50\n").unwrap();
    let o = run(&dir, &["refcheck", &large, &without]);
    assert!(o.status.success(), "{}", err(&o));
    let o = run(&dir, &["refcheck", &large, &without, "--fail-region", "40"]);
    assert_eq!(o.status.code(), Some(1), "{}", err(&o));
}
