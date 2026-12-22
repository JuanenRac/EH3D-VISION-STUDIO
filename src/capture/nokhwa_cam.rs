// =============================================================================
// EH3D-VISION-STUDIO - src/capture/nokhwa_cam.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The backend of live cameras that uses the `nokhwa` crate (Media Foundation on Windows, V4L2 on Linux), behind the feature `nokhwa`, which is off by default. The crate does the talking to
//! the system, so there is no unsafe code here; this file turns what it says into what the rest of the program knows: the list of cameras with a key that does not change, the formats the
//! program can read (YUYV, motion JPEG, RGB and grey), and the frames as brightness. The conversions are plain functions that the tests run on made-up bytes; the part that touches the
//! system (`NokhwaBackend`) has been compiled and nothing else: it has never been run on a camera, and no property of a camera (exposure, focus...) is offered through it yet.

use super::fourcc;
use super::pixels;
use super::{
    Camera, CameraId, CameraInfo, CapError, CaptureBackend, Code, FormatDesc, Frame, PixelFormat,
    Property, PropertyRange, PropertyValue,
};
use crate::image::Gray;
use nokhwa::pixel_format::RgbFormat;
use nokhwa::utils::{
    ApiBackend, CameraFormat, CameraIndex, CameraInfo as NkInfo, FrameFormat, RequestedFormat,
    RequestedFormatType, Resolution,
};
use std::time::Instant;

/// The pixel format of this program that a format of the crate is, or `None` for one that the program does not read (NV12, BGR).
pub fn pixel_of(f: FrameFormat) -> Option<PixelFormat> {
    match f {
        FrameFormat::YUYV => Some(PixelFormat::Yuyv),
        FrameFormat::MJPEG => Some(PixelFormat::Mjpeg),
        FrameFormat::RAWRGB => Some(PixelFormat::Rgb24),
        FrameFormat::GRAY => Some(PixelFormat::Gray8),
        _ => None,
    }
}

/// The format of the crate that a pixel format of this program is.
pub fn frame_format_of(p: PixelFormat) -> FrameFormat {
    match p {
        PixelFormat::Yuyv => FrameFormat::YUYV,
        PixelFormat::Mjpeg => FrameFormat::MJPEG,
        PixelFormat::Rgb24 => FrameFormat::RAWRGB,
        PixelFormat::Gray8 => FrameFormat::GRAY,
    }
}

/// The formats of a camera as the program lists them: the ones it can read, cleaned the way every backend cleans its list.
pub fn formats_of(list: &[CameraFormat]) -> Vec<FormatDesc> {
    let mapped: Vec<FormatDesc> = list
        .iter()
        .filter_map(|f| {
            Some(FormatDesc {
                width: f.width(),
                height: f.height(),
                fps: f.frame_rate(),
                pixel: pixel_of(f.format())?,
            })
        })
        .collect();
    fourcc::clean(&mapped)
}

/// What the program makes of the text a system gives about where a camera is: the vendor and the product when the text carries `vid_XXXX` and `pid_XXXX` (Media Foundation writes its
/// symbolic link that way) or `vid=XXXX`/`pid=XXXX`, and the text itself, cut to what a key may hold, as the port.
pub fn id_of(misc: &str, name: &str) -> CameraId {
    let lower = misc.to_ascii_lowercase();
    let number = |tag: &str| -> u16 {
        let Some(at) = lower.find(tag) else { return 0 };
        let digits: String = lower[at + tag.len()..]
            .trim_start_matches(['_', '=', ':'])
            .chars()
            .take(4)
            .collect();
        if digits.len() == 4 {
            u16::from_str_radix(&digits, 16).unwrap_or(0)
        } else {
            0
        }
    };
    let source = if misc.trim().is_empty() { name } else { misc };
    let port: String = source
        .chars()
        .map(|c| {
            if c.is_ascii_graphic() && !matches!(c, '@' | ':') {
                c
            } else {
                '_'
            }
        })
        .take(64)
        .collect();
    CameraId {
        vendor: number("vid"),
        product: number("pid"),
        serial: String::new(),
        port,
    }
}

/// The brightness of the bytes of a frame in the format they arrived in.
pub fn luma_of(
    format: FrameFormat,
    width: usize,
    height: usize,
    bytes: &[u8],
) -> Result<Gray, CapError> {
    match format {
        FrameFormat::YUYV => pixels::yuyv_to_luma(bytes, width, height),
        FrameFormat::MJPEG => pixels::mjpeg_to_luma(bytes),
        FrameFormat::RAWRGB => pixels::rgb24_to_luma(bytes, width, height),
        FrameFormat::GRAY => pixels::gray8_to_luma(bytes, width, height),
        other => Err(CapError::new(
            Code::FrameNotDecoded,
            format!("nokhwa: frames of {other} are not read"),
        )),
    }
}

