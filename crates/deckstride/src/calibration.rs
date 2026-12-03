//! One-time, worker-only measurement deciding whether a cold first slide should be
//! shown as a quick low-resolution preview before its full-resolution render.
//!
//! A preview costs an extra render but shortens the wait for the first visible frame.
//! That only pays off when a full-resolution render is slow (low-end CPUs, very large
//! target screens). The worker renders a built-in synthetic slide at the preview edge
//! and at the target edge, and the presenter saves the result in settings with a
//! machine fingerprint so later launches skip the measurement.
use hayro::{RenderCache, hayro_syntax::Pdf};
use serde::{Deserialize, Serialize};
use std::time::{Duration, Instant};

/// Edge of the quick preview render, in pixels.
pub const PREVIEW_EDGE: u32 = 512;
/// A synthetic full render estimated at or above this many milliseconds is worth
/// previewing. The synthetic slide measured 45–75% of real decks' cost (i5-8500), so
/// this is roughly 80–130 ms for a real slide; shorter first-frame waits are hardly
/// noticeable, while a preview adds a render.
pub const PREVIEW_WORTH_MS: f32 = 60.;
/// Calibration rounds per edge; the fastest is kept to reduce scheduling noise.
const ROUNDS: usize = 2;

/// Persisted result of one calibration (settings field `preview_calibration`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PreviewCalibration {
    /// CPU brand, logical CPU count and architecture the measurement belongs to.
    pub machine: String,
    /// Target edge measured, in pixels (160–4096).
    pub edge: u32,
    /// Fastest synthetic-slide render at [`PREVIEW_EDGE`], in milliseconds.
    pub preview_ms: f32,
    /// Fastest synthetic-slide render at `edge`, in milliseconds.
    pub full_ms: f32,
}
impl PreviewCalibration {
    pub fn validate(&self) -> Result<(), String> {
        let ms_valid = |ms: f32| ms.is_finite() && (0. ..=600_000.).contains(&ms);
        if self.machine.is_empty()
            || self.machine.len() > 256
            || !(160..=4096).contains(&self.edge)
            || !ms_valid(self.preview_ms)
            || !ms_valid(self.full_ms)
        {
            return Err("Invalid preview calibration".into());
        }
        Ok(())
    }
}

/// Whether a cold first slide at `edge` should first be rendered as a preview.
/// Without a calibration the original always-preview behavior is kept. A calibration
/// for another edge is scaled by pixel area until it is remeasured.
pub fn wants_preview(calibration: Option<&PreviewCalibration>, edge: u32) -> bool {
    if edge <= PREVIEW_EDGE {
        return false;
    }
    let Some(c) = calibration else {
        return true;
    };
    let scale = (edge as f32 / c.edge.max(1) as f32).powi(2);
    let full_ms = c.full_ms * scale;
    full_ms >= PREVIEW_WORTH_MS && c.preview_ms * 2. <= full_ms
}

/// CPU brand, logical CPU count and architecture. Reads OS CPU information, so it
/// runs only in workers.
pub fn machine_fingerprint() -> String {
    let mut system = sysinfo::System::new();
    system.refresh_cpu_list(sysinfo::CpuRefreshKind::nothing());
    let cpus = system.cpus();
    let brand = cpus.first().map_or("unknown CPU", |cpu| cpu.brand().trim());
    let mut text = format!("{brand} | {} CPUs | {}", cpus.len(), std::env::consts::ARCH);
    text.truncate(256);
    text
}

