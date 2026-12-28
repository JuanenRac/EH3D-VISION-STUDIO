// =============================================================================
// EH3D-VISION-STUDIO - src/gui.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The window itself (built with the `gui` feature): it draws the state of `window::Window` and passes on what the person does. Everything that can be decided without a screen is
//! decided there, in code that is tested.

use crate::browse::{self, Browser};
use crate::config::Config;
use crate::image::Gray;
use crate::lang::{Lang, Msg};
use crate::readings::EDGE_LABELS;
use crate::ring::SizeClass;
use crate::server::{find_server_candidates, link_settings, panel_client, sc, APP};
use crate::shot::{ShotRequest, ShotTheme, PATIENCE_FRAMES};
use crate::tools::ShapeKind;
use crate::window::{
    Section, Status, Window, DESIGN_EXTENSIONS, IMAGE_EXTENSIONS, OUTPUT_EXTENSIONS,
};
use eframe::egui::{
    self, Color32, FontData, FontDefinitions, FontFamily, Pos2, Rect, Stroke, TextureOptions,
};
use eh3d_view::server_gui;
use eh3d_view::server_panel::{error_text, ServerPanel};
use eh3d_view::texts::Lang as ViewLang;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

// the colours of the theme Forge, the one the other programs of the suite start with: amber on charcoal
const BACKGROUND: Color32 = Color32::from_rgb(0x0f, 0x0d, 0x0b);
const PANEL: Color32 = Color32::from_rgb(0x17, 0x13, 0x10);
const RAISED: Color32 = Color32::from_rgb(0x22, 0x1c, 0x17);
const TEXT: Color32 = Color32::from_rgb(0xf4, 0xec, 0xe0);
const DIM: Color32 = Color32::from_rgb(0x9c, 0x8d, 0x7a);
const ACCENT: Color32 = Color32::from_rgb(0xff, 0xb0, 0x00);
const OK: Color32 = Color32::from_rgb(0x9b, 0xe3, 0x4a);
const DANGER: Color32 = Color32::from_rgb(0xff, 0x54, 0x70);
const MARK: Color32 = Color32::from_rgb(0x2f, 0xd8, 0xff);

/// The longest side of the texture the picture is drawn with; a larger picture is shown reduced (the marks are still placed on the full picture).
const TEXTURE_SIDE: usize = 4096;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Image,
    Design,
    Export,
    Other,
    Mask,
    SaveMark,
    LoadMark,
    SaveCard,
    SaveCalibration,
}

enum Outcome {
    Cancel,
    Pick(PathBuf),
}

/// The window that opens a file or asks for the name of the file to write.
struct Dialog {
    kind: Kind,
    browser: Browser,
    /// The name being typed when the window asks for a file to write.
    export: Option<String>,
}

/// What a search for servers on the network found: the `host:port` of each, or the reason it could not run.
type Found = Result<Vec<String>, sc::ClientError>;

/// The settings of the server in the window: the panel of the suite (the boxes, the login, the state of the link), the client it works through and the search on the network, which
/// runs in a thread because it waits for answers.
struct ServerUi {
    panel: ServerPanel,
    client: sc::Client,
    /// The search that is running, and what the last one found.
    search: Option<Arc<Mutex<Option<Found>>>>,
    found: Option<Found>,
}

impl ServerUi {
    fn new(cfg: &Config) -> ServerUi {
        let settings = link_settings(cfg).unwrap_or_default();
        ServerUi {
            panel: ServerPanel::new(&settings, APP),
            client: panel_client(&settings),
            search: None,
            found: None,
        }
    }
}

/// The language of the panel of the suite that is the one of the window.
fn view_lang(lang: Lang) -> ViewLang {
    ViewLang::from_code(lang.code()).unwrap_or(ViewLang::En)
}

struct App {
    win: Window,
    server: ServerUi,
    /// The picture mode, while the window is there only to be photographed.
    shot: Option<ShotState>,
    dialog: Option<Dialog>,
    fit_pending: bool,
    /// Where the drag that draws an example began, in pixels of the picture.
    drag_from: Option<(f64, f64)>,
    texture: Option<(u64, egui::TextureHandle)>,
}

fn extension_is(path: &Path, list: &[&str]) -> bool {
    path.extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
        .is_some_and(|e| list.contains(&e.as_str()))
}

impl App {
    fn new(cfg: Config, problem: Option<String>, files: &[PathBuf]) -> App {
        let lang = Lang::from_setting(&cfg.language);
        let server = ServerUi::new(&cfg);
        let mut app = App {
            win: Window::new(lang, cfg, problem),
            server,
            shot: None,
            dialog: None,
            fit_pending: false,
            drag_from: None,
            texture: None,
        };
        for f in files {
            app.open_any(f);
        }
        app
    }

    /// Opens a file by what it is: a picture or the points of a design.
    fn open_any(&mut self, path: &Path) {
        if extension_is(path, &DESIGN_EXTENSIONS) {
            self.win.load_design(path);
        } else if self.win.open_image(path) {
            self.fit_pending = true;
        }
    }

    fn folder(&self) -> PathBuf {
        self.win
            .image
            .as_ref()
            .and_then(|i| i.path.parent().map(|p| p.to_path_buf()))
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(browse::start_dir)
    }

