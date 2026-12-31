// =============================================================================
// EH3D-VISION-STUDIO - src/main.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
// EH3D-VISION-STUDIO - command line.
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D). GPL-3.0-or-later.
#![forbid(unsafe_code)]

mod camcli;
mod cli_args;
mod verbs;

use cli_args::{finish, flag, num, switch};
use eh3d_vision_studio::align::{
    accept, fit, isocam_args as isocam_lines, pair_nearest, Transform,
};
use eh3d_vision_studio::batch::{check_detailed, list_pictures, report_csv, summary, NO_MARKS, OK};
use eh3d_vision_studio::board::{
    report as board_report, scale_from_squares, to_csv as board_csv, to_json as board_json,
};
use eh3d_vision_studio::charuco::detect::detect as charuco_detect;
use eh3d_vision_studio::charuco::solve::{calibrate as charuco_calibrate, Check};
use eh3d_vision_studio::charuco::{card as charuco_card, Dictionary};
use eh3d_vision_studio::config::Config;
use eh3d_vision_studio::convention::{
    blob_findings, document, fiducial_findings, focus_finding, validate, Finding, Source,
    DEFAULT_EVIDENCE,
};
use eh3d_vision_studio::correlate::{correlate, to_csv as correlate_csv};
use eh3d_vision_studio::cross::{find_crosses, CrossSettings};
use eh3d_vision_studio::diff::{
    compare as diff_compare, mask as diff_mask, to_csv as diff_csv, to_json as diff_json,
    DiffSettings,
};
use eh3d_vision_studio::discovery::candidates;
use eh3d_vision_studio::edge::{
    measure as edge_measure, summary as edge_summary, to_csv as edge_csv, to_json as edge_json,
};
use eh3d_vision_studio::fiducial::{find_with, refine, Polarity};
use eh3d_vision_studio::flatten::flatten;
use eh3d_vision_studio::footprint::{
    judge as footprint_judge, to_csv as footprint_csv, to_json as footprint_json, FootprintSettings,
};
use eh3d_vision_studio::histogram::{
    histogram, report as histogram_report, summary as histogram_summary, to_csv as histogram_csv,
    to_json as histogram_json,
};
use eh3d_vision_studio::image::{from_bytes, Gray};
use eh3d_vision_studio::inspect::{
    find_package, judge, parse_table, summary as inspect_summary, to_csv as inspect_csv,
    to_json as inspect_json, Package,
};
use eh3d_vision_studio::lang::Lang;
use eh3d_vision_studio::lens::{
    fit_lens, residual_report, residuals_summary, residuals_to_csv, residuals_to_json, undistort2,
};
use eh3d_vision_studio::limit::{read_limited, read_text_limited, write_bytes, write_text};
use eh3d_vision_studio::measure::{
    cut_note, measure_parts_cut, to_csv, to_json, Part, PartSettings,
};
use eh3d_vision_studio::offset::{
    estimate_nozzle, mirror_parts, nozzle_cfg, pick_offset, pick_offsets, to_csv as offset_csv,
    to_json as offset_json, to_table_csv as offset_table, OffsetSettings,
};
use eh3d_vision_studio::orientation::{
    analyse as orientation_analyse, to_csv as orientation_csv, to_json as orientation_json,
};
use eh3d_vision_studio::pads::{measure_row, to_csv as pads_csv, to_json as pads_json};
use eh3d_vision_studio::perspective::{parse_corners, rectify};
use eh3d_vision_studio::points::parse as parse_points;
use eh3d_vision_studio::quality;
use eh3d_vision_studio::reference::{
    map as reference_map, to_csv as reference_csv, to_json as reference_json,
};
use eh3d_vision_studio::report::html as report_html;
use eh3d_vision_studio::ring::find_rings;
use eh3d_vision_studio::scale::{from_pitch, Scale};
use eh3d_vision_studio::server::{
    apply_remote, check_link, config_lines, describe, link_settings, plain_token_warning, sc,
    Client,
};
use eh3d_vision_studio::sharpmap::{
    heat as sharp_heat, sharp_map, to_csv as sharp_csv, to_json as sharp_json,
};
use eh3d_vision_studio::shots::{plan as shots_plan, to_csv as shots_csv};
use eh3d_vision_studio::sim::to_pgm;
use eh3d_vision_studio::square::{find_squares, find_turned_crosses, ShapeSettings};
use eh3d_vision_studio::turnpair::{pair_turned, PAIR_AMBIGUOUS, PAIR_FEW, PAIR_NONE};
use std::env;
use std::path::Path;
use std::process::ExitCode;

const HELP: &str = "eh3d-vision: fiducials in a camera image

  eh3d-vision find (IMAGE | --camera) [--light] [--min-diam PX] [--max-diam PX] [--known-mm D] [--refine] [--undistort] [--flatten PX]   the round marks found (--known-mm gives millimetres, --refine the centre to a fraction of a pixel with a confidence, --undistort straightens the places with lens_k1 and lens_k2 of vision.cfg, --flatten takes uneven light out first; --camera takes the picture from the camera of capture_backend of vision.cfg instead of a file, and without --known-mm the millimetres come from mm_per_px)
  eh3d-vision camera (list | grab --output FILE.pgm) [--lang CODE] [--replace]   the cameras of capture_backend of vision.cfg, or one picture of the camera of capture_camera written to a file (auto is the camera of the system and needs a program built with the feature nokhwa; sim is the simulated camera and files a folder of pictures; no real camera has been tried)
  eh3d-vision align DESIGN.csv MEASURED.csv [--scale] [--in-order] [--any-turn] [--isocam-args] [--max-rms 0.1] [--max-stretch 0.01]   the turn and the shift that put the board where it is; the marks are paired with the design by their places (--in-order: by the order of the lines of the two files; --any-turn, or pair_any_turn of vision.cfg, pairs the marks whatever the turn of the board, with a mark missing or an extra one)
  eh3d-vision measure IMAGE [--mm-per-px V] [--light] [--flatten PX] [--format csv|json] [--output FILE] [--replace]   the parts of a picture: centre, turn, length, width and area in millimetres, as a CSV or JSON file
  eh3d-vision crosses IMAGE [--turned] [--light] [--min-size PX] [--max-size PX] [--flatten PX]   the cross-shaped marks found (plus signs; with --turned the arms may have any angle and the angle is printed)
  eh3d-vision offset IMAGE --package NAME [--table FILE] [--mm-per-px V] [--nozzle-x MM] [--nozzle-y MM] [--nominal-angle DEG] [--tolerance MM] [--max-offset MM] [--max-turn DEG] [--mirror] [--each] [--ignore-cut] [--light] [--flatten PX] [--format csv|json] [--output FILE] [--replace]   where a picked part is held, from a picture of it taken from below (one part in it): its offset from the axis of the nozzle and its turn from the way it should be held, the correction that puts it right, its size against the body of the package; --mirror when the camera sees the part turned over left to right; --each takes every part of the picture (a tray) and writes a table of corrections, one row for each; exit 2 when a part is the wrong size, too far off or turned too much
  eh3d-vision nozzle IMAGE IMAGE... --package NAME [--table FILE] [--mm-per-px V] [--mirror] [--ignore-cut] [--light] [--flatten PX] [--output FILE] [--replace]   where the axis of the nozzle is, from pictures of parts picked with it (one part in each, at least two pictures): the lines nozzle_x_mm and nozzle_y_mm for vision.cfg, with how spread the parts are
  eh3d-vision quality IMAGE [--min-contrast V] [--min-mean V] [--max-mean V] [--min-sharpness V] [--format csv|json] [--output FILE] [--replace]   whether a picture is good enough to measure from: its sharpness, contrast and mean grey level, and why it is refused (flat, dark, bright or blurry); exit 2 when it is refused
  eh3d-vision inspect IMAGE --package NAME [--table FILE] [--mm-per-px V] [--tolerance MM] [--max-angle DEG] [--count N] [--ignore-cut] [--light] [--flatten PX] [--format csv|json] [--output FILE] [--replace]   each part of a picture compared with the body of its package from a table (CSV with package, body_long_mm, body_short_mm), one verdict per part; exit 2 when a part fails
  eh3d-vision shots (--package NAME [--table FILE] | --body-long MM --body-short MM) --fov-w MM --fov-h MM [--overlap F] [--margin MM] [--output FILE] [--replace]   the places of the camera that cover a part bigger than its field (millimetres from the centre of the part), row after row, as CSV; no camera is needed
  eh3d-vision lens IMAGE [--columns C] [--rows R] [--max-rms PX] [--light] [--flatten PX] [--residuals] [--format csv|json] [--output FILE] [--replace]   the two radial factors of the lens from a grid of marks (columns and rows as grid_columns and grid_rows), refused when the marks stay farther than --max-rms pixels from their lattice; --residuals writes, mark by mark, how far each lies from its place before and after the correction, the farthest mark, three bands of distance from the centre and the ratio of the outer band to the inner one (a ratio well above 1: two radial terms are not enough)
  eh3d-vision rings IMAGE [--light] [--min-size PX] [--max-size PX] [--split PX] [--flatten PX]   the ring marks found (donuts: a round mark with a hole), with the outer and inner diameter, the size class when the rings are of two sizes (--split gives the diameter that tells small from large, else it is found from the diameters), the score of the shape and a confidence
  eh3d-vision squares IMAGE [--light] [--min-size PX] [--max-size PX] [--flatten PX]   the square marks found, turned by any angle (centre, side and angle)
  eh3d-vision calibrate IMAGE --pitch-mm D [--light] [--tolerance 0.05] [--flatten PX]   the millimetres of a pixel from a target whose neighbouring marks are D millimetres apart
  eh3d-vision batch FOLDER [--light] [--flatten PX] [--report FILE.csv] [--html FILE.html] [--lang CODE] [--replace]   every PNG and PGM picture of a folder: marks, scores and diameters, or the code of what went wrong, one line each; --html writes a page that stands alone, with a drawing of each picture and the warnings, in the language of --lang or of vision.cfg
  eh3d-vision correlate IMAGE [--diameter PX] [--min-score S] [--light] [--flatten PX]   the round marks found by sliding a disc of that diameter over the picture and working out the correlation at every place (a mark that the search by threshold loses on uneven light), with the place to a fraction of a pixel and the score
  eh3d-vision rectify IMAGE --corners X1,Y1,X2,Y2,X3,Y3,X4,Y4 --output FILE.pgm [--size WxH] [--fill V] [--replace]   the picture drawn again as seen from straight above, from the four corners of a rectangle in it (top left, top right, bottom right, bottom left, in pixels)
  eh3d-vision pads IMAGE [--mm-per-px V] [--expect-pitch MM] [--count N] [--tolerance F] [--light] [--flatten PX] [--format csv|json] [--output FILE] [--replace]   a row of pads: the pitch, how much it varies, how far the pads lie from the row and their size; exit 2 when the pitch varies, a pad is off the row or the pitch is not the one asked for
  eh3d-vision diff BEFORE AFTER [--threshold V] [--min-area PX] [--max-changed F] [--fail-region PX] [--mask FILE.pgm] [--format csv|json] [--output FILE] [--replace]   two pictures of the same size compared: how many pixels changed, how much, where and in how many regions; exit 2 when more than --max-changed of the pixels changed, or when one region has as many pixels as a square of side --fail-region (diff_fail_region_px, 40; 0 = off)
  eh3d-vision orientation IMAGE [--expect-deg D] [--tolerance DEG] [--body-contrast V] [--mark-contrast V] [--min-mark-px N] [--mm-per-px V] [--format csv|json] [--output FILE] [--replace]   which way a part with a mark on it (the band of a diode, the dot of pin 1) is held: the direction from the middle of the part to the mark, the quarter of a turn it is nearest to and how far from it, and how far from the wanted direction; exit 2 when there is no mark, it is in the middle, or it points off the wanted direction (or off a quarter of a turn when none is asked for)
  eh3d-vision footprint IMAGE --pad-length MM --pad-width MM [--tolerance MM] [--count N] [--mm-per-px V] [--light] [--flatten PX] [--format csv|json] [--output FILE] [--replace]   each pad of a picture judged on its own against the size of the design, with a tolerance in millimetres: one line per pad with the differences; exit 2 when a pad is off or the count is not the one asked for
  eh3d-vision sharpmap IMAGE [--cells N] [--min-share F] [--heat FILE.pgm] [--format csv|json] [--output FILE] [--replace]   a map of where the picture is sharp: a grid of cells with the sharpness of each, the weak ones, the tilt along x and y and (with --heat) a picture of the map; exit 2 when a cell is much less sharp than the median
  eh3d-vision board IMAGE [--square-mm D] [--pitch-mm D] [--max-aspect F] [--max-spread F] [--light] [--flatten PX] [--format csv|json] [--output FILE] [--report FILE.txt] [--replace]   the millimetres of a pixel from a board of squares (D is the side or the distance between centres), along x, along y and from the side, with a report; exit 2 when the pixels are not square, the distances between neighbours differ or the side and the pitch do not agree
  eh3d-vision edge IMAGE --from X,Y --to X,Y [--step PX] [--max-uncertainty PX] [--flatten PX] [--format csv|json] [--output FILE] [--replace]   where an edge is, to a fraction of a pixel, along a line laid across it (from a point on one side to a point on the other, both inside the picture), with the uncertainty of the position (one standard deviation, from the noise of the two flat grounds and the slope of the edge), the contrast and the width of the transition; exit 2 when the uncertainty is above the limit
  eh3d-vision histogram IMAGE [--bins N] [--flatten PX] [--format csv|json] [--output FILE] [--replace]   the histogram of the grey levels in 8 to 256 groups and the thresholds that Otsu, isodata and the triangle method pick, how much of the variance two groups explain and whether the three agree (the value for `threshold` of vision.cfg when the automatic one is not good)
  eh3d-vision refcheck REFERENCE PICTURE [--tolerance MASK.pgm] [--threshold V] [--min-area PX] [--max-changed F] [--fail-region PX] [--map FILE.pgm] [--format csv|json] [--output FILE] [--replace]   a picture compared with a reference of the same size through a mask of tolerance (a mask pixel at 0 keeps the general threshold, 1 to 254 allows that many levels more, 255 is not looked at): the pixels outside the tolerance, how much they pass it, in how many regions and where; --map writes them as a picture; exit 2 when the share is above the limit, or when one region has as many pixels as a square of side --fail-region (diff_fail_region_px, 40; 0 = off)
  eh3d-vision charuco card [--lang CODE] [--output FILE.svg] [--replace]   the board of calibration (squares and markers, calib_squares_x, calib_squares_y, calib_square_mm and calib_marker_seed of vision.cfg) as a drawing in millimetres to print at 100 %, with the guide in the language
  eh3d-vision charuco calibrate IMAGE [--check-mm D] [--allow-unchecked] [--output FILE.cal] [--replace]   the calibration of the camera from a picture of that board: the markers are read, the corners found, the map from pixels to millimetres fitted three ways and refused when the residual, the gap between the methods or the distance D measured with a ruler between the two outer corners of a row (calib_check_mm) do not hold; without D the calibration is refused unless --allow-unchecked or calib_allow_unchecked
  eh3d-vision charuco guide [--check-mm D] [--allow-unchecked] [--output FILE.cal] [--lang CODE] [--replace]   the same calibration step by step with the camera of vision.cfg (with capture_backend = sim the board is put in front of the simulated camera, and the result is not valid for a real one)
  eh3d-vision train IMAGE --rect X,Y,W,H [--rect X,Y,W,H ...] --output FILE [--replace|--overwrite|--create] [--flatten PX] [--json]   a mark that is none of the known shapes, trained from one or more rectangles cut around it (all of the same size, from train_min_side to train_max_side): their average is kept in a file of a mark (the first line is EH3DMARK 1); a file that exists is never written over unless --replace (--overwrite says the same, --create asks for a new file, the default); exit 2 when the examples do not look like each other, have no contrast, or the mark looks like itself a few pixels away (it could not be told from its neighbours)
  eh3d-vision locate --mark FILE IMAGE [--turn DEG] [--min-score S] [--flatten PX] [--json]   the places of the picture that look like a trained mark, with the angle and the score of each (--turn lets the search turn the mark up to DEG each way, 180 is every angle; train_turn_max_deg of vision.cfg when it is not given); exit 2 when the mark is not found, is ambiguous or is found more times than max_parts
  eh3d-vision pair DESIGN.csv MEASURED.csv [--any-turn] [--max-turn DEG] [--tolerance MM] [--min-marks N] [--json]   which mark found goes with which mark of the design: by place by default (the same number of marks, the board nearly where it should be), or with --any-turn whatever the turn of the board, up to --max-turn (pair_max_turn_deg of vision.cfg), with a mark missing or an extra one told apart, and the turn, the shift and what is left over; exit 2 when the pairing is ambiguous (a design that looks the same when turned: narrow --max-turn), none is found or fewer marks than --min-marks are paired
  eh3d-vision light-check IMAGE [--cells N] [--max-saturated F] [--max-uneven F] [--max-tilt F] [--format text|json|csv] [--output FILE] [--replace]   whether the light of a picture is good to measure from: its mean, the share burnt out, how much the zones differ and the tilt from one side to the other, and why not when it is not (light_* of vision.cfg); exit 2 when the light is not good
  eh3d-vision tape-locate IMAGE [--mm-per-px V] [--light] [--pitch-mm MM] [--hole-mm MM] [--format text|json] [--output FILE] [--replace]   the holes along the edge of a tape of parts, the pitch measured against the pitch of the tape, how far the holes lie from their line, the pockets and the one nearest to the centre of the picture, where a part would be picked (tape_* of vision.cfg); exit 2 when there are too few holes, one is missing or off the line, or the pitch or the size is not right
  eh3d-vision calib-card [--columns N] [--rows N] [--pitch-mm MM] [--lang CODE] [--output FILE.svg] [--replace]   the card of calibration of round dots (card_* of vision.cfg) as a drawing in millimetres to print at 100 %, with the larger dot at the top left and a bar to measure; a card that does not fit its page is refused, never drawn smaller
  eh3d-vision jpeg FRAME [--output FILE.pgm] [--replace] [--json]   the brightness of the picture of a baseline or progressive JPEG frame, read within the limits mjpeg_max_bytes and mjpeg_max_pixels; a frame that is cut or wrong is refused with a code that does not change (jpeg_truncated, jpeg_bad_marker, jpeg_bad_table, jpeg_bad_size, jpeg_unsupported, jpeg_bad_data)
  eh3d-vision server health|config|discover|check|detect|send KIND ... [--address HOST:PORT] [--machine ID]   the EH3D server of the machine (server_address, server_token, server_machine and server_mdns of vision.cfg): health asks whether it answers, config reads the values of the configuration file that the server keeps for the machine (written as lines for vision.cfg with --output, never over a file without --replace), discover lists the servers that answer on the local network (only with server_mdns = on and a program built with the feature mdns; they are candidates for the person to choose, never connected to by themselves), check FILE tells whether a result follows the convention of the server (schema, kind, picture, findings, units, evidence), detect fiducials|barcode|focus|blobs IMAGE [--seed N] [--artifact] asks the simulated station of the server for a result about the picture (evidence simulator), send quality|offset|pads|diff|orientation|footprint|sharpmap|board takes the arguments of the command of that name and keeps its result as JSON on the server, and send fiducials|focus|blobs IMAGE [--evidence camera|picture|simulator] [--max-findings N] keeps the result in the convention of the server with its schema

