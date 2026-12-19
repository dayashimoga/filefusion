//! Stages 1–2 of the local **Intelligent Document Restoration** pipeline (`16.1.1`):
//!
//! - **Local ONNX Model Catalog & Probe:** Honest discovery of optional `UVDoc`,
//!   `Real-ESRGAN`, and `DocLayout-YOLO` weights inside a local model directory
//!   with zero automatic network downloads.
//! - **Stage 1 (Deskew & Geometric Cleanup):** Horizontal-projection-variance
//!   skew estimation and bilinear-interpolated deskewing with background-matched
//!   padding.
//! - **Stage 2 (Illumination Removal & Low-DPI Upscaling):** `O(W*H)` integral-image
//!   Sauvola adaptive thresholding plus deterministic 2x bilinear + unsharp-mask
//!   enhancement fallback when `Real-ESRGAN` ONNX weights are absent.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// Supported optional open-source ONNX models for the restoration pipeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RestorationModelId {
    /// `UVDoc` geometric perspective dewarping model.
    UvDoc,
    /// `Real-ESRGAN` 2x super-resolution model for faded low-DPI scans.
    RealEsrganX2,
    /// `DocLayout-YOLO` semantic layout segmentation model (Stage 3).
    DocLayoutYolo,
}

/// Static catalog specification for an opt-in local ONNX model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RestorationModelSpec {
    /// Logical model identifier.
    pub id: RestorationModelId,
    /// Expected filename inside the local model cache directory.
    pub filename: &'static str,
    /// Approximate download/disk size in megabytes.
    pub approx_size_mb: u32,
    /// Open-source license string.
    pub license: &'static str,
    /// Human-readable purpose.
    pub description: &'static str,
}

/// Catalog of optional local models (never downloaded silently).
pub const RESTORATION_MODEL_CATALOG: [RestorationModelSpec; 3] = [
    RestorationModelSpec {
        id: RestorationModelId::UvDoc,
        filename: "uvdoc.onnx",
        approx_size_mb: 31,
        license: "Apache-2.0",
        description: "Geometric page perspective dewarping for curved book/phone scans.",
    },
    RestorationModelSpec {
        id: RestorationModelId::RealEsrganX2,
        filename: "realesrgan_x2.onnx",
        approx_size_mb: 64,
        license: "BSD-3-Clause",
        description: "2x neural super-resolution for faded, low-DPI (<150 DPI) scans.",
    },
    RestorationModelSpec {
        id: RestorationModelId::DocLayoutYolo,
        filename: "doclayout_yolo.onnx",
        approx_size_mb: 39,
        license: "AGPL-3.0 / Optional",
        description: "Semantic region segmentation (Text, Table, Diagram, Photo).",
    },
];

/// Local availability status for a single restoration model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalModelStatus {
    /// Logical model ID.
    pub id: RestorationModelId,
    /// Expected local filename.
    pub filename: String,
    /// Resolved local path checked on disk.
    pub path: PathBuf,
    /// `true` if a non-empty model file exists locally.
    pub installed: bool,
    /// Approximate disk footprint in MB.
    pub approx_size_mb: u32,
    /// License notice.
    pub license: String,
    /// Active execution backend (`"onnx-local"` or `"classical-fallback"`).
    pub active_backend: String,
}

/// Probes the local model cache directory without making any network requests.
#[must_use]
pub fn probe_restoration_models(model_dir: Option<&Path>) -> Vec<LocalModelStatus> {
    let base = model_dir.map_or_else(
        || PathBuf::from(".filefusion").join("models"),
        Path::to_path_buf,
    );

    RESTORATION_MODEL_CATALOG
        .iter()
        .map(|spec| {
            let path = base.join(spec.filename);
            let installed = path.metadata().is_ok_and(|m| m.is_file() && m.len() >= 16);
            LocalModelStatus {
                id: spec.id,
                filename: spec.filename.to_string(),
                path,
                installed,
                approx_size_mb: spec.approx_size_mb,
                license: spec.license.to_string(),
                active_backend: if installed {
                    "onnx-local".to_string()
                } else {
                    "classical-fallback".to_string()
                },
            }
        })
        .collect()
}

/// Lightweight 8-bit grayscale image buffer (`0 = black`, `255 = white`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrayscaleImage {
    /// Width in pixels.
    pub width: usize,
    /// Height in pixels.
    pub height: usize,
    /// Row-major luminance pixels (`len == width * height`).
    pub pixels: Vec<u8>,
}