    fn open_dialog(&mut self, kind: Kind) {
        let extensions: &[&'static str] = match kind {
            Kind::Image | Kind::Other | Kind::Mask => &IMAGE_EXTENSIONS,
            Kind::Design => &DESIGN_EXTENSIONS,
            Kind::Export => &OUTPUT_EXTENSIONS,
            Kind::SaveMark | Kind::LoadMark => &["eh3dmark"],
            Kind::SaveCard => &["svg"],
            Kind::SaveCalibration => &["cal"],
        };
        let export = match kind {
            Kind::Export => Some(self.win.suggested_output()),
            Kind::SaveMark => Some("mark.eh3dmark".to_string()),
            Kind::SaveCard => Some("board.svg".to_string()),
            Kind::SaveCalibration => Some("camera.cal".to_string()),
            _ => None,
        };
        self.dialog = Some(Dialog {
            kind,
            browser: Browser::new(self.folder(), extensions),
            export,
        });
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        egui::Panel::top("top").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("EH3D-VISION-STUDIO")
                        .strong()
                        .size(18.0)
                        .color(ACCENT),
                );
                ui.separator();
                if ui.button(Msg::OpenImage.tr(lang)).clicked() {
                    self.open_dialog(Kind::Image);
                }
                if ui.button(Msg::OpenDesign.tr(lang)).clicked() {
                    self.open_dialog(Kind::Design);
                }
                let can_export = self.win.isocam_lines().is_some();
                if ui
                    .add_enabled(can_export, egui::Button::new(Msg::ExportIsocam.tr(lang)))
                    .clicked()
                {
                    self.open_dialog(Kind::Export);
                }
                if ui
                    .add_enabled(
                        self.win.image.is_some(),
                        egui::Button::new(Msg::Fit.tr(lang)),
                    )
                    .clicked()
                {
                    self.fit_pending = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::ComboBox::from_id_salt("language")
                        .selected_text(self.win.lang.name())
                        .show_ui(ui, |ui| {
                            for l in Lang::ALL {
                                ui.selectable_value(&mut self.win.lang, l, l.name());
                            }
                        });
                    ui.label(egui::RichText::new(Msg::Language.tr(lang)).color(DIM));
                });
            });
        });
    }

    /// The fields of one section; true when the person left a field of the search (the marks are then looked for again).
    fn fields(&mut self, ui: &mut egui::Ui, section: Section) -> bool {
        let lang = self.win.lang;
        let mut left = false;
        for i in 0..self.win.fields.len() {
            if self.win.fields[i].section != section {
                continue;
            }
            let label = self.win.fields[i].label.tr(lang);
            let mut text = self.win.fields[i].text.clone();
            ui.label(label);
            let response =
                ui.add(egui::TextEdit::singleline(&mut text).desired_width(f32::INFINITY));
            if response.changed() {
                self.win.set_field(i, text);
            }
            if response.lost_focus() {
                left = true;
            }
        }
        left
    }

    fn heading(ui: &mut egui::Ui, text: &str) {
        ui.add_space(8.0);
        ui.label(egui::RichText::new(text).strong().color(ACCENT));
        ui.separator();
    }

    fn search_section(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        Self::heading(ui, Msg::SearchTitle.tr(lang));
        let mut again = self.fields(ui, Section::Search) && self.win.image.is_some();
        let mut light = self.win.light_marks();
        if ui.checkbox(&mut light, Msg::LightMarks.tr(lang)).changed() {
            self.win.set_light_marks(light);
            again = self.win.image.is_some();
        }
        if ui
            .add_enabled(
                self.win.image.is_some(),
                egui::Button::new(Msg::Detect.tr(lang)),
            )
            .clicked()
        {
            again = true;
        }
        if again {
            self.win.detect();
        }
    }

    /// The centres to a fraction of a pixel, with the confidence of each mark.
    fn refine_section(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        Self::heading(ui, Msg::RefineTitle.tr(lang));
        let mut on = self.win.cfg.refine_subpixel;
        let changed = ui.checkbox(&mut on, Msg::RefineSubpixel.tr(lang)).changed();
        if changed {
            self.win.cfg.refine_subpixel = on;
        }
        let left = self.fields(ui, Section::Refine);
        if (changed || left) && self.win.image.is_some() {
            self.win.detect();
        }
    }

    fn pitch_section(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        Self::heading(ui, Msg::PitchTitle.tr(lang));
        self.fields(ui, Section::Pitch);
        let ready = self.win.image.is_some() && !self.win.marks.is_empty();
        if ui
            .add_enabled(ready, egui::Button::new(Msg::ScaleFromPitch.tr(lang)))
            .clicked()
        {
            self.win.calibrate_pitch();
        }
    }

    fn shapes_section(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        Self::heading(ui, Msg::ShapesTitle.tr(lang));
        self.fields(ui, Section::Shapes);
        let has_image = self.win.image.is_some();
        ui.horizontal(|ui| {
            if ui
                .add_enabled(has_image, egui::Button::new(Msg::FindSquares.tr(lang)))
                .clicked()
            {
                self.win.find_shapes(ShapeKind::Square);
            }
            if ui
                .add_enabled(has_image, egui::Button::new(Msg::FindCrosses.tr(lang)))
                .clicked()
            {
                self.win.find_shapes(ShapeKind::Cross);
            }
        });
        let lines = self.win.shape_lines();
        egui::ScrollArea::vertical()
            .id_salt("shapes")
            .max_height(120.0)
            .show(ui, |ui| {
                for line in lines {
                    ui.label(egui::RichText::new(line).color(DIM));
                }
            });
    }

    fn rings_section(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        Self::heading(ui, Msg::RingsTitle.tr(lang));
        self.fields(ui, Section::Rings);
        if ui
            .add_enabled(
                self.win.image.is_some(),
                egui::Button::new(Msg::FindRings.tr(lang)),
            )
            .clicked()
        {
            self.win.find_ring_marks();
        }
        let lines = self.win.ring_lines();
        egui::ScrollArea::vertical()
            .id_salt("rings")
            .max_height(120.0)
            .show(ui, |ui| {
                for line in lines {
                    ui.label(egui::RichText::new(line).color(DIM));
                }
            });
    }

    fn measure_section(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        Self::heading(ui, Msg::PartsTitle.tr(lang));
        self.fields(ui, Section::Measure);
        let has_image = self.win.image.is_some();
        let has_parts = !self.win.parts.is_empty();
        ui.horizontal(|ui| {
            if ui
                .add_enabled(has_image, egui::Button::new(Msg::MeasureParts.tr(lang)))
                .clicked()
            {
                self.win.measure();
            }
            if ui
                .add_enabled(has_parts, egui::Button::new(Msg::SaveParts.tr(lang)))
                .clicked()
            {
                self.win.save_parts();
            }
        });
        let lines = self.win.part_lines();
        egui::ScrollArea::vertical()
            .id_salt("parts")
            .max_height(140.0)
            .show(ui, |ui| {
                for line in lines {
                    ui.label(egui::RichText::new(line).color(DIM));
                }
            });
    }

    fn batch_section(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        Self::heading(ui, Msg::BatchTitle.tr(lang));
        self.fields(ui, Section::Batch);
        let mut replace = self.win.cfg.replace_output;
        if ui
            .checkbox(&mut replace, Msg::ReplaceOutput.tr(lang))
            .changed()
        {
            self.win.cfg.replace_output = replace;
        }
        if self.win.batch_running() {
            // the pictures are read in a thread: the window keeps answering, shows how far it is and can stop it
            let fraction = self.win.batch_fraction();
            ui.add(egui::ProgressBar::new(fraction).text(format!("{:.0} %", fraction * 100.0)));
            if ui.button(Msg::Cancel.tr(lang)).clicked() {
                self.win.cancel_batch();
            }
        } else if ui
            .add_enabled(
                self.win.image.is_some(),
                egui::Button::new(Msg::BatchRun.tr(lang)),
            )
            .clicked()
        {
            self.win.start_batch_report();
        }
    }

    fn marks_section(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        Self::heading(ui, Msg::Marks.tr(lang));
        if self.win.image.is_none() {
            return;
        }
        if self.win.marks.is_empty() {
            ui.label(egui::RichText::new(Msg::NoMarks.tr(lang)).color(DIM));
            return;
        }
        let in_mm = self.win.marks_mm();
        egui::ScrollArea::vertical()
            .id_salt("marks")
            .max_height(170.0)
            .show(ui, |ui| {
                for i in 0..self.win.marks.len() {
                    let m = self.win.marks[i];
                    let mut line = format!(
                        "{}: ({:.1}, {:.1}) px  \u{2300} {:.1} px",
                        i + 1,
                        m.x,
                        m.y,
                        m.diameter
                    );
                    if let Some(mm) = in_mm.as_ref().and_then(|v| v.get(i)) {
                        line.push_str(&format!("  ->  ({:.3}, {:.3}) mm", mm.0, mm.1));
                    }
                    if let Some(c) = self.win.confidence.get(i) {
                        line.push_str(&format!("  {} {c:.2}", Msg::Confidence.tr(lang)));
                    }
                    if ui
                        .selectable_label(self.win.selected == Some(i), line)
                        .clicked()
                    {
                        self.win.selected = Some(i);
                    }
                }
            });
    }

    fn scale_section(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        Self::heading(ui, Msg::ScaleTitle.tr(lang));
        self.fields(ui, Section::Scale);
        if ui
            .add_enabled(
                self.win.selected.is_some(),
                egui::Button::new(Msg::UseSelected.tr(lang)),
            )
            .clicked()
        {
            self.win.calibrate_selected();
        }
        let colour = if self.win.scale.is_some() { OK } else { DIM };
        ui.label(egui::RichText::new(self.win.scale_line()).color(colour));
    }

    fn distortion_section(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        Self::heading(ui, Msg::DistortionTitle.tr(lang));
        Self::help(ui, lang, "help_distortion", Msg::HelpDistortion);
        self.fields(ui, Section::Grid);
        if ui
            .add_enabled(
                self.win.image.is_some(),
                egui::Button::new(Msg::FitDistortion.tr(lang)),
            )
            .clicked()
        {
            self.win.fit_grid();
        }
        if let Some(line) = self.win.distortion_line() {
            ui.label(egui::RichText::new(line).color(OK));
        }
        let mut show = self.win.cfg.show_lens_grid;
        if ui.checkbox(&mut show, Msg::ShowLensGrid.tr(lang)).changed() {
            self.win.cfg.show_lens_grid = show;
        }
        if ui.button(Msg::UseConfiguredLens.tr(lang)).clicked() {
            self.win.use_configured_lens();
        }
        if ui
            .add_enabled(
                self.win.distortion.is_some() && self.win.image.is_some(),
                egui::Button::new(Msg::SaveLens.tr(lang)),
            )
            .clicked()
        {
            self.win.save_lens();
        }
        let mut on = self.win.use_distortion;
        let changed = ui
            .add_enabled_ui(self.win.distortion.is_some(), |ui| {
                ui.checkbox(&mut on, Msg::ApplyDistortion.tr(lang))
                    .changed()
            })
            .inner;
        if changed {
            self.win.set_use_distortion(on);
        }
    }

    fn inspect_section(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        Self::heading(ui, Msg::InspectTitle.tr(lang));
        self.fields(ui, Section::Inspect);
        let has_image = self.win.image.is_some();
        let has_parts = !self.win.parts.is_empty();
        ui.horizontal(|ui| {
            if ui.button(Msg::InspectLoad.tr(lang)).clicked() {
                self.win.load_packages();
            }
            if ui
                .add_enabled(
                    has_image && has_parts,
                    egui::Button::new(Msg::InspectRun.tr(lang)),
                )
                .clicked()
            {
                self.win.inspect_parts();
            }
            if ui
                .add_enabled(
                    !self.win.judged.is_empty(),
                    egui::Button::new(Msg::InspectSave.tr(lang)),
                )
                .clicked()
            {
                self.win.save_inspection();
            }
        });
        // the packages of the table: a click names the package of the parts
        let names: Vec<String> = self.win.packages.iter().map(|p| p.name.clone()).collect();
        if !names.is_empty() {
            ui.horizontal_wrapped(|ui| {
                for name in names {
                    if ui.small_button(name.as_str()).clicked() {
                        if let Some(i) = self
                            .win
                            .fields
                            .iter()
                            .position(|f| f.key == "inspect_package")
                        {
                            self.win.set_field(i, name.clone());
                        }
                    }
                }
            });
        }
        let lines = self.win.inspect_lines();
        egui::ScrollArea::vertical()
            .id_salt("inspect")
            .max_height(140.0)
            .show(ui, |ui| {
                for (line, passes) in lines {
                    let colour = if passes { OK } else { DANGER };
                    ui.label(egui::RichText::new(line).color(colour));
                }
            });
    }

    fn offset_section(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        Self::heading(ui, Msg::OffsetTitle.tr(lang));
        let mut mirrored = self.win.cfg.pick_mirror;
        if ui
            .checkbox(&mut mirrored, Msg::OffsetMirror.tr(lang))
            .changed()
        {
            self.win.set_pick_mirror(mirrored);
        }
        self.fields(ui, Section::Offset);
        let has_image = self.win.image.is_some();
        ui.horizontal(|ui| {
            if ui
                .add_enabled(has_image, egui::Button::new(Msg::OffsetRun.tr(lang)))
                .clicked()
            {
                self.win.offset_parts();
            }
            if ui
                .add_enabled(
                    !self.win.held.is_empty(),
                    egui::Button::new(Msg::OffsetSave.tr(lang)),
                )
                .clicked()
            {
                self.win.save_offsets();
            }
        });
        let lines = self.win.offset_lines();
        egui::ScrollArea::vertical()
            .id_salt("offsets")
            .max_height(140.0)
            .show(ui, |ui| {
                for (line, passes) in lines {
                    let colour = if passes { OK } else { DANGER };
                    ui.label(egui::RichText::new(line).color(colour));
                }
            });
    }

    fn quality_section(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        Self::heading(ui, Msg::QualityTitle.tr(lang));
        Self::help(ui, lang, "help_quality", Msg::HelpQuality);
        let mut on = self.win.cfg.quality_check;
        if ui
            .checkbox(&mut on, Msg::QualityCheckBox.tr(lang))
            .changed()
        {
            self.win.set_quality_check(on);
        }
        self.fields(ui, Section::Quality);
        let has_image = self.win.image.is_some();
        if ui
            .add_enabled(has_image, egui::Button::new(Msg::QualityRun.tr(lang)))
            .clicked()
        {
            self.win.check_quality();
        }
        if let Some(line) = self.win.quality_line() {
            ui.label(egui::RichText::new(line).color(DIM));
        }
    }

    fn shots_section(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        Self::heading(ui, Msg::ShotsTitle.tr(lang));
        self.fields(ui, Section::Shots);
        let has_image = self.win.image.is_some();
        ui.horizontal(|ui| {
            if ui
                .add_enabled(has_image, egui::Button::new(Msg::ShotsRun.tr(lang)))
                .clicked()
            {
                self.win.plan_shots();
            }
            if ui
                .add_enabled(
                    self.win.plan.is_some(),
                    egui::Button::new(Msg::ShotsSave.tr(lang)),
                )
                .clicked()
            {
                self.win.save_shots();
            }
        });
        let lines = self.win.shots_lines();
        egui::ScrollArea::vertical()
            .id_salt("shots")
            .max_height(140.0)
            .show(ui, |ui| {
                for line in lines {
                    ui.label(egui::RichText::new(line).color(DIM));
                }
            });
    }

    fn correlate_section(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        Self::heading(ui, Msg::CorrelateTitle.tr(lang));
        self.fields(ui, Section::Correlate);
        let has_image = self.win.image.is_some();
        if ui
            .add_enabled(has_image, egui::Button::new(Msg::CorrelateRun.tr(lang)))
            .clicked()
        {
            self.win.find_matches();
        }
        let lines = self.win.match_lines();
        egui::ScrollArea::vertical()
            .id_salt("matches")
            .max_height(120.0)
            .show(ui, |ui| {
                for line in lines {
                    ui.label(egui::RichText::new(line).color(DIM));
                }
            });
    }

    fn rectify_section(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        Self::heading(ui, Msg::RectifyTitle.tr(lang));
        self.fields(ui, Section::Rectify);
        let has_image = self.win.image.is_some();
        if ui
            .add_enabled(has_image, egui::Button::new(Msg::RectifyRun.tr(lang)))
            .clicked()
        {
            self.win.rectify_picture();
        }
    }

    fn pads_section(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        Self::heading(ui, Msg::PadsTitle.tr(lang));
        self.fields(ui, Section::Pads);
        let has_parts = !self.win.parts.is_empty();
        ui.horizontal(|ui| {
            if ui
                .add_enabled(has_parts, egui::Button::new(Msg::PadsRun.tr(lang)))
                .clicked()
            {
                self.win.judge_row();
            }
            if ui
                .add_enabled(
                    self.win.row.is_some(),
                    egui::Button::new(Msg::PadsSave.tr(lang)),
                )
                .clicked()
            {
                self.win.save_row();
            }
        });
        if let Some(line) = self.win.row_line() {
            ui.label(egui::RichText::new(line).color(DIM));
        }
    }

    fn diff_section(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        Self::heading(ui, Msg::DiffTitle.tr(lang));
        Self::help(ui, lang, "help_diff", Msg::HelpDiff);
        self.fields(ui, Section::Diff);
        if ui.button(Msg::DiffOpenOther.tr(lang)).clicked() {
            self.open_dialog(Kind::Other);
        }
        if let Some(other) = &self.win.other {
            ui.label(egui::RichText::new(other.name.clone()).color(DIM));
        }
        let ready = self.win.image.is_some() && self.win.other.is_some();
        ui.horizontal(|ui| {
            if ui
                .add_enabled(ready, egui::Button::new(Msg::DiffRun.tr(lang)))
                .clicked()
            {
                self.win.compare_pictures();
            }
            if ui
                .add_enabled(
                    self.win.changes.is_some(),
                    egui::Button::new(Msg::DiffSave.tr(lang)),
                )
                .clicked()
            {
                self.win.save_changes();
            }
        });
        if let Some(line) = self.win.diff_line() {
            ui.label(egui::RichText::new(line).color(DIM));
        }
    }

    /// A line of help under the heading of a section: closed until the person opens it.
    fn help(ui: &mut egui::Ui, lang: Lang, key: &str, text: Msg) {
        egui::CollapsingHeader::new(Msg::HelpToggle.tr(lang))
            .id_salt(key)
            .show(ui, |ui| {
                ui.label(egui::RichText::new(text.tr(lang)).color(DIM));
            });
    }

    fn histogram_section(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        Self::heading(ui, Msg::HistogramTitle.tr(lang));
        Self::help(ui, lang, "help_histogram", Msg::HelpHistogram);
        if ui
            .add_enabled(
                self.win.image.is_some(),
                egui::Button::new(Msg::HistogramRun.tr(lang)),
            )
            .clicked()
        {
            self.win.read_histogram();
        }
        let Some(bars) = self.win.histogram_bars() else {
            return;
        };
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), 56.0), egui::Sense::hover());
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, 0.0, BACKGROUND);
        // the height of a bar follows the square root of its count, so that a small group is seen beside a big one
        let top = bars.iter().copied().max().unwrap_or(1).max(1) as f32;
        let width = rect.width() / bars.len() as f32;
        for (k, count) in bars.iter().enumerate() {
            let height = rect.height() * (*count as f32 / top).sqrt();
            let x = rect.left() + k as f32 * width;
            let bar = Rect::from_min_max(
                Pos2::new(x, rect.bottom() - height),
                Pos2::new(x + (width - 1.0).max(1.0), rect.bottom()),
            );
            painter.rect_filled(bar, 0.0, ACCENT);
        }
        // the cut of Otsu, the one the search for marks uses when no threshold is given
        if let Some(r) = self.win.histogram_report() {
            let x = rect.left() + (f32::from(r.otsu) + 1.0) / 256.0 * rect.width();
            painter.line_segment(
                [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
                Stroke::new(1.5, MARK),
            );
        }
    }

    fn edge_section(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        Self::heading(ui, Msg::EdgeTitle.tr(lang));
        Self::help(ui, lang, "help_edge", Msg::HelpEdge);
        for (k, label) in EDGE_LABELS.iter().enumerate() {
            ui.label(label.tr(lang));
            let mut text = self.win.edge_line[k].clone();
            if ui
                .add(egui::TextEdit::singleline(&mut text).desired_width(f32::INFINITY))
                .changed()
            {
                self.win.set_edge_field(k, text);
            }
        }
        self.fields(ui, Section::Edge);
        if ui
            .add_enabled(
                self.win.image.is_some(),
                egui::Button::new(Msg::EdgeRun.tr(lang)),
            )
            .clicked()
        {
            self.win.measure_edge();
        }
    }

    fn reference_section(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        Self::heading(ui, Msg::ReferenceTitle.tr(lang));
        Self::help(ui, lang, "help_reference", Msg::HelpReference);
        if ui.button(Msg::ReferenceOpenMask.tr(lang)).clicked() {
            self.open_dialog(Kind::Mask);
        }
        if let Some(mask) = &self.win.mask {
            ui.label(egui::RichText::new(mask.name.clone()).color(DIM));
        }
        let ready = self.win.image.is_some() && self.win.other.is_some();
        if ui
            .add_enabled(ready, egui::Button::new(Msg::ReferenceRun.tr(lang)))
            .clicked()
        {
            self.win.check_reference();
        }
    }

    /// The settings of the server: the panel of the suite, and the search for servers on the network (only when the switch of the settings that were applied is on).
    fn server_section(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        let shown = view_lang(lang);
        ui.add_space(8.0);
        ui.separator();
        Self::help(ui, lang, "help_server", Msg::HelpServer);
        self.server.panel.refresh(&self.server.client);
        if let Some(action) = server_gui::show(ui, &mut self.server.panel, shown) {
            if let Some(settings) = self.server.panel.handle(action, &mut self.server.client) {
                match self.win.apply_link(&settings) {
                    Ok(()) => self.server.client = panel_client(&settings),
                    Err(why) => self.win.status = Status::Failed(why),
                }
            }
        }
        if !self.win.cfg.server_mdns {
            return;
        }
        let searching = self.server.search.is_some();
        if ui
            .add_enabled(!searching, egui::Button::new(Msg::ServerFind.tr(lang)))
            .clicked()
        {
            if let Ok(settings) = self.win.link() {
                let slot: Arc<Mutex<Option<Found>>> = Arc::new(Mutex::new(None));
                let theirs = slot.clone();
                let find = self.win.cfg.find_settings();
                std::thread::spawn(move || {
                    let found = find_server_candidates(&settings, &find);
                    if let Ok(mut place) = theirs.lock() {
                        *place = Some(found);
                    }
                });
                self.server.search = Some(slot);
                self.server.found = None;
            }
        }
        match &self.server.found {
            Some(Ok(list)) if list.is_empty() => {
                ui.label(egui::RichText::new(Msg::ServerNoneFound.tr(lang)).color(DIM));
            }
            Some(Ok(list)) => {
                ui.label(egui::RichText::new(Msg::ServerCandidates.tr(lang)).color(DIM));
                for address in list.clone() {
                    if ui.button(address.as_str()).clicked() {
                        self.server.panel.form.address = address;
                    }
                }
            }
            Some(Err(why)) => {
                ui.colored_label(DANGER, error_text(shown, why));
            }
            None => {}
        }
    }

    /// Takes what the search for servers found, when it is done; while it runs the window asks to be drawn again soon.
    fn poll_search(&mut self, ctx: &egui::Context) {
        let Some(slot) = self.server.search.clone() else {
            return;
        };
        let done = slot.lock().ok().and_then(|mut place| place.take());
        match done {
            Some(found) => {
                self.server.found = Some(found);
                self.server.search = None;
            }
            None => ctx.request_repaint_after(std::time::Duration::from_millis(200)),
        }
    }

    fn train_section(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        Self::heading(ui, Msg::TrainTitle.tr(lang));
        let mut drawing = self.win.train.drawing;
        if ui
            .checkbox(&mut drawing, Msg::DrawExamples.tr(lang))
            .changed()
        {
            self.win.train.drawing = drawing;
            self.drag_from = None;
        }
        ui.label(
            egui::RichText::new(
                Msg::ExampleCount.with(lang, &[&self.win.train.examples.len().to_string()]),
            )
            .color(DIM),
        );
        ui.horizontal(|ui| {
            let some = !self.win.train.examples.is_empty();
            if ui
                .add_enabled(some, egui::Button::new(Msg::TrainButton.tr(lang)))
                .clicked()
            {
                self.win.train_mark();
            }
            if ui
                .add_enabled(some, egui::Button::new(Msg::ClearExamples.tr(lang)))
                .clicked()
            {
                self.win.clear_examples();
            }
        });
        ui.label(egui::RichText::new(self.win.mark_line()).color(DIM));
        ui.horizontal(|ui| {
            let ready = self.win.train.mark.is_some();
            if ui
                .add_enabled(ready, egui::Button::new(Msg::SaveMark.tr(lang)))
                .clicked()
            {
                self.open_dialog(Kind::SaveMark);
            }
            if ui.button(Msg::LoadMark.tr(lang)).clicked() {
                self.open_dialog(Kind::LoadMark);
            }
        });
        self.fields(ui, Section::Train);
        let can = self.win.train.mark.is_some() && self.win.image.is_some();
        if ui
            .add_enabled(can, egui::Button::new(Msg::FindMark.tr(lang)))
            .clicked()
        {
            self.win.find_trained_mark();
        }
    }

    fn calib_section(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        Self::heading(ui, Msg::CalibTitle.tr(lang));
        if ui.button(Msg::CalibCard.tr(lang)).clicked() {
            self.open_dialog(Kind::SaveCard);
        }
        if ui.button(Msg::CalibTake.tr(lang)).clicked() {
            self.win.calib_take();
        }
        if ui
            .add_enabled(
                self.win.image.is_some(),
                egui::Button::new(Msg::CalibUseOpen.tr(lang)),
            )
            .clicked()
        {
            self.win.calib_use_open();
        }
        if ui
            .add_enabled(
                self.win.calib.picture.is_some(),
                egui::Button::new(Msg::CalibFind.tr(lang)),
            )
            .clicked()
        {
            self.win.calib_find();
        }
        self.fields(ui, Section::Calib);
        let mut unchecked = self.win.cfg.calib_allow_unchecked;
        if ui
            .checkbox(&mut unchecked, Msg::CalibUnchecked.tr(lang))
            .changed()
        {
            self.win.set_calib_unchecked(unchecked);
        }
        if ui
            .add_enabled(
                self.win.calib.found.is_some(),
                egui::Button::new(Msg::CalibFit.tr(lang)),
            )
            .clicked()
        {
            self.win.calib_fit();
        }
        if ui
            .add_enabled(
                self.win.calib.result.is_some(),
                egui::Button::new(Msg::CalibSave.tr(lang)),
            )
            .clicked()
        {
            self.open_dialog(Kind::SaveCalibration);
        }
        for line in self.win.calib_lines() {
            ui.label(egui::RichText::new(line).color(DIM));
        }
    }

    fn align_section(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        Self::heading(ui, Msg::AlignTitle.tr(lang));
        ui.label(egui::RichText::new(self.win.design_line()).color(DIM));
        let mut allow = self.win.cfg.allow_scale;
        if ui.checkbox(&mut allow, Msg::AllowScale.tr(lang)).changed() {
            self.win.set_allow_scale(allow);
        }
        let mut any = self.win.cfg.pair_any_turn;
        if ui.checkbox(&mut any, Msg::PairAnyTurn.tr(lang)).changed() {
            self.win.set_pair_any_turn(any);
        }
        self.fields(ui, Section::Align);
        if ui.button(Msg::Align.tr(lang)).clicked() {
            self.win.align();
        }
        for (text, problem) in self.win.alignment_lines() {
            let colour = if problem { DANGER } else { OK };
            ui.label(egui::RichText::new(text).color(colour));
        }
        if let Some(lines) = self.win.isocam_lines() {
            Self::heading(ui, Msg::IsocamTitle.tr(lang));
            let mut text = lines.join("\n");
            ui.add(
                egui::TextEdit::multiline(&mut text)
                    .desired_rows(lines.len().clamp(2, 8))
                    .desired_width(f32::INFINITY),
            );
        }
    }

    fn side_panel(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("tools")
            .default_size(340.0)
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("tools")
                    .show(ui, |ui| {
                        self.search_section(ui);
                        self.quality_section(ui);
                        self.histogram_section(ui);
                        self.refine_section(ui);
                        self.marks_section(ui);
                        self.scale_section(ui);
                        self.pitch_section(ui);
                        self.distortion_section(ui);
                        self.edge_section(ui);
                        self.shapes_section(ui);
                        self.rings_section(ui);
                        self.measure_section(ui);
                        self.inspect_section(ui);
                        self.offset_section(ui);
                        self.shots_section(ui);
                        self.correlate_section(ui);
                        self.rectify_section(ui);
                        self.pads_section(ui);
                        self.diff_section(ui);
                        self.reference_section(ui);
                        self.train_section(ui);
                        self.calib_section(ui);
                        self.align_section(ui);
                        self.batch_section(ui);
                        self.server_section(ui);
                    });
            });
    }

    fn status_bar(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        egui::Panel::bottom("status").show(ui, |ui| {
            ui.horizontal(|ui| {
                let colour = if self.win.status.is_problem() {
                    DANGER
                } else {
                    OK
                };
                ui.label(egui::RichText::new(self.win.status.text(lang)).color(colour));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(egui::RichText::new(Msg::ZoomHint.tr(lang)).color(DIM));
                    ui.separator();
                    server_gui::link_badge(ui, self.server.panel.badge(), view_lang(lang));
                });
            });
        });
    }

    /// Makes the texture of the picture when a new one was opened.
    fn update_texture(&mut self, ctx: &egui::Context) {
        let serial = self.win.image_serial;
        if self.texture.as_ref().is_some_and(|(s, _)| *s == serial) {
            return;
        }
        self.texture = self
            .win
            .image
            .as_ref()
            .and_then(|i| texture_of(ctx, &i.gray))
            .map(|t| (serial, t));
        self.fit_pending = true;
    }

    fn canvas(&mut self, ui: &mut egui::Ui) {
        let lang = self.win.lang;
        let ctx = ui.ctx().clone();
        self.update_texture(&ctx);
        egui::CentralPanel::no_frame().show(ui, |ui| {
            let size = ui.available_size();
            let (response, painter) = ui.allocate_painter(size, egui::Sense::click_and_drag());
            let rect = response.rect;
            let (w, h) = (f64::from(rect.width()), f64::from(rect.height()));
            painter.rect_filled(rect, 0.0, BACKGROUND);
            if self.win.image.is_none() {
                painter.text(
                    rect.center(),
                    egui::Align2::CENTER_CENTER,
                    Msg::DropHint.tr(lang),
                    egui::FontId::proportional(18.0),
                    DIM,
                );
                return;
            }
            if self.fit_pending && w > 40.0 && h > 40.0 {
                self.win.fit_view(w, h);
                self.fit_pending = false;
            }
            if response.double_clicked() {
                self.fit_pending = true;
            }
            if self.win.train.drawing {
                // a drag draws an example around a mark instead of moving the picture
                let under = |p: Pos2| {
                    let at = p - rect.min;
                    self.win
                        .viewport
                        .to_image(f64::from(at.x), f64::from(at.y), w, h)
                };
                if response.drag_started() {
                    self.drag_from = ui.input(|i| i.pointer.press_origin()).map(under);
                }
                if response.drag_stopped() {
                    let to = response.interact_pointer_pos().map(under);
                    if let (Some(from), Some(to)) = (self.drag_from.take(), to) {
                        self.win.add_example(from, to);
                    }
                }
            } else if response.dragged() {
                let d = response.drag_delta();
                self.win.viewport.pan_px(f64::from(d.x), f64::from(d.y));
            }
            if let Some(p) = response.hover_pos() {
                let (scroll, pinch) = ui.input(|i| (i.smooth_scroll_delta.y, i.zoom_delta()));
                let factor = (f64::from(scroll) * 0.0015).exp() * f64::from(pinch);
                if (factor - 1.0).abs() > 1e-9 {
                    let at = p - rect.min;
                    self.win
                        .viewport
                        .zoom_at(f64::from(at.x), f64::from(at.y), w, h, factor);
                }
            }
            if response.clicked() {
                if let Some(p) = response.interact_pointer_pos() {
                    self.select_at(p, rect);
                }
            }
            self.paint(&painter, rect);
        });
    }

    /// Where a point of the picture is on the screen.
    fn screen(&self, rect: Rect, x: f64, y: f64) -> Pos2 {
        let (px, py) =
            self.win
                .viewport
                .to_screen(x, y, f64::from(rect.width()), f64::from(rect.height()));
        Pos2::new(rect.min.x + px as f32, rect.min.y + py as f32)
    }

    /// Selects the mark under a click, if there is one.
    fn select_at(&mut self, click: Pos2, rect: Rect) {
        let zoom = self.win.viewport.zoom;
        let mut best: Option<(usize, f32)> = None;
        for (i, m) in self.win.marks.iter().enumerate() {
            let p = self.win.mark_px(m);
            let at = self.screen(rect, p.0, p.1);
            let reach = ((m.diameter / 2.0 * zoom) as f32).max(6.0) + 4.0;
            let d = at.distance(click);
            if d <= reach && best.is_none_or(|(_, b)| d < b) {
                best = Some((i, d));
            }
        }
        if let Some((i, _)) = best {
            self.win.selected = Some(i);
        }
    }

    fn paint(&self, painter: &egui::Painter, rect: Rect) {
        let painter = painter.with_clip_rect(rect);
        let Some(img) = &self.win.image else {
            return;
        };
        let zoom = self.win.viewport.zoom;
        if let Some((_, tex)) = &self.texture {
            let area = Rect::from_min_max(
                self.screen(rect, 0.0, 0.0),
                self.screen(rect, img.gray.w as f64, img.gray.h as f64),
            );
            let uv = Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0));
            painter.image(tex.id(), area, uv, Color32::WHITE);
        }
        // the rings: the outer and the inner circle, in a colour for each size class
        for r in &self.win.rings {
            let at = self.screen(rect, r.x, r.y);
            let colour = match r.size {
                SizeClass::Small => ACCENT,
                SizeClass::Large => OK,
                SizeClass::Single => MARK,
            };
            painter.circle_stroke(at, (r.outer / 2.0 * zoom) as f32, Stroke::new(2.0, colour));
            painter.circle_stroke(at, (r.inner / 2.0 * zoom) as f32, Stroke::new(1.5, colour));
        }
        // the places where the fitted lens puts the lattice of the grid: small circles that the marks should lie in
        for place in self.win.lens_grid_px() {
            let at = self.screen(rect, place.0, place.1);
            painter.circle_stroke(at, 7.0, Stroke::new(1.5, OK));
        }
        let in_mm = self.win.marks_mm();
        for (i, m) in self.win.marks.iter().enumerate() {
            let p = self.win.mark_px(m);
            let at = self.screen(rect, p.0, p.1);
            let selected = self.win.selected == Some(i);
            let colour = if selected { ACCENT } else { MARK };
            let radius = ((m.diameter / 2.0 * zoom) as f32).max(4.0);
            painter.circle_stroke(
                at,
                radius,
                Stroke::new(if selected { 3.0 } else { 2.0 }, colour),
            );
            let arm = radius + 6.0;
            painter.line_segment(
                [at - egui::vec2(arm, 0.0), at + egui::vec2(arm, 0.0)],
                Stroke::new(1.0, colour),
            );
            painter.line_segment(
                [at - egui::vec2(0.0, arm), at + egui::vec2(0.0, arm)],
                Stroke::new(1.0, colour),
            );
            let text = match in_mm.as_ref().and_then(|v| v.get(i)) {
                Some(mm) => format!("{}  ({:.2}, {:.2}) mm", i + 1, mm.0, mm.1),
                None => format!("{}  ({:.1}, {:.1}) px", i + 1, p.0, p.1),
            };
            painter.text(
                at + egui::vec2(radius + 4.0, -radius - 4.0),
                egui::Align2::LEFT_BOTTOM,
                text,
                egui::FontId::proportional(13.0),
                colour,
            );
        }
        for s in &self.win.shapes {
            let at = self.screen(rect, s.x, s.y);
            let half = ((s.size / 2.0 * zoom) as f32).max(4.0);
            // the turn is counter-clockwise as the machine sees it, and the screen goes down
            let (sin, cos) = (
                s.angle_deg.to_radians().sin() as f32,
                s.angle_deg.to_radians().cos() as f32,
            );
            let at_local =
                |x: f32, y: f32| at + egui::vec2(x * cos - y * sin, -(x * sin + y * cos));
            match s.kind {
                ShapeKind::Square => {
                    let corners = [
                        at_local(-half, -half),
                        at_local(half, -half),
                        at_local(half, half),
                        at_local(-half, half),
                    ];
                    for (a, b) in corners.iter().zip(corners.iter().cycle().skip(1)) {
                        painter.line_segment([*a, *b], Stroke::new(2.0, OK));
                    }
                }
                ShapeKind::Cross => {
                    painter.line_segment(
                        [at_local(-half, 0.0), at_local(half, 0.0)],
                        Stroke::new(2.0, ACCENT),
                    );
                    painter.line_segment(
                        [at_local(0.0, -half), at_local(0.0, half)],
                        Stroke::new(2.0, ACCENT),
                    );
                }
            }
        }
        if self.win.cfg.show_residuals {
            for r in self.win.residuals() {
                let (from, to) = (
                    self.screen(rect, r.design.0, r.design.1),
                    self.screen(rect, r.found.0, r.found.1),
                );
                let colour = if r.mm > self.win.cfg.max_rms {
                    DANGER
                } else {
                    OK
                };
                painter.line_segment([from, to], Stroke::new(2.0, colour));
                painter.text(
                    to + egui::vec2(8.0, 8.0),
                    egui::Align2::LEFT_TOP,
                    format!("{:.3} mm", r.mm),
                    egui::FontId::proportional(12.0),
                    colour,
                );
            }
        }
        // the examples of a mark, and the places where the trained mark was found with the way it is turned (clockwise on the screen)
        for r in &self.win.train.examples {
            let area = Rect::from_min_max(
                self.screen(rect, r.x as f64, r.y as f64),
                self.screen(rect, (r.x + r.w) as f64, (r.y + r.h) as f64),
            );
            let corners = [
                area.left_top(),
                area.right_top(),
                area.right_bottom(),
                area.left_bottom(),
            ];
            for (a, b) in corners.iter().zip(corners.iter().cycle().skip(1)) {
                painter.line_segment([*a, *b], Stroke::new(2.0, ACCENT));
            }
        }
        if let Some(mark) = &self.win.train.mark {
            let reach = ((mark.w.min(mark.h) as f64 / 2.0 * zoom) as f32).max(8.0);
            for f in &self.win.train.found {
                let at = self.screen(rect, f.x, f.y);
                let (sin, cos) = (f.angle_deg as f32).to_radians().sin_cos();
                painter.circle_stroke(at, reach, Stroke::new(2.0, OK));
                painter.line_segment(
                    [at, at + egui::vec2(cos * reach, sin * reach)],
                    Stroke::new(2.0, OK),
                );
                painter.text(
                    at + egui::vec2(reach + 4.0, reach + 4.0),
                    egui::Align2::LEFT_TOP,
                    format!("{:.1}\u{00b0}  {:.2}", f.angle_deg, f.score),
                    egui::FontId::proportional(12.0),
                    OK,
                );
            }
        }
        for d in self.win.design_px() {
            let at = self.screen(rect, d.0, d.1);
            let arm = 7.0;
            let stroke = Stroke::new(2.0, OK);
            painter.line_segment(
                [at + egui::vec2(-arm, -arm), at + egui::vec2(arm, arm)],
                stroke,
            );
            painter.line_segment(
                [at + egui::vec2(-arm, arm), at + egui::vec2(arm, -arm)],
                stroke,
            );
        }
    }

    fn dialog_window(&mut self, ctx: &egui::Context) {
        let Some(mut dialog) = self.dialog.take() else {
            return;
        };
        match show_dialog(ctx, &mut dialog, self.win.lang) {
            None => self.dialog = Some(dialog),
            Some(Outcome::Cancel) => {}
            Some(Outcome::Pick(path)) => {
                let done = match dialog.kind {
                    Kind::Image => {
                        let ok = self.win.open_image(&path);
                        if ok {
                            self.fit_pending = true;
                        }
                        ok
                    }
                    Kind::Design => self.win.load_design(&path),
                    Kind::Export => self.win.export_isocam(&path),
                    Kind::Other => self.win.open_other(&path),
                    Kind::Mask => self.win.open_mask(&path),
                    Kind::SaveMark => self.win.save_mark(&path),
                    Kind::LoadMark => self.win.load_mark(&path),
                    Kind::SaveCard => self.win.calib_save_card(&path),
                    Kind::SaveCalibration => self.win.calib_save(&path),
                };
                if !done {
                    // the window stays open so that another file or name can be tried
                    self.dialog = Some(dialog);
                }
            }
        }
    }
}