IMAGE is a PNG or a PGM file. The CSV files have one point per line: x,y in millimetres, in the same order in both files.

Exit codes: 0 done; 1 a command that could not be carried out (a file that cannot be read or written, a limit passed, a calibration that is refused); 2 a check that was not passed (something is refused or different, or no mark is found) or a wrong use (an unknown command or option, a value that makes no sense or one that is missing).

Examples (the tests run these lines on small pictures of their own):
  eh3d-vision train scene.pgm --rect 20,20,16,16 --output mark.eh3dmark
  eh3d-vision locate --mark mark.eh3dmark scene.pgm --json
  eh3d-vision pair design.csv found.csv --any-turn --max-turn 90
  eh3d-vision light-check light.pgm
  eh3d-vision tape-locate tape.pgm --mm-per-px 0.05
  eh3d-vision calib-card --output card.svg
  eh3d-vision jpeg frame.jpg --output frame.pgm";

/// `align --in-order` pairs by the order of the lines; says so when pairing by the places would take the board to a clearly smaller turn that fits at least as well.
fn warn_if_places_say_otherwise(
    design: &[(f64, f64)],
    measured: &[(f64, f64)],
    by_order: &Transform,
    allow: bool,
) {
    let Ok(other) = pair_nearest(design, measured) else {
        return;
    };
    if other == measured {
        return;
    }
    let Ok(t) = fit(design, &other, allow) else {
        return;
    };
    if t.theta_deg.abs() + 1.0 < by_order.theta_deg.abs() && t.rms_mm <= by_order.rms_mm + 1e-6 {
        eprintln!(
            "warning: the marks were paired by the order of the lines (turn {:+.2} degrees); paired by their places the turn is {:+.2} degrees. Check the order or leave out --in-order",
            by_order.theta_deg, t.theta_deg
        );
    }
}

/// The configuration file (the default values when there is none; a file that is wrong has already stopped the program in `main`).
fn config() -> Config {
    loaded().0.clone()
}

/// What the configuration file said when the program started, with what is wrong with it. It is read once: a file that changes while a command runs can not turn into the default values half way.
fn loaded() -> &'static (Config, Option<String>) {
    static READ: std::sync::OnceLock<(Config, Option<String>)> = std::sync::OnceLock::new();
    READ.get_or_init(Config::load)
}

/// Whether the marks and parts are light on a dark ground: `--light`, or else `polarity` of the configuration file.
fn polarity(light: bool) -> Polarity {
    if light {
        Polarity::Light
    } else {
        config().polarity
    }
}

/// The largest file that is read, in MiB: `max_file_mib` of the configuration file.
fn max_mib() -> u64 {
    config().max_file_mib
}

fn points(path: &str) -> Result<Vec<(f64, f64)>, String> {
    let text = read_text_limited(Path::new(path), max_mib())?;
    parse_points(&text, path)
}

/// The picture of a file, read within the size limit, with the uneven light taken out when the option or the configuration file gives a window.
fn picture(path: &str, cfg: &Config, flatten_px: Option<usize>) -> Result<Gray, String> {
    let img = from_bytes(&read_limited(Path::new(path), cfg.max_file_mib)?)?;
    match flatten_px.unwrap_or(cfg.flatten_window) {
        0 => Ok(img),
        window => flatten(&img, window),
    }
}

/// Prints a text, or writes it to a new file when `output` is given.
fn deliver(text: &str, output: Option<String>, replace: bool) -> Result<(), String> {
    match output {
        Some(path) => write_text(Path::new(&path), text, replace),
        None => {
            print!("{text}");
            Ok(())
        }
    }
}

/// The settings of the search for squares or for turned crosses that the configuration file gives: each shape has its own range of size and its own elongation.
fn shape_settings(s: &mut ShapeSettings, cfg: &Config, squares: bool) {
    s.threshold = cfg.threshold;
    if squares {
        s.min_size = cfg.square_min_size;
        s.max_size = cfg.square_max_size;
        s.max_elongation = cfg.square_max_elongation;
    } else {
        s.min_size = cfg.cross_min_size;
        s.max_size = cfg.cross_max_size;
        s.max_elongation = cfg.cross_max_elongation;
    }
    s.min_fill = cfg.square_min_fill;
    s.min_score = cfg.cross_min_score;
    s.max_spots = cfg.max_parts;
}

/// A whole number, or an error that names what it is for.
fn count(text: &str, what: &str) -> Result<usize, String> {
    text.trim()
        .parse::<usize>()
        .map_err(|_| format!("{what} '{text}' is not a whole number"))
}

/// What `offset` and `nozzle` read from their options and the configuration file before the picture is looked at.
struct PickOptions {
    /// `--ignore-cut`: judge the whole parts although others are cut by the edge.
    ignore_cut: bool,
    parts: PartSettings,
    flatten_px: Option<usize>,
    mm_per_px: Option<f64>,
    package: String,
    table: Option<String>,
    settings: OffsetSettings,
    /// The camera sees the part turned over left to right (`--mirror` or `pick_mirror`).
    mirror: bool,
}

/// Takes the options of a command about a part held by a nozzle out of `args`: the polarity, the light, the scale, the package and its table, and the numbers of the offset.
fn pick_options(cmd: &str, args: &mut Vec<String>, cfg: &Config) -> Result<PickOptions, String> {
    let mut parts = PartSettings {
        polarity: polarity(switch(args, "--light")),
        ..PartSettings::default()
    };
    let mirror = switch(args, "--mirror") || cfg.pick_mirror;
    let flatten_px = flag(args, "--flatten")?
        .map(|v| count(&v, "--flatten"))
        .transpose()?;
    let mm_per_px = flag(args, "--mm-per-px")?
        .map(|v| num(&v, "--mm-per-px"))
        .transpose()?;
    let package = flag(args, "--package")?;
    let table = flag(args, "--table")?;
    let package = package
        .or_else(|| (!cfg.inspect_package.is_empty()).then(|| cfg.inspect_package.clone()))
        .ok_or_else(|| format!("{cmd} needs --package, the name of the package in the table (or inspect_package in vision.cfg)"))?;
    let mut settings = cfg.offset_settings();
    for (name, slot) in [
        ("--nozzle-x", &mut settings.nozzle_x_mm),
        ("--nozzle-y", &mut settings.nozzle_y_mm),
        ("--nominal-angle", &mut settings.nominal_angle_deg),
        ("--tolerance", &mut settings.tolerance_mm),
        ("--max-offset", &mut settings.max_offset_mm),
        ("--max-turn", &mut settings.max_turn_deg),
    ] {
        if let Some(v) = flag(args, name)? {
            *slot = num(&v, name)?;
        }
    }
    parts.threshold = cfg.threshold;
    parts.min_area_px = cfg.part_min_area;
    parts.max_area_px = cfg.part_max_area;
    parts.max_parts = cfg.max_parts;
    Ok(PickOptions {
        ignore_cut: switch(args, "--ignore-cut"),
        parts,
        flatten_px,
        mm_per_px,
        package,
        table,
        settings,
        mirror,
    })
}