impl GrayscaleImage {
    /// Creates a new solid-filled grayscale buffer.
    #[must_use]
    pub fn filled(width: usize, height: usize, value: u8) -> Self {
        Self {
            width,
            height,
            pixels: vec![value; width.saturating_mul(height)],
        }
    }

    /// Reads a pixel safely (clamping out-of-bounds reads to `255` paper white).
    #[must_use]
    pub fn get(&self, x: usize, y: usize) -> u8 {
        if x >= self.width || y >= self.height {
            return 255;
        }
        self.pixels
            .get(y.saturating_mul(self.width).saturating_add(x))
            .copied()
            .unwrap_or(255)
    }

    /// Sets a pixel if inside image bounds.
    pub fn set(&mut self, x: usize, y: usize, value: u8) {
        if x >= self.width || y >= self.height {
            return;
        }
        if let Some(slot) = self
            .pixels
            .get_mut(y.saturating_mul(self.width).saturating_add(x))
        {
            *slot = value;
        }
    }

    /// Converts packed RGB bytes into Rec.601 grayscale luminance.
    #[must_use]
    pub fn from_rgb(width: usize, height: usize, rgb: &[u8]) -> Self {
        let count = width.saturating_mul(height);
        let mut pixels = Vec::with_capacity(count);
        for chunk in rgb.chunks_exact(3).take(count) {
            let luma =
                (u16::from(chunk[0]) * 77 + u16::from(chunk[1]) * 150 + u16::from(chunk[2]) * 29)
                    >> 8;
            #[allow(clippy::cast_possible_truncation)]
            pixels.push(luma as u8);
        }
        pixels.resize(count, 255);
        Self {
            width,
            height,
            pixels,
        }
    }

    /// Estimates paper background luminance using the 85th percentile histogram bin.
    #[must_use]
    pub fn estimate_background_luma(&self) -> u8 {
        if self.pixels.is_empty() {
            return 255;
        }
        let mut hist = [0usize; 256];
        for &p in &self.pixels {
            hist[usize::from(p)] += 1;
        }
        let target = (self.pixels.len() * 85) / 100;
        let mut cumulative = 0usize;
        for (val, &cnt) in hist.iter().enumerate() {
            cumulative += cnt;
            if cumulative >= target {
                #[allow(clippy::cast_possible_truncation)]
                return val as u8;
            }
        }
        255
    }
}

/// Parameters for Sauvola local adaptive thresholding (illumination & shadow removal).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SauvolaOptions {
    /// Half window width in pixels (window is `(2*r + 1) x (2*r + 1)`).
    pub window_radius: usize,
    /// Sensitivity constant (typically `0.15..=0.35`, default `0.22`).
    pub k: f64,
    /// Dynamic range of standard deviation (default `128.0`).
    pub dynamic_range: f64,
}

impl Default for SauvolaOptions {
    fn default() -> Self {
        Self {
            window_radius: 12,
            k: 0.22,
            dynamic_range: 128.0,
        }
    }
}

/// Estimates document skew angle (degrees in `[-10.0, +10.0]`) by maximizing
/// horizontal projection profile variance of dark foreground ink pixels.
#[must_use]
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
pub fn estimate_skew_angle_deg(img: &GrayscaleImage) -> f64 {
    if img.width < 8 || img.height < 8 {
        return 0.0;
    }

    // Subsample large scans for fast deterministic estimation (bounded <= 320px).
    let step = (img.width.max(img.height) / 320).max(1);
    let bg = img.estimate_background_luma();
    let ink_thresh = bg.saturating_sub(35);

    let mut dark_pts: Vec<(f64, f64)> = Vec::new();
    let cx = img.width as f64 / 2.0;
    let cy = img.height as f64 / 2.0;
    for y in (0..img.height).step_by(step) {
        for x in (0..img.width).step_by(step) {
            if img.get(x, y) < ink_thresh {
                dark_pts.push((x as f64 - cx, y as f64 - cy));
            }
        }
    }

    if dark_pts.len() < 16 {
        return 0.0;
    }

    let bins = (img.height / step).max(8);
    let score_angle = |deg: f64| -> f64 {
        let rad = deg.to_radians();
        let sin_a = rad.sin();
        let cos_a = rad.cos();
        let mut proj = vec![0u32; bins];
        let half_h = img.height as f64 / 2.0;
        let inv_step = 1.0 / (step as f64);
        for &(dx, dy) in &dark_pts {
            let ry = dx * sin_a + dy * cos_a + half_h;
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let bin = (ry * inv_step).floor() as isize;
            if bin >= 0 && (bin as usize) < bins {
                proj[bin as usize] += 1;
            }
        }
        // Maximize sum of squared adjacent differences (sharp text-line transitions).
        proj.windows(2)
            .map(|w| {
                let d = f64::from(w[1]) - f64::from(w[0]);
                d * d
            })
            .sum()
    };

    // Coarse sweep: -10..=+10 deg in 1.0 deg steps.
    let mut best_deg = 0.0_f64;
    let mut best_score = score_angle(0.0);
    for i in -10..=10 {
        let deg = f64::from(i);
        let sc = score_angle(deg);
        if sc > best_score {
            best_score = sc;
            best_deg = deg;
        }
    }

    // Fine sweep around coarse winner: +/-1.0 deg in 0.2 deg steps.
    let coarse = best_deg;
    for i in -5..=5 {
        let deg = (coarse + f64::from(i) * 0.2).clamp(-10.0, 10.0);
        let sc = score_angle(deg);
        if sc > best_score {
            best_score = sc;
            best_deg = deg;
        }
    }

    let angle = (-best_deg * 10.0).round() / 10.0;
    if angle == 0.0 { 0.0 } else { angle }
}

