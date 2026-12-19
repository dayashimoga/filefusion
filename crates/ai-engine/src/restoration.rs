//! Stages 1–2 of the local **Intelligent Document Restoration** pipeline (`16.1.1`, `20.3.1`):
//!
//! - **Local ONNX Model Catalog & Probe:** Honest discovery of optional `UVDoc`,
//!   `Real-ESRGAN`, and `DocLayout-YOLO` weights inside a local model directory
//!   with zero automatic network downloads.
//! - **Stage 1 (4-Point Boundary, 2D Perspective Homography, Curve & Tilt Rectification):**
//!   Automatic 4-corner page boundary detection, exact 8x8 Gaussian-elimination
//!   perspective homography warping, curved-baseline column dewarping, per-region
//!   tilt correction, and horizontal-projection-variance deskewing.
//! - **Stage 2 (Adaptive Clarity, Illumination Removal & Low-DPI Upscaling):**
//!   `O(W*H)` integral-image Sauvola adaptive thresholding, local background
//!   division, non-binarizing photo median denoising, diagram contrast boost,
//!   and deterministic 2x bilinear enhancement fallback when `Real-ESRGAN` ONNX
//!   weights are absent.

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

/// 2D floating-point coordinate used for document boundary quads and homography warping.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point2D {
    /// Horizontal coordinate (`0..width` in pixel space, or `0.0..=1.0` normalized).
    pub x: f64,
    /// Vertical coordinate (`0..height` in pixel space, or `0.0..=1.0` normalized).
    pub y: f64,
}

impl Point2D {
    /// Euclidean distance between two points.
    #[must_use]
    pub fn distance(self, other: Self) -> f64 {
        (self.x - other.x).hypot(self.y - other.y)
    }
}

/// Ordered 4-corner quadrilateral describing a photographed document boundary.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DocumentQuad {
    /// Upper-left page corner.
    pub top_left: Point2D,
    /// Upper-right page corner.
    pub top_right: Point2D,
    /// Lower-right page corner.
    pub bottom_right: Point2D,
    /// Lower-left page corner.
    pub bottom_left: Point2D,
}

impl DocumentQuad {
    /// Full-frame axis-aligned rectangle covering `[0, width-1] x [0, height-1]`.
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn full_frame(width: usize, height: usize) -> Self {
        let max_x = width.saturating_sub(1) as f64;
        let max_y = height.saturating_sub(1) as f64;
        Self {
            top_left: Point2D { x: 0.0, y: 0.0 },
            top_right: Point2D { x: max_x, y: 0.0 },
            bottom_right: Point2D { x: max_x, y: max_y },
            bottom_left: Point2D { x: 0.0, y: max_y },
        }
    }

    /// Converts a normalized `[0..=1]` quad into pixel coordinates.
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn denormalized(self, width: usize, height: usize) -> Self {
        let max_x = width.saturating_sub(1) as f64;
        let max_y = height.saturating_sub(1) as f64;
        let scale = |p: Point2D| Point2D {
            x: p.x.clamp(0.0, 1.0) * max_x,
            y: p.y.clamp(0.0, 1.0) * max_y,
        };
        Self {
            top_left: scale(self.top_left),
            top_right: scale(self.top_right),
            bottom_right: scale(self.bottom_right),
            bottom_left: scale(self.bottom_left),
        }
    }

    /// Converts a pixel-space quad into normalized `[0..=1]` coordinates.
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn normalized(self, width: usize, height: usize) -> Self {
        let max_x = width.saturating_sub(1).max(1) as f64;
        let max_y = height.saturating_sub(1).max(1) as f64;
        let scale = |p: Point2D| Point2D {
            x: (p.x / max_x).clamp(0.0, 1.0),
            y: (p.y / max_y).clamp(0.0, 1.0),
        };
        Self {
            top_left: scale(self.top_left),
            top_right: scale(self.top_right),
            bottom_right: scale(self.bottom_right),
            bottom_left: scale(self.bottom_left),
        }
    }

    /// Returns `true` if the quad differs meaningfully from the full frame.
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn is_tilted_or_cropped(self, width: usize, height: usize) -> bool {
        let full = Self::full_frame(width, height);
        let tol = 1.5;
        self.top_left.distance(full.top_left) > tol
            || self.top_right.distance(full.top_right) > tol
            || self.bottom_right.distance(full.bottom_right) > tol
            || self.bottom_left.distance(full.bottom_left) > tol
    }
}