fn failed(code: Code, what: &str, e: impl std::fmt::Display) -> CapError {
    CapError::new(code, format!("nokhwa: {what}: {e}"))
}

/// The cameras that the crate finds, with the index each one has today.
#[derive(Debug, Default)]
pub struct NokhwaBackend {
    indexes: Vec<(CameraId, CameraIndex)>,
}

impl NokhwaBackend {
    fn probe(info: &NkInfo) -> Result<Vec<FormatDesc>, CapError> {
        let want = RequestedFormat::new::<RgbFormat>(RequestedFormatType::None);
        let mut cam = nokhwa::Camera::new(info.index().clone(), want)
            .map_err(|e| failed(Code::CameraBusy, "opening to list the formats", e))?;
        let listed = cam
            .compatible_camera_formats()
            .map_err(|e| failed(Code::BackendUnavailable, "listing the formats", e));
        let _ = cam.stop_stream();
        Ok(formats_of(&listed?))
    }
}

impl CaptureBackend for NokhwaBackend {
    fn name(&self) -> &'static str {
        "nokhwa"
    }

    fn enumerate(&mut self) -> Result<Vec<CameraInfo>, CapError> {
        let found = nokhwa::query(ApiBackend::Auto)
            .map_err(|e| failed(Code::BackendUnavailable, "looking for cameras", e))?;
        let mut out = Vec::new();
        self.indexes.clear();
        for info in &found {
            let Ok(formats) = Self::probe(info) else {
                continue;
            };
            if formats.is_empty() {
                continue;
            }
            let id = id_of(&info.misc(), &info.human_name());
            self.indexes.push((id.clone(), info.index().clone()));
            out.push(CameraInfo {
                name: info.human_name(),
                id,
                formats,
            });
        }
        Ok(out)
    }

    fn open(&mut self, id: &CameraId, format: FormatDesc) -> Result<Box<dyn Camera>, CapError> {
        if !format.is_usable() {
            return Err(CapError::new(
                Code::FormatInvalid,
                format!("{}x{} at {}", format.width, format.height, format.fps),
            ));
        }
        let listed = self.enumerate()?;
        let info = listed
            .into_iter()
            .find(|c| c.id == *id)
            .ok_or_else(|| CapError::new(Code::CameraNotFound, id.key()))?;
        if !info.formats.contains(&format) {
            return Err(CapError::new(
                Code::FormatUnsupported,
                format!(
                    "{}x{} at {} as {}",
                    format.width,
                    format.height,
                    format.fps,
                    format.pixel.name()
                ),
            ));
        }
        let index = self
            .indexes
            .iter()
            .find(|(i, _)| i == id)
            .map(|(_, n)| n.clone())
            .ok_or_else(|| CapError::new(Code::CameraNotFound, id.key()))?;
        let exact = CameraFormat::new(
            Resolution::new(format.width, format.height),
            frame_format_of(format.pixel),
            format.fps,
        );
        let want = RequestedFormat::new::<RgbFormat>(RequestedFormatType::Exact(exact));
        let mut cam = nokhwa::Camera::new(index, want)
            .map_err(|e| failed(Code::CameraBusy, "opening the camera", e))?;
        cam.open_stream()
            .map_err(|e| failed(Code::CameraBusy, "starting the stream", e))?;
        Ok(Box::new(NokhwaCamera {
            cam,
            info,
            format,
            count: 0,
            started: Instant::now(),
            closed: false,
        }))
    }
}

/// An open camera of the crate.
struct NokhwaCamera {
    cam: nokhwa::Camera,
    info: CameraInfo,
    format: FormatDesc,
    count: u64,
    started: Instant,
    closed: bool,
}

impl Camera for NokhwaCamera {
    fn info(&self) -> &CameraInfo {
        &self.info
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
        // the crate waits for the next frame inside `grab`, so a frame is always on its way while the stream is open
        !self.closed && self.cam.is_stream_open()
    }

    fn frame_count(&self) -> u64 {
        self.count
    }

