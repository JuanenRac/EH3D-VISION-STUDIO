// =============================================================================
// EH3D-VISION-STUDIO - src/capture/files.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! A camera that plays back the pictures of a folder. Every `.pgm` and `.png` file of the folder, in the order of its name, is one frame; they all have to be the same size. The camera is
//! listed as `0000:0001:files@<folder name>`, gives one format (`WIDTHxHEIGHT@FPS:gray8`, where the rate is only the one that was asked for), and `grab` gives the pictures one after the
//! other and starts again from the first (`loop_frames`) or says `no_new_frames` after the last. It reads no clock: the time of a frame is its number divided by the rate. What it proves
//! is how the program behaves on pictures that a person put there, so its frames say `simulator`, never `camera`.

use super::{
    Camera, CameraId, CameraInfo, CapError, CaptureBackend, Code, FormatDesc, Frame, PixelFormat,
    Property, PropertyRange, PropertyValue,
};
use crate::image::{self, Gray};
use std::path::{Path, PathBuf};

/// The most pictures a folder may hold for this camera; a longer list is refused instead of read.
pub const MAX_FILES: usize = 10_000;
/// The biggest file of the folder that is read, in bytes.
pub const MAX_FILE_BYTES: u64 = 64 * 1024 * 1024;
/// The most bytes all the pictures of a folder may hold together unless the configuration says otherwise (`capture_folder_max_mb`).
pub const MAX_TOTAL_BYTES: u64 = 512 * 1024 * 1024;

/// The pictures of a folder as a camera.
#[derive(Debug, Clone)]
pub struct FilesBackend {
    folder: PathBuf,
    fps: u32,
    loop_frames: bool,
    max_files: usize,
    max_total_bytes: u64,
}

impl FilesBackend {
    /// A camera over `folder`, at the rate `fps` (1 to 1000; the pictures are not paced by it) and starting again after the last picture when `loop_frames` is true.
    pub fn new(folder: impl Into<PathBuf>, fps: u32, loop_frames: bool) -> FilesBackend {
        FilesBackend {
            folder: folder.into(),
            fps: fps.clamp(1, 1000),
            loop_frames,
            max_files: MAX_FILES,
            max_total_bytes: MAX_TOTAL_BYTES,
        }
    }

    /// The same camera with its own limits: the most pictures (at least 1, at most `MAX_FILES`) and the most bytes of all of them together; a folder over either is refused, not read.
    pub fn with_limits(mut self, max_files: usize, max_total_bytes: u64) -> FilesBackend {
        self.max_files = max_files.clamp(1, MAX_FILES);
        self.max_total_bytes = max_total_bytes;
        self
    }

    /// The pictures of the folder in the order of their names.
    fn list(&self) -> Result<Vec<PathBuf>, CapError> {
        let dir = std::fs::read_dir(&self.folder).map_err(|e| {
            CapError::new(
                Code::CameraNotFound,
                format!("{}: {e}", self.folder.display()),
            )
        })?;
        let mut files: Vec<PathBuf> = Vec::new();
        for entry in dir {
            let path = entry
                .map_err(|e| CapError::new(Code::CameraNotFound, e.to_string()))?
                .path();
            let ext = path
                .extension()
                .and_then(|e| e.to_str())
                .map(str::to_ascii_lowercase);
            if matches!(ext.as_deref(), Some("pgm" | "png")) && path.is_file() {
                files.push(path);
            }
            if files.len() > self.max_files {
                return Err(CapError::new(
                    Code::FrameBadSize,
                    format!("more than {} pictures in the folder", self.max_files),
                ));
            }
        }
        let mut total: u64 = 0;
        for f in &files {
            total = total.saturating_add(std::fs::metadata(f).map(|m| m.len()).unwrap_or(0));
            if total > self.max_total_bytes {
                return Err(CapError::new(
                    Code::FrameBadSize,
                    format!(
                        "the pictures of the folder hold more than {} bytes together",
                        self.max_total_bytes
                    ),
                ));
            }
        }
        files.sort();
        Ok(files)
    }

    fn folder_name(&self) -> String {
        self.folder
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("folder")
            .chars()
            .map(|c| {
                if c.is_ascii_graphic() && !matches!(c, '@' | ':') {
                    c
                } else {
                    '_'
                }
            })
            .take(60)
            .collect()
    }

    fn id(&self) -> CameraId {
        CameraId {
            vendor: 0,
            product: 1,
            serial: "files".into(),
            port: self.folder_name(),
        }
    }
}

/// Reads one picture, refusing a file that is too big before it is read.
fn read_picture(path: &Path) -> Result<Gray, CapError> {
    let shown = path.display();
    let size = std::fs::metadata(path)
        .map_err(|e| CapError::new(Code::FrameTruncated, format!("{shown}: {e}")))?
        .len();
    if size > MAX_FILE_BYTES {
        return Err(CapError::new(
            Code::FrameBadSize,
            format!("{shown}: {size} bytes is more than {MAX_FILE_BYTES}"),
        ));
    }
    let bytes = std::fs::read(path)
        .map_err(|e| CapError::new(Code::FrameTruncated, format!("{shown}: {e}")))?;
    image::from_bytes(&bytes)
        .map_err(|e| CapError::new(Code::FrameNotDecoded, format!("{shown}: {e}")))
}