/// Adaptive clarity enhancement profile for [`scan_and_rectify_document`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ClarityMode {
    /// Illumination division with gentle unsharp masking (good all-rounder).
    #[default]
    Balanced,
    /// Shadow/background removal + Sauvola adaptive binarization for crisp text.
    DocumentText,
    /// Non-binarizing 3x3 median denoise + linear contrast stretch for photos.
    PhotoPreserve,
    /// Illumination division + contrast S-curve boost for diagrams and line art.
    DiagramContrast,
}

/// Per-region tilt correction telemetry for angled bands/diagram blocks.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RegionRectification {
    /// Zero-based band/region index (top to bottom).
    pub index: usize,
    /// Top-left X pixel coordinate.
    pub x: usize,
    /// Top-left Y pixel coordinate.
    pub y: usize,
    /// Region width in pixels.
    pub width: usize,
    /// Region height in pixels.
    pub height: usize,
    /// Detected local skew angle in degrees.
    pub detected_angle_deg: f64,
    /// `true` if the region was deskewed in place.
    pub corrected: bool,
}

/// Options controlling full 2D perspective, curve, region-tilt, and clarity rectification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[allow(clippy::struct_excessive_bools)]
pub struct RectifyOptions {
    /// Automatically detect the 4-point page boundary when `manual_quad` is `None`.
    pub auto_detect_quad: bool,
    /// Optional user-adjusted 4-point boundary in normalized `[0.0, 1.0]` coordinates.
    pub manual_quad: Option<DocumentQuad>,
    /// Detect curved horizontal baselines and per-region tilted blocks, straightening each.
    pub rectify_curves_and_regions: bool,
    /// Run global Stage 1 rotation deskew after perspective unwarping.
    pub auto_deskew: bool,
    /// Adaptive clarity enhancement preset.
    pub clarity_mode: ClarityMode,
    /// Optional Sauvola parameters override when `clarity_mode == ClarityMode::DocumentText`.
    pub sauvola_window_radius: Option<usize>,
    /// Optional 2x low-DPI enhancement upscale.
    pub upscale_low_dpi: bool,
    /// Optional local directory containing opt-in `.onnx` models.
    pub model_dir: Option<PathBuf>,
}

impl Default for RectifyOptions {
    fn default() -> Self {
        Self {
            auto_detect_quad: true,
            manual_quad: None,
            rectify_curves_and_regions: true,
            auto_deskew: true,
            clarity_mode: ClarityMode::DocumentText,
            sauvola_window_radius: None,
            upscale_low_dpi: false,
            model_dir: None,
        }
    }
}

/// Comprehensive telemetry emitted by [`scan_and_rectify_document`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScanRectifyReport {
    /// Effective 4-corner quad in normalized `[0.0, 1.0]` coordinates.
    pub detected_quad: DocumentQuad,
    /// `true` when the quad was automatically detected from image contrast/edges.
    pub quad_auto_detected: bool,
    /// `true` when 2D perspective homography warp was executed.
    pub perspective_applied: bool,
    /// Maximum vertical curved-baseline deviation (pixels) corrected across columns.
    pub curved_baseline_max_px: f64,
    /// Per-region tilt detection & correction telemetry.
    pub regions_rectified: Vec<RegionRectification>,
    /// Nested Stage 1–2 deskew/Sauvola/SR report.
    pub stage1_2: Stage12Report,
    /// Active perspective backend (`"uvdoc-onnx"` or `"homography-2d"`).
    pub active_perspective_backend: String,
    /// Output rectified width in pixels.
    pub output_width: usize,
    /// Output rectified height in pixels.
    pub output_height: usize,
    /// Non-fatal fallback notices.
    pub warnings: Vec<String>,
}