/// The texture of a picture; a picture larger than the limit is reduced for it.
fn texture_of(ctx: &egui::Context, gray: &Gray) -> Option<egui::TextureHandle> {
    let side = gray.w.max(gray.h);
    let image = if side > TEXTURE_SIDE {
        let f = TEXTURE_SIDE as f64 / side as f64;
        let (w, h) = (
            ((gray.w as f64 * f).round() as usize).max(1),
            ((gray.h as f64 * f).round() as usize).max(1),
        );
        let small = gray.resize(w, h).ok()?;
        egui::ColorImage::from_gray([small.w, small.h], &small.data)
    } else {
        egui::ColorImage::from_gray([gray.w, gray.h], &gray.data)
    };
    Some(ctx.load_texture("picture", image, TextureOptions::LINEAR))
}

/// Draws the window that opens a file (or asks for the name of the file to write) and says what the person chose.
fn show_dialog(ctx: &egui::Context, d: &mut Dialog, lang: Lang) -> Option<Outcome> {
    let mut outcome = None;
    let mut open = true;
    let title = match d.kind {
        Kind::Image => Msg::OpenImageTitle,
        Kind::Design => Msg::OpenDesignTitle,
        Kind::Export => Msg::ExportTitle,
        Kind::Other => Msg::OpenOtherTitle,
        Kind::Mask => Msg::OpenMaskTitle,
        Kind::SaveMark => Msg::SaveMark,
        Kind::LoadMark => Msg::LoadMark,
        Kind::SaveCard => Msg::CalibCard,
        Kind::SaveCalibration => Msg::CalibSave,
    };
    egui::Window::new(title.tr(lang))
        .open(&mut open)
        .collapsible(false)
        .default_size([620.0, 460.0])
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                if ui.button(Msg::Up.tr(lang)).clicked() {
                    d.browser.up();
                }
                let edit = egui::TextEdit::singleline(&mut d.browser.path_text)
                    .desired_width(ui.available_width());
                let response = ui.add(edit);
                if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    if let Some(p) = d.browser.go_typed() {
                        if d.export.is_none() {
                            outcome = Some(Outcome::Pick(p));
                        }
                    }
                }
            });
            if let Some(e) = &d.browser.error {
                ui.colored_label(DANGER, e.as_str());
            }
            if ui
                .checkbox(&mut d.browser.show_all, Msg::AllFiles.tr(lang))
                .changed()
            {
                d.browser.refresh();
            }
            egui::ScrollArea::vertical()
                .max_height(300.0)
                .show(ui, |ui| {
                    if d.browser.entries.is_empty() {
                        ui.label(egui::RichText::new(Msg::EmptyFolder.tr(lang)).color(DIM));
                    }
                    for e in d.browser.entries.clone() {
                        let label = if e.is_dir {
                            format!("{}/", e.name)
                        } else {
                            format!("{}    ({})", e.name, browse::size_text(e.size))
                        };
                        if !ui.selectable_label(false, label).clicked() {
                            continue;
                        }
                        if e.is_dir {
                            d.browser.enter(&e.name);
                        } else if d.export.is_some() {
                            d.export = Some(e.name.clone());
                        } else if let Some(p) = d.browser.enter(&e.name) {
                            outcome = Some(Outcome::Pick(p));
                        }
                    }
                });
            ui.separator();
            ui.horizontal(|ui| {
                if let Some(name) = d.export.as_mut() {
                    ui.label(Msg::FileName.tr(lang));
                    ui.add(egui::TextEdit::singleline(name).desired_width(260.0));
                    if ui.button(Msg::Export.tr(lang)).clicked() && !name.trim().is_empty() {
                        outcome = Some(Outcome::Pick(d.browser.dir.join(name.trim())));
                    }
                }
                if ui.button(Msg::Cancel.tr(lang)).clicked() {
                    outcome = Some(Outcome::Cancel);
                }
            });
        });
    if !open && outcome.is_none() {
        outcome = Some(Outcome::Cancel);
    }
    outcome
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // a file dropped on the window is opened
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .collect()
        });
        for p in &dropped {
            self.open_any(p);
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::O)) {
            self.open_dialog(Kind::Image);
        }
        // the report of a folder that is being read in a thread: its progress, and the page when it is done
        if self.win.poll_batch() {
            ctx.request_repaint_after(std::time::Duration::from_millis(100));
        }
        self.poll_search(&ctx);
        self.top_bar(ui);
        self.status_bar(ui);
        self.side_panel(ui);
        self.canvas(ui);
        self.dialog_window(&ctx);
        self.shot_tick(&ctx);
    }
}

