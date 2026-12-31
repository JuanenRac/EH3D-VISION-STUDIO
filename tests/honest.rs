// =============================================================================
// EH3D-VISION-STUDIO - tests/honest.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! Nothing is shown that belongs to another picture, no option is taken and then ignored, and the settings file holds for every command.

use eh3d_vision_studio::config::Config;
use eh3d_vision_studio::lang::Lang;
use eh3d_vision_studio::window::Window;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn scratch(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("eh3d_vision_honest_{}_{name}", std::process::id()));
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

/// A picture of 160 by 120 pixels of grey `ground` with squares of 20 pixels of grey `square`, 3 by 2 of them, 40 pixels apart.
fn squares(ground: u8, square: u8) -> Vec<u8> {
    let (w, h) = (160usize, 120usize);
    let mut bytes = format!("P5\n{w} {h}\n255\n").into_bytes();
    for y in 0..h {
        for x in 0..w {
            let inside = x >= 20 && y >= 20 && (x - 20) % 40 < 20 && (y - 20) % 40 < 20;
            let inside = inside && x < 120 && y < 80;
            bytes.push(if inside { square } else { ground });
        }
    }
    bytes
}

#[test]
fn another_picture_forgets_the_histogram_and_the_edge_of_the_one_before() {
    let dir = scratch("window");
    fs::write(dir.join("a.pgm"), squares(220, 20)).unwrap();
    fs::write(dir.join("b.pgm"), squares(200, 40)).unwrap();
    let mut w = Window::new(Lang::En, Config::default(), None);
    assert!(w.open_image(&dir.join("a.pgm")));
    assert!(w.read_histogram(), "{:?}", w.status);
    for (i, v) in ["5", "30", "35", "30"].into_iter().enumerate() {
        w.set_edge_field(i, v.to_string());
    }
    assert!(w.measure_edge(), "{:?}", w.status);
    assert!(w.histogram.is_some() && w.edge.is_some());
    assert!(w.open_image(&dir.join("b.pgm")));
    assert!(w.histogram.is_none() && w.edge.is_none() && w.reference.is_none());
}

#[test]
fn board_takes_the_polarity_of_the_settings_file() {
    let dir = scratch("board");
    fs::write(dir.join("light.pgm"), squares(20, 220)).unwrap();
    fs::write(dir.join("vision.cfg"), "polarity = light\n").unwrap();
    let o = run(&dir, &["board", "light.pgm", "--pitch-mm", "4"]);
    let text = String::from_utf8_lossy(&o.stdout);
    let row: Vec<&str> = text.lines().nth(1).unwrap_or("").split(',').collect();
    assert_eq!(row.first(), Some(&"6"), "{text}{o:?}");
}

#[test]
fn server_refuses_an_option_that_the_command_does_not_use() {
    let dir = scratch("server");
    for args in [
        &["server", "check", "x.json", "--output", "o.txt"][..],
        &["server", "health", "--output", "o.txt"],
        &["server", "discover", "--replace"],
        &["server", "send", "quality", "p.pgm", "--output", "o.txt"],
    ] {
        let o = run(&dir, args);
        let e = String::from_utf8_lossy(&o.stderr);
        assert_eq!(o.status.code(), Some(2), "{args:?}: {e}");
        assert!(e.contains("for server"), "{args:?}: {e}");
    }
}

#[test]
fn run_bat_hands_over_its_arguments_without_comparing_them() {
    let bat = fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("run.bat")).unwrap();
    assert!(!bat.contains("\"%ARGS%\"==\"\""), "{bat}");
    assert!(bat.contains("-- %*"), "{bat}");
}