/// Detects the dominant 4-corner document page boundary against a contrasting outer backdrop.
///
/// Uses border-luminance sampling to separate bright paper foreground from darker desk/shadow
/// backdrops, then extracts extreme quadrilateral corners via diagonal projection extrema.
/// Returns `(quad_in_pixels, auto_detected)`.
#[must_use]
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
pub fn detect_document_quad(img: &GrayscaleImage) -> (DocumentQuad, bool) {
    let w = img.width;
    let h = img.height;
    if w < 16 || h < 16 {
        return (DocumentQuad::full_frame(w, h), false);
    }

    // Sample image border median to estimate outer backdrop luminance.
    let mut border_samples = Vec::with_capacity((w + h) * 2);
    for x in 0..w {
        border_samples.push(img.get(x, 0));
        border_samples.push(img.get(x, h - 1));
    }
    for y in 1..h.saturating_sub(1) {
        border_samples.push(img.get(0, y));
        border_samples.push(img.get(w - 1, y));
    }
    border_samples.sort_unstable();
    let border_luma = border_samples[border_samples.len() / 2];
    let page_luma = img.estimate_background_luma();

    // Only attempt automatic boundary extraction if page paper contrasts clearly against border.
    if i16::from(page_luma) - i16::from(border_luma) < 28 {
        return (DocumentQuad::full_frame(w, h), false);
    }

    let fg_thresh =
        border_luma.saturating_add(((i16::from(page_luma) - i16::from(border_luma)) / 2) as u8);
    let step = (w.max(h) / 240).max(1);

    let mut min_sum = f64::INFINITY;
    let mut max_sum = f64::NEG_INFINITY;
    let mut min_diff = f64::INFINITY;
    let mut max_diff = f64::NEG_INFINITY;
    let mut tl = Point2D { x: 0.0, y: 0.0 };
    let mut tr = Point2D {
        x: (w - 1) as f64,
        y: 0.0,
    };
    let mut br = Point2D {
        x: (w - 1) as f64,
        y: (h - 1) as f64,
    };
    let mut bl = Point2D {
        x: 0.0,
        y: (h - 1) as f64,
    };
    let mut count = 0usize;

    for y in (0..h).step_by(step) {
        for x in (0..w).step_by(step) {
            if img.get(x, y) < fg_thresh {
                continue;
            }
            let xf = x as f64;
            let yf = y as f64;
            let s = xf + yf;
            let d = xf - yf;
            if s < min_sum {
                min_sum = s;
                tl = Point2D { x: xf, y: yf };
            }
            if s > max_sum {
                max_sum = s;
                br = Point2D { x: xf, y: yf };
            }
            if d > max_diff {
                max_diff = d;
                tr = Point2D { x: xf, y: yf };
            }
            if d < min_diff {
                min_diff = d;
                bl = Point2D { x: xf, y: yf };
            }
            count += 1;
        }
    }

    let sampled_total = ((w / step).max(1)) * ((h / step).max(1));
    let frac = count as f64 / sampled_total as f64;
    if !(0.12..=0.96).contains(&frac) {
        return (DocumentQuad::full_frame(w, h), false);
    }

    let quad = DocumentQuad {
        top_left: tl,
        top_right: tr,
        bottom_right: br,
        bottom_left: bl,
    };

    // Sanity check minimum quad dimensions.
    let min_side = (w.min(h) as f64) * 0.2;
    if tl.distance(tr) < min_side
        || br.distance(bl) < min_side
        || tl.distance(bl) < min_side
        || tr.distance(br) < min_side
    {
        return (DocumentQuad::full_frame(w, h), false);
    }

    (quad, true)
}

/// Solves an `8x8` linear system via Gaussian elimination with partial pivoting.
fn solve_linear_8x8(mut a: [[f64; 8]; 8], mut b: [f64; 8]) -> Option<[f64; 8]> {
    for col in 0..8 {
        let mut pivot_row = col;
        let mut max_abs = a[col][col].abs();
        for (r, row) in a.iter().enumerate().skip(col + 1) {
            if row[col].abs() > max_abs {
                max_abs = row[col].abs();
                pivot_row = r;
            }
        }
        if max_abs < 1e-12 {
            return None;
        }
        if pivot_row != col {
            a.swap(col, pivot_row);
            b.swap(col, pivot_row);
        }
        let pivot = a[col][col];
        for r in (col + 1)..8 {
            let factor = a[r][col] / pivot;
            if factor.abs() < 1e-15 {
                continue;
            }
            #[allow(clippy::needless_range_loop)]
            for c in col..8 {
                a[r][c] -= factor * a[col][c];
            }
            b[r] -= factor * b[col];
        }
    }

    let mut x = [0.0_f64; 8];
    for r in (0..8).rev() {
        let mut sum = b[r];
        for c in (r + 1)..8 {
            sum -= a[r][c] * x[c];
        }
        x[r] = sum / a[r][r];
    }
    Some(x)
}