/// The icon of the program for the window, from the file of the brand.
fn window_icon() -> Option<egui::IconData> {
    let bytes: &[u8] = include_bytes!("../images/brand/icon-256.png");
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .ok()?;
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
        return None;
    }
    buf.truncate(info.buffer_size());
    Some(egui::IconData {
        rgba: buf,
        width: info.width,
        height: info.height,
    })
}

/// The fonts of the system that draw Japanese and Chinese are added to the ones of egui, which have no such letters.
fn install_fonts(ctx: &egui::Context) {
    let candidates = [
        "C:/Windows/Fonts/msyh.ttc",
        "C:/Windows/Fonts/YuGothM.ttc",
        "C:/Windows/Fonts/meiryo.ttc",
        "C:/Windows/Fonts/simsun.ttc",
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
        "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
        "/System/Library/Fonts/PingFang.ttc",
    ];
    for path in candidates {
        if let Ok(bytes) = std::fs::read(path) {
            let mut fonts = FontDefinitions::default();
            fonts
                .font_data
                .insert("cjk".into(), Arc::new(FontData::from_owned(bytes)));
            for family in [FontFamily::Monospace, FontFamily::Proportional] {
                fonts.families.entry(family).or_default().push("cjk".into());
            }
            ctx.set_fonts(fonts);
            return;
        }
    }
}