/// The millimetres of a pixel and the package (read from its table) that the options name.
fn pick_inputs(cmd: &str, opts: &PickOptions, cfg: &Config) -> Result<(f64, Package), String> {
    let mm = opts.mm_per_px.unwrap_or(cfg.mm_per_px);
    if mm <= 0.0 {
        return Err(format!(
            "{cmd} needs the scale: --mm-per-px, or mm_per_px in vision.cfg (the command calibrate works it out)"
        ));
    }
    let table_file = opts
        .table
        .clone()
        .unwrap_or_else(|| cfg.package_table.clone());
    if table_file.is_empty() {
        return Err(format!(
            "{cmd} needs the table of packages: --table, or package_table in vision.cfg"
        ));
    }
    let table = parse_table(&read_text_limited(
        Path::new(&table_file),
        cfg.max_file_mib,
    )?)
    .map_err(|e| format!("{table_file}: {e}"))?;
    let body = find_package(&table, &opts.package)?.clone();
    Ok((mm, body))
}

/// Says that a measurement takes the picture as it is although the factors of the lens are set.
fn warn_lens(cfg: &Config) {
    if cfg.lens_k1 != 0.0 || cfg.lens_k2 != 0.0 {
        eprintln!("warning: lens_k1 and lens_k2 are set, but this measurement does not correct the distortion of the lens (only find --undistort does)");
    }
}

/// The picture of a file that parts are going to be measured from: checked first when `quality_check` is on (as it was taken, before the light is flattened).
fn checked_picture(path: &str, cfg: &Config, flatten_px: Option<usize>) -> Result<Gray, String> {
    warn_lens(cfg);
    let raw = picture(path, cfg, Some(0))?;
    if cfg.quality_check {
        quality::require_good(&raw, &cfg.quality_settings()).map_err(|e| {
            let text = format!("{path}: {e}");
            // a poor picture is a check that was not passed; anything else is a failure of the work
            if e.starts_with("poor_picture") {
                not_passed(text)
            } else {
                text
            }
        })?;
    }
    match flatten_px.unwrap_or(cfg.flatten_window) {
        0 => Ok(raw),
        window => flatten(&raw, window),
    }
}

/// The mark in front of the message of a check that was not passed: the program looked and the answer is no. It is taken off before the message is written.
const NOT_PASSED: char = '\u{1}';

/// The message of a check that was not passed, which ends the program with another code than a failure of the work.
fn not_passed(message: impl std::fmt::Display) -> String {
    format!("{NOT_PASSED}{message}")
}

/// Refuses a number of parts that is not the one asked for.
fn expect_count(found: usize, expected: Option<usize>) -> Result<(), String> {
    match expected {
        Some(n) if n != found => Err(not_passed(format!(
            "parts_count: {found} parts were found and {n} were expected"
        ))),
        _ => Ok(()),
    }
}

/// The parts of a picture of picked parts, in millimetres: the picture is read, checked when `quality_check` is on (as it was taken, before the light is flattened), measured and turned over
/// left to right when the camera sees them mirrored.
fn picked_parts(
    path: &str,
    cfg: &Config,
    opts: &PickOptions,
    mm_per_px: f64,
) -> Result<Vec<Part>, String> {
    let img = checked_picture(path, cfg, opts.flatten_px)?;
    let (parts, cut) = measure_parts_cut(&img, &opts.parts, Scale { mm_per_px })?;
    if cut > 0 {
        if !opts.ignore_cut {
            return Err(not_passed(cut_note(cut)));
        }
        eprintln!("{}", cut_note(cut));
    }
    Ok(if opts.mirror {
        mirror_parts(&parts)
    } else {
        parts
    })
}

/// What `pads` and `server send pads` do: the parts of the picture are measured and the row of pads is judged. The text, whether the row passes and a line for the error output.
fn pads_run(
    args: &mut Vec<String>,
    cfg: &Config,
    json: bool,
) -> Result<(String, bool, String), String> {
    let mut s = PartSettings {
        polarity: polarity(switch(args, "--light")),
        ..PartSettings::default()
    };
    let flatten_px = flag(args, "--flatten")?
        .map(|v| count(&v, "--flatten"))
        .transpose()?;
    let mm_per_px = flag(args, "--mm-per-px")?
        .map(|v| num(&v, "--mm-per-px"))
        .transpose()?
        .unwrap_or(cfg.mm_per_px);
    let mut settings = cfg.pad_settings();
    if let Some(v) = flag(args, "--tolerance")? {
        settings.tolerance = num(&v, "--tolerance")?;
    }
    settings.expected_pitch_mm = flag(args, "--expect-pitch")?
        .map(|v| num(&v, "--expect-pitch"))
        .transpose()?;
    let expected_count = flag(args, "--count")?
        .map(|v| count(&v, "--count"))
        .transpose()?;
    finish(args, 1)?;
    let path = args.first().ok_or("pads needs an image")?;
    if mm_per_px <= 0.0 {
        return Err(
            "pads needs the scale: --mm-per-px, or mm_per_px in vision.cfg (the command calibrate works it out)"
                .into(),
        );
    }
    s.threshold = cfg.threshold;
    s.min_area_px = cfg.part_min_area;
    s.max_area_px = cfg.part_max_area;
    s.max_parts = cfg.max_parts;
    let img = checked_picture(path, cfg, flatten_px)?;
    let (parts, cut) = measure_parts_cut(&img, &s, Scale { mm_per_px })?;
    if cut > 0 {
        eprintln!("{}", cut_note(cut));
    }
    expect_count(parts.len(), expected_count)?;
    let row = measure_row(&parts, &settings)?;
    let note = format!(
        "{} pads, pitch {:.4} mm (from {:.4} to {:.4}), {:.4} mm off the row, row at {:+.2} degrees: {}",
        row.count,
        row.pitch_mm,
        row.pitch_min_mm,
        row.pitch_max_mm,
        row.row_deviation_mm,
        row.row_angle_deg,
        if row.passes() {
            "good".to_string()
        } else {
            format!("refused ({})", row.reasons.join(", "))
        }
    );
    let text = if json {
        pads_json(&row)
    } else {
        pads_csv(&row)
    };
    Ok((text, row.passes(), note))
}

/// What the line of `diff` and `refcheck` says about the largest region and the size from which one fails them; nothing when that rule is off.
fn region_note(largest_px: u64, s: &DiffSettings) -> String {
    s.fail_area().map_or_else(String::new, |area| {
        format!(" (the largest of {largest_px} pixels, {area} or more fail)")
    })
}

/// What `diff` and `server send diff` do: the two pictures are compared. The text, whether they count as the same and a line for the error output. `--mask` writes the picture of the changes.
fn diff_run(
    args: &mut Vec<String>,
    cfg: &Config,
    json: bool,
    replace: bool,
) -> Result<(String, bool, String), String> {
    let mut s = cfg.diff_settings();
    if let Some(v) = flag(args, "--threshold")? {
        s.threshold = u8::try_from(count(&v, "--threshold")?)
            .map_err(|_| format!("--threshold '{v}' is not from 0 to 254"))?;
    }
    if let Some(v) = flag(args, "--min-area")? {
        s.min_area = count(&v, "--min-area")? as u64;
    }
    if let Some(v) = flag(args, "--max-changed")? {
        s.max_changed = num(&v, "--max-changed")?;
    }
    if let Some(v) = flag(args, "--fail-region")? {
        s.fail_side = count(&v, "--fail-region")?;
    }
    let mask_file = flag(args, "--mask")?;
    finish(args, 2)?;
    let (before, after) = match (args.first(), args.get(1)) {
        (Some(a), Some(b)) => (a, b),
        _ => return Err("diff needs two pictures: the one before and the one after".into()),
    };
    let a = picture(before, cfg, Some(0))?;
    let b = picture(after, cfg, Some(0))?;
    let d = diff_compare(&a, &b, &s)?;
    if let Some(file) = mask_file {
        write_bytes(Path::new(&file), &to_pgm(&diff_mask(&a, &b, &s)?), replace)?;
    }
    let note = format!(
        "{} of {} pixels changed ({:.3} percent), {} regions{}, the largest difference {} levels: {}",
        d.changed_px,
        d.total_px,
        d.changed_share * 100.0,
        d.regions,
        region_note(d.largest_px, &s),
        d.max_abs,
        if d.same { "the same" } else { "changed" }
    );
    let text = if json { diff_json(&d) } else { diff_csv(&d) };
    Ok((text, d.same, note))
}

/// What `orientation` and `server send orientation` do: the part of the picture is read for the way it is held. The text, whether the part is good and a line for the error output.
fn orientation_run(
    args: &mut Vec<String>,
    cfg: &Config,
    json: bool,
) -> Result<(String, bool, String), String> {
    let mut s = cfg.orientation_settings();
    if let Some(v) = flag(args, "--expect-deg")? {
        s.expected_deg = Some(num(&v, "--expect-deg")?);
    }
    if let Some(v) = flag(args, "--tolerance")? {
        s.tolerance_deg = num(&v, "--tolerance")?;
    }
    if let Some(v) = flag(args, "--body-contrast")? {
        s.body_contrast = num(&v, "--body-contrast")?;
    }
    if let Some(v) = flag(args, "--mark-contrast")? {
        s.mark_contrast = num(&v, "--mark-contrast")?;
    }
    if let Some(v) = flag(args, "--min-mark-px")? {
        s.min_mark_px = count(&v, "--min-mark-px")? as u64;
    }
    let mm_per_px = flag(args, "--mm-per-px")?
        .map(|v| num(&v, "--mm-per-px"))
        .transpose()?
        .unwrap_or(cfg.mm_per_px);
    finish(args, 1)?;
    let path = args.first().ok_or("orientation needs an image")?;
    if mm_per_px <= 0.0 {
        return Err(
            "orientation needs the scale: --mm-per-px, or mm_per_px in vision.cfg (the command calibrate works it out)"
                .into(),
        );
    }
    let img = picture(path, cfg, Some(0))?;
    let o = orientation_analyse(&img, mm_per_px, &s)?;
    let note = format!(
        "mark of {} pixels {:.3} mm from the middle, pointing {:+.1} degrees (quarter {:+.0}, {:+.1} off it){}: {}",
        o.mark_px,
        o.distance_mm,
        o.direction_deg,
        o.quarter_deg,
        o.skew_deg,
        o.error_deg
            .map(|e| format!(", {e:+.1} off the wanted direction"))
            .unwrap_or_default(),
        if o.passes() {
            "good".to_string()
        } else {
            format!("refused ({})", o.reasons.join(", "))
        }
    );
    let text = if json {
        orientation_json(&o)
    } else {
        orientation_csv(&o)
    };
    Ok((text, o.passes(), note))
}

/// What `footprint` and `server send footprint` do: the pads of the picture are measured and each is judged against the design.
fn footprint_run(
    args: &mut Vec<String>,
    cfg: &Config,
    json: bool,
) -> Result<(String, bool, String), String> {
    let mut s = PartSettings {
        polarity: polarity(switch(args, "--light")),
        ..PartSettings::default()
    };
    let flatten_px = flag(args, "--flatten")?
        .map(|v| count(&v, "--flatten"))
        .transpose()?;
    let mm_per_px = flag(args, "--mm-per-px")?
        .map(|v| num(&v, "--mm-per-px"))
        .transpose()?
        .unwrap_or(cfg.mm_per_px);
    let length_mm = flag(args, "--pad-length")?
        .map(|v| num(&v, "--pad-length"))
        .transpose()?
        .ok_or("footprint needs --pad-length, the longer side of a pad in millimetres")?;
    let width_mm = flag(args, "--pad-width")?
        .map(|v| num(&v, "--pad-width"))
        .transpose()?
        .ok_or("footprint needs --pad-width, the shorter side of a pad in millimetres")?;
    let tolerance_mm = flag(args, "--tolerance")?
        .map(|v| num(&v, "--tolerance"))
        .transpose()?
        .unwrap_or(cfg.footprint_tolerance_mm);
    let expected_count = flag(args, "--count")?
        .map(|v| count(&v, "--count"))
        .transpose()?;
    finish(args, 1)?;
    let path = args.first().ok_or("footprint needs an image")?;
    if mm_per_px <= 0.0 {
        return Err(
            "footprint needs the scale: --mm-per-px, or mm_per_px in vision.cfg (the command calibrate works it out)"
                .into(),
        );
    }
    s.threshold = cfg.threshold;
    s.min_area_px = cfg.part_min_area;
    s.max_area_px = cfg.part_max_area;
    s.max_parts = cfg.max_parts;
    let img = checked_picture(path, cfg, flatten_px)?;
    let (parts, cut) = measure_parts_cut(&img, &s, Scale { mm_per_px })?;
    if cut > 0 {
        eprintln!("{}", cut_note(cut));
    }
    let design = FootprintSettings {
        length_mm,
        width_mm,
        tolerance_mm,
        expected_count,
    };
    let f = footprint_judge(&parts, &design)?;
    let note = format!(
        "{} pads, {} good, the worst side {:.4} mm off the design (mean {:+.4} mm long, {:+.4} mm wide): {}",
        f.pads.len(),
        f.pads_ok(),
        f.worst_mm,
        f.mean_d_length_mm,
        f.mean_d_width_mm,
        if f.passes() {
            "good".to_string()
        } else {
            format!("refused ({})", f.reasons.join(", "))
        }
    );
    let text = if json {
        footprint_json(&f)
    } else {
        footprint_csv(&f)
    };
    Ok((text, f.passes(), note))
}