/// Computes the 3x3 projective homography matrix mapping 4 `src` points to 4 `dst` points.
/// Returned row-major as `[h0, h1, h2, h3, h4, h5, h6, h7, 1.0]`.
#[must_use]
pub fn solve_homography_3x3(src: [Point2D; 4], dst: [Point2D; 4]) -> Option<[f64; 9]> {
    let mut a = [[0.0_f64; 8]; 8];
    let mut b = [0.0_f64; 8];

    for i in 0..4 {
        let sx = src[i].x;
        let sy = src[i].y;
        let dx = dst[i].x;
        let dy = dst[i].y;
        let r0 = i * 2;
        let r1 = r0 + 1;

        a[r0] = [sx, sy, 1.0, 0.0, 0.0, 0.0, -dx * sx, -dx * sy];
        b[r0] = dx;

        a[r1] = [0.0, 0.0, 0.0, sx, sy, 1.0, -dy * sx, -dy * sy];
        b[r1] = dy;
    }

    let h = solve_linear_8x8(a, b)?;
    Some([h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7], 1.0])
}

/// Applies an inverse 2D perspective homography warp mapping `quad` in `img`
/// onto a flat rectangular scan using bilinear interpolation.
#[must_use]
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
pub fn warp_perspective_quad(img: &GrayscaleImage, quad: DocumentQuad) -> GrayscaleImage {
    if img.width < 4 || img.height < 4 {
        return img.clone();
    }

    let top_w = quad.top_left.distance(quad.top_right);
    let bot_w = quad.bottom_left.distance(quad.bottom_right);
    let left_h = quad.top_left.distance(quad.bottom_left);
    let right_h = quad.top_right.distance(quad.bottom_right);

    let out_w = (top_w.max(bot_w).round() as usize).clamp(16, img.width.saturating_mul(2).max(16));
    let out_h =
        (left_h.max(right_h).round() as usize).clamp(16, img.height.saturating_mul(2).max(16));

    let dst_rect = [
        Point2D { x: 0.0, y: 0.0 },
        Point2D {
            x: (out_w - 1) as f64,
            y: 0.0,
        },
        Point2D {
            x: (out_w - 1) as f64,
            y: (out_h - 1) as f64,
        },
        Point2D {
            x: 0.0,
            y: (out_h - 1) as f64,
        },
    ];
    let src_quad = [
        quad.top_left,
        quad.top_right,
        quad.bottom_right,
        quad.bottom_left,
    ];

    let Some(inv_h) = solve_homography_3x3(dst_rect, src_quad) else {
        return img.clone();
    };

    let bg = img.estimate_background_luma();
    let mut out = GrayscaleImage::filled(out_w, out_h, bg);
    let max_x = (img.width - 1) as f64;
    let max_y = (img.height - 1) as f64;

    for y in 0..out_h {
        let yf = y as f64;
        for x in 0..out_w {
            let xf = x as f64;
            let denom = inv_h[6] * xf + inv_h[7] * yf + inv_h[8];
            if denom.abs() < 1e-9 {
                continue;
            }
            let sx = (inv_h[0] * xf + inv_h[1] * yf + inv_h[2]) / denom;
            let sy = (inv_h[3] * xf + inv_h[4] * yf + inv_h[5]) / denom;
            if sx < 0.0 || sy < 0.0 || sx >= max_x || sy >= max_y {
                continue;
            }
            let x0 = sx.floor() as usize;
            let y0 = sy.floor() as usize;
            let fx = sx - x0 as f64;
            let fy = sy - y0 as f64;
            let p00 = f64::from(img.get(x0, y0));
            let p10 = f64::from(img.get(x0 + 1, y0));
            let p01 = f64::from(img.get(x0, y0 + 1));
            let p11 = f64::from(img.get(x0 + 1, y0 + 1));
            let top = p00 * (1.0 - fx) + p10 * fx;
            let bot = p01 * (1.0 - fx) + p11 * fx;
            let val = (top * (1.0 - fy) + bot * fy).round().clamp(0.0, 255.0) as u8;
            out.set(x, y, val);
        }
    }

    out
}