/// The colours of the theme Forge for the controls of egui.
fn apply_theme(ctx: &egui::Context, theme: ShotTheme) {
    match theme {
        ShotTheme::Forge => {}
        ShotTheme::Dark => {
            ctx.set_visuals(egui::Visuals::dark());
            return;
        }
        ShotTheme::Light => {
            ctx.set_visuals(egui::Visuals::light());
            return;
        }
    }
    let mut v = egui::Visuals::dark();
    v.panel_fill = PANEL;
    v.window_fill = RAISED;
    v.extreme_bg_color = Color32::from_rgb(0x14, 0x11, 0x0e);
    v.override_text_color = Some(TEXT);
    v.selection.bg_fill = Color32::from_rgba_unmultiplied(0xff, 0xb0, 0x00, 110);
    v.selection.stroke = Stroke::new(1.5, ACCENT);
    v.widgets.inactive.bg_stroke =
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xff, 0xb0, 0x00, 110));
    v.widgets.inactive.weak_bg_fill = RAISED;
    v.widgets.hovered.bg_stroke = Stroke::new(1.5, ACCENT);
    v.widgets.hovered.weak_bg_fill = Color32::from_rgb(0x33, 0x28, 0x1c);
    v.widgets.active.bg_stroke = Stroke::new(2.0, ACCENT);
    v.widgets.inactive.corner_radius = 6.0.into();
    v.widgets.hovered.corner_radius = 6.0.into();
    v.widgets.active.corner_radius = 6.0.into();
    ctx.set_visuals(v);
}