/// Reuse `previous` when it matches this machine and edge, otherwise measure.
pub fn calibrate(
    edge: u32,
    previous: Option<PreviewCalibration>,
) -> Result<PreviewCalibration, String> {
    let edge = edge.clamp(160, 4096);
    let machine = machine_fingerprint();
    if let Some(previous) = previous
        && previous.machine == machine
        && previous.edge == edge
        && previous.validate().is_ok()
    {
        return Ok(previous);
    }
    let pdf = Pdf::new(synthetic_pdf()).map_err(|e| format!("Calibration page: {e:?}"))?;
    let page = pdf.pages().first().ok_or("Calibration page missing")?;
    let fastest = |target: u32| {
        (0..ROUNDS)
            .map(|_| {
                let (w, h) = page.render_dimensions();
                let scale = target as f32 / w.max(h);
                let start = Instant::now();
                // A fresh cache matches the cold first-slide case being decided.
                let pixmap = hayro::render(
                    page,
                    &RenderCache::new(),
                    &Default::default(),
                    &Default::default(),
                    &hayro::PixmapSettings {
                        x_scale: scale,
                        y_scale: scale,
                        ..Default::default()
                    },
                );
                std::hint::black_box(pixmap.width());
                start.elapsed()
            })
            .min()
            .unwrap_or(Duration::ZERO)
            .as_secs_f32()
            * 1000.
    };
    let preview_ms = fastest(PREVIEW_EDGE.min(edge));
    let full_ms = fastest(edge);
    let calibration = PreviewCalibration {
        machine,
        edge,
        preview_ms,
        full_ms,
    };
    calibration.validate()?;
    Ok(calibration)
}

/// A 16:9 slide mixing a gradient background, translucent vector shapes, text in a
/// standard font and a scaled photo-like image: the work typical slides demand.
pub fn synthetic_pdf() -> Vec<u8> {
    use std::fmt::Write;
    const IMAGE: (usize, usize) = (480, 270);
    let mut content = String::from("q 0 0 1280 720 re W n /Sh0 sh Q\n");
    for i in 0..120_i32 {
        // A translucent filled and stroked circle from four Bézier quarter arcs.
        let (x, y, r) = (
            (i * 97 % 1280) as f32,
            (i * 53 % 720) as f32,
            (12 + i * 7 % 60) as f32,
        );
        let k = 0.552 * r;
        let _ = writeln!(
            content,
            "q /GS0 gs {:.2} {:.2} {:.2} rg 0.1 0.1 0.1 RG 2 w \
             {x} {} m {} {} {} {} {} {y} c {} {} {} {} {x} {} c \
             {} {} {} {} {} {y} c {} {} {} {} {x} {} c b Q",
            (i % 5) as f32 / 5.,
            (i % 7) as f32 / 7.,
            (i % 3) as f32 / 3.,
            y - r,
            x + k,
            y - r,
            x + r,
            y - k,
            x + r,
            x + r,
            y + k,
            x + k,
            y + r,
            y + r,
            x - k,
            y + r,
            x - r,
            y + k,
            x - r,
            x - r,
            y - k,
            x - k,
            y - r,
            y - r,
        );
    }
    content.push_str("BT /F1 30 Tf 0 0 0 rg 60 650 Td (Calibration slide) Tj ET\n");
    for line in 0..18 {
        let _ = writeln!(
            content,
            "BT /F1 {} Tf 0.1 0.1 0.2 rg 60 {} Td (Speaker point {line}: rendering text, \
             shapes, gradients and images together.) Tj ET",
            14 + line % 4,
            600 - line * 30,
        );
    }
    content.push_str("q 560 0 0 315 680 340 cm /Im0 Do Q\n");
    let mut pixels = Vec::with_capacity(IMAGE.0 * IMAGE.1 * 3);
    for y in 0..IMAGE.1 {
        for x in 0..IMAGE.0 {
            pixels.extend([
                ((x * 255) / IMAGE.0) as u8,
                ((y * 255) / IMAGE.1) as u8,
                ((x ^ y) & 0xff) as u8,
            ]);
        }
    }
    let objects: Vec<Vec<u8>> = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 1280 720] /Contents 4 0 R \
          /Resources << /Font << /F1 5 0 R >> /XObject << /Im0 6 0 R >> \
          /ExtGState << /GS0 << /ca 0.6 /CA 0.8 >> >> \
          /Shading << /Sh0 << /ShadingType 2 /ColorSpace /DeviceRGB /Coords [0 0 1280 720] \
          /Function << /FunctionType 2 /Domain [0 1] /C0 [0.95 0.97 1] /C1 [0.75 0.85 0.95] /N 1 >> \
          /Extend [true true] >> >> >> >>"
            .to_vec(),
        stream("", content.as_bytes()),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_vec(),
        stream(
            &format!(
                "/Type /XObject /Subtype /Image /Width {} /Height {} \
                 /ColorSpace /DeviceRGB /BitsPerComponent 8 ",
                IMAGE.0, IMAGE.1
            ),
            &pixels,
        ),
    ];
    let mut bytes = b"%PDF-1.4\n".to_vec();
    let mut offsets = Vec::with_capacity(objects.len());
    for (i, object) in objects.iter().enumerate() {
        offsets.push(bytes.len());
        bytes.extend(format!("{} 0 obj\n", i + 1).bytes());
        bytes.extend(object);
        bytes.extend(b"\nendobj\n");
    }
    let start = bytes.len();
    bytes.extend(format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).bytes());
    for offset in offsets {
        bytes.extend(format!("{offset:010} 00000 n \n").bytes());
    }
    bytes.extend(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{start}\n%%EOF\n",
            objects.len() + 1
        )
        .bytes(),
    );
    bytes
}
fn stream(dictionary: &str, data: &[u8]) -> Vec<u8> {
    let mut bytes = format!("<< {dictionary}/Length {} >>\nstream\n", data.len()).into_bytes();
    bytes.extend(data);
    bytes.extend(b"\nendstream");
    bytes
}