/// What `sharpmap` and `server send sharpmap` do: the picture is cut into cells and the sharpness of each is worked out. `--heat` writes the picture of the map.
fn sharpmap_run(
    args: &mut Vec<String>,
    cfg: &Config,
    json: bool,
    replace: bool,
) -> Result<(String, bool, String), String> {
    let mut s = cfg.sharp_settings();
    if let Some(v) = flag(args, "--cells")? {
        s.cells = count(&v, "--cells")?;
    }
    if let Some(v) = flag(args, "--min-share")? {
        s.min_share = num(&v, "--min-share")?;
    }
    let heat_file = flag(args, "--heat")?;
    finish(args, 1)?;
    let path = args.first().ok_or("sharpmap needs an image")?;
    let img = picture(path, cfg, Some(0))?;
    let m = sharp_map(&img, &s)?;
    if let Some(file) = heat_file {
        let hot = sharp_heat(&m, img.w, img.h)?;
        write_bytes(Path::new(&file), &to_pgm(&hot), replace)?;
    }
    let note = format!(
        "{} cells, {} weak, {} empty, the sharpness from {:.1} to {:.1} (median {:.1}), tilt {:+.2} along x and {:+.2} along y: {}",
        m.cells.len(),
        m.weak,
        m.empty,
        m.min,
        m.max,
        m.median,
        m.tilt_x,
        m.tilt_y,
        if m.passes() {
            "even".to_string()
        } else {
            format!("refused ({})", m.reasons.join(", "))
        }
    );
    let text = if json { sharp_json(&m) } else { sharp_csv(&m) };
    Ok((text, m.passes(), note))
}

/// What `board` and `server send board` do: the squares of the picture give the scale along x and along y. `--report` writes the report for a person. The text, whether the board is good
/// and the report for the error output.
fn board_run(
    args: &mut Vec<String>,
    cfg: &Config,
    json: bool,
    replace: bool,
) -> Result<(String, bool, String), String> {
    let mut shapes = ShapeSettings {
        polarity: polarity(switch(args, "--light")),
        ..ShapeSettings::default()
    };
    let flatten_px = flag(args, "--flatten")?
        .map(|v| count(&v, "--flatten"))
        .transpose()?;
    shape_settings(&mut shapes, cfg, true);
    let mut s = cfg.board_settings();
    if let Some(v) = flag(args, "--square-mm")? {
        s.square_mm = num(&v, "--square-mm")?;
    }
    if let Some(v) = flag(args, "--pitch-mm")? {
        s.pitch_mm = num(&v, "--pitch-mm")?;
    }
    if let Some(v) = flag(args, "--max-aspect")? {
        s.max_aspect = num(&v, "--max-aspect")?;
    }
    if let Some(v) = flag(args, "--max-spread")? {
        s.max_spread = num(&v, "--max-spread")?;
    }
    if let Some(v) = flag(args, "--min-size")? {
        shapes.min_size = num(&v, "--min-size")?;
    }
    if let Some(v) = flag(args, "--max-size")? {
        shapes.max_size = num(&v, "--max-size")?;
    }
    let report_file = flag(args, "--report")?;
    finish(args, 1)?;
    let path = args.first().ok_or("board needs an image")?;
    let img = picture(path, cfg, flatten_px)?;
    let squares = find_squares(&img, &shapes)?;
    let b = scale_from_squares(&squares, &s)?;
    let report = board_report(&b, &s);
    if let Some(file) = report_file {
        write_text(Path::new(&file), &report, replace)?;
    }
    let text = if json { board_json(&b) } else { board_csv(&b) };
    Ok((text, b.passes(), report))
}

/// The client of the server for the settings of the configuration file, with `--address` and `--machine` over them.
fn server_settings(args: &mut Vec<String>, cfg: &Config) -> Result<sc::Settings, String> {
    let mut s = link_settings(cfg)?;
    if let Some(a) = flag(args, "--address")? {
        s.set("server_address", &a).map_err(|e| e.to_string())?;
    }
    if let Some(m) = flag(args, "--machine")? {
        s.set("server_machine", &m).map_err(|e| e.to_string())?;
    }
    check_link(&s)?;
    if let Some(w) = plain_token_warning(&s) {
        eprintln!("warning: {w}");
    }
    Ok(s)
}

/// Two numbers written `X,Y`.
fn xy(text: &str, what: &str) -> Result<(f64, f64), String> {
    let (a, b) = text
        .split_once(',')
        .ok_or_else(|| format!("{what} '{text}' is not X,Y"))?;
    Ok((num(a, what)?, num(b, what)?))
}

/// What `edge` does: the text, whether the position is sure enough and a line for the error output.
fn edge_run(
    args: &mut Vec<String>,
    cfg: &Config,
    json: bool,
) -> Result<(String, bool, String), String> {
    let mut s = cfg.edge_settings();
    if let Some(v) = flag(args, "--step")? {
        s.step_px = num(&v, "--step")?;
    }
    if let Some(v) = flag(args, "--max-uncertainty")? {
        s.max_uncertainty_px = num(&v, "--max-uncertainty")?;
    }
    let from = xy(
        &flag(args, "--from")?.ok_or("edge needs --from X,Y")?,
        "--from",
    )?;
    let to = xy(&flag(args, "--to")?.ok_or("edge needs --to X,Y")?, "--to")?;
    let flatten_px = flag(args, "--flatten")?
        .map(|v| count(&v, "--flatten"))
        .transpose()?;
    finish(args, 1)?;
    let path = args.first().ok_or("edge needs an image")?;
    let img = picture(path, cfg, flatten_px)?;
    let e = edge_measure(&img, from, to, &s)?;
    let text = if json { edge_json(&e) } else { edge_csv(&e) };
    Ok((text, e.sure, edge_summary(&e, s.max_uncertainty_px)))
}

/// What `refcheck` does: the picture against its reference through the mask of tolerance. The text, whether it is the same and a line for the error output.
fn refcheck_run(
    args: &mut Vec<String>,
    cfg: &Config,
    json: bool,
    replace: bool,
) -> Result<(String, bool, String), String> {
    let mut s = cfg.diff_settings();
    if let Some(v) = flag(args, "--threshold")? {
        s.threshold = u8::try_from(count(&v, "--threshold")?)
            .map_err(|_| format!("--threshold '{v}' is not from 0 to 254"))?;
    }
    if let Some(v) = flag(args, "--min-area")? {
        s.min_area = count(&v, "--min-area")? as u64;
    }
    if let Some(v) = flag(args, "--max-changed")? {
        s.max_changed = num(&v, "--max-changed")?;
    }
    if let Some(v) = flag(args, "--fail-region")? {
        s.fail_side = count(&v, "--fail-region")?;
    }
    let tolerance = flag(args, "--tolerance")?;
    let map_file = flag(args, "--map")?;
    finish(args, 2)?;
    let (reference, shown) = match (args.first(), args.get(1)) {
        (Some(a), Some(b)) => (a, b),
        _ => return Err("refcheck needs two pictures: the reference and the one to check".into()),
    };
    let a = picture(reference, cfg, Some(0))?;
    let b = picture(shown, cfg, Some(0))?;
    let mask = tolerance
        .map(|file| picture(&file, cfg, Some(0)))
        .transpose()?;
    let (map, c) = reference_map(&a, &b, mask.as_ref(), &s)?;
    if let Some(file) = map_file {
        write_bytes(Path::new(&file), &to_pgm(&map), replace)?;
    }
    let note = format!(
        "{} of {} pixels looked at are outside the tolerance ({:.3} percent; {} left out by the mask), {} regions{}, the farthest {} levels over: {}",
        c.outside_px,
        c.checked_px,
        c.outside_share * 100.0,
        c.ignored_px,
        c.regions,
        region_note(c.largest_px, &s),
        c.max_excess,
        if c.same { "the same" } else { "different" }
    );
    let text = if json {
        reference_json(&c)
    } else {
        reference_csv(&c)
    };
    Ok((text, c.same, note))
}

/// The result of the convention of the server about a picture: the kind (`fiducials`, `focus` or `blobs`), the document and whether it is a good result (marks found, a sharp picture,
/// spots found).
fn official_document(
    kind: &str,
    args: &mut Vec<String>,
    cfg: &Config,
) -> Result<(String, bool), String> {
    let light = switch(args, "--light");
    let flatten_px = flag(args, "--flatten")?
        .map(|v| count(&v, "--flatten"))
        .transpose()?;
    let evidence = flag(args, "--evidence")?.unwrap_or_else(|| DEFAULT_EVIDENCE.to_string());
    let max_findings = flag(args, "--max-findings")?
        .map(|v| count(&v, "--max-findings"))
        .transpose()?
        .unwrap_or(50);
    let mut s = cfg.settings();
    if light {
        s.polarity = Polarity::Light;
    }
    if let Some(v) = flag(args, "--min-diam")? {
        s.min_diameter = num(&v, "--min-diam")?;
    }
    if let Some(v) = flag(args, "--max-diam")? {
        s.max_diameter = num(&v, "--max-diam")?;
    }
    finish(args, 1)?;
    let path = args
        .first()
        .ok_or_else(|| format!("{kind} needs an image"))?;
    let bytes = read_limited(Path::new(path), cfg.max_file_mib)?;
    let raw = from_bytes(&bytes)?;
    let source = Source::of_file(raw.w, raw.h, &bytes);
    let (findings, good) = match kind {
        "focus" => {
            let q = quality::measure(&raw)?;
            let f = focus_finding(&q, cfg.focus_reference)?;
            let sharp = matches!(f, Finding::Focus { sharp: true, .. });
            (vec![f], sharp)
        }
        _ => {
            let img = match flatten_px.unwrap_or(cfg.flatten_window) {
                0 => raw,
                window => flatten(&raw, window)?,
            };
            let list = if kind == "fiducials" {
                let mut marks = find_with(&img, &s, cfg.threshold)?;
                if cfg.refine_subpixel {
                    for f in &mut marks {
                        let r = refine(&img, f, s.polarity, cfg.full_contrast);
                        (f.x, f.y) = (r.x, r.y);
                    }
                }
                let mut list = fiducial_findings(&marks);
                list.truncate(max_findings.min(1000));
                list
            } else {
                blob_findings(&img, s.polarity, max_findings)?
            };
            let found = !list.is_empty();
            (list, found)
        }
    };
    Ok((document(kind, &source, &findings, &evidence)?, good))
}

/// A client to look for servers with: only a program built with the feature `mdns` has the resolver.
#[cfg(feature = "mdns")]
fn discovery_client(settings: sc::Settings) -> Result<Client, String> {
    Ok(Client::finder(settings)
        .map_err(|e| describe(&e))?
        .with_mdns())
}

#[cfg(not(feature = "mdns"))]
fn discovery_client(_settings: sc::Settings) -> Result<Client, String> {
    Err("this program was built without the search of the local network (build it with --features mdns)".into())
}

/// What `charuco card` and `charuco calibrate` do. The calibration of a picture file has the evidence `picture`: only a camera makes it `camera`.
fn charuco_run(args: &mut Vec<String>, cfg: &Config, replace: bool) -> Result<(), String> {
    let output = flag(args, "--output")?;
    if args.is_empty() {
        return Err("charuco needs card, calibrate or guide".into());
    }
    let what = args.remove(0);
    let spec = cfg.board_spec();
    let dict = Dictionary::for_board(&spec)?;
    match what.as_str() {
        "card" => {
            let lang = match flag(args, "--lang")? {
                Some(code) => Lang::from_code(&code).ok_or_else(|| {
                    format!("--lang '{code}' is not one of en, es, de, fr, it, ja, zh, pt")
                })?,
                None => Lang::from_setting(&cfg.language),
            };
            finish(args, 0)?;
            deliver(&charuco_card::svg(&spec, &dict, lang)?, output, replace)
        }
        "calibrate" => {
            let mut settings = cfg.calib_settings();
            if let Some(v) = flag(args, "--check-mm")? {
                settings.check_mm = num(&v, "--check-mm")?;
            }
            if switch(args, "--allow-unchecked") {
                settings.allow_unchecked = true;
            }
            finish(args, 1)?;
            let path = args.first().ok_or("charuco calibrate needs an image")?;
            let img = picture(path, cfg, None)?;
            let found = charuco_detect(&img, &spec, &dict).map_err(|e| e.to_string())?;
            let cal = charuco_calibrate(&found, &spec, &settings).map_err(|e| e.to_string())?;
            let ruler = match cal.check {
                Check::NotMeasured => "not checked against a ruler".to_string(),
                Check::Measured { error_mm, .. } => format!("ruler {error_mm:+.3} mm"),
            };
            eprintln!(
                "{} corners, {:.5} mm per pixel, {:.3} px left (largest {:.3}), methods {:.2} % of a square apart, {ruler}, evidence {}",
                cal.corners, cal.mm_per_px, cal.rms_px, cal.max_px, cal.gap * 100.0, cal.evidence
            );
            deliver(&cal.to_text(), output, replace)
        }
        "guide" => camcli::guided(args, cfg, output, replace),
        other => Err(format!("charuco {other}: it is card, calibrate or guide")),
    }
}