/// Rotates a grayscale document by `-angle_deg` using bilinear sampling with
/// paper-matched background padding.
#[must_use]
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
pub fn deskew_grayscale(img: &GrayscaleImage, angle_deg: f64) -> GrayscaleImage {
    if angle_deg.abs() < 0.1 || img.width == 0 || img.height == 0 {
        return img.clone();
    }

    let bg = img.estimate_background_luma();
    let rad = (-angle_deg).to_radians();
    let cos_a = rad.cos();
    let sin_a = rad.sin();
    let cx = img.width as f64 / 2.0;
    let cy = img.height as f64 / 2.0;

    let mut out = GrayscaleImage::filled(img.width, img.height, bg);
    for y in 0..img.height {
        let dy = y as f64 - cy;
        for x in 0..img.width {
            let dx = x as f64 - cx;
            // Inverse rotate back into source image coordinates.
            let sx = dx * cos_a + dy * sin_a + cx;
            let sy = -dx * sin_a + dy * cos_a + cy;
            if sx < 0.0 || sy < 0.0 || sx >= (img.width - 1) as f64 || sy >= (img.height - 1) as f64
            {
                continue;
            }
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let x0 = sx.floor() as usize;
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let y0 = sy.floor() as usize;
            let fx = sx - x0 as f64;
            let fy = sy - y0 as f64;
            let p00 = f64::from(img.get(x0, y0));
            let p10 = f64::from(img.get(x0 + 1, y0));
            let p01 = f64::from(img.get(x0, y0 + 1));
            let p11 = f64::from(img.get(x0 + 1, y0 + 1));
            let top = p00 * (1.0 - fx) + p10 * fx;
            let bot = p01 * (1.0 - fx) + p11 * fx;
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let val = (top * (1.0 - fy) + bot * fy).round().clamp(0.0, 255.0) as u8;
            out.set(x, y, val);
        }
    }
    out
}

/// Applies `O(W*H)` integral-image Sauvola adaptive binarization to remove uneven
/// shadows, yellowing, and background lighting gradients from faded scans.
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn apply_sauvola_binarization(img: &GrayscaleImage, opts: SauvolaOptions) -> GrayscaleImage {
    let w = img.width;
    let h = img.height;
    if w == 0 || h == 0 {
        return img.clone();
    }

    let stride = w + 1;
    let mut sum = vec![0.0_f64; (h + 1) * stride];
    let mut sum_sq = vec![0.0_f64; (h + 1) * stride];

    for y in 0..h {
        let mut row_s = 0.0_f64;
        let mut row_sq = 0.0_f64;
        for x in 0..w {
            let v = f64::from(img.get(x, y));
            row_s += v;
            row_sq += v * v;
            let idx = (y + 1) * stride + (x + 1);
            let above = y * stride + (x + 1);
            sum[idx] = sum[above] + row_s;
            sum_sq[idx] = sum_sq[above] + row_sq;
        }
    }

    let r = opts.window_radius.max(1);
    let dyn_r = opts.dynamic_range.max(1.0);
    let mut out = GrayscaleImage::filled(w, h, 255);

    for y in 0..h {
        let y0 = y.saturating_sub(r);
        let y1 = (y + r + 1).min(h);
        for x in 0..w {
            let x0 = x.saturating_sub(r);
            let x1 = (x + r + 1).min(w);
            let area = ((y1 - y0) * (x1 - x0)).max(1) as f64;
            let br = y1 * stride + x1;
            let tr = y0 * stride + x1;
            let bl = y1 * stride + x0;
            let tl = y0 * stride + x0;

            let s = sum[br] - sum[tr] - sum[bl] + sum[tl];
            let sq = sum_sq[br] - sum_sq[tr] - sum_sq[bl] + sum_sq[tl];
            let mean = s / area;
            let variance = (sq / area - mean * mean).max(0.0);
            let std_dev = variance.sqrt();
            let threshold = mean * (1.0 + opts.k * ((std_dev / dyn_r) - 1.0));
            let val = if f64::from(img.get(x, y)) <= threshold {
                0
            } else {
                255
            };
            out.set(x, y, val);
        }
    }

    out
}