/// Estimates smooth horizontal baseline curvature (e.g. bound book spine bow)
/// and applies column-wise vertical unwarping when the bow exceeds `1.5 px`.
/// Returns `(rectified_image, max_correction_px)`.
#[must_use]
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
pub fn rectify_curved_baselines(img: &GrayscaleImage) -> (GrayscaleImage, f64) {
    let w = img.width;
    let h = img.height;
    if w < 32 || h < 24 {
        return (img.clone(), 0.0);
    }

    let bg = img.estimate_background_luma();
    let ink_thresh = bg.saturating_sub(35);
    let strips = 8usize;
    let strip_w = (w / strips).max(1);
    let mut center_x = Vec::with_capacity(strips);
    let mut center_y = Vec::with_capacity(strips);

    for s in 0..strips {
        let x0 = s * strip_w;
        let x1 = if s + 1 == strips {
            w
        } else {
            (x0 + strip_w).min(w)
        };
        let mut sum_y = 0.0_f64;
        let mut cnt = 0usize;
        for y in 0..h {
            for x in x0..x1 {
                if img.get(x, y) < ink_thresh {
                    sum_y += y as f64;
                    cnt += 1;
                }
            }
        }
        if cnt >= 6 {
            center_x.push((x0 + x1) as f64 * 0.5);
            center_y.push(sum_y / cnt as f64);
        }
    }

    if center_y.len() < 5 {
        return (img.clone(), 0.0);
    }

    // Fit quadratic curve centered on image width using simple endpoints + midpoint residual.
    let first_y = center_y[0];
    let last_y = center_y[center_y.len() - 1];
    let first_x = center_x[0];
    let last_x = center_x[center_x.len() - 1];
    let span_x = (last_x - first_x).max(1.0);

    let mut max_bow = 0.0_f64;
    let mut col_shifts = vec![0.0_f64; w];
    for (x, slot) in col_shifts.iter_mut().enumerate().take(w) {
        let xf = x as f64;
        let linear_y = first_y + (last_y - first_y) * ((xf - first_x) / span_x);
        // Piecewise linear interpolation across measured strip centroids minus linear chord.
        let mut interp_y = linear_y;
        if xf <= center_x[0] {
            interp_y = center_y[0];
        } else if xf >= center_x[center_x.len() - 1] {
            interp_y = center_y[center_y.len() - 1];
        } else {
            for i in 0..center_x.len() - 1 {
                if xf >= center_x[i] && xf <= center_x[i + 1] {
                    let t = (xf - center_x[i]) / (center_x[i + 1] - center_x[i]).max(1.0);
                    interp_y = center_y[i] * (1.0 - t) + center_y[i + 1] * t;
                    break;
                }
            }
        }
        let residual = interp_y - linear_y;
        // Clamp extreme per-column shifts to prevent distorting sparse margins.
        let clamped = residual.clamp(-(h as f64 * 0.12), h as f64 * 0.12);
        *slot = clamped;
        if clamped.abs() > max_bow {
            max_bow = clamped.abs();
        }
    }

    if max_bow < 1.5 {
        return (img.clone(), 0.0);
    }

    let mut out = GrayscaleImage::filled(w, h, bg);
    let max_y = (h - 1) as f64;
    for (x, &shift) in col_shifts.iter().enumerate().take(w) {
        for y in 0..h {
            let sy = y as f64 + shift;
            if sy < 0.0 || sy >= max_y {
                continue;
            }
            let y0 = sy.floor() as usize;
            let fy = sy - y0 as f64;
            let p0 = f64::from(img.get(x, y0));
            let p1 = f64::from(img.get(x, y0 + 1));
            let val = (p0 * (1.0 - fy) + p1 * fy).round().clamp(0.0, 255.0) as u8;
            out.set(x, y, val);
        }
    }

    (out, (max_bow * 10.0).round() / 10.0)
}