impl CaptureBackend for FilesBackend {
    fn name(&self) -> &'static str {
        "files"
    }

    fn evidence(&self) -> &'static str {
        "simulator"
    }

    fn enumerate(&mut self) -> Result<Vec<CameraInfo>, CapError> {
        let files = self.list()?;
        let Some(first) = files.first() else {
            return Ok(Vec::new());
        };
        let g = read_picture(first)?;
        Ok(vec![CameraInfo {
            name: format!("Pictures of {}", self.folder_name()),
            id: self.id(),
            formats: vec![FormatDesc {
                width: u32::try_from(g.w).unwrap_or(0),
                height: u32::try_from(g.h).unwrap_or(0),
                fps: self.fps,
                pixel: PixelFormat::Gray8,
            }],
        }])
    }

    fn open(&mut self, id: &CameraId, format: FormatDesc) -> Result<Box<dyn Camera>, CapError> {
        let info = self
            .enumerate()?
            .into_iter()
            .find(|c| c.id == *id)
            .ok_or_else(|| CapError::new(Code::CameraNotFound, id.key()))?;
        if !info.formats.contains(&format) {
            return Err(CapError::new(
                Code::FormatUnsupported,
                format!(
                    "{}x{} as {}",
                    format.width,
                    format.height,
                    format.pixel.name()
                ),
            ));
        }
        Ok(Box::new(FilesCamera {
            files: self.list()?,
            info,
            format,
            loop_frames: self.loop_frames,
            next: 0,
            count: 0,
            closed: false,
        }))
    }
}

/// An open camera over a folder.
struct FilesCamera {
    files: Vec<PathBuf>,
    info: CameraInfo,
    format: FormatDesc,
    loop_frames: bool,
    next: usize,
    count: u64,
    closed: bool,
}

impl Camera for FilesCamera {
    fn info(&self) -> &CameraInfo {
        &self.info
    }

