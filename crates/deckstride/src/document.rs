//! Read-only document loading, natural ordering, notes and bounded cached rendering.
use crate::settings;
use hayro::{
    RenderCache,
    hayro_syntax::{
        Pdf,
        object::{Array, Dict, String as PdfString},
    },
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    cell::{Cell, RefCell},
    cmp::Ordering,
    collections::BTreeMap,
    path::{Path, PathBuf},
};
use twox_hash::XxHash3_128;
pub const MAX_FILE: u64 = 512 * 1024 * 1024;
pub const MAX_PAGES: usize = 10000;
pub const MAX_FRAME: usize = 4096 * 4096 * 4;
/// Raw frame files carry an 8-byte size header and a checksum trailer.
const FRAME_HEADER: usize = 8;
/// Trailer of a raw frame file; see `docs/interfaces/extraction-cache.md`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameChecksum {
    /// 32-byte SHA-256: the managed blank picture (and retired `slides-v1` artifacts).
    Sha256,
    /// 4-byte little-endian CRC-32 (IEEE): `slides-v2` artifacts. Detecting truncation
    /// and accidental damage of disposable frames needs no cryptographic digest, and
    /// SHA-256 dominated warm reads on CPUs without SHA instructions.
    Crc32,
}
impl FrameChecksum {
    const fn len(self) -> usize {
        match self {
            Self::Sha256 => 32,
            Self::Crc32 => 4,
        }
    }
    fn digest(self, header: &[u8], pixels: &[u8]) -> Vec<u8> {
        match self {
            Self::Sha256 => Sha256::new()
                .chain_update(header)
                .chain_update(pixels)
                .finalize()
                .to_vec(),
            Self::Crc32 => {
                let mut crc = crc32fast::Hasher::new();
                crc.update(header);
                crc.update(pixels);
                crc.finalize().to_le_bytes().to_vec()
            }
        }
    }
}
/// Slide artifacts are disposable and verified with CRC-32 (raw frame v2).
const SLIDE_CHECKSUM: FrameChecksum = FrameChecksum::Crc32;
/// Rendered pages after which the reusable Hayro cache is dropped, bounding its
/// font, glyph and color-space growth within a long-lived worker.
const RENDER_CACHE_PAGES: u32 = 32;
const IMAGE_EXTENSIONS: [&str; 8] = ["png", "jpg", "jpeg", "webp", "bmp", "gif", "tif", "tiff"];
const MAX_NOTES_TOTAL: usize = 8 * 1024 * 1024;
const MAX_NOTE: usize = 256 * 1024;
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DeckInfo {
    pub path: PathBuf,
    pub key: String,
    pub title: String,
    pub names: Vec<String>,
    pub notes: Vec<String>,
    pub warnings: Vec<String>,
    pub source_id: String,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FrameInfo {
    pub page: usize,
    pub width: u32,
    pub height: u32,
    pub path: PathBuf,
    pub identity: String,
}
pub struct Frame {
    pub info: FrameInfo,
    pub rgba: Vec<u8>,
}
pub struct Document {
    pub info: DeckInfo,
    source: Source,
    cache: PathBuf,
    _cache_lease: crate::cache::Lease,
}
self_cell::self_cell!(
    /// A parsed PDF with a Hayro render cache borrowed from it, reused across pages.
    struct PdfRenderer {
        owner: Pdf,
        #[not_covariant]
        dependent: RenderCache,
    }
);
struct PdfSource {
    renderer: RefCell<PdfRenderer>,
    renders: Cell<u32>,
}
enum Source {
    Pdf(PdfSource),
    Images(Vec<PathBuf>),
}
/// Slide sources and per-slide notes gathered while opening a document.
struct Loaded {
    source: Source,
    names: Vec<String>,
    notes: Vec<String>,
    source_id: String,
}
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let (aa, bb) = (a.as_bytes(), b.as_bytes());
    let (mut i, mut j) = (0, 0);
    while i < aa.len() && j < bb.len() {
        if aa[i].is_ascii_digit() && bb[j].is_ascii_digit() {
            let (si, sj) = (i, j);
            while i < aa.len() && aa[i].is_ascii_digit() {
                i += 1;
            }
            while j < bb.len() && bb[j].is_ascii_digit() {
                j += 1;
            }
            let a = a[si..i].trim_start_matches('0');
            let b = b[sj..j].trim_start_matches('0');
            let cmp = a.len().cmp(&b.len()).then_with(|| a.cmp(b));
            if cmp != Ordering::Equal {
                return cmp;
            }
        } else {
            let cmp = aa[i].to_ascii_lowercase().cmp(&bb[j].to_ascii_lowercase());
            if cmp != Ordering::Equal {
                return cmp;
            }
            i += 1;
            j += 1;
        }
    }
    (aa.len() - i).cmp(&(bb.len() - j)).then_with(|| a.cmp(b))
}
pub(crate) fn read_limited(path: &Path, limit: u64) -> Result<Vec<u8>, String> {
    use std::io::Read;
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    if file.metadata().map_err(|e| e.to_string())?.len() > limit {
        return Err(format!("{} exceeds file size limit", path.display()));
    }
    let mut bytes = Vec::new();
    file.take(limit + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() as u64 > limit {
        return Err("File grew beyond limit".into());
    }
    Ok(bytes)
}
fn text(path: &Path) -> Result<String, String> {
    String::from_utf8(read_limited(path, 256 * 1024)?).map_err(|e| e.to_string())
}
fn pdf_text(value: PdfString<'_>) -> String {
    let bytes = value.as_bytes();
    if bytes.starts_with(&[254, 255]) {
        String::from_utf16_lossy(
            &bytes[2..]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from_be_bytes([c[0], c[1]]))
                .collect::<Vec<_>>(),
        )
    } else {
        String::from_utf8_lossy(bytes).into_owned()
    }
}
impl Document {
    pub fn open(path: &Path, cache: PathBuf) -> Result<Self, String> {
        Self::open_inner(path, cache, true)
    }
    pub fn open_slides(path: &Path, cache: PathBuf) -> Result<Self, String> {
        Self::open_inner(path, cache, false)
    }
    fn open_inner(path: &Path, cache: PathBuf, load_notes: bool) -> Result<Self, String> {
        let path = std::fs::canonicalize(path).map_err(|e| e.to_string())?;
        let key = settings::project_key(&path);
        let cache_lease = crate::cache::lease(&cache, &key)?;
        let mut warnings = vec![];
        let Loaded {
            source,
            names,
            mut notes,
            source_id,
        } = if path.is_dir() {
            load_folder(&path, load_notes, &mut warnings)?
        } else {
            load_pdf(&path, load_notes, &mut warnings)?
        };
        if load_notes && let Err(error) = crate::notes::overlay(&path, &names, &mut notes) {
            warnings.push(format!("Presentation notes: {error}"));
        }
        let title = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let info = DeckInfo {
            path,
            key,
            title,
            names,
            notes,
            warnings,
            source_id,
        };
        Ok(Self {
            info,
            source,
            cache,
            _cache_lease: cache_lease,
        })
    }
    pub fn render(&self, page: usize, edge: u32) -> Result<Frame, String> {
        self.load(page, edge, Some(edge))?
            .map(|(frame, _)| frame)
            .ok_or_else(|| "Missing rendered frame".into())
    }
    pub fn cached(&self, page: usize, edge: u32) -> Result<Option<Frame>, String> {
        Ok(self.load(page, edge, None)?.map(|(frame, _)| frame))
    }
    /// Return the verified artifact at `edge`, or render (or reuse) one at `fallback`.
    /// The boolean reports a hit at `edge`. Folder images are read and hashed once.
    pub fn cached_or_render(
        &self,
        page: usize,
        edge: u32,
        fallback: u32,
    ) -> Result<(Frame, bool), String> {
        self.load(page, edge, Some(fallback))?
            .ok_or_else(|| "Missing rendered frame".into())
    }
    fn load(
        &self,
        page: usize,
        edge: u32,
        render_edge: Option<u32>,
    ) -> Result<Option<(Frame, bool)>, String> {
        if page >= self.info.names.len() {
            return Err("Slide out of range".into());
        }
        let (identity, bytes) = match &self.source {
            Source::Pdf(_) => (self.info.source_id.clone(), None),
            Source::Images(files) => {
                let bytes = read_limited(&files[page], MAX_FILE)?;
                (content_id(&bytes), Some(bytes))
            }
        };
        let dir = self.cache.join(&self.info.key).join(&identity);
        let edge = edge.clamp(160, 4096);
        if let Some(frame) = self.read_artifact(&dir, &identity, page, edge) {
            return Ok(Some((frame, true)));
        }
        let Some(render_edge) = render_edge.map(|e| e.clamp(160, 4096)) else {
            return Ok(None);
        };
        if render_edge != edge
            && let Some(frame) = self.read_artifact(&dir, &identity, page, render_edge)
        {
            return Ok(Some((frame, false)));
        }
        self.render_artifact(&dir, identity, bytes, page, render_edge)
            .map(|frame| Some((frame, false)))
    }
    fn artifact_path(&self, dir: &Path, page: usize, edge: u32) -> PathBuf {
        let renderer_key = match self.source {
            Source::Pdf(_) => "hayro09-straight",
            Source::Images(_) => "hayro09",
        };
        dir.join(format!("{page}-{edge}-{renderer_key}.rgba"))
    }
    fn read_artifact(&self, dir: &Path, identity: &str, page: usize, edge: u32) -> Option<Frame> {
        let path = self.artifact_path(dir, page, edge);
        let (width, height, rgba) = read_frame(&path).ok()?;
        Some(Frame {
            info: FrameInfo {
                page,
                width,
                height,
                path,
                identity: identity.to_owned(),
            },
            rgba,
        })
    }
    fn render_artifact(
        &self,
        dir: &Path,
        identity: String,
        bytes: Option<Vec<u8>>,
        page: usize,
        edge: u32,
    ) -> Result<Frame, String> {
        let path = self.artifact_path(dir, page, edge);
        let (width, height, rgba) = match (&self.source, bytes) {
            (Source::Pdf(pdf), _) => pdf.render(page, edge)?,
            (Source::Images(_), Some(bytes)) => decode_image(bytes, edge)?,
            (Source::Images(_), None) => return Err("Missing slide image".into()),
        };
        write_frame(&path, width, height, &rgba, SLIDE_CHECKSUM, false)?;
        let manifest = serde_json::json!({
            "version": 2,
            "source": self.info.path,
            "source_id": identity,
            "renderer": "hayro-0.9/image-0.25",
            "page": page,
            "edge": edge,
            "width": width,
            "height": height,
            "checksum": "crc32",
            "artifact": path.file_name().unwrap_or_default().to_string_lossy(),
        });
        let manifest = serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?;
        settings::write_atomically(
            &dir.join(format!("{page}-{edge}-extraction.json")),
            &[&manifest],
            false,
        )?;
        Ok(Frame {
            info: FrameInfo {
                page,
                width,
                height,
                path,
                identity,
            },
            rgba,
        })
    }
}
impl PdfSource {
    fn new(pdf: Pdf) -> Self {
        Self {
            renderer: RefCell::new(PdfRenderer::new(pdf, |_| RenderCache::new())),
            renders: Cell::new(0),
        }
    }
    fn page_count(&self) -> usize {
        self.renderer.borrow().borrow_owner().pages().len()
    }
    /// Render one page as straight RGBA, reusing parsed fonts and resources between pages.
    fn render(&self, page: usize, edge: u32) -> Result<(u32, u32, Vec<u8>), String> {
        let mut renderer = self.renderer.borrow_mut();
        if self.renders.get() >= RENDER_CACHE_PAGES {
            renderer.with_dependent_mut(|_, cache| *cache = RenderCache::new());
            self.renders.set(0);
        }
        self.renders.set(self.renders.get() + 1);
        renderer.with_dependent(|pdf, cache| {
            let p = &pdf.pages()[page];
            let (w, h) = p.render_dimensions();
            if !w.is_finite() || !h.is_finite() || w <= 0. || h <= 0. {
                return Err("Invalid PDF page geometry".into());
            }
            let scale = edge as f32 / w.max(h);
            let pixmap = hayro::render(
                p,
                cache,
                &Default::default(),
                &Default::default(),
                &hayro::PixmapSettings {
                    x_scale: scale,
                    y_scale: scale,
                    ..Default::default()
                },
            );
            let (width, height) = (u32::from(pixmap.width()), u32::from(pixmap.height()));
            // Hayro stores premultiplied pixels; our cache/UI contract is straight RGBA.
            let rgba = pixmap.take_rgba8(hayro::vello_cpu::peniko::ImageAlphaType::Alpha);
            Ok((width, height, rgba))
        })
    }
}
/// Content identity of a source PDF or slide image: XXH3-128 as 32 lowercase hex digits.
/// It names cache directories and detects changed sources; it is not a security digest.
fn content_id(bytes: &[u8]) -> String {
    format!("{:032x}", XxHash3_128::oneshot(bytes))
}
fn is_slide_image(path: &Path) -> bool {
    path.extension()
        .and_then(|s| s.to_str())
        .is_some_and(|ext| IMAGE_EXTENSIONS.iter().any(|e| ext.eq_ignore_ascii_case(e)))
}
fn file_name(path: &Path) -> String {
    path.file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .into_owned()
}
fn load_folder(
    path: &Path,
    load_notes: bool,
    warnings: &mut Vec<String>,
) -> Result<Loaded, String> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(path).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let file = entry.path();
        if is_slide_image(&file) && entry.file_type().map_err(|e| e.to_string())?.is_file() {
            files.push((file_name(&file), file));
        }
        if files.len() > MAX_PAGES {
            return Err("Too many slides (limit 10000)".into());
        }
    }
    if files.is_empty() {
        return Err("Folder contains no supported images".into());
    }
    files.sort_by(|(a, _), (b, _)| natural_cmp(a, b));
    let (names, files): (Vec<_>, Vec<_>) = files.into_iter().unzip();
    let notes = if load_notes {
        folder_notes(path, &files, &names, warnings)
    } else {
        vec![String::new(); names.len()]
    };
    let mut identity = XxHash3_128::new();
    for name in &names {
        identity.write(name.as_bytes());
        identity.write(&[0]);
    }
    Ok(Loaded {
        source: Source::Images(files),
        names,
        notes,
        source_id: format!("{:032x}", identity.finish_128()),
    })
}
/// Global `notes.json`/`notes.toml`, keyed by file name, when exactly one exists.
fn global_notes(path: &Path, warnings: &mut Vec<String>) -> BTreeMap<String, String> {
    let json = path.join("notes.json");
    let toml = path.join("notes.toml");
    let result = match (json.exists(), toml.exists()) {
        (true, true) => {
            warnings.push("Both notes.json and notes.toml exist; using sidecars only. Remove one global notes file to select it.".into());
            return BTreeMap::new();
        }
        (true, false) => {
            text(&json).and_then(|s| serde_json::from_str(&s).map_err(|e| e.to_string()))
        }
        (false, true) => text(&toml).and_then(|s| toml::from_str(&s).map_err(|e| e.to_string())),
        (false, false) => return BTreeMap::new(),
    };
    result.unwrap_or_else(|e| {
        warnings.push(format!("Global notes: {e}"));
        BTreeMap::new()
    })
}
fn folder_notes(
    path: &Path,
    files: &[PathBuf],
    names: &[String],
    warnings: &mut Vec<String>,
) -> Vec<String> {
    let mut global = global_notes(path, warnings);
    let mut notes = Vec::with_capacity(names.len());
    let mut total = 0;
    for (file, name) in files.iter().zip(names) {
        let sidecar = file.with_extension("txt");
        let note = if sidecar.exists() {
            text(&sidecar).unwrap_or_else(|e| {
                warnings.push(format!("{name} notes: {e}"));
                String::new()
            })
        } else {
            global.remove(name).unwrap_or_default()
        };
        total += note.len();
        if total > MAX_NOTES_TOTAL {
            warnings.push("Notes exceed 8 MiB; remaining notes omitted".into());
            break;
        }
        notes.push(note);
    }
    notes.resize(names.len(), String::new());
    notes
}
fn load_pdf(path: &Path, load_notes: bool, warnings: &mut Vec<String>) -> Result<Loaded, String> {
    let bytes = read_limited(path, MAX_FILE)?;
    let source_id = content_id(&bytes);
    let pdf = Pdf::new(bytes).map_err(|e| {
        format!("Cannot open PDF (encrypted/unsupported PDFs may need an unlocked export): {e:?}")
    })?;
    let count = pdf.pages().len();
    if count == 0 || count > MAX_PAGES {
        return Err("PDF must have 1–10000 pages".into());
    }
    let names = (1..=count).map(|n| format!("Slide {n}")).collect();
    let notes = if load_notes {
        annotation_notes(&pdf, warnings)
    } else {
        vec![String::new(); count]
    };
    let source = PdfSource::new(pdf);
    debug_assert_eq!(source.page_count(), count);
    Ok(Loaded {
        source: Source::Pdf(source),
        names,
        notes,
        source_id,
    })
}
/// Per-page text of annotation `Contents`, bounded per page and in total.
fn annotation_notes(pdf: &Pdf, warnings: &mut Vec<String>) -> Vec<String> {
    let mut notes: Vec<String> = pdf
        .pages()
        .iter()
        .map(|page| {
            let mut note = String::new();
            if let Some(annotations) = page.raw().get::<Array<'_>>(b"Annots") {
                for annotation in annotations.iter::<Dict<'_>>() {
                    if let Some(content) = annotation.get::<PdfString<'_>>(b"Contents") {
                        let s = pdf_text(content);
                        if note.len() + s.len() < MAX_NOTE {
                            note.push_str(&s);
                            note.push('\n');
                        }
                    }
                }
            }
            note
        })
        .collect();
    if notes.iter().map(String::len).sum::<usize>() > MAX_NOTES_TOTAL {
        notes.fill(String::new());
        warnings.push("PDF annotation notes exceed 8 MiB; notes omitted".into());
    }
    notes
}
fn decode_image(bytes: Vec<u8>, edge: u32) -> Result<(u32, u32, Vec<u8>), String> {
    let mut reader = image::ImageReader::new(std::io::Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    let mut limits = image::Limits::default();
    limits.max_alloc = Some(512 * 1024 * 1024);
    limits.max_image_width = Some(32768);
    limits.max_image_height = Some(32768);
    reader.limits(limits);
    fit_rgba(reader.decode().map_err(|e| e.to_string())?, edge, true)
}
/// Scale `image` to fit an `edge`×`edge` square (keeping its aspect ratio; smaller
/// images are enlarged only with `enlarge`) and return straight RGBA pixels.
/// Uses SIMD bilinear convolution: for a 24-megapixel photo to 1920 pixels this took
/// ≈60 ms instead of ≈240 ms with `image`'s triangle filter on an i5-8500.
pub(crate) fn fit_rgba(
    image: image::DynamicImage,
    edge: u32,
    enlarge: bool,
) -> Result<(u32, u32, Vec<u8>), String> {
    use fast_image_resize::{FilterType, PixelType, ResizeAlg, ResizeOptions, Resizer, images};
    let (w, h) = (image.width(), image.height());
    let ratio = (f64::from(edge) / f64::from(w)).min(f64::from(edge) / f64::from(h));
    if w == 0 || h == 0 || ratio == 1. || (!enlarge && ratio > 1.) {
        let image = image.into_rgba8();
        return Ok((w, h, image.into_raw()));
    }
    let size = |side: u32| ((f64::from(side) * ratio).round() as u32).clamp(1, edge);
    let (nw, nh) = (size(w), size(h));
    let options = ResizeOptions::new().resize_alg(ResizeAlg::Convolution(FilterType::Bilinear));
    // Opaque images resize as RGB (a quarter less work) and gain alpha afterwards.
    let (pixels, pixel) = if image.color().has_alpha() {
        (image.into_rgba8().into_raw(), PixelType::U8x4)
    } else {
        (image.into_rgb8().into_raw(), PixelType::U8x3)
    };
    let source = images::ImageRef::new(w, h, &pixels, pixel).map_err(|e| e.to_string())?;
    let mut target = images::Image::new(nw, nh, pixel);
    Resizer::new()
        .resize(&source, &mut target, &options)
        .map_err(|e| e.to_string())?;
    let mut rgba = target.into_vec();
    if pixel == PixelType::U8x3 {
        rgba = rgba
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|&[r, g, b]| [r, g, b, 255])
            .collect();
    }
    Ok((nw, nh, rgba))
}
pub fn validate_frame(w: u32, h: u32, len: usize) -> Result<(), String> {
    if w == 0
        || h == 0
        || w > 4096
        || h > 4096
        || u64::from(w) * u64::from(h) * 4 != len as u64
        || len > MAX_FRAME
    {
        Err("Invalid frame dimensions or length".into())
    } else {
        Ok(())
    }
}
/// Read and verify a slide artifact (raw frame v2).
pub fn read_frame(path: &Path) -> Result<(u32, u32, Vec<u8>), String> {
    let overhead = FRAME_HEADER + SLIDE_CHECKSUM.len();
    let data = read_limited(path, (MAX_FRAME + overhead) as u64)?;
    let (width, height, rgba, _) = decode_frame(data, SLIDE_CHECKSUM)?;
    Ok((width, height, rgba))
}
/// Validate a raw frame file and return its dimensions, pixels and lowercase-hex
/// checksum. Pixels are moved out of `data` without another copy.
pub(crate) fn decode_frame(
    mut data: Vec<u8>,
    checksum: FrameChecksum,
) -> Result<(u32, u32, Vec<u8>, String), String> {
    let overhead = FRAME_HEADER + checksum.len();
    if data.len() < overhead {
        return Err("Truncated frame".into());
    }
    let w = u32::from_le_bytes([data[0], data[1], data[2], data[3]]);
    let h = u32::from_le_bytes([data[4], data[5], data[6], data[7]]);
    validate_frame(w, h, data.len() - overhead)?;
    let end = data.len() - checksum.len();
    let digest = checksum.digest(&data[..FRAME_HEADER], &data[FRAME_HEADER..end]);
    if digest != data[end..] {
        return Err("Frame checksum mismatch".into());
    }
    data.truncate(end);
    data.drain(..FRAME_HEADER);
    Ok((w, h, data, hex(&digest)))
}
/// Atomically write a raw frame file and return its checksum. Only `durable` files
/// are synced; disposable slide artifacts are verified on read instead.
pub(crate) fn write_frame(
    path: &Path,
    width: u32,
    height: u32,
    rgba: &[u8],
    checksum: FrameChecksum,
    durable: bool,
) -> Result<String, String> {
    validate_frame(width, height, rgba.len())?;
    let mut header = [0; FRAME_HEADER];
    header[..4].copy_from_slice(&width.to_le_bytes());
    header[4..].copy_from_slice(&height.to_le_bytes());
    let digest = checksum.digest(&header, rgba);
    settings::write_atomically(path, &[&header, rgba, &digest], durable)?;
    Ok(hex(&digest))
}
fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    bytes
        .iter()
        .fold(String::with_capacity(bytes.len() * 2), |mut out, b| {
            let _ = write!(out, "{b:02x}");
            out
        })
}