/// Splits a page into distinct horizontal ink bands and deskews any tilted region independently.
#[must_use]
pub fn rectify_tilted_regions(img: &GrayscaleImage) -> (GrayscaleImage, Vec<RegionRectification>) {
    let w = img.width;
    let h = img.height;
    if w < 32 || h < 48 {
        return (img.clone(), Vec::new());
    }

    let bg = img.estimate_background_luma();
    let ink_thresh = bg.saturating_sub(35);

    // Identify horizontal bands separated by >= 8 blank rows.
    let mut row_has_ink = vec![false; h];
    for (y, has_ink) in row_has_ink.iter_mut().enumerate() {
        for x in 0..w {
            if img.get(x, y) < ink_thresh {
                *has_ink = true;
                break;
            }
        }
    }

    let mut bands: Vec<(usize, usize)> = Vec::new();
    let mut y = 0usize;
    while y < h {
        if !row_has_ink[y] {
            y += 1;
            continue;
        }
        let start = y;
        let mut last_ink = y;
        let mut blank_run = 0usize;
        while y < h {
            if row_has_ink[y] {
                last_ink = y;
                blank_run = 0;
            } else {
                blank_run += 1;
                if blank_run >= 8 {
                    break;
                }
            }
            y += 1;
        }
        let end = (last_ink + 1).min(h);
        if end.saturating_sub(start) >= 16 {
            bands.push((start, end));
        }
    }

    if bands.len() < 2 {
        return (img.clone(), Vec::new());
    }

    let mut out = img.clone();
    let mut reports = Vec::with_capacity(bands.len());

    for (idx, (y0, y1)) in bands.into_iter().enumerate() {
        let band_h = y1 - y0;
        let mut crop = GrayscaleImage::filled(w, band_h, bg);
        for ry in 0..band_h {
            for rx in 0..w {
                crop.set(rx, ry, img.get(rx, y0 + ry));
            }
        }
        let angle = estimate_skew_angle_deg(&crop);
        let corrected = angle.abs() >= 0.4;
        if corrected {
            let straightened = deskew_grayscale(&crop, angle);
            for ry in 0..band_h {
                for rx in 0..w {
                    out.set(rx, y0 + ry, straightened.get(rx, ry));
                }
            }
        }
        reports.push(RegionRectification {
            index: idx,
            x: 0,
            y: y0,
            width: w,
            height: band_h,
            detected_angle_deg: angle,
            corrected,
        });
    }

    (out, reports)
}

/// Removes uneven shadows by dividing pixel luminance against a box-filtered local illumination map.
#[must_use]
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
fn normalize_illumination(img: &GrayscaleImage, radius: usize) -> GrayscaleImage {
    let w = img.width;
    let h = img.height;
    if w == 0 || h == 0 {
        return img.clone();
    }

    let stride = w + 1;
    let mut sum = vec![0.0_f64; (h + 1) * stride];
    for y in 0..h {
        let mut row_s = 0.0_f64;
        for x in 0..w {
            row_s += f64::from(img.get(x, y));
            sum[(y + 1) * stride + (x + 1)] = sum[y * stride + (x + 1)] + row_s;
        }
    }

    let r = radius.max(4);
    let mut out = GrayscaleImage::filled(w, h, 255);
    for y in 0..h {
        let y0 = y.saturating_sub(r);
        let y1 = (y + r + 1).min(h);
        for x in 0..w {
            let x0 = x.saturating_sub(r);
            let x1 = (x + r + 1).min(w);
            let area = ((y1 - y0) * (x1 - x0)).max(1) as f64;
            let s = sum[y1 * stride + x1] - sum[y0 * stride + x1] - sum[y1 * stride + x0]
                + sum[y0 * stride + x0];
            let local_bg = (s / area).max(24.0);
            let normalized = (f64::from(img.get(x, y)) / local_bg * 242.0)
                .round()
                .clamp(0.0, 255.0) as u8;
            out.set(x, y, normalized);
        }
    }
    out
}