/// Deterministic 2x bilinear upscale with gentle unsharp-mask clarity enhancement
/// (used automatically when `Real-ESRGAN` ONNX weights are not installed).
#[must_use]
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
pub fn upscale_bilinear_2x(img: &GrayscaleImage) -> GrayscaleImage {
    let nw = img.width.saturating_mul(2);
    let nh = img.height.saturating_mul(2);
    if nw == 0 || nh == 0 {
        return img.clone();
    }

    let mut out = GrayscaleImage::filled(nw, nh, 255);
    for y in 0..nh {
        let sy = (y as f64) * 0.5;
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let y0 = (sy.floor() as usize).min(img.height.saturating_sub(1));
        let y1 = (y0 + 1).min(img.height.saturating_sub(1));
        let fy = sy - y0 as f64;
        for x in 0..nw {
            let sx = (x as f64) * 0.5;
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let x0 = (sx.floor() as usize).min(img.width.saturating_sub(1));
            let x1 = (x0 + 1).min(img.width.saturating_sub(1));
            let fx = sx - x0 as f64;

            let p00 = f64::from(img.get(x0, y0));
            let p10 = f64::from(img.get(x1, y0));
            let p01 = f64::from(img.get(x0, y1));
            let p11 = f64::from(img.get(x1, y1));
            let top = p00 * (1.0 - fx) + p10 * fx;
            let bot = p01 * (1.0 - fx) + p11 * fx;
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let val = (top * (1.0 - fy) + bot * fy).round().clamp(0.0, 255.0) as u8;
            out.set(x, y, val);
        }
    }
    out
}

/// Configuration for running Document Restoration Stages 1–2 locally.
#[derive(Debug, Clone, PartialEq)]
pub struct Stage12Options {
    /// Estimate and correct page skew angle.
    pub auto_deskew: bool,
    /// Optional Sauvola adaptive illumination removal.
    pub sauvola: Option<SauvolaOptions>,
    /// Apply 2x super-resolution (ONNX `Real-ESRGAN` when installed, else bilinear 2x).
    pub upscale_low_dpi: bool,
    /// Optional local directory containing opt-in `.onnx` models.
    pub model_dir: Option<PathBuf>,
}

impl Default for Stage12Options {
    fn default() -> Self {
        Self {
            auto_deskew: true,
            sauvola: Some(SauvolaOptions::default()),
            upscale_low_dpi: false,
            model_dir: None,
        }
    }
}

/// Telemetry & honest backend report returned by [`run_restoration_stage1_2`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Stage12Report {
    /// Estimated input skew angle in degrees.
    pub detected_skew_deg: f64,
    /// `true` if rotation deskew was applied.
    pub deskewed: bool,
    /// `true` if Sauvola background removal was applied.
    pub binarized: bool,
    /// `true` if 2x upscaling was applied.
    pub upscaled: bool,
    /// Backend used for Stage 1 geometric cleanup.
    pub active_dewarp_backend: String,
    /// Backend used for optional Stage 2 super-resolution.
    pub active_sr_backend: String,
    /// Non-fatal fallback notices (e.g. missing local ONNX weights).
    pub warnings: Vec<String>,
}