/// Opens the window. The files given here are opened at once: a picture, and a file of points as the design.
pub fn run(files: Vec<PathBuf>, cfg: Config, problem: Option<String>) -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1280.0, 780.0])
        .with_min_inner_size([860.0, 520.0])
        .with_title("EH3D-VISION-STUDIO");
    if let Some(icon) = window_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "EH3D-VISION-STUDIO",
        options,
        Box::new(move |cc| {
            install_fonts(&cc.egui_ctx);
            apply_theme(&cc.egui_ctx, ShotTheme::Forge);
            Ok(Box::new(App::new(cfg, problem, &files)))
        }),
    )
}

/// How the picture mode ended: nothing yet, the file was written, or the reason it was not.
type ShotOutcome = Arc<Mutex<Option<Result<(), String>>>>;

/// The picture being taken.
struct ShotState {
    request: ShotRequest,
    frame: u32,
    outcome: ShotOutcome,
}

impl App {
    /// Counts the frames, asks for the picture after the frames waited, writes it and closes the window when it is written or when it does not come.
    fn shot_tick(&mut self, ctx: &egui::Context) {
        let Some(shot) = self.shot.as_mut() else {
            return;
        };
        shot.frame += 1;
        ctx.request_repaint();
        let due = 3 + shot.request.wait;
        let finished = match shot.outcome.lock() {
            Ok(slot) => slot.is_some(),
            Err(_) => true,
        };
        if finished {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        } else if shot.frame == due {
            let (output, replace) = (shot.request.output.clone(), shot.request.replace);
            let (outcome, repaint) = (shot.outcome.clone(), ctx.clone());
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(
                egui::ScreenshotCallback::new(move |image| {
                    let result = save_shot_png(&image, &output, replace);
                    if let Ok(mut slot) = outcome.lock() {
                        *slot = Some(result);
                    }
                    repaint.request_repaint();
                }),
            ));
        } else if shot.frame > due + PATIENCE_FRAMES {
            if let Ok(mut slot) = shot.outcome.lock() {
                *slot = Some(Err(
                    "the picture did not come back from the window".to_owned()
                ));
            }
        }
    }
}