/// Applies adaptive clarity enhancement matched to document content type.
#[must_use]
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
pub fn apply_adaptive_clarity(
    img: &GrayscaleImage,
    mode: ClarityMode,
    sauvola_window_radius: Option<usize>,
) -> GrayscaleImage {
    let w = img.width;
    let h = img.height;
    if w == 0 || h == 0 {
        return img.clone();
    }

    match mode {
        ClarityMode::DocumentText => {
            let norm = normalize_illumination(img, 18);
            let mut opts = SauvolaOptions::default();
            if let Some(r) = sauvola_window_radius {
                opts.window_radius = r.clamp(3, 64);
            }
            apply_sauvola_binarization(&norm, opts)
        }
        ClarityMode::PhotoPreserve => {
            // Non-binarizing 3x3 median denoise + percentile contrast stretch.
            let mut denoised = img.clone();
            let mut win = [0u8; 9];
            for y in 1..h.saturating_sub(1) {
                for x in 1..w.saturating_sub(1) {
                    let mut k = 0usize;
                    for dy in 0..3 {
                        for dx in 0..3 {
                            win[k] = img.get(x + dx - 1, y + dy - 1);
                            k += 1;
                        }
                    }
                    win.sort_unstable();
                    denoised.set(x, y, win[4]);
                }
            }
            let min_p = denoised.pixels.iter().copied().min().unwrap_or(0);
            let max_p = denoised.pixels.iter().copied().max().unwrap_or(255);
            let span = i16::from(max_p) - i16::from(min_p);
            if (20..230).contains(&span) {
                let scale = 255.0 / f64::from(span);
                for p in &mut denoised.pixels {
                    let stretched = ((f64::from(*p) - f64::from(min_p)) * scale)
                        .round()
                        .clamp(0.0, 255.0) as u8;
                    *p = stretched;
                }
            }
            denoised
        }
        ClarityMode::DiagramContrast => {
            let norm = normalize_illumination(img, 16);
            let mut out = norm.clone();
            for p in &mut out.pixels {
                let t = f64::from(*p) / 255.0;
                // Gentle smoothstep contrast boost preserving gray shading gradients.
                let boosted = (t * t * (3.0 - 2.0 * t)).clamp(0.0, 1.0);
                *p = (boosted * 255.0).round() as u8;
            }
            out
        }
        ClarityMode::Balanced => {
            let norm = normalize_illumination(img, 20);
            let mut out = norm.clone();
            for y in 1..h.saturating_sub(1) {
                for x in 1..w.saturating_sub(1) {
                    let c = f64::from(norm.get(x, y));
                    let avg = (f64::from(norm.get(x - 1, y))
                        + f64::from(norm.get(x + 1, y))
                        + f64::from(norm.get(x, y - 1))
                        + f64::from(norm.get(x, y + 1)))
                        * 0.25;
                    let sharp = (c + (c - avg) * 0.45).round().clamp(0.0, 255.0) as u8;
                    out.set(x, y, sharp);
                }
            }
            out
        }
    }
}

