// =============================================================================
// EH3D-VISION-STUDIO - src/trainpanel.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The training of a mark in the window, without a screen: the rectangles that are drawn around a mark, the mark that they make, its file and the places where the picture looks like it.
//! It does what the commands `train` and `locate` do, with the same settings and the same refusals.

use std::path::Path;

use crate::lang::Msg;
use crate::train::{
    ambiguity, locate, train, Found, Rect, Template, BAD_FILE, MARK_AMBIGUOUS, MAX_FILE,
    MAX_SAMPLES, SAMPLE_COUNT,
};
use crate::window::{file_name, Status, Window};

/// What the window holds of the training of a mark.
#[derive(Debug, Clone, Default)]
pub struct TrainPanel {
    /// Whether a drag on the picture draws an example instead of moving the picture.
    pub drawing: bool,
    /// The rectangles around the same mark, in pixels of the open picture; all of one size.
    pub examples: Vec<Rect>,
    /// The mark that was trained or read from a file.
    pub mark: Option<Template>,
    /// The places of the open picture that look like the mark.
    pub found: Vec<Found>,
}

impl TrainPanel {
    /// Forgets what belongs to a picture; the mark itself stays.
    pub fn forget_picture(&mut self) {
        self.examples.clear();
        self.found.clear();
    }
}

/// A rectangle of `w` by `h` pixels centred at `centre`, moved inside a picture of `iw` by `ih` pixels; `None` when it is larger than the picture.
fn placed(centre: (f64, f64), w: usize, h: usize, iw: usize, ih: usize) -> Option<Rect> {
    if w == 0 || h == 0 || w > iw || h > ih {
        return None;
    }
    let start = |c: f64, side: usize, most: usize| {
        (c - side as f64 / 2.0)
            .round()
            .clamp(0.0, (most - side) as f64) as usize
    };
    Some(Rect {
        x: start(centre.0, w, iw),
        y: start(centre.1, h, ih),
        w,
        h,
    })
}