#[cfg(test)]
mod tests {
    use super::fit_rgba;
    use image::{DynamicImage, Rgb, RgbImage, Rgba, RgbaImage};

    #[test]
    fn fit_keeps_aspect_colour_and_alpha_and_enlarges_only_on_request() {
        let opaque = DynamicImage::ImageRgb8(RgbImage::from_pixel(600, 300, Rgb([10, 120, 240])));
        let (w, h, rgba) = fit_rgba(opaque.clone(), 200, true).unwrap();
        assert_eq!((w, h, rgba.len()), (200, 100, 200 * 100 * 4));
        assert!(
            rgba.as_chunks::<4>()
                .0
                .iter()
                .all(|p| *p == [10, 120, 240, 255])
        );
        // Small images are enlarged for slides but kept as-is for blank pictures.
        let small = DynamicImage::ImageRgba8(RgbaImage::from_pixel(30, 60, Rgba([200, 0, 0, 128])));
        let (w, h, rgba) = fit_rgba(small.clone(), 120, true).unwrap();
        assert_eq!((w, h), (60, 120));
        // Premultiplied resizing (no dark fringes) may round colour by one step.
        assert!(
            rgba.as_chunks::<4>()
                .0
                .iter()
                .all(|p| p[0].abs_diff(200) <= 1 && p[1..] == [0, 0, 128]),
            "{:?}",
            &rgba[..4]
        );
        assert_eq!(fit_rgba(small, 120, false).unwrap().0, 30);
        // Extreme aspect ratios never collapse to zero-sized frames.
        let thin = DynamicImage::ImageRgb8(RgbImage::new(4000, 1));
        let (w, h, _) = fit_rgba(thin, 100, true).unwrap();
        assert_eq!((w, h), (100, 1));
        assert_eq!(fit_rgba(opaque, 600, true).unwrap().0, 600);
    }
}