    fn evidence(&self) -> &'static str {
        "simulator"
    }

    fn format(&self) -> FormatDesc {
        self.format
    }

    fn property_range(&self, _p: Property) -> Option<PropertyRange> {
        None
    }

    fn get(&self, p: Property) -> Result<PropertyValue, CapError> {
        Err(CapError::new(Code::PropertyUnsupported, p.name()))
    }

    fn set(&mut self, p: Property, _v: PropertyValue) -> Result<(), CapError> {
        Err(CapError::new(Code::PropertyUnsupported, p.name()))
    }

    fn has_new_frame(&self) -> bool {
        !self.closed && (self.loop_frames || self.next < self.files.len())
    }

    fn frame_count(&self) -> u64 {
        self.count
    }

    fn grab(&mut self) -> Result<Frame, CapError> {
        if self.closed {
            return Err(CapError::new(Code::CameraDisconnected, self.info.id.key()));
        }
        if self.next >= self.files.len() {
            if !self.loop_frames || self.files.is_empty() {
                return Err(CapError::new(
                    Code::NoNewFrames,
                    "the last picture of the folder was given",
                ));
            }
            self.next = 0;
        }
        let path = &self.files[self.next];
        let g = read_picture(path)?;
        if u32::try_from(g.w) != Ok(self.format.width)
            || u32::try_from(g.h) != Ok(self.format.height)
        {
            return Err(CapError::new(
                Code::FrameBadSize,
                format!(
                    "{}: {}x{} where {}x{} are expected",
                    path.display(),
                    g.w,
                    g.h,
                    self.format.width,
                    self.format.height
                ),
            ));
        }
        self.next += 1;
        self.count += 1;
        Ok(Frame {
            seq: self.count,
            time_us: self.count * 1_000_000 / u64::from(self.format.fps.max(1)),
            raw: g.data.clone(),
            raw_format: PixelFormat::Gray8,
            luma: g,
        })
    }

    fn close(&mut self) {
        self.closed = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder(tag: &str) -> PathBuf {
        let d =
            std::env::temp_dir().join(format!("eh3d_vision_files_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn pgm(w: usize, h: usize, value: u8) -> Vec<u8> {
        let mut v = format!("P5\n{w} {h}\n255\n").into_bytes();
        v.extend(std::iter::repeat_n(value, w * h));
        v
    }

    fn write(dir: &Path, name: &str, bytes: &[u8]) {
        std::fs::write(dir.join(name), bytes).unwrap();
    }

    fn open(b: &mut FilesBackend) -> Box<dyn Camera> {
        let info = b.enumerate().unwrap().remove(0);
        b.open(&info.id, info.formats[0]).unwrap()
    }

    #[test]
    fn the_pictures_come_in_the_order_of_their_names_and_say_simulator() {
        let d = folder("order");
        write(&d, "b.pgm", &pgm(8, 6, 20));
        write(&d, "a.pgm", &pgm(8, 6, 10));
        write(&d, "notes.txt", b"not a picture");
        let mut b = FilesBackend::new(&d, 30, false);
        assert_eq!(b.name(), "files");
        assert_eq!(b.evidence(), "simulator");
        let mut cam = open(&mut b);
        assert_eq!(cam.evidence(), "simulator");
        assert_eq!(cam.info().formats.len(), 1);
        let f1 = cam.grab().unwrap();
        let f2 = cam.grab().unwrap();
        assert_eq!((f1.seq, f2.seq), (1, 2));
        assert_eq!((f1.luma.at(0, 0), f2.luma.at(0, 0)), (10, 20));
        assert_eq!(f1.raw_format, PixelFormat::Gray8);
        assert_eq!(f1.time_us, 33_333);
        assert_eq!(cam.frame_count(), 2);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn after_the_last_picture_it_says_no_new_frames_or_starts_again() {
        let d = folder("end");
        write(&d, "a.pgm", &pgm(4, 4, 1));
        write(&d, "b.pgm", &pgm(4, 4, 2));
        let mut once = open(&mut FilesBackend::new(&d, 10, false));
        once.grab().unwrap();
        once.grab().unwrap();
        assert!(!once.has_new_frame());
        assert_eq!(once.grab().unwrap_err().code, Code::NoNewFrames);
        let mut again = open(&mut FilesBackend::new(&d, 10, true));
        for want in [1, 2, 1, 2, 1] {
            assert!(again.has_new_frame());
            assert_eq!(again.grab().unwrap().luma.at(0, 0), want);
        }
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_picture_of_another_size_is_refused_and_a_closed_camera_is_gone() {
        let d = folder("size");
        write(&d, "a.pgm", &pgm(4, 4, 1));
        write(&d, "b.pgm", &pgm(5, 4, 2));
        let mut cam = open(&mut FilesBackend::new(&d, 10, false));
        cam.grab().unwrap();
        assert_eq!(cam.grab().unwrap_err().code, Code::FrameBadSize);
        cam.close();
        assert_eq!(cam.grab().unwrap_err().code, Code::CameraDisconnected);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn an_empty_or_missing_folder_has_no_camera_and_a_wrong_format_is_refused() {
        let d = folder("empty");
        let mut b = FilesBackend::new(&d, 10, false);
        assert!(b.enumerate().unwrap().is_empty());
        let _ = std::fs::remove_dir_all(&d);
        assert_eq!(b.enumerate().unwrap_err().code, Code::CameraNotFound);
        let d = folder("fmt");
        write(&d, "a.pgm", &pgm(4, 4, 1));
        let mut b = FilesBackend::new(&d, 10, false);
        let info = b.enumerate().unwrap().remove(0);
        let wrong = FormatDesc {
            width: 9,
            ..info.formats[0]
        };
        assert_eq!(
            b.open(&info.id, wrong).err().map(|e| e.code),
            Some(Code::FormatUnsupported)
        );
        let other = CameraId {
            serial: "other".into(),
            ..info.id.clone()
        };
        assert_eq!(
            b.open(&other, info.formats[0]).err().map(|e| e.code),
            Some(Code::CameraNotFound)
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_broken_picture_is_a_decoding_error_and_the_cameras_have_no_properties() {
        let d = folder("broken");
        write(&d, "a.pgm", &pgm(4, 4, 1));
        write(&d, "b.pgm", b"P5\n4 4\n255\nshort");
        let mut cam = open(&mut FilesBackend::new(&d, 10, false));
        cam.grab().unwrap();
        assert_eq!(cam.grab().unwrap_err().code, Code::FrameNotDecoded);
        assert!(cam.property_range(Property::ALL[0]).is_none());
        assert_eq!(
            cam.get(Property::ALL[0]).unwrap_err().code,
            Code::PropertyUnsupported
        );
        assert_eq!(
            cam.set(Property::ALL[0], PropertyValue::auto())
                .unwrap_err()
                .code,
            Code::PropertyUnsupported
        );
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn the_name_of_the_folder_makes_a_key_that_reads_back() {
        let d = folder("key space");
        write(&d, "a.pgm", &pgm(4, 4, 1));
        let mut b = FilesBackend::new(&d, 5000, false);
        let info = b.enumerate().unwrap().remove(0);
        assert_eq!(info.formats[0].fps, 1000);
        let key = info.id.key();
        assert_eq!(CameraId::parse(&key).unwrap(), info.id);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn a_folder_over_the_limit_of_files_or_of_bytes_is_refused() {
        let d = folder("limits");
        for i in 0..3 {
            write(&d, &format!("{i}.pgm"), &pgm(8, 6, 1));
        }
        let mut ok = FilesBackend::new(&d, 10, false).with_limits(3, 10_000);
        assert_eq!(ok.enumerate().unwrap().len(), 1);
        let mut few = FilesBackend::new(&d, 10, false).with_limits(2, 10_000);
        assert_eq!(few.enumerate().unwrap_err().code, Code::FrameBadSize);
        let mut small = FilesBackend::new(&d, 10, false).with_limits(3, 100);
        assert_eq!(small.enumerate().unwrap_err().code, Code::FrameBadSize);
        let _ = std::fs::remove_dir_all(&d);
    }
}