#[cfg(test)]
mod tests {
    use super::*;
    fn calibration(edge: u32, preview_ms: f32, full_ms: f32) -> PreviewCalibration {
        PreviewCalibration {
            machine: "test".into(),
            edge,
            preview_ms,
            full_ms,
        }
    }
    #[test]
    fn preview_is_used_only_when_a_full_render_is_slow() {
        assert!(wants_preview(None, 1920), "uncalibrated keeps previews");
        assert!(
            !wants_preview(None, 512),
            "nothing to gain at the preview size"
        );
        assert!(!wants_preview(Some(&calibration(1920, 4., 14.)), 1920));
        assert!(wants_preview(Some(&calibration(1920, 10., 90.)), 1920));
        // Similar cost: a preview would not shorten the first frame meaningfully.
        assert!(!wants_preview(Some(&calibration(1920, 50., 90.)), 1920));
        // Another target edge is scaled by area: 30 ms at 1920 ≈ 137 ms at 4096.
        assert!(!wants_preview(Some(&calibration(1920, 4., 30.)), 1920));
        assert!(wants_preview(Some(&calibration(1920, 4., 30.)), 4096));
    }
    #[test]
    fn calibration_reuses_matching_results_and_measures_otherwise() {
        let machine = machine_fingerprint();
        assert!(!machine.is_empty() && machine.len() <= 256);
        let saved = PreviewCalibration {
            machine: machine.clone(),
            ..calibration(1024, 123., 456.)
        };
        assert_eq!(calibrate(1024, Some(saved.clone())).unwrap(), saved);
        let measured = calibrate(800, Some(saved)).unwrap();
        assert_eq!(
            (measured.machine.as_str(), measured.edge),
            (machine.as_str(), 800)
        );
        assert!(measured.full_ms > 0. && measured.preview_ms > 0.);
        measured.validate().unwrap();
        let other = calibrate(800, Some(calibration(800, 1., 1.))).unwrap();
        assert_ne!(other.full_ms, 1., "another machine's result is remeasured");
    }
    #[test]
    fn synthetic_slide_renders_varied_content_and_invalid_results_are_rejected() {
        let pdf = Pdf::new(synthetic_pdf()).unwrap();
        let page = &pdf.pages()[0];
        let pixmap = hayro::render(
            page,
            &RenderCache::new(),
            &Default::default(),
            &Default::default(),
            &hayro::PixmapSettings {
                x_scale: 0.25,
                y_scale: 0.25,
                ..Default::default()
            },
        );
        let rgba = pixmap.take_rgba8(hayro::vello_cpu::peniko::ImageAlphaType::Alpha);
        let distinct: std::collections::BTreeSet<_> = rgba.chunks(4).take(20_000).collect();
        assert!(distinct.len() > 100, "{} colors", distinct.len());
        for bad in [
            calibration(100, 1., 1.),
            calibration(1920, f32::NAN, 1.),
            calibration(1920, 1., -1.),
            PreviewCalibration {
                machine: String::new(),
                ..calibration(1920, 1., 1.)
            },
        ] {
            assert!(bad.validate().is_err(), "{bad:?}");
        }
    }
}
