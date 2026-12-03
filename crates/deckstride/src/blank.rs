//! Bounded, worker-only preparation of the optional blank-screen picture.
use crate::{
    document::{Frame, FrameChecksum, FrameInfo},
    worker::{Bridge, Request},
};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

const EDGE: u32 = 2048;
const MAX_RGBA: usize = EDGE as usize * EDGE as usize * 4;

/// Copy/normalize a selected image, or load the existing managed copy.
/// Call only in a supervised worker (or tests), never on an input/UI path.
pub fn prepare(source: Option<&Path>, path: &Path) -> Result<Frame, String> {
    if let Some(source) = source {
        let bytes = crate::document::read_limited(source, 64 * 1024 * 1024)?;
        let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
            .with_guessed_format()
            .map_err(|e| e.to_string())?;
        let mut limits = image::Limits::default();
        limits.max_alloc = Some(256 * 1024 * 1024);
        limits.max_image_width = Some(32768);
        limits.max_image_height = Some(32768);
        reader.limits(limits);
        let image = reader.decode().map_err(|e| e.to_string())?;
        let image = if image.width() > EDGE || image.height() > EDGE {
            image.resize(EDGE, EDGE, image::imageops::FilterType::Triangle)
        } else {
            image
        }
        .to_rgba8();
        let (width, height) = image.dimensions();
        let rgba = image.into_raw();
        // The managed copy outlives its source, so it is synced like settings.
        let sha256 =
            crate::document::write_frame(path, width, height, &rgba, FrameChecksum::Sha256, true)?;
        return Ok(frame(path, width, height, rgba, sha256));
    }
    let data = crate::document::read_limited(path, (MAX_RGBA + 40) as u64)?;
    let (width, height, rgba, sha256) = crate::document::decode_frame(data, FrameChecksum::Sha256)
        .map_err(|e| format!("Blank picture: {e}"))?;
    if width > EDGE || height > EDGE {
        return Err("Blank picture exceeds 2048 pixels per edge".into());
    }
    Ok(frame(path, width, height, rgba, sha256))
}
fn frame(path: &Path, width: u32, height: u32, rgba: Vec<u8>, sha256: String) -> Frame {
    Frame {
        info: FrameInfo {
            page: 0,
            width,
            height,
            path: path.into(),
            identity: sha256,
        },
        rgba,
    }
}

/// Output-side loading is independent of slide reads and never reports a picture as a slide.
#[derive(Default)]
pub struct Output {
    requested: Option<FrameInfo>,
    loader: Option<Bridge>,
    pub picture: Option<Arc<Frame>>,
}
impl Output {
    pub fn set(&mut self, info: Option<&FrameInfo>) -> bool {
        if self.requested.as_ref().map(identity) == info.map(identity) {
            return false;
        }
        self.requested = info.cloned();
        self.picture = None;
        self.loader = info.map(|info| {
            let loader = Bridge::new(Duration::from_secs(10));
            loader.submit(
                0,
                0,
                Request::BlankPicture {
                    source: None,
                    path: info.path.clone(),
                },
            );
            loader
        });
        true
    }
    pub fn poll(&mut self) -> Option<Result<(), String>> {
        let completion = self.loader.as_ref()?.rx.try_recv().ok()?;
        self.loader = None;
        Some((|| {
            let packet = completion.result?;
            if let Some(error) = packet.reply.error {
                return Err(error);
            }
            let info = packet.reply.frame.ok_or("Missing blank picture")?;
            if self.requested.as_ref().map(identity) != Some(identity(&info)) {
                return Err(
                    "Blank picture changed while loading; choose it again to retry.".into(),
                );
            }
            self.picture = Some(Arc::new(Frame {
                info,
                rgba: packet.data,
            }));
            Ok(())
        })())
    }
}
fn identity(info: &FrameInfo) -> (&PathBuf, &str, u32, u32) {
    (&info.path, &info.identity, info.width, info.height)
}