impl Window {
    /// Takes the drag from `from` to `to` (pixels of the picture) as an example. The first one sets the size; the ones after it keep that size and only their centre counts, so that a
    /// person does not have to draw the same size twice.
    pub fn add_example(&mut self, from: (f64, f64), to: (f64, f64)) -> bool {
        let Some(img) = &self.image else {
            self.status = Status::NeedImage;
            return false;
        };
        let (iw, ih) = (img.gray.w, img.gray.h);
        if ![from.0, from.1, to.0, to.1].iter().all(|v| v.is_finite()) {
            return false;
        }
        if self.train.examples.len() >= MAX_SAMPLES {
            self.status = Status::Failed(format!("{SAMPLE_COUNT}: at most {MAX_SAMPLES} examples"));
            return false;
        }
        let (w, h) = match self.train.examples.first() {
            Some(r) => (r.w, r.h),
            None => {
                let side =
                    |a: f64, b: f64, most: usize| (a - b).abs().round().min(most as f64) as usize;
                (side(from.0, to.0, iw), side(from.1, to.1, ih))
            }
        };
        let least = self.cfg.train_min_side;
        let most = self.cfg.train_max_side;
        let centre = ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0);
        match placed(centre, w, h, iw, ih) {
            Some(r) if w >= least && h >= least && w <= most && h <= most => {
                self.train.examples.push(r);
                self.status = Status::ExampleCount(self.train.examples.len());
                true
            }
            _ => {
                self.status = Status::ExampleSize { least, most };
                false
            }
        }
    }

    /// Forgets the examples.
    pub fn clear_examples(&mut self) {
        self.train.examples.clear();
        self.status = Status::ExampleCount(0);
    }

    /// Makes the mark out of the examples.
    pub fn train_mark(&mut self) -> bool {
        if self.refused_for_the_configuration() {
            return false;
        }
        let result = match self.image {
            Some(_) => self
                .working()
                .and_then(|g| train(&g, &self.train.examples, &self.cfg.train_settings())),
            None => {
                self.status = Status::NeedImage;
                return false;
            }
        };
        match result {
            Ok(t) => {
                self.status = Status::MarkReady {
                    w: t.w,
                    h: t.h,
                    samples: t.samples,
                };
                self.train.mark = Some(t);
                self.train.found.clear();
                true
            }
            Err(e) => {
                self.status = Status::Failed(e);
                false
            }
        }
    }

    /// Writes the mark to a file. The picture and the design that were opened are never written over, and a file that exists only when `replace_output` says so.
    pub fn save_mark(&mut self, path: &Path) -> bool {
        if self.refused_for_the_configuration() {
            return false;
        }
        let Some(mark) = &self.train.mark else {
            self.status = Status::NeedTrainedMark;
            return false;
        };
        if self.is_opened_file(path) {
            self.status = Status::SameFile;
            return false;
        }
        match crate::limit::write_bytes(path, &mark.to_bytes(), self.cfg.replace_output) {
            Ok(()) => {
                self.status = Status::MarkSaved(file_name(path));
                true
            }
            Err(e) => {
                self.status = Status::Failed(e);
                false
            }
        }
    }

    /// Reads the file of a mark, within the same limits as the command `locate`.
    pub fn load_mark(&mut self, path: &Path) -> bool {
        let bytes = match self.read_limited(path) {
            Ok(b) => b,
            Err(s) => {
                self.status = s;
                return false;
            }
        };
        let read = if bytes.len() > MAX_FILE {
            Err(format!("{BAD_FILE}: the file is larger than the limit"))
        } else {
            Template::from_bytes(&bytes)
        };
        match read {
            Ok(t) => {
                self.status = Status::MarkReady {
                    w: t.w,
                    h: t.h,
                    samples: t.samples,
                };
                self.train.mark = Some(t);
                self.train.found.clear();
                true
            }
            Err(e) => {
                self.status = Status::Failed(format!("{}: {e}", file_name(path)));
                false
            }
        }
    }

    /// Looks for the mark in the picture, turned as far as `train_turn_max_deg` says. A mark that looks like itself when it is moved is refused, as by the command `locate`.
    pub fn find_trained_mark(&mut self) -> bool {
        self.train.found.clear();
        let Some(mark) = self.train.mark.clone() else {
            self.status = Status::NeedTrainedMark;
            return false;
        };
        if self.image.is_none() {
            self.status = Status::NeedImage;
            return false;
        }
        let settings = self.cfg.train_settings();
        let alike = ambiguity(&mark.data, mark.w, mark.h);
        if alike > settings.max_ambiguity {
            self.status = Status::Failed(format!(
                "{MARK_AMBIGUOUS}: the mark looks like itself {alike:.2} when it is moved a few pixels, more than the {} that is allowed",
                settings.max_ambiguity
            ));
            return false;
        }
        match self.working().and_then(|g| locate(&g, &mark, &settings)) {
            Ok(found) => {
                self.status = Status::MarkFound(found.len());
                self.train.found = found;
                !self.train.found.is_empty()
            }
            Err(e) => {
                self.status = Status::Failed(e);
                false
            }
        }
    }

    /// The label of the state of the mark for the panel.
    pub fn mark_line(&self) -> String {
        match &self.train.mark {
            Some(t) => Msg::MarkReady.with(
                self.lang,
                &[&t.w.to_string(), &t.h.to_string(), &t.samples.to_string()],
            ),
            None => Msg::NoTrainedMark.tr(self.lang).to_string(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::capture::sim::{home, render, Look, Scene};
    use crate::config::Config;
    use crate::lang::Lang;
    use crate::window::Loaded;

    /// A mark with a shape of its own: a dark L with a dot, so that no turn and no shift of it looks like it.
    fn shape() -> crate::image::Gray {
        let mut g = crate::image::Gray::blank(31, 31, 220).unwrap();
        for y in 4..27 {
            for x in 6..11 {
                g.data[y * 31 + x] = 30;
            }
        }
        for y in 22..27 {
            for x in 6..24 {
                g.data[y * 31 + x] = 30;
            }
        }
        g.disc(21.0, 9.0, 4.0, 60);
        g
    }

    fn picture(turn: f64) -> crate::image::Gray {
        let mut pose = home();
        pose.theta_deg = turn;
        let scene = Scene::Stamps {
            design: vec![(12.0, 6.0)],
            mm_per_px: 0.25,
            mark: shape(),
        };
        let look = Look {
            pose,
            exposure: 100.0,
            gain: 0.0,
        };
        render(&scene, &look, 200, 160)
    }

    fn window(turn: f64) -> Window {
        let cfg = Config {
            train_turn_max_deg: 60.0,
            ..Config::default()
        };
        let mut w = Window::new(Lang::En, cfg, None);
        w.image = Some(Loaded {
            name: "a.pgm".into(),
            path: "a.pgm".into(),
            gray: picture(turn),
        });
        w
    }

    /// Where the pose puts the mark in the picture of `picture`.
    fn centre(turn: f64) -> (f64, f64) {
        let (s, c) = turn.to_radians().sin_cos();
        (
            100.0 + (c * 12.0 - s * 6.0) / 0.25,
            80.0 - (s * 12.0 + c * 6.0) / 0.25,
        )
    }

    #[test]
    fn a_mark_drawn_on_a_simulated_picture_is_trained_and_found_again_turned() {
        let mut w = window(0.0);
        let c = centre(0.0);
        assert!(w.add_example((c.0 - 17.0, c.1 - 17.0), (c.0 + 17.0, c.1 + 17.0)));
        assert!(w.train_mark(), "{:?}", w.status);
        assert_eq!(w.train.mark.as_ref().unwrap().w, 34);
        w.image.as_mut().unwrap().gray = picture(35.0);
        assert!(w.find_trained_mark(), "{:?}", w.status);
        let at = centre(35.0);
        let best = w.train.found[0];
        assert!(
            (best.x - at.0).abs() < 1.5 && (best.y - at.1).abs() < 1.5,
            "{best:?}"
        );
        // the search turns clockwise on the screen and the board turned the other way
        assert!((best.angle_deg + 35.0).abs() < 2.0, "{best:?}");
    }

    #[test]
    fn the_examples_after_the_first_keep_its_size_and_stay_inside_the_picture() {
        let mut w = window(0.0);
        assert!(w.add_example((10.0, 10.0), (40.0, 30.0)));
        assert!(w.add_example((199.0, 159.0), (199.0, 159.0)));
        assert_eq!(
            w.train.examples[1],
            Rect {
                x: 170,
                y: 140,
                w: 30,
                h: 20
            }
        );
        w.clear_examples();
        assert!(w.train.examples.is_empty());
    }

    #[test]
    fn a_drag_of_the_wrong_size_and_a_missing_mark_are_refused() {
        let mut w = window(0.0);
        assert!(!w.add_example((10.0, 10.0), (12.0, 12.0)));
        assert!(matches!(w.status, Status::ExampleSize { .. }));
        assert!(!w.add_example((0.0, 0.0), (199.0, 159.0)));
        assert!(!w.add_example((f64::NAN, 0.0), (20.0, 20.0)));
        assert!(w.train.examples.is_empty());
        assert!(!w.train_mark());
        assert!(!w.find_trained_mark());
        assert_eq!(w.status, Status::NeedTrainedMark);
        assert!(!w.save_mark(Path::new("never.eh3dmark")));
    }

    #[test]
    fn a_mark_is_saved_and_read_again_and_a_file_is_not_written_over() {
        let dir = std::env::temp_dir().join(format!("eh3d-vision-mark-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("l.eh3dmark");
        let mut w = window(0.0);
        let c = centre(0.0);
        assert!(w.add_example((c.0 - 17.0, c.1 - 17.0), (c.0 + 17.0, c.1 + 17.0)));
        assert!(w.train_mark());
        assert!(w.save_mark(&file), "{:?}", w.status);
        assert!(!w.save_mark(&file));
        let trained = w.train.mark.clone();
        w.train.mark = None;
        assert!(w.load_mark(&file), "{:?}", w.status);
        assert_eq!(w.train.mark, trained);
        std::fs::write(&file, b"not a mark").unwrap();
        assert!(!w.load_mark(&file));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
