// =============================================================================
// EH3D-VISION-STUDIO - src/capture/source.rs
// Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
// GPL-3.0-or-later - see LICENSE
// =============================================================================
//! The camera that `vision.cfg` asks for, and one picture of it. `capture_backend` names the backend: `auto` is the camera of the system, which only a program built with the feature
//! `nokhwa` has; the simulated camera (`sim`) and the folder of pictures (`files`) are never used unless they are asked for by name, so a made-up picture is never taken for one of a camera.
//! Nothing here has been run on a real camera.

use super::camid;
use super::choice::{apply_profile, choose_format, parse_format, parse_profile};
use super::health::mean;
use super::settle::settle;
use super::sim::{home, Shared, SimBackend, Spec, World};
use super::{Camera, CameraId, CameraInfo, CapError, CaptureBackend, Code, Frame};
use crate::config::Config;

/// A backend made from the configuration.
pub struct Source {
    pub backend: Box<dyn CaptureBackend>,
    /// The world the simulated camera looks at, which a test or a guide may change; `None` for every other backend.
    pub world: Option<Shared>,
}

/// The backend of a real camera with that name, when this program was built with it.
fn real(name: &str) -> Result<Source, CapError> {
    #[cfg(feature = "nokhwa")]
    if name == "nokhwa" {
        return Ok(plain(Box::new(super::nokhwa_cam::NokhwaBackend::default())));
    }
    #[cfg(all(feature = "v4l2", target_os = "linux"))]
    if name == "v4l2" {
        return Ok(plain(Box::new(super::v4l2::V4l2Backend)));
    }
    #[cfg(all(feature = "mfoundation", target_os = "windows"))]
    if name == "mfoundation" {
        return Ok(plain(Box::new(super::mf::MfBackend)));
    }
    #[cfg(all(feature = "libcamera", target_os = "linux"))]
    if name == "libcamera" {
        return Ok(plain(Box::new(super::libcam::LibcameraBackend)));
    }
    Err(CapError::with_key(
        Code::BackendUnavailable,
        "capture_backend",
        format!("this program was not built with the camera backend {name} on this system (write sim or files to work without a camera)"),
    ))
}

/// A backend with no world of its own.
fn plain(backend: Box<dyn CaptureBackend>) -> Source {
    Source {
        backend,
        world: None,
    }
}

/// The backend that `capture_backend` asks for.
pub fn source(cfg: &Config) -> Result<Source, CapError> {
    match cfg.capture_backend.as_str() {
        "sim" => {
            let world = World::board(home()).shared();
            let sim = SimBackend::new(1, world.clone());
            sim.add(Spec::standard(1, "1-1"));
            Ok(Source {
                backend: Box::new(sim),
                world: Some(world),
            })
        }
        "files" => match cfg.files_backend() {
            Some(files) => Ok(plain(Box::new(files))),
            None => Err(CapError::with_key(
                Code::CameraNotFound,
                "capture_folder",
                "the backend files plays back a folder, and none is written",
            )),
        },
        "auto" => real("nokhwa"),
        named => real(named),
    }
}

/// Opens the camera of `capture_camera` (the first one listed when it is empty) at the format of `capture_format`, with the settings of `capture_profile`.
pub fn open(cfg: &Config, backend: &mut dyn CaptureBackend) -> Result<Box<dyn Camera>, CapError> {
    let listed: Vec<CameraInfo> = backend.enumerate()?;
    let at = if cfg.capture_camera.trim().is_empty() {
        if listed.is_empty() {
            return Err(CapError::with_key(
                Code::CameraNotFound,
                "capture_backend",
                format!("{}: no camera is listed", backend.name()),
            ));
        }
        0
    } else {
        camid::locate(&CameraId::parse(cfg.capture_camera.trim())?, &listed)?.0
    };
    let info = &listed[at];
    let format = choose_format(info, parse_format(&cfg.capture_format)?)?;
    let mut cam = backend.open(&info.id, format)?;
    apply_profile(cam.as_mut(), &parse_profile(&cfg.capture_profile)?)?;
    Ok(cam)
}

/// One picture of an open camera. A camera (or the simulated one) is first given the frames of `capture_settle_frames` to settle; the pictures of a folder are taken one by one, none thrown
/// away. A picture darker than `capture_black_mean` is refused.
pub fn take(cfg: &Config, backend: &str, cam: &mut dyn Camera) -> Result<Frame, CapError> {
    let frame = if backend == "files" {
        cam.grab()?
    } else {
        settle(cam, &cfg.settle_settings())?.frame
    };
    let brightness = mean(&frame);
    if brightness < cfg.capture_black_mean {
        return Err(CapError::with_key(
            Code::StreamBlack,
            "capture_black_mean",
            format!("the mean brightness is {brightness:.1}"),
        ));
    }
    Ok(frame)
}

/// The camera of the configuration, opened, one picture taken and the camera closed: the picture, the name of the camera, the name of the backend and what the picture proves.
pub fn picture(cfg: &Config) -> Result<(Frame, String, &'static str, &'static str), CapError> {
    let mut src = source(cfg)?;
    let backend = src.backend.name();
    let mut cam = open(cfg, src.backend.as_mut())?;
    let frame = take(cfg, backend, cam.as_mut());
    let name = cam.info().name.clone();
    let evidence = cam.evidence();
    cam.close();
    Ok((frame?, name, backend, evidence))
}