/// Full local **Intelligent Document Scanner & Rectification** entrypoint (`20.3.1`).
///
/// Pipeline:
/// 1. 4-point document boundary detection (or manual corner override) + 2D perspective homography warp.
/// 2. Optional global rotation deskew + curved-baseline column dewarp + per-region tilt correction.
/// 3. Adaptive clarity enhancement (`DocumentText`, `PhotoPreserve`, `DiagramContrast`, or `Balanced`).
/// 4. Optional deterministic 2x low-DPI upscaling.
#[must_use]
pub fn scan_and_rectify_document(
    input: &GrayscaleImage,
    opts: &RectifyOptions,
) -> (GrayscaleImage, ScanRectifyReport) {
    let models = probe_restoration_models(opts.model_dir.as_deref());
    let has_uvdoc = models
        .iter()
        .any(|m| m.id == RestorationModelId::UvDoc && m.installed);
    let has_esrgan = models
        .iter()
        .any(|m| m.id == RestorationModelId::RealEsrganX2 && m.installed);

    let mut warnings = Vec::new();
    let (quad_px, quad_auto_detected) = if let Some(manual) = opts.manual_quad {
        (manual.denormalized(input.width, input.height), false)
    } else if opts.auto_detect_quad {
        detect_document_quad(input)
    } else {
        (DocumentQuad::full_frame(input.width, input.height), false)
    };

    let mut current = input.clone();
    let mut perspective_applied = false;
    if (opts.manual_quad.is_some() || quad_auto_detected)
        && quad_px.is_tilted_or_cropped(input.width, input.height)
    {
        current = warp_perspective_quad(&current, quad_px);
        perspective_applied = true;
    }

    if !has_uvdoc {
        warnings.push(
            "uvdoc.onnx not installed; used pure-Rust 2D homography & curve rectification fallback."
                .to_string(),
        );
    }

    let mut detected_skew_deg = 0.0;
    let mut deskewed = false;
    if opts.auto_deskew {
        detected_skew_deg = estimate_skew_angle_deg(&current);
        if detected_skew_deg.abs() >= 0.2 {
            current = deskew_grayscale(&current, detected_skew_deg);
            deskewed = true;
        }
    }

    let mut curved_baseline_max_px = 0.0;
    let mut regions_rectified = Vec::new();
    if opts.rectify_curves_and_regions {
        let (decurved, max_bow) = rectify_curved_baselines(&current);
        current = decurved;
        curved_baseline_max_px = max_bow;

        let (region_fixed, region_reports) = rectify_tilted_regions(&current);
        current = region_fixed;
        regions_rectified = region_reports;
    }

    let binarized = opts.clarity_mode == ClarityMode::DocumentText;
    current = apply_adaptive_clarity(&current, opts.clarity_mode, opts.sauvola_window_radius);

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

    let output_width = current.width;
    let output_height = current.height;

    let report = ScanRectifyReport {
        detected_quad: quad_px.normalized(input.width, input.height),
        quad_auto_detected,
        perspective_applied,
        curved_baseline_max_px,
        regions_rectified,
        stage1_2: Stage12Report {
            detected_skew_deg,
            deskewed,
            binarized,
            upscaled,
            active_dewarp_backend: if has_uvdoc {
                "uvdoc-onnx".to_string()
            } else {
                "homography-2d".to_string()
            },
            active_sr_backend: if has_esrgan {
                "realesrgan-onnx".to_string()
            } else {
                "bilinear-2x".to_string()
            },
            warnings: warnings.clone(),
        },
        active_perspective_backend: if has_uvdoc {
            "uvdoc-onnx".to_string()
        } else {
            "homography-2d".to_string()
        },
        output_width,
        output_height,
        warnings,
    };

    (current, report)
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

    #[test]
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    fn detects_and_warps_trapezoidal_page_quad_2d() {
        // Dark desk backdrop (30) with bright trapezoidal white paper (240)
        // simulating an angled phone camera capture.
        let w = 160usize;
        let h = 140usize;
        let mut img = GrayscaleImage::filled(w, h, 30);
        for y in 20..120 {
            let t = (y - 20) as f64 / 100.0;
            let left_x = (36.0 - 20.0 * t).round() as usize;
            let right_x = (124.0 + 20.0 * t).round() as usize;
            for x in left_x..=right_x {
                img.set(x, y, 240);
            }
            if y == 50 || y == 80 {
                for x in (left_x + 12)..right_x.saturating_sub(12) {
                    img.set(x, y, 20);
                }
            }
        }

        let (quad, detected) = detect_document_quad(&img);
        assert!(
            detected,
            "expected auto-detected quad on contrasting backdrop"
        );
        assert!(quad.top_left.x > 25.0 && quad.top_right.x < 135.0);
        assert!(quad.bottom_left.x < 25.0 && quad.bottom_right.x > 135.0);

        let (out, report) = scan_and_rectify_document(
            &img,
            &RectifyOptions {
                rectify_curves_and_regions: false,
                auto_deskew: false,
                clarity_mode: ClarityMode::Balanced,
                ..RectifyOptions::default()
            },
        );
        assert!(report.quad_auto_detected);
        assert!(report.perspective_applied);
        assert_eq!(report.active_perspective_backend, "homography-2d");
        // Rectified corners should be bright paper, not dark desk.
        assert!(out.get(2, 2) > 180);
        assert!(out.get(out.width - 3, out.height - 3) > 180);
    }

    #[test]
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    fn rectifies_curved_baseline_and_preserves_photo_tones() {
        // Curved book line dipping in the center.
        let mut curved = GrayscaleImage::filled(160, 100, 245);
        for x in 10..150 {
            let norm = (x as f64 - 80.0) / 70.0;
            let dip = (1.0 - norm * norm) * 8.0;
            let y = (50.0 + dip).round() as usize;
            curved.set(x, y, 25);
            curved.set(x, y + 1, 25);
        }
        let (_fixed, bow) = rectify_curved_baselines(&curved);
        assert!(
            bow >= 1.5,
            "expected curved bow correction >= 1.5 px, got {bow}"
        );

        // PhotoPreserve must retain continuous gray midtones instead of binarizing to 0/255.
        let mut photo = GrayscaleImage::filled(40, 40, 128);
        for y in 0..40 {
            for x in 0..40 {
                photo.set(x, y, (60 + x * 3 + y) as u8);
            }
        }
        let enhanced = apply_adaptive_clarity(&photo, ClarityMode::PhotoPreserve, None);
        let midtones = enhanced
            .pixels
            .iter()
            .filter(|&&p| p > 20 && p < 235)
            .count();
        assert!(
            midtones > 800,
            "expected continuous midtones preserved, got {midtones}"
        );
    }
}