fn run(mut args: Vec<String>) -> Result<(), String> {
    if args.is_empty() || args[0] == "help" || args.iter().any(|a| a == "--help" || a == "-h") {
        println!("{HELP}");
        return Ok(());
    }
    let cmd = args.remove(0);
    match cmd.as_str() {
        "find" => {
            let mut s = config().settings();
            s.polarity = polarity(switch(&mut args, "--light"));
            if let Some(v) = flag(&mut args, "--min-diam")? {
                s.min_diameter = num(&v, "--min-diam")?;
            }
            if let Some(v) = flag(&mut args, "--max-diam")? {
                s.max_diameter = num(&v, "--max-diam")?;
            }
            let refine_on = switch(&mut args, "--refine");
            let camera = switch(&mut args, "--camera");
            let undistort_on = switch(&mut args, "--undistort");
            let flatten_px = flag(&mut args, "--flatten")?
                .map(|v| count(&v, "--flatten"))
                .transpose()?;
            let known = flag(&mut args, "--known-mm")?
                .map(|v| num(&v, "--known-mm"))
                .transpose()?;
            finish(&args, usize::from(!camera))?;
            let cfg = config();
            let img = if camera {
                let img = camcli::frame(&cfg)?;
                match flatten_px.unwrap_or(cfg.flatten_window) {
                    0 => img,
                    window => flatten(&img, window)?,
                }
            } else {
                let path = args.first().ok_or("find needs an image")?;
                picture(path, &cfg, flatten_px)?
            };
            let mut found = find_with(&img, &s, cfg.threshold)?;
            // the centre to a fraction of a pixel, and the confidence of each mark, when the option or the configuration file asks for it
            let mut confidence: Vec<f64> = Vec::new();
            if refine_on || cfg.refine_subpixel {
                for f in &mut found {
                    let r = refine(&img, f, s.polarity, cfg.full_contrast);
                    (f.x, f.y) = (r.x, r.y);
                    confidence.push(r.confidence);
                }
            }
            let centre = (img.w as f64 / 2.0, img.h as f64 / 2.0);
            if undistort_on {
                if cfg.lens_k1 == 0.0 && cfg.lens_k2 == 0.0 {
                    return Err("--undistort needs lens_k1 and lens_k2 in vision.cfg (the command lens works them out)".into());
                }
                let norm = centre.0.hypot(centre.1);
                for f in &mut found {
                    (f.x, f.y) = undistort2((f.x, f.y), centre, cfg.lens_k1, cfg.lens_k2, norm);
                }
            }
            let scale = match (known, found.first()) {
                (Some(mm), Some(f)) => {
                    // with marks of different sizes nobody can tell which one is the known one
                    if let Some(other) = found
                        .iter()
                        .find(|o| (o.diameter - f.diameter).abs() > 0.05 * f.diameter)
                    {
                        return Err(format!(
                            "--known-mm: the marks found have different diameters ({:.1} and {:.1} px), so the one of known size cannot be told: leave only that size with --min-diam and --max-diam",
                            f.diameter, other.diameter
                        ));
                    }
                    Some(Scale::from_known_diameter(f.diameter, mm)?)
                }
                // no mark of a known size was named: the millimetres of a pixel of vision.cfg, when they are known
                (None, _) if cfg.mm_per_px > 0.0 => Some(Scale {
                    mm_per_px: cfg.mm_per_px,
                }),
                _ => None,
            };
            for (i, f) in found.iter().enumerate() {
                let sure = confidence
                    .get(i)
                    .map(|c| format!(", confidence {c:.2}"))
                    .unwrap_or_default();
                match scale {
                    Some(sc) => {
                        let (x, y) = sc.point(f.x, f.y, centre);
                        println!("{}: ({:.1}, {:.1}) px, diameter {:.1} px, score {:.2}{sure}  ->  ({x:.3}, {y:.3}) mm from the centre", i + 1, f.x, f.y, f.diameter, f.score);
                    }
                    None => println!(
                        "{}: ({:.1}, {:.1}) px, diameter {:.1} px, score {:.2}{sure}",
                        i + 1,
                        f.x,
                        f.y,
                        f.diameter,
                        f.score
                    ),
                }
            }
            if found.is_empty() {
                println!("no marks found");
                return Err(not_passed("no marks found"));
            }
            Ok(())
        }
        "align" => {
            let allow = switch(&mut args, "--scale");
            let isocam_args = switch(&mut args, "--isocam-args");
            // pairing by place is what is done unless the order of the lines is asked for; --pair-nearest names it
            let pair = switch(&mut args, "--pair-nearest");
            let in_order = switch(&mut args, "--in-order");
            let any_turn = switch(&mut args, "--any-turn");
            if usize::from(pair) + usize::from(in_order) + usize::from(any_turn) > 1 {
                return Err(
                    "--pair-nearest, --in-order and --any-turn are three ways of pairing: give one"
                        .into(),
                );
            }
            let cfg = config();
            // an option comes before vision.cfg, and vision.cfg before the factory value
            let allow = allow || cfg.allow_scale;
            let max_rms = flag(&mut args, "--max-rms")?
                .map(|v| num(&v, "--max-rms"))
                .transpose()?
                .unwrap_or(cfg.max_rms);
            let max_stretch = flag(&mut args, "--max-stretch")?
                .map(|v| num(&v, "--max-stretch"))
                .transpose()?
                .unwrap_or(cfg.max_stretch);
            if !(max_rms.is_finite()
                && max_rms >= 0.0
                && max_stretch.is_finite()
                && max_stretch >= 0.0)
            {
                return Err(
                    "--max-rms and --max-stretch must be numbers that are not negative".into(),
                );
            }
            if args.len() < 2 {
                return Err("align needs the design points and the measured points".into());
            }
            finish(&args, 2)?;
            let mut design = points(&args[0])?;
            let mut measured = points(&args[1])?;
            if any_turn || (cfg.pair_any_turn && !pair && !in_order) {
                // whatever the turn of the board: a mark that is missing or extra is left out of both lists, and is said on the error output
                let settings = cfg.pair_settings();
                let p = pair_turned(&design, &measured, &settings).map_err(|e| {
                    // marks that cannot be paired are a check that was not passed, as in the command pair
                    if [PAIR_AMBIGUOUS, PAIR_NONE, PAIR_FEW]
                        .iter()
                        .any(|code| e.starts_with(code))
                    {
                        not_passed(e)
                    } else {
                        e
                    }
                })?;
                if !p.missing.is_empty() || !p.extra.is_empty() {
                    eprintln!(
                        "{} of {} design marks paired; {} marks found are not of the design",
                        p.pairs.len(),
                        design.len(),
                        p.extra.len()
                    );
                }
                (design, measured) = p.points(&design, &measured);
            } else if !in_order {
                // the measured marks in any order: each design mark takes the nearest one
                measured = pair_nearest(&design, &measured)?;
            }
            let t = fit(&design, &measured, allow)?;
            if in_order {
                warn_if_places_say_otherwise(&design, &measured, &t, allow);
            }
            println!(
                "shift ({:+.4}, {:+.4}) mm, turn {:+.4} degrees, size {:.5}, residual {:.4} mm",
                t.dx, t.dy, t.theta_deg, t.scale, t.rms_mm
            );
            // the arguments for the other program are printed only for a fit that is accepted: a script that captures the output must not receive a rejected fit
            let verdict = accept(&t, max_rms, max_stretch);
            if isocam_args && verdict.is_ok() {
                // the marks as the options of eh3d-isocam, one pair for each row: design x, design y, measured x, measured y
                for line in isocam_lines(&design, &measured) {
                    println!("{line}");
                }
            }
            verdict.map_err(not_passed)
        }
        "batch" => {
            let mut settings = config().settings();
            settings.polarity = polarity(switch(&mut args, "--light"));
            let replace = switch(&mut args, "--replace");
            let flatten_px = flag(&mut args, "--flatten")?
                .map(|v| count(&v, "--flatten"))
                .transpose()?;
            let report = flag(&mut args, "--report")?;
            let html_path = flag(&mut args, "--html")?;
            let lang_code = flag(&mut args, "--lang")?;
            finish(&args, 1)?;
            let folder = args.first().ok_or("batch needs a folder")?;
            let cfg = config();
            let replace = replace || cfg.replace_output;
            let lang = match lang_code {
                Some(code) => Lang::from_code(&code).ok_or_else(|| {
                    format!("--lang '{code}' is not en, es, de, fr, it, ja, zh or pt")
                })?,
                None => Lang::from_setting(&cfg.language),
            };
            let window = flatten_px.unwrap_or(cfg.flatten_window);
            let files = list_pictures(Path::new(folder), cfg.batch_max_files)?;
            let items: Vec<_> = files
                .iter()
                .map(|f| check_detailed(f, cfg.max_file_mib, &settings, cfg.threshold, window))
                .collect();
            let rows: Vec<_> = items.iter().map(|i| i.row.clone()).collect();
            if let Some(path) = &html_path {
                write_text(
                    Path::new(path),
                    &report_html(&items, lang, cfg.report_low_score),
                    replace,
                )?;
                eprintln!("the HTML report is in {path}");
            }
            let text = report_csv(&rows);
            let line = summary(&rows);
            match report {
                Some(path) => {
                    write_text(Path::new(&path), &text, replace)?;
                    println!("{line}; the report is in {path}");
                }
                None => {
                    print!("{text}");
                    eprintln!("{line}");
                }
            }
            // a picture that could not be used is an error for a script, after the report is written
            if rows.iter().any(|r| r.status != OK && r.status != NO_MARKS) {
                return Err(
                    "some pictures could not be used (see the status column of the report)".into(),
                );
            }
            // a folder in which nothing was found must not look like a good one to a script
            if !rows.is_empty() && rows.iter().all(|r| r.status == NO_MARKS) {
                return Err(not_passed(
                    "no marks were found in any picture of the folder",
                ));
            }
            Ok(())
        }
        "calibrate" => {
            let mut settings = config().settings();
            settings.polarity = polarity(switch(&mut args, "--light"));
            let flatten_px = flag(&mut args, "--flatten")?
                .map(|v| count(&v, "--flatten"))
                .transpose()?;
            let cfg = config();
            let pitch = match flag(&mut args, "--pitch-mm")? {
                Some(v) => num(&v, "--pitch-mm")?,
                None if cfg.pitch_mm > 0.0 => cfg.pitch_mm,
                None => {
                    return Err("calibrate needs --pitch-mm (or pitch_mm in vision.cfg), the distance in millimetres between neighbouring marks".into())
                }
            };
            let tolerance = flag(&mut args, "--tolerance")?
                .map(|v| num(&v, "--tolerance"))
                .transpose()?
                .unwrap_or(cfg.pitch_tolerance);
            finish(&args, 1)?;
            let path = args.first().ok_or("calibrate needs an image")?;
            warn_lens(&cfg);
            let img = picture(path, &cfg, flatten_px)?;
            let marks: Vec<(f64, f64)> = find_with(&img, &settings, cfg.threshold)?
                .iter()
                .map(|f| (f.x, f.y))
                .collect();
            let p = from_pitch(&marks, pitch, tolerance)?;
            println!(
                "{} marks, {pitch} mm apart: {:.6} mm per pixel (the distances to the nearest neighbour differ by {:.1} %)",
                p.marks,
                p.scale.mm_per_px,
                p.spread * 100.0
            );
            println!("mm_per_px = {:.6}", p.scale.mm_per_px);
            Ok(())
        }
        "shots" => {
            let replace = switch(&mut args, "--replace");
            let package = flag(&mut args, "--package")?;
            let table_path = flag(&mut args, "--table")?;
            let long = flag(&mut args, "--body-long")?
                .map(|v| num(&v, "--body-long"))
                .transpose()?;
            let short = flag(&mut args, "--body-short")?
                .map(|v| num(&v, "--body-short"))
                .transpose()?;
            let fov_w = flag(&mut args, "--fov-w")?
                .map(|v| num(&v, "--fov-w"))
                .transpose()?
                .ok_or(
                    "shots needs --fov-w, the width of the field of the camera in millimetres",
                )?;
            let fov_h = flag(&mut args, "--fov-h")?
                .map(|v| num(&v, "--fov-h"))
                .transpose()?
                .ok_or(
                    "shots needs --fov-h, the height of the field of the camera in millimetres",
                )?;
            let cfg = config();
            let overlap = flag(&mut args, "--overlap")?
                .map(|v| num(&v, "--overlap"))
                .transpose()?
                .unwrap_or(cfg.shots_overlap);
            let margin = flag(&mut args, "--margin")?
                .map(|v| num(&v, "--margin"))
                .transpose()?
                .unwrap_or(cfg.shots_margin);
            let output = flag(&mut args, "--output")?;
            finish(&args, 0)?;
            // nothing about the part on the command line: the size or the package of the configuration
            let (package, long, short) = if package.is_none() && long.is_none() && short.is_none() {
                if cfg.shots_part_width > 0.0 && cfg.shots_part_height > 0.0 {
                    (
                        None,
                        Some(cfg.shots_part_width),
                        Some(cfg.shots_part_height),
                    )
                } else if !cfg.inspect_package.is_empty() {
                    (Some(cfg.inspect_package.clone()), None, None)
                } else {
                    (package, long, short)
                }
            } else {
                (package, long, short)
            };
            let (width, height) = match (package, long, short) {
                (Some(name), None, None) => {
                    let file = table_path.unwrap_or_else(|| cfg.package_table.clone());
                    if file.is_empty() {
                        return Err("shots with --package needs the table of packages: --table, or package_table in vision.cfg".into());
                    }
                    let table =
                        parse_table(&read_text_limited(Path::new(&file), cfg.max_file_mib)?)
                            .map_err(|e| format!("{file}: {e}"))?;
                    let body = find_package(&table, &name)?;
                    (body.long_mm, body.short_mm)
                }
                (None, Some(l), Some(s)) => (l, s),
                _ => {
                    return Err("shots needs either --package (with a table) or both --body-long and --body-short (or shots_part_width and shots_part_height, or inspect_package, in vision.cfg)".into())
                }
            };
            let plan = shots_plan(width, height, fov_w, fov_h, overlap, margin)?;
            deliver(&shots_csv(&plan), output, replace || cfg.replace_output)?;
            eprintln!(
                "{} pictures ({} x {})",
                plan.shots.len(),
                plan.columns,
                plan.rows
            );
            Ok(())
        }
        "offset" => {
            let replace = switch(&mut args, "--replace");
            let each = switch(&mut args, "--each");
            let cfg = config();
            let opts = pick_options("offset", &mut args, &cfg)?;
            let replace = replace || cfg.replace_output;
            let format = flag(&mut args, "--format")?.unwrap_or_else(|| "csv".to_string());
            let output = flag(&mut args, "--output")?;
            finish(&args, 1)?;
            if !matches!(format.as_str(), "csv" | "json") {
                return Err(format!("--format '{format}' is not csv or json"));
            }
            if each && format == "json" {
                return Err("--each writes a CSV table; --format json is for one part".into());
            }
            let path = args.first().ok_or("offset needs an image")?;
            let (mm, body) = pick_inputs("offset", &opts, &cfg)?;
            let parts = picked_parts(path, &cfg, &opts, mm)?;
            if each {
                // every part of the picture, each on its own: the table of corrections of a tray
                let held = pick_offsets(&parts, &body, &opts.settings)?;
                deliver(&offset_table(&held, &body), output, replace)?;
                let failing = held.iter().filter(|o| !o.passes()).count();
                eprintln!(
                    "{} parts, {} pass and {} do not",
                    held.len(),
                    held.len() - failing,
                    failing
                );
                if failing > 0 {
                    return Err(not_passed(format!(
                        "{failing} of {} parts do not pass for the package {}",
                        held.len(),
                        body.name
                    )));
                }
                return Ok(());
            }
            let held = pick_offset(&parts, &body, &opts.settings)?;
            let text = if format == "json" {
                offset_json(&held, &body)
            } else {
                offset_csv(&held, &body)
            };
            deliver(&text, output, replace)?;
            let (cx, cy, cr) = held.correction();
            eprintln!(
                "offset ({:+.3}, {:+.3}) mm, turn {:+.2} degrees; correction ({:+.3}, {:+.3}) mm, {:+.2} degrees",
                held.x_mm, held.y_mm, held.rot_deg, cx, cy, cr
            );
            // a part that fails is an error for a script, after the file is written
            if !held.passes() {
                return Err(not_passed(format!(
                    "the part does not pass for the package {}: {}",
                    body.name,
                    held.reasons.join(", ")
                )));
            }
            Ok(())
        }
        "nozzle" => {
            let replace = switch(&mut args, "--replace");
            let cfg = config();
            let opts = pick_options("nozzle", &mut args, &cfg)?;
            let replace = replace || cfg.replace_output;
            let output = flag(&mut args, "--output")?;
            finish(&args, usize::MAX)?;
            if args.len() < 2 {
                return Err(
                    "nozzle needs at least two pictures, each with one part picked with the nozzle"
                        .into(),
                );
            }
            let (mm, body) = pick_inputs("nozzle", &opts, &cfg)?;
            let mut held = Vec::new();
            for path in &args {
                let parts = picked_parts(path, &cfg, &opts, mm)?;
                held.push(
                    pick_offset(&parts, &body, &opts.settings)
                        .map_err(|e| format!("{path}: {e}"))?,
                );
            }
            let e = estimate_nozzle(&held)?;
            deliver(&nozzle_cfg(&e), output, replace)?;
            eprintln!(
                "the axis of the nozzle from {} parts: ({:+.4}, {:+.4}) mm; spread {:.4} mm in x and {:.4} mm in y, the farthest part {:.4} mm from it; mean turn {:+.2} degrees",
                e.count, e.x_mm, e.y_mm, e.spread_x_mm, e.spread_y_mm, e.farthest_mm, e.mean_turn_deg
            );
            Ok(())
        }
        "quality" => {
            let replace = switch(&mut args, "--replace");
            let cfg = config();
            let mut s = cfg.quality_settings();
            for (name, slot) in [
                ("--min-contrast", &mut s.min_contrast),
                ("--min-mean", &mut s.min_mean),
                ("--max-mean", &mut s.max_mean),
                ("--min-sharpness", &mut s.min_sharpness),
            ] {
                if let Some(v) = flag(&mut args, name)? {
                    *slot = num(&v, name)?;
                }
            }
            let format = flag(&mut args, "--format")?.unwrap_or_else(|| "csv".to_string());
            let output = flag(&mut args, "--output")?;
            finish(&args, 1)?;
            if !matches!(format.as_str(), "csv" | "json") {
                return Err(format!("--format '{format}' is not csv or json"));
            }
            let path = args.first().ok_or("quality needs an image")?;
            let img = picture(path, &cfg, Some(0))?;
            let q = quality::measure(&img)?;
            let why = quality::reasons(&q, &s)?;
            let text = if format == "json" {
                quality::to_json(&q, &why)
            } else {
                quality::to_csv(&q, &why)
            };
            deliver(&text, output, replace || cfg.replace_output)?;
            eprintln!(
                "sharpness {:.2}, contrast {:.2}, mean level {:.2}: {}",
                q.sharpness,
                q.contrast,
                q.mean,
                if why.is_empty() {
                    "good".to_string()
                } else {
                    format!("poor ({})", why.join(", "))
                }
            );
            // a picture that is refused is an error for a script, after the file is written
            if !why.is_empty() {
                return Err(not_passed(format!(
                    "the picture is not good enough to measure from: {}",
                    why.join(", ")
                )));
            }
            Ok(())
        }
        "inspect" => {
            let mut s = PartSettings {
                polarity: polarity(switch(&mut args, "--light")),
                ..PartSettings::default()
            };
            let replace = switch(&mut args, "--replace");
            let flatten_px = flag(&mut args, "--flatten")?
                .map(|v| count(&v, "--flatten"))
                .transpose()?;
            let mm_per_px = flag(&mut args, "--mm-per-px")?
                .map(|v| num(&v, "--mm-per-px"))
                .transpose()?;
            let package = flag(&mut args, "--package")?;
            let table_path = flag(&mut args, "--table")?;
            let cfg = config();
            let package = package
                .or_else(|| (!cfg.inspect_package.is_empty()).then(|| cfg.inspect_package.clone()))
                .ok_or("inspect needs --package, the name of the package in the table (or inspect_package in vision.cfg)")?;
            let replace = replace || cfg.replace_output;
            let tolerance = flag(&mut args, "--tolerance")?
                .map(|v| num(&v, "--tolerance"))
                .transpose()?
                .unwrap_or(cfg.inspect_tolerance);
            let max_angle = flag(&mut args, "--max-angle")?
                .map(|v| num(&v, "--max-angle"))
                .transpose()?
                .unwrap_or(cfg.inspect_max_angle);
            let format = flag(&mut args, "--format")?.unwrap_or_else(|| "csv".to_string());
            let output = flag(&mut args, "--output")?;
            let expected_count = flag(&mut args, "--count")?
                .map(|v| count(&v, "--count"))
                .transpose()?;
            let ignore_cut = switch(&mut args, "--ignore-cut");
            finish(&args, 1)?;
            if !matches!(format.as_str(), "csv" | "json") {
                return Err(format!("--format '{format}' is not csv or json"));
            }
            let path = args.first().ok_or("inspect needs an image")?;
            let mm = mm_per_px.unwrap_or(cfg.mm_per_px);
            if mm <= 0.0 {
                return Err(
                    "inspect needs the scale: --mm-per-px, or mm_per_px in vision.cfg (the command calibrate works it out)"
                        .into(),
                );
            }
            let table_file = table_path.unwrap_or_else(|| cfg.package_table.clone());
            if table_file.is_empty() {
                return Err(
                    "inspect needs the table of packages: --table, or package_table in vision.cfg"
                        .into(),
                );
            }
            let table = parse_table(&read_text_limited(
                Path::new(&table_file),
                cfg.max_file_mib,
            )?)
            .map_err(|e| format!("{table_file}: {e}"))?;
            let body = find_package(&table, &package)?;
            s.threshold = cfg.threshold;
            s.min_area_px = cfg.part_min_area;
            s.max_area_px = cfg.part_max_area;
            s.max_parts = cfg.max_parts;
            let img = checked_picture(path, &cfg, flatten_px)?;
            let (parts, cut) = measure_parts_cut(&img, &s, Scale { mm_per_px: mm })?;
            if parts.is_empty() {
                return Err(not_passed(
                    "no_parts: no part was found in the picture, so nothing was inspected",
                ));
            }
            let judged = judge(&parts, body, tolerance, max_angle)?;
            let text = if format == "json" {
                inspect_json(&judged, body, tolerance)
            } else {
                inspect_csv(&judged, body)
            };
            deliver(&text, output, replace)?;
            let line = inspect_summary(&judged);
            eprintln!("{line}");
            // a part that fails, is missing or was not looked at is an error for a script, after the verdicts are written
            if cut > 0 && ignore_cut {
                eprintln!("{}", cut_note(cut));
            }
            if judged.iter().any(|j| !j.passes()) {
                return Err(not_passed(format!(
                    "some parts do not fit the package {}",
                    body.name
                )));
            }
            if cut > 0 && !ignore_cut {
                return Err(not_passed(cut_note(cut)));
            }
            expect_count(judged.len(), expected_count)
        }
        "lens" => {
            let mut settings = config().settings();
            settings.polarity = polarity(switch(&mut args, "--light"));
            let flatten_px = flag(&mut args, "--flatten")?
                .map(|v| count(&v, "--flatten"))
                .transpose()?;
            let cfg = config();
            let columns = flag(&mut args, "--columns")?
                .map(|v| count(&v, "--columns"))
                .transpose()?
                .unwrap_or(cfg.grid_columns);
            let rows = flag(&mut args, "--rows")?
                .map(|v| count(&v, "--rows"))
                .transpose()?
                .unwrap_or(cfg.grid_rows);
            let max_rms = flag(&mut args, "--max-rms")?
                .map(|v| num(&v, "--max-rms"))
                .transpose()?
                .unwrap_or(cfg.lens_max_rms);
            let want_residuals = switch(&mut args, "--residuals");
            let replace = switch(&mut args, "--replace");
            let format = flag(&mut args, "--format")?.unwrap_or_else(|| "csv".to_string());
            let output = flag(&mut args, "--output")?;
            if !matches!(format.as_str(), "csv" | "json") {
                return Err(format!("--format '{format}' is not csv or json"));
            }
            if !want_residuals && (output.is_some() || replace) {
                return Err("--output and --replace are for --residuals".into());
            }
            finish(&args, 1)?;
            let path = args.first().ok_or("lens needs an image")?;
            let img = picture(path, &cfg, flatten_px)?;
            let marks: Vec<(f64, f64)> = find_with(&img, &settings, cfg.threshold)?
                .iter()
                .map(|f| (f.x, f.y))
                .collect();
            let centre = (img.w as f64 / 2.0, img.h as f64 / 2.0);
            let l = fit_lens(
                &marks,
                columns,
                rows,
                centre,
                centre.0.hypot(centre.1),
                max_rms,
            )?;
            if want_residuals {
                let r = residual_report(
                    &marks,
                    columns,
                    rows,
                    centre,
                    centre.0.hypot(centre.1),
                    l.k1,
                    l.k2,
                )?;
                let text = if format == "json" {
                    residuals_to_json(&r)
                } else {
                    residuals_to_csv(&r)
                };
                deliver(&text, output, replace || cfg.replace_output)?;
                eprintln!("{}", residuals_summary(&r));
                return Ok(());
            }
            println!(
                "{} marks: k1 {:.5}, k2 {:.5}; before the correction they were {:.3} px from their lattice, after it {:.3} px",
                l.marks, l.k1, l.k2, l.rms_before, l.rms_after
            );
            println!("lens_k1 = {:.6}", l.k1);
            println!("lens_k2 = {:.6}", l.k2);
            Ok(())
        }
        "edge" => {
            let replace = switch(&mut args, "--replace");
            let cfg = config();
            let format = flag(&mut args, "--format")?.unwrap_or_else(|| "csv".to_string());
            let output = flag(&mut args, "--output")?;
            if !matches!(format.as_str(), "csv" | "json") {
                return Err(format!("--format '{format}' is not csv or json"));
            }
            let (text, sure, note) = edge_run(&mut args, &cfg, format == "json")?;
            deliver(&text, output, replace || cfg.replace_output)?;
            eprintln!("{note}");
            if sure {
                Ok(())
            } else {
                Err(not_passed("the position of the edge is not sure enough"))
            }
        }
        "histogram" => {
            let replace = switch(&mut args, "--replace");
            let cfg = config();
            let bins = flag(&mut args, "--bins")?
                .map(|v| count(&v, "--bins"))
                .transpose()?
                .unwrap_or(16);
            let flatten_px = flag(&mut args, "--flatten")?
                .map(|v| count(&v, "--flatten"))
                .transpose()?;
            let format = flag(&mut args, "--format")?.unwrap_or_else(|| "csv".to_string());
            let output = flag(&mut args, "--output")?;
            finish(&args, 1)?;
            if !matches!(format.as_str(), "csv" | "json") {
                return Err(format!("--format '{format}' is not csv or json"));
            }
            let path = args.first().ok_or("histogram needs an image")?;
            let img = picture(path, &cfg, flatten_px.or(Some(0)))?;
            let h = histogram(&img)?;
            let text = if format == "json" {
                histogram_json(&h, bins)?
            } else {
                histogram_csv(&h, bins)?
            };
            deliver(&text, output, replace || cfg.replace_output)?;
            eprintln!("{}", histogram_summary(&histogram_report(&h)));
            Ok(())
        }
        "refcheck" => {
            let replace = switch(&mut args, "--replace");
            let cfg = config();
            let format = flag(&mut args, "--format")?.unwrap_or_else(|| "csv".to_string());
            let output = flag(&mut args, "--output")?;
            if !matches!(format.as_str(), "csv" | "json") {
                return Err(format!("--format '{format}' is not csv or json"));
            }
            let (text, same, note) = refcheck_run(
                &mut args,
                &cfg,
                format == "json",
                replace || cfg.replace_output,
            )?;
            deliver(&text, output, replace || cfg.replace_output)?;
            eprintln!("{note}");
            if same {
                Ok(())
            } else {
                Err(not_passed("the picture is different from the reference"))
            }
        }
        "rings" => {
            let light = switch(&mut args, "--light");
            let flatten_px = flag(&mut args, "--flatten")?
                .map(|v| count(&v, "--flatten"))
                .transpose()?;
            let cfg = config();
            let mut s = cfg.ring_settings();
            if light {
                s.polarity = Polarity::Light;
            }
            if let Some(v) = flag(&mut args, "--min-size")? {
                s.min_diameter = num(&v, "--min-size")?;
            }
            if let Some(v) = flag(&mut args, "--max-size")? {
                s.max_diameter = num(&v, "--max-size")?;
            }
            if let Some(v) = flag(&mut args, "--split")? {
                s.split = num(&v, "--split")?;
            }
            finish(&args, 1)?;
            let path = args.first().ok_or("rings needs an image")?;
            let img = picture(path, &cfg, flatten_px)?;
            let found = find_rings(&img, &s)?;
            for (i, r) in found.iter().enumerate() {
                println!(
                    "{}: ({:.2}, {:.2}) px, outer {:.1} px, inner {:.1} px, size {}, score {:.2}, confidence {:.2}",
                    i + 1,
                    r.x,
                    r.y,
                    r.outer,
                    r.inner,
                    r.size.word(),
                    r.score,
                    r.confidence
                );
            }
            if found.is_empty() {
                println!("no rings found");
                return Err(not_passed("no rings found"));
            }
            Ok(())
        }
        "squares" => {
            let mut s = ShapeSettings {
                polarity: polarity(switch(&mut args, "--light")),
                ..ShapeSettings::default()
            };
            let flatten_px = flag(&mut args, "--flatten")?
                .map(|v| count(&v, "--flatten"))
                .transpose()?;
            let cfg = config();
            shape_settings(&mut s, &cfg, true);
            if let Some(v) = flag(&mut args, "--min-size")? {
                s.min_size = num(&v, "--min-size")?;
            }
            if let Some(v) = flag(&mut args, "--max-size")? {
                s.max_size = num(&v, "--max-size")?;
            }
            finish(&args, 1)?;
            let path = args.first().ok_or("squares needs an image")?;
            let img = picture(path, &cfg, flatten_px)?;
            let found = find_squares(&img, &s)?;
            for (i, q) in found.iter().enumerate() {
                println!(
                    "{}: ({:.2}, {:.2}) px, side {:.1} px, angle {:+.1} degrees, score {:.2}",
                    i + 1,
                    q.x,
                    q.y,
                    q.side,
                    q.angle_deg,
                    q.score
                );
            }
            if found.is_empty() {
                println!("no squares found");
                return Err(not_passed("no squares found"));
            }
            Ok(())
        }
        "crosses" => {
            let turned = switch(&mut args, "--turned");
            let mut s = CrossSettings {
                polarity: polarity(switch(&mut args, "--light")),
                ..CrossSettings::default()
            };
            let flatten_px = flag(&mut args, "--flatten")?
                .map(|v| count(&v, "--flatten"))
                .transpose()?;
            let cfg = config();
            s.threshold = cfg.threshold;
            s.min_size = cfg.cross_min_size;
            s.max_size = cfg.cross_max_size;
            s.max_elongation = cfg.cross_max_elongation;
            s.max_spots = cfg.max_parts;
            if let Some(v) = flag(&mut args, "--min-size")? {
                s.min_size = num(&v, "--min-size")?;
            }
            if let Some(v) = flag(&mut args, "--max-size")? {
                s.max_size = num(&v, "--max-size")?;
            }
            finish(&args, 1)?;
            let path = args.first().ok_or("crosses needs an image")?;
            let img = picture(path, &cfg, flatten_px)?;
            if turned {
                let mut shape = ShapeSettings {
                    polarity: s.polarity,
                    min_size: s.min_size,
                    max_size: s.max_size,
                    ..ShapeSettings::default()
                };
                shape_settings(&mut shape, &cfg, false);
                shape.polarity = s.polarity;
                shape.min_size = s.min_size;
                shape.max_size = s.max_size;
                let found = find_turned_crosses(&img, &shape)?;
                for (i, c) in found.iter().enumerate() {
                    println!(
                        "{}: ({:.2}, {:.2}) px, size {:.0} px, arm {:.1} px, angle {:+.1} degrees, score {:.2}",
                        i + 1,
                        c.x,
                        c.y,
                        c.size,
                        c.arm,
                        c.angle_deg,
                        c.score
                    );
                }
                if found.is_empty() {
                    println!("no crosses found");
                    return Err(not_passed("no crosses found"));
                }
                return Ok(());
            }
            let found = find_crosses(&img, &s)?;
            for (i, c) in found.iter().enumerate() {
                println!(
                    "{}: ({:.2}, {:.2}) px, size {:.0} px, arm {:.1} px, score {:.2}",
                    i + 1,
                    c.x,
                    c.y,
                    c.size,
                    c.arm,
                    c.score
                );
            }
            if found.is_empty() {
                println!("no crosses found");
                return Err(not_passed("no crosses found"));
            }
            Ok(())
        }
        "measure" => {
            let mut s = PartSettings {
                polarity: polarity(switch(&mut args, "--light")),
                ..PartSettings::default()
            };
            let replace = switch(&mut args, "--replace");
            let flatten_px = flag(&mut args, "--flatten")?
                .map(|v| count(&v, "--flatten"))
                .transpose()?;
            let mm_per_px = flag(&mut args, "--mm-per-px")?
                .map(|v| num(&v, "--mm-per-px"))
                .transpose()?;
            let format = flag(&mut args, "--format")?.unwrap_or_else(|| "csv".to_string());
            let output = flag(&mut args, "--output")?;
            finish(&args, 1)?;
            if !matches!(format.as_str(), "csv" | "json") {
                return Err(format!("--format '{format}' is not csv or json"));
            }
            let path = args.first().ok_or("measure needs an image")?;
            let cfg = config();
            let replace = replace || cfg.replace_output;
            let mm = mm_per_px.unwrap_or(cfg.mm_per_px);
            if mm <= 0.0 {
                return Err(
                    "measure needs the scale: --mm-per-px, or mm_per_px in vision.cfg (the command calibrate works it out)"
                        .into(),
                );
            }
            s.threshold = cfg.threshold;
            s.min_area_px = cfg.part_min_area;
            s.max_area_px = cfg.part_max_area;
            s.max_parts = cfg.max_parts;
            let img = checked_picture(path, &cfg, flatten_px)?;
            let scale = Scale { mm_per_px: mm };
            let (parts, cut) = measure_parts_cut(&img, &s, scale)?;
            if cut > 0 {
                eprintln!("{}", cut_note(cut));
            }
            let text = if format == "json" {
                to_json(&parts, img.w, img.h, scale)
            } else {
                to_csv(&parts)
            };
            deliver(&text, output, replace)
        }
        "correlate" => {
            let cfg = config();
            let mut s = cfg.correlate_settings();
            s.polarity = polarity(switch(&mut args, "--light"));
            if let Some(v) = flag(&mut args, "--diameter")? {
                s.diameter = num(&v, "--diameter")?;
            }
            if let Some(v) = flag(&mut args, "--min-score")? {
                s.min_score = num(&v, "--min-score")?;
            }
            let flatten_px = flag(&mut args, "--flatten")?
                .map(|v| count(&v, "--flatten"))
                .transpose()?;
            finish(&args, 1)?;
            let path = args.first().ok_or("correlate needs an image")?;
            let img = picture(path, &cfg, flatten_px)?;
            let found = correlate(&img, &s)?;
            print!("{}", correlate_csv(&found));
            eprintln!(
                "{} marks of {} pixels with a correlation of {} or more",
                found.len(),
                s.diameter,
                s.min_score
            );
            if found.is_empty() {
                return Err(not_passed("no marks found"));
            }
            Ok(())
        }
        "rectify" => {
            let replace = switch(&mut args, "--replace");
            let cfg = config();
            let corners = parse_corners(
                &flag(&mut args, "--corners")?
                    .ok_or("rectify needs --corners X1,Y1,X2,Y2,X3,Y3,X4,Y4")?,
            )?;
            let size = flag(&mut args, "--size")?
                .map(|v| {
                    let (w, h) = v
                        .split_once('x')
                        .ok_or_else(|| format!("--size '{v}' is not WIDTHxHEIGHT"))?;
                    Ok::<_, String>((count(w, "--size")?, count(h, "--size")?))
                })
                .transpose()?;
            let fill = flag(&mut args, "--fill")?
                .map(|v| {
                    v.trim()
                        .parse::<u8>()
                        .map_err(|_| format!("--fill '{v}' is not from 0 to 255"))
                })
                .transpose()?
                .unwrap_or(0);
            let output = flag(&mut args, "--output")?.ok_or("rectify needs --output FILE.pgm")?;
            finish(&args, 1)?;
            let path = args.first().ok_or("rectify needs an image")?;
            let img = picture(path, &cfg, Some(0))?;
            let out = rectify(&img, &corners, size, fill, cfg.rectify_max_side)?;
            write_bytes(
                Path::new(&output),
                &to_pgm(&out),
                replace || cfg.replace_output,
            )?;
            eprintln!("{} by {} pixels written to {output}", out.w, out.h);
            Ok(())
        }
        "pads" => {
            let replace = switch(&mut args, "--replace");
            let cfg = config();
            let format = flag(&mut args, "--format")?.unwrap_or_else(|| "csv".to_string());
            let output = flag(&mut args, "--output")?;
            if !matches!(format.as_str(), "csv" | "json") {
                return Err(format!("--format '{format}' is not csv or json"));
            }
            let (text, passes, note) = pads_run(&mut args, &cfg, format == "json")?;
            deliver(&text, output, replace || cfg.replace_output)?;
            eprintln!("{note}");
            if passes {
                Ok(())
            } else {
                Err(not_passed("the row of pads is not good"))
            }
        }
        "diff" => {
            let replace = switch(&mut args, "--replace");
            let cfg = config();
            let format = flag(&mut args, "--format")?.unwrap_or_else(|| "csv".to_string());
            let output = flag(&mut args, "--output")?;
            if !matches!(format.as_str(), "csv" | "json") {
                return Err(format!("--format '{format}' is not csv or json"));
            }
            let replace = replace || cfg.replace_output;
            let (text, same, note) = diff_run(&mut args, &cfg, format == "json", replace)?;
            deliver(&text, output, replace)?;
            eprintln!("{note}");
            if same {
                Ok(())
            } else {
                Err(not_passed("the pictures are not the same"))
            }
        }
        "orientation" => {
            let replace = switch(&mut args, "--replace");
            let cfg = config();
            let format = flag(&mut args, "--format")?.unwrap_or_else(|| "csv".to_string());
            let output = flag(&mut args, "--output")?;
            if !matches!(format.as_str(), "csv" | "json") {
                return Err(format!("--format '{format}' is not csv or json"));
            }
            let (text, passes, note) = orientation_run(&mut args, &cfg, format == "json")?;
            deliver(&text, output, replace || cfg.replace_output)?;
            eprintln!("{note}");
            if passes {
                Ok(())
            } else {
                Err(not_passed("the part is not held right"))
            }
        }
        "footprint" => {
            let replace = switch(&mut args, "--replace");
            let cfg = config();
            let format = flag(&mut args, "--format")?.unwrap_or_else(|| "csv".to_string());
            let output = flag(&mut args, "--output")?;
            if !matches!(format.as_str(), "csv" | "json") {
                return Err(format!("--format '{format}' is not csv or json"));
            }
            let (text, passes, note) = footprint_run(&mut args, &cfg, format == "json")?;
            deliver(&text, output, replace || cfg.replace_output)?;
            eprintln!("{note}");
            if passes {
                Ok(())
            } else {
                Err(not_passed("the footprint is not good"))
            }
        }
        "sharpmap" => {
            let replace = switch(&mut args, "--replace");
            let cfg = config();
            let format = flag(&mut args, "--format")?.unwrap_or_else(|| "csv".to_string());
            let output = flag(&mut args, "--output")?;
            if !matches!(format.as_str(), "csv" | "json") {
                return Err(format!("--format '{format}' is not csv or json"));
            }
            let replace = replace || cfg.replace_output;
            let (text, passes, note) = sharpmap_run(&mut args, &cfg, format == "json", replace)?;
            deliver(&text, output, replace)?;
            eprintln!("{note}");
            if passes {
                Ok(())
            } else {
                Err(not_passed("the picture is not sharp everywhere"))
            }
        }
        "board" => {
            let replace = switch(&mut args, "--replace");
            let cfg = config();
            let format = flag(&mut args, "--format")?.unwrap_or_else(|| "csv".to_string());
            let output = flag(&mut args, "--output")?;
            if !matches!(format.as_str(), "csv" | "json") {
                return Err(format!("--format '{format}' is not csv or json"));
            }
            let replace = replace || cfg.replace_output;
            let (text, passes, report) = board_run(&mut args, &cfg, format == "json", replace)?;
            deliver(&text, output, replace)?;
            eprint!("{report}");
            if passes {
                Ok(())
            } else {
                Err(not_passed("the board does not give a good scale"))
            }
        }
        "camera" => camcli::camera(&mut args, &config()),
        "charuco" => {
            let replace = switch(&mut args, "--replace");
            let cfg = config();
            charuco_run(&mut args, &cfg, replace || cfg.replace_output)
        }
        "server" => {
            let replace = switch(&mut args, "--replace");
            let cfg = config();
            let settings = server_settings(&mut args, &cfg)?;
            let output = flag(&mut args, "--output")?;
            if args.is_empty() {
                return Err("server needs health, config, discover, check, detect or send".into());
            }
            let sub = args.remove(0);
            // an option that the command does not use would leave the file asked for unwritten without a word
            if output.is_some() && !matches!(sub.as_str(), "config" | "detect") {
                return Err(format!(
                    "unknown option --output for server {sub} (see help)"
                ));
            }
            if replace && !matches!(sub.as_str(), "config" | "detect" | "send") {
                return Err(format!(
                    "unknown option --replace for server {sub} (see help)"
                ));
            }
            if sub == "check" {
                finish(&args, 1)?;
                let path = args.first().ok_or("server check needs a JSON file")?;
                let text = read_text_limited(Path::new(path), cfg.max_file_mib)?;
                let c = validate(&text).map_err(not_passed)?;
                println!(
                    "ok: {} result, {} findings, evidence {}, picture {} x {} px",
                    c.kind, c.findings, c.evidence, c.width, c.height
                );
                return Ok(());
            }
            if sub == "discover" {
                finish(&args, 0)?;
                let preferred = settings.server_address.clone();
                let found = discovery_client(settings)?
                    .discover()
                    .map_err(|e| describe(&e))?;
                let safe = candidates(&found, &cfg.find_settings(), &preferred);
                for c in &safe.list {
                    println!("{}", c.address);
                }
                if !safe.refused.is_empty() {
                    eprintln!(
                        "{} answer(s) left out: not a well formed address of the local network, written twice or over the limit (find_server_* in vision.cfg)",
                        safe.refused.len()
                    );
                }
                if safe.list.is_empty() {
                    eprintln!("no server answered on the local network");
                } else {
                    eprintln!("these are candidates, not proofs: any device of the network can answer. Choose the one you trust and write it as server_address");
                }
                return Ok(());
            }
            let mut client = Client::tcp(settings).map_err(|e| describe(&e))?;
            match sub.as_str() {
                "detect" => {
                    let as_artifact = switch(&mut args, "--artifact");
                    let seed = flag(&mut args, "--seed")?
                        .map(|v| {
                            v.parse::<u64>()
                                .map_err(|_| format!("--seed '{v}' is not a whole number"))
                        })
                        .transpose()?
                        .unwrap_or(0);
                    finish(&args, 2)?;
                    let (what, path) = match (args.first(), args.get(1)) {
                        (Some(w), Some(p)) => (w.clone(), p.clone()),
                        _ => return Err(
                            "server detect needs fiducials, barcode, focus or blobs and an image"
                                .into(),
                        ),
                    };
                    let bytes = read_limited(Path::new(&path), cfg.max_file_mib)?;
                    let img = from_bytes(&bytes)?;
                    let source = Source::of_file(img.w, img.h, &bytes);
                    let got = client
                        .detect(&what, &source, seed, as_artifact, &mut || {
                            std::thread::sleep(std::time::Duration::from_millis(500));
                        })
                        .map_err(|e| describe(&e))?;
                    match (&got.document, &got.artifact_id) {
                        (Some(d), _) => {
                            deliver(&format!("{d}\n"), output, replace || cfg.replace_output)?
                        }
                        (None, Some(id)) => println!("{id}"),
                        (None, None) => {}
                    }
                    eprintln!(
                        "the station of the server answered job {}: {}",
                        got.job,
                        got.artifact_id
                            .map_or("the result is above".to_string(), |id| format!(
                                "the result is kept as artifact {id}"
                            ))
                    );
                    Ok(())
                }
                "health" => {
                    finish(&args, 0)?;
                    client.health().map_err(|e| describe(&e))?;
                    println!("ok");
                    Ok(())
                }
                "config" => {
                    finish(&args, 0)?;
                    let pairs = client.fetch_config().map_err(|e| describe(&e))?;
                    let (_, done) = apply_remote(&cfg, &pairs)?;
                    let taken: Vec<(String, String)> = pairs
                        .into_iter()
                        .filter(|p| done.applied.contains(&p.0))
                        .collect();
                    deliver(&config_lines(&taken), output, replace || cfg.replace_output)?;
                    eprintln!(
                        "{} values from the server, {} left out{}",
                        done.applied.len(),
                        done.ignored.len(),
                        if done.ignored.is_empty() {
                            String::new()
                        } else {
                            format!(" ({})", done.ignored.join(", "))
                        }
                    );
                    Ok(())
                }
                "send" => {
                    if args.is_empty() {
                        return Err("server send needs quality, offset, pads, diff, orientation, footprint, sharpmap, board, fiducials, focus or blobs".into());
                    }
                    let kind = args.remove(0);
                    if matches!(kind.as_str(), "fiducials" | "focus" | "blobs") {
                        let (doc, good) = official_document(&kind, &mut args, &cfg)?;
                        let id = client.send_document(&doc).map_err(|e| describe(&e))?;
                        eprintln!(
                            "the {kind} result was sent{}",
                            id.map(|i| format!(" as {i}")).unwrap_or_default()
                        );
                        return if good {
                            Ok(())
                        } else {
                            Err(not_passed(format!("the {kind} result is not good")))
                        };
                    }
                    let (json, passes) = match kind.as_str() {
                        "quality" => {
                            finish(&args, 1)?;
                            let path = args.first().ok_or("server send quality needs an image")?;
                            let img = picture(path, &cfg, Some(0))?;
                            let q = quality::measure(&img)?;
                            let why = quality::reasons(&q, &cfg.quality_settings())?;
                            (quality::to_json(&q, &why), why.is_empty())
                        }
                        "offset" => {
                            let opts = pick_options("offset", &mut args, &cfg)?;
                            finish(&args, 1)?;
                            let path = args.first().ok_or("server send offset needs an image")?;
                            let (mm, body) = pick_inputs("offset", &opts, &cfg)?;
                            let parts = picked_parts(path, &cfg, &opts, mm)?;
                            let held = pick_offset(&parts, &body, &opts.settings)?;
                            (offset_json(&held, &body), held.passes())
                        }
                        "pads" => {
                            let (text, passes, _) = pads_run(&mut args, &cfg, true)?;
                            (text, passes)
                        }
                        "diff" => {
                            let (text, same, _) = diff_run(&mut args, &cfg, true, replace)?;
                            (text, same)
                        }
                        "orientation" => {
                            let (text, passes, _) = orientation_run(&mut args, &cfg, true)?;
                            (text, passes)
                        }
                        "footprint" => {
                            let (text, passes, _) = footprint_run(&mut args, &cfg, true)?;
                            (text, passes)
                        }
                        "sharpmap" => {
                            let (text, passes, _) = sharpmap_run(&mut args, &cfg, true, replace)?;
                            (text, passes)
                        }
                        "board" => {
                            let (text, passes, _) = board_run(&mut args, &cfg, true, replace)?;
                            (text, passes)
                        }
                        other => {
                            return Err(format!(
                                "{other}: server send takes quality, offset, pads, diff, orientation, footprint, sharpmap, board, fiducials, focus or blobs"
                            ))
                        }
                    };
                    let id = client.send_result(&kind, &json).map_err(|e| describe(&e))?;
                    eprintln!(
                        "the {kind} result was sent{}",
                        id.map(|i| format!(" as {i}")).unwrap_or_default()
                    );
                    // a result that is refused is an error for a script, after it was sent
                    if passes {
                        Ok(())
                    } else {
                        Err(not_passed(format!("the {kind} result is not good")))
                    }
                }
                other => Err(format!(
                    "{other}: server takes health, config, discover, check, detect or send"
                )),
            }
        }
        other => Err(format!("{other}: unknown command (see help)")),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    // the default values are not the ones of the person: an offset worked out without the axis of the nozzle or the mirror of the camera would move a machine the wrong way
    let wants_help = matches!(args.first().map(String::as_str), None | Some("help"))
        || args.iter().any(|a| a == "--help" || a == "-h");
    if !wants_help {
        if let Some(problem) = &loaded().1 {
            eprintln!("error: {problem}; nothing was done: correct the configuration file or take it away");
            return ExitCode::from(1);
        }
    }
    if let Some(cmd) = args
        .first()
        .filter(|c| !wants_help && verbs::COMMANDS.contains(&c.as_str()))
    {
        // a command that could not be carried out ends with 1, a check that was not passed and a wrong use with 2
        return match verbs::run(cmd, args[1..].to_vec()) {
            Ok(0) => ExitCode::SUCCESS,
            Ok(n) => ExitCode::from(n),
            Err(e) => {
                eprintln!("error: {}", e.trim_start_matches(NOT_PASSED));
                ExitCode::from(exit_code(&e))
            }
        };
    }
    match run(args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {}", e.trim_start_matches(NOT_PASSED));
            ExitCode::from(exit_code(&e))
        }
    }
}

/// The exit code for an error: 2 when a check was not passed or the command line was used wrongly (an unknown command or option, a value that does not make
/// sense or one that is missing; told by the words of the message, so the English ones) and 1 for a failure of the work (a file that cannot be read or written).
fn exit_code(message: &str) -> u8 {
    const USAGE: [&str; 10] = [
        "--lang '",
        "unknown ",
        "(see help)",
        "unexpected argument",
        " needs ",
        "is not a number",
        " must be ",
        "has no value",
        "is given twice",
        ": it is card, calibrate or guide",
    ];
    if message.starts_with(NOT_PASSED) || USAGE.iter().any(|m| message.contains(m)) {
        2
    } else {
        1
    }
}