/// Writes the picture the window gave back as a PNG file, a new file unless `replace` is true.
fn save_shot_png(image: &egui::ColorImage, path: &Path, replace: bool) -> Result<(), String> {
    let mut open = std::fs::OpenOptions::new();
    open.write(true);
    if replace {
        open.create(true).truncate(true);
    } else {
        open.create_new(true);
    }
    let file = open
        .open(path)
        .map_err(|e| format!("{}: {e}", path.display()))?;
    let mut encoder = png::Encoder::new(
        std::io::BufWriter::new(file),
        image.size[0] as u32,
        image.size[1] as u32,
    );
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    let data: Vec<u8> = image.pixels.iter().flat_map(|c| c.to_array()).collect();
    writer.write_image_data(&data).map_err(|e| e.to_string())?;
    // the end of the file is written here, so that a failure is reported and not lost in a drop
    writer.finish().map_err(|e| e.to_string())
}

/// Opens the window at the size asked, shows the files, saves the picture as the request says and closes by itself. The window keeps no settings. The answer is the reason when the
/// picture could not be written.
pub fn run_shot(files: Vec<PathBuf>, lang: Lang, request: ShotRequest) -> Result<(), String> {
    if !request.replace && request.output.exists() {
        return Err(format!(
            "{} exists; give --replace to write over it",
            request.output.display()
        ));
    }
    let folder = request
        .output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .map(Path::to_path_buf);
    if folder.is_some_and(|dir| !dir.is_dir()) {
        return Err(format!(
            "the folder of {} does not exist",
            request.output.display()
        ));
    }
    if let Some(missing) = files.iter().find(|f| !f.is_file()) {
        return Err(format!("{} is not a file", missing.display()));
    }
    // the window of a picture starts from the default values and from the files it is given, never from the files of the person
    let cfg = Config {
        language: lang.code().to_owned(),
        ..Config::default()
    };
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([request.size.0 as f32, request.size.1 as f32])
        .with_title("EH3D-VISION-STUDIO");
    if let Some(icon) = window_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    let outcome: ShotOutcome = Arc::new(Mutex::new(None));
    let outcome_for_app = outcome.clone();
    let theme = request.theme;
    eframe::run_native(
        "EH3D-VISION-STUDIO",
        options,
        Box::new(move |cc| {
            install_fonts(&cc.egui_ctx);
            apply_theme(&cc.egui_ctx, theme);
            let mut app = App::new(cfg, None, &files);
            app.win.prepare_shot(request.mark, request.align)?;
            app.shot = Some(ShotState {
                request,
                frame: 0,
                outcome: outcome_for_app,
            });
            Ok(Box::new(app))
        }),
    )
    .map_err(|e| e.to_string())?;
    let taken = outcome.lock().map_err(|e| e.to_string())?.take();
    match taken {
        Some(result) => result,
        None => Err("the window closed before the picture was taken".to_owned()),
    }
}
