// =============================================================================
// EH3D-VISION-STUDIO - src/calibpanel.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The calibration of the camera step by step in the window, without a screen: the board to print, a picture of it (from the camera of `vision.cfg` or the one that is open), the corners,
//! the fit and the file. It does what the commands `charuco card`, `charuco calibrate` and `charuco guide` do, with the same settings and the same refusals.

use std::path::Path;

use crate::charuco::detect::{detect, Detection};
use crate::charuco::guide::take_picture;
use crate::charuco::solve::{calibrate, Calibration};
use crate::charuco::{card, BoardSpec, Dictionary};
use crate::image::Gray;
use crate::lang::Msg;
use crate::window::{file_name, Status, Window};

/// The picture the calibration is made from.
#[derive(Debug, Clone)]
pub struct CalibPicture {
    pub gray: Gray,
    /// `picture` (the open one), `camera` or `simulator`.
    pub evidence: &'static str,
    /// The name, the backend and the evidence of the camera, when one took the picture.
    pub camera: Option<(String, &'static str)>,
}

/// What the window holds of the calibration; each step forgets the ones after it.
#[derive(Debug, Clone, Default)]
pub struct CalibPanel {
    pub picture: Option<CalibPicture>,
    pub found: Option<Detection>,
    pub result: Option<Calibration>,
    /// The last fit was refused for the lack of a measured distance.
    pub measure_asked: bool,
}

impl CalibPanel {
    fn take(&mut self, picture: CalibPicture) {
        *self = CalibPanel {
            picture: Some(picture),
            ..CalibPanel::default()
        };
    }
}

impl Window {
    fn board(&mut self) -> Option<(BoardSpec, Dictionary)> {
        let spec = self.cfg.board_spec();
        match Dictionary::for_board(&spec) {
            Ok(dict) => Some((spec, dict)),
            Err(e) => {
                self.status = Status::Failed(e);
                None
            }
        }
    }

    fn calib_write(&mut self, path: &Path, text: &str) -> bool {
        if self.refused_for_the_configuration() {
            return false;
        }
        if self.is_opened_file(path) {
            self.status = Status::SameFile;
            return false;
        }
        match crate::limit::write_bytes(path, text.as_bytes(), self.cfg.replace_output) {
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

    /// Writes the board of `vision.cfg` as a drawing to print at 100 %.
    pub fn calib_save_card(&mut self, path: &Path) -> bool {
        let Some((spec, dict)) = self.board() else {
            return false;
        };
        match card::svg(&spec, &dict, self.lang) {
            Ok(svg) => self.calib_write(path, &svg),
            Err(e) => {
                self.status = Status::Failed(e);
                false
            }
        }
    }

    /// Takes a picture with the camera of `vision.cfg`.
    pub fn calib_take(&mut self) -> bool {
        if self.refused_for_the_configuration() {
            return false;
        }
        let mut camera = None;
        match take_picture(&self.cfg, &mut |name, _, _| camera = Some(name.to_string())) {
            Ok(shot) => {
                self.calib.take(CalibPicture {
                    gray: shot.gray,
                    evidence: shot.evidence,
                    camera: camera.map(|name| (name, shot.backend)),
                });
                self.status = Status::Ready;
                true
            }
            Err(e) => {
                self.status = Status::Failed(e.text(self.lang));
                false
            }
        }
    }

    /// Takes the open picture, as the command `charuco calibrate` takes a file.
    pub fn calib_use_open(&mut self) -> bool {
        let Some(img) = &self.image else {
            self.status = Status::NeedImage;
            return false;
        };
        self.calib.take(CalibPicture {
            gray: img.gray.clone(),
            evidence: "picture",
            camera: None,
        });
        self.status = Status::Ready;
        true
    }

    /// Looks for the board in the picture that was taken.
    pub fn calib_find(&mut self) -> bool {
        let Some((spec, dict)) = self.board() else {
            return false;
        };
        let Some(picture) = &self.calib.picture else {
            self.status = Status::NeedImage;
            return false;
        };
        self.calib.result = None;
        self.calib.measure_asked = false;
        match detect(&picture.gray, &spec, &dict) {
            Ok(found) => {
                self.calib.found = Some(found);
                self.status = Status::Ready;
                true
            }
            Err(e) => {
                self.calib.found = None;
                self.status = Status::Failed(e.text(self.lang));
                false
            }
        }
    }

    /// Whether a calibration that was not compared with a measured distance is accepted.
    pub fn set_calib_unchecked(&mut self, on: bool) {
        self.cfg.calib_allow_unchecked = on;
        self.calib.result = None;
    }

    /// Fits the corners that were found, with the settings of `vision.cfg`.
    pub fn calib_fit(&mut self) -> bool {
        if self.refused_for_the_configuration() {
            return false;
        }
        let (Some(picture), Some(found)) = (&self.calib.picture, &self.calib.found) else {
            self.status = Status::NeedImage;
            return false;
        };
        let spec = self.cfg.board_spec();
        let fit = calibrate(found, &spec, &self.cfg.calib_settings())
            .and_then(|c| c.with_evidence(picture.evidence));
        match fit {
            Ok(cal) => {
                self.calib.result = Some(cal);
                self.calib.measure_asked = false;
                self.status = Status::Ready;
                true
            }
            Err(e) => {
                self.calib.result = None;
                self.calib.measure_asked = e.code == crate::capture::Code::CalibUnverified;
                self.status = Status::Failed(e.text(self.lang));
                false
            }
        }
    }

    /// Writes the calibration that passed to a file, which is never the open picture and replaces one only when `replace_output` says so.
    pub fn calib_save(&mut self, path: &Path) -> bool {
        let Some(cal) = &self.calib.result else {
            self.status = Status::NeedImage;
            return false;
        };
        let text = cal.to_text();
        self.calib_write(path, &text)
    }

    /// What the steps that were done say, in the language of the window.
    pub fn calib_lines(&self) -> Vec<String> {
        let lang = self.lang;
        let spec = self.cfg.board_spec();
        let mut lines = vec![Msg::GuideBoard.with(
            lang,
            &[
                &spec.cols.to_string(),
                &spec.rows.to_string(),
                &spec.square_mm.to_string(),
            ],
        )];
        let Some(picture) = &self.calib.picture else {
            return lines;
        };
        if let Some((name, backend)) = &picture.camera {
            lines.push(Msg::GuideCamera.with(lang, &[name.as_str(), backend, picture.evidence]));
        }
        lines.push(Msg::GuidePicture.with(
            lang,
            &[&picture.gray.w.to_string(), &picture.gray.h.to_string()],
        ));
        if let Some(found) = &self.calib.found {
            lines.push(Msg::GuideCorners.with(lang, &[&found.corners.len().to_string()]));
        }
        if self.calib.measure_asked {
            let row = (spec.cols.saturating_sub(2)) as f64 * spec.square_mm;
            lines.push(Msg::CalibMeasure.with(lang, &[&row.to_string()]));
        }
        if let Some(cal) = &self.calib.result {
            lines.push(Msg::GuideFit.with(
                lang,
                &[
                    &format!("{:.5}", cal.mm_per_px),
                    &format!("{:.3}", cal.rms_px),
                ],
            ));
            if cal.evidence != "camera" {
                lines.push(Msg::GuideNotACamera.tr(lang).to_string());
            }
        }
        lines
    }
}