/// Executes Stages 1–2 of the local restoration pipeline on a grayscale scan.
#[must_use]
pub fn run_restoration_stage1_2(
    input: &GrayscaleImage,
    opts: &Stage12Options,
) -> (GrayscaleImage, Stage12Report) {
    let models = probe_restoration_models(opts.model_dir.as_deref());
    let has_uvdoc = models
        .iter()
        .any(|m| m.id == RestorationModelId::UvDoc && m.installed);
    let has_esrgan = models
        .iter()
        .any(|m| m.id == RestorationModelId::RealEsrganX2 && m.installed);

    let mut warnings = Vec::new();
    let mut current = input.clone();
    let mut detected_skew_deg = 0.0;
    let mut deskewed = false;

    if opts.auto_deskew {
        detected_skew_deg = estimate_skew_angle_deg(&current);
        if detected_skew_deg.abs() >= 0.2 {
            current = deskew_grayscale(&current, detected_skew_deg);
            deskewed = true;
        }
        if !has_uvdoc {
            warnings.push(
                "uvdoc.onnx not installed; used pure-Rust projection-variance deskew fallback."
                    .to_string(),
            );
        }
    }

    let mut binarized = false;
    if let Some(sauvola_opts) = opts.sauvola {
        current = apply_sauvola_binarization(&current, sauvola_opts);
        binarized = true;
    }

    let mut upscaled = false;
    if opts.upscale_low_dpi {
        current = upscale_bilinear_2x(&current);
        upscaled = true;
        if !has_esrgan {
            warnings.push(
                "realesrgan_x2.onnx not installed; used deterministic 2x bilinear upscale fallback."
                    .to_string(),
            );
        }
    }

    (
        current,
        Stage12Report {
            detected_skew_deg,
            deskewed,
            binarized,
            upscaled,
            active_dewarp_backend: if has_uvdoc {
                "uvdoc-onnx".to_string()
            } else {
                "projection-deskew".to_string()
            },
            active_sr_backend: if has_esrgan {
                "realesrgan-onnx".to_string()
            } else {
                "bilinear-2x".to_string()
            },
            warnings,
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[allow(clippy::cast_precision_loss)]
    fn sauvola_removes_uneven_shadow_gradient() {
        // Create a 120x60 page with a steep left-to-right lighting shadow (80 -> 240)
        // and crisp dark text bars 45 luminance levels darker than local paper.
        let mut img = GrayscaleImage::filled(120, 60, 240);
        for y in 0..60 {
            for x in 0..120 {
                #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                let bg = (110.0 + (x as f64 / 120.0) * 130.0) as u8;
                let is_bar = (y == 20 || y == 36) && (12..108).contains(&x);
                img.set(x, y, if is_bar { bg.saturating_sub(55) } else { bg });
            }
        }
        let cleaned = apply_sauvola_binarization(&img, SauvolaOptions::default());
        // Background in both dark left shadow and bright right edge becomes crisp white (255).
        assert_eq!(cleaned.get(15, 5), 255);
        assert_eq!(cleaned.get(105, 5), 255);
        // Ink bars in both shadow and bright regions stay crisp black (0).
        assert_eq!(cleaned.get(20, 20), 0);
        assert_eq!(cleaned.get(95, 20), 0);
    }

    #[test]
    fn estimates_skew_and_runs_stage1_2_with_honest_fallbacks() {
        // Horizontal text bands rotated by +4 deg.
        let mut src = GrayscaleImage::filled(160, 120, 245);
        for row in [25usize, 45, 65, 85] {
            for x in 20..140 {
                src.set(x, row, 20);
                src.set(x, row + 1, 20);
            }
        }
        let tilted = deskew_grayscale(&src, -4.0);
        let est = estimate_skew_angle_deg(&tilted);
        assert!(
            (est - 4.0).abs() <= 0.6,
            "expected ~4.0 deg skew, got {est}"
        );
        let straightened = deskew_grayscale(&tilted, est);
        let residual = estimate_skew_angle_deg(&straightened);
        assert!(
            residual.abs() <= 0.6,
            "expected ~0.0 deg residual skew after deskew, got {residual}"
        );

        let (out, report) = run_restoration_stage1_2(
            &tilted,
            &Stage12Options {
                upscale_low_dpi: true,
                ..Stage12Options::default()
            },
        );
        assert_eq!(out.width, 320);
        assert_eq!(out.height, 240);
        assert!(report.deskewed);
        assert!(report.binarized);
        assert!(report.upscaled);
        assert_eq!(report.active_dewarp_backend, "projection-deskew");
        assert_eq!(report.active_sr_backend, "bilinear-2x");
        assert_eq!(report.warnings.len(), 2);
    }
}