    fn grab(&mut self) -> Result<Frame, CapError> {
        if self.closed {
            return Err(CapError::new(Code::CameraDisconnected, self.info.id.key()));
        }
        let buf = self
            .cam
            .frame()
            .map_err(|e| failed(Code::FrameTimeout, "waiting for a frame", e))?;
        let size = buf.resolution();
        let source = buf.source_frame_format();
        let raw_format = pixel_of(source).ok_or_else(|| {
            CapError::new(
                Code::FrameNotDecoded,
                format!("nokhwa: frames of {source} are not read"),
            )
        })?;
        let luma = luma_of(
            source,
            size.width() as usize,
            size.height() as usize,
            buf.buffer(),
        )?;
        self.count += 1;
        Ok(Frame {
            seq: self.count,
            time_us: u64::try_from(self.started.elapsed().as_micros()).unwrap_or(u64::MAX),
            luma,
            raw: buf.buffer().to_vec(),
            raw_format,
        })
    }

    fn close(&mut self) {
        if !self.closed {
            let _ = self.cam.stop_stream();
            self.closed = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cf(w: u32, h: u32, f: FrameFormat, fps: u32) -> CameraFormat {
        CameraFormat::new(Resolution::new(w, h), f, fps)
    }

    #[test]
    fn the_four_formats_of_the_program_map_both_ways_and_the_others_are_left_out() {
        for p in PixelFormat::ALL {
            assert_eq!(pixel_of(frame_format_of(p)), Some(p));
        }
        assert_eq!(pixel_of(FrameFormat::NV12), None);
        assert_eq!(pixel_of(FrameFormat::RAWBGR), None);
    }

    #[test]
    fn the_list_keeps_what_can_be_read_and_drops_the_rest_and_the_repeats() {
        let list = [
            cf(640, 480, FrameFormat::YUYV, 30),
            cf(640, 480, FrameFormat::YUYV, 30),
            cf(1280, 720, FrameFormat::MJPEG, 30),
            cf(640, 480, FrameFormat::NV12, 30),
            cf(640, 480, FrameFormat::GRAY, 0),
        ];
        let got = formats_of(&list);
        assert_eq!(got.len(), 2);
        assert!(got
            .iter()
            .any(|f| f.pixel == PixelFormat::Yuyv && f.width == 640));
        assert!(got
            .iter()
            .any(|f| f.pixel == PixelFormat::Mjpeg && f.width == 1280));
        assert!(formats_of(&[]).is_empty());
    }

    #[test]
    fn the_vendor_and_the_product_are_read_from_a_symbolic_link() {
        let id = id_of(
            r"\\?\usb#vid_046d&pid_0825&mi_00#7&1f2d#{e5323777-f976}\global",
            "Cam",
        );
        assert_eq!((id.vendor, id.product), (0x046d, 0x0825));
        assert!(CameraId::parse(&id.key()).is_ok(), "{}", id.key());
        let none = id_of("/dev/video0", "Cam");
        assert_eq!((none.vendor, none.product), (0, 0));
        assert_eq!(none.port, "/dev/video0");
        assert_eq!(id_of("  ", "My cam: 1@x").port, "My_cam__1_x");
        assert!(id_of(&"a".repeat(500), "x").port.len() <= 64);
        assert_eq!(id_of("vid_12", "x").vendor, 0);
    }

    #[test]
    fn the_brightness_of_each_format_comes_from_its_bytes() {
        let yuyv = [10u8, 128, 20, 128, 30, 128, 40, 128];
        let g = luma_of(FrameFormat::YUYV, 4, 1, &yuyv).unwrap();
        assert_eq!(g.data, vec![10, 20, 30, 40]);
        let grey = luma_of(FrameFormat::GRAY, 2, 2, &[1, 2, 3, 4]).unwrap();
        assert_eq!(grey.data, vec![1, 2, 3, 4]);
        let rgb = luma_of(FrameFormat::RAWRGB, 2, 1, &[255, 255, 255, 0, 0, 0]).unwrap();
        assert_eq!(rgb.data, vec![255, 0]);
        let jpeg = pixels::stored_jpeg(&Gray::new(8, 8, vec![90; 64]).unwrap());
        let m = luma_of(FrameFormat::MJPEG, 8, 8, &jpeg).unwrap();
        assert_eq!((m.w, m.h), (8, 8));
    }

    #[test]
    fn a_frame_of_the_wrong_size_or_of_a_format_not_read_is_an_error() {
        assert_eq!(
            luma_of(FrameFormat::GRAY, 2, 2, &[1, 2, 3])
                .unwrap_err()
                .code,
            Code::FrameTruncated
        );
        assert_eq!(
            luma_of(FrameFormat::GRAY, 2, 2, &[0; 9]).unwrap_err().code,
            Code::FrameBadSize
        );
        assert_eq!(
            luma_of(FrameFormat::NV12, 2, 2, &[0; 6]).unwrap_err().code,
            Code::FrameNotDecoded
        );
        assert!(luma_of(FrameFormat::MJPEG, 2, 2, b"not a jpeg").is_err());
    }
}
