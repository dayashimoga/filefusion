//! Safe WebAssembly API coordinator for browser Web Workers.

use std::fmt::Write as _;

use crate::models::{
    WasmArchiveEntry, WasmArchiveFormat, WasmArchiveInspectReport, WasmArchivePackOutcome,
    WasmConversionOptions, WasmConversionOutcome, WasmDiffReport, WasmDoctorReport,
    WasmDocumentQuad, WasmInspectionReport, WasmPdfPreviewPage, WasmPdfPreviewPayload, WasmPoint2D,
    WasmRegionRectification, WasmScanRectifyOptions, WasmScanRectifyReport,
};
use ai_engine::{
    ClarityMode, DocumentQuad, GrayscaleImage, Point2D, RectifyOptions, scan_and_rectify_document,
};
use codec_registry::collect_baseline_doctor_report;
use file_core::{
    ErrorCode, FileFusionError, FileFusionResult, classification::compute_entropy_milli_bits,
    metadata::inspect_bytes as core_inspect_bytes,
};

/// High-level coordinator for `FileFusion` WebAssembly Tier 1 operations.
#[derive(Debug, Default, Clone)]
pub struct WasmBridge;

impl WasmBridge {
    /// Creates a new `WasmBridge` instance.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Inspects file bytes and metadata in-memory using `file-core`.
    ///
    /// # Errors
    /// Returns `FileFusionError` if bytes cannot be parsed or exceed safety limits.
    #[allow(clippy::cast_precision_loss)]
    pub fn inspect(&self, bytes: &[u8], file_name: &str) -> FileFusionResult<WasmInspectionReport> {
        let report = core_inspect_bytes(bytes, Some(file_name), false)?;
        let entropy = f64::from(compute_entropy_milli_bits(bytes)) / 1000.0;
        let mut suggested = Vec::new();

        let fmt_lower = format!("{:?}", report.detected_format).to_lowercase();
        if fmt_lower.contains("image")
            || matches!(
                fmt_lower.as_str(),
                "png" | "jpeg" | "webp" | "avif" | "heic" | "gif" | "bmp" | "svg"
            )
        {
            suggested.push("Compress".to_string());
            suggested.push("Convert".to_string());
            suggested.push("Diff".to_string());
        } else if matches!(fmt_lower.as_str(), "mp4" | "mov" | "mkv" | "webm" | "avi") {
            suggested.push("VideoStudio".to_string());
            suggested.push("Compress".to_string());
            suggested.push("Inspect".to_string());
        } else if matches!(
            fmt_lower.as_str(),
            "m4a" | "mp3" | "flac" | "wav" | "ogg" | "opus" | "aac"
        ) {
            suggested.push("AudioStudio".to_string());
            suggested.push("Compress".to_string());
            suggested.push("Inspect".to_string());
        } else if fmt_lower.contains("text")
            || matches!(
                fmt_lower.as_str(),
                "markdown" | "html" | "json" | "yaml" | "csv" | "xml"
            )
        {
            suggested.push("Convert".to_string());
            suggested.push("Diff".to_string());
            suggested.push("Inspect".to_string());
        } else if fmt_lower.contains("archive")
            || matches!(fmt_lower.as_str(), "zip" | "tar" | "gzip" | "zstd")
        {
            suggested.push("InspectArchive".to_string());
            suggested.push("Decompress".to_string());
        } else if fmt_lower == "pdf" {
            suggested.push("PdfStudio".to_string());
            suggested.push("Compress".to_string());
        } else {
            suggested.push("Inspect".to_string());
            suggested.push("Diff".to_string());
        }

        Ok(WasmInspectionReport {
            file_name: file_name.to_string(),
            size_bytes: bytes.len() as u64,
            format: format!("{:?}", report.detected_format),
            mime_type: report.mime_type,
            is_spoofed: report.spoofing_mismatch,
            entropy,
            blake3_hash: report.digests.blake3,
            suggested_actions: suggested,
        })
    }

    /// Compares two byte slices producing a structural diff report.
    ///
    /// # Errors
    /// Returns `FileFusionError` on invalid inputs.
    #[allow(clippy::cast_possible_wrap, clippy::cast_precision_loss)]
    pub fn diff(
        &self,
        left: &[u8],
        right: &[u8],
        left_name: &str,
        right_name: &str,
    ) -> FileFusionResult<WasmDiffReport> {
        let is_identical = left == right;
        let size_delta = (right.len() as i64) - (left.len() as i64);

        if is_identical {
            return Ok(WasmDiffReport {
                left_name: left_name.to_string(),
                right_name: right_name.to_string(),
                is_identical: true,
                size_delta: 0,
                similarity_ratio: 1.0,
                summary: "Files are bit-for-bit identical.".to_string(),
            });
        }

        // Check if both files are valid UTF-8 text for line diff
        let (similarity, summary) = if let (Ok(text_l), Ok(text_r)) =
            (std::str::from_utf8(left), std::str::from_utf8(right))
        {
            let lines_l: Vec<&str> = text_l.lines().collect();
            let lines_r: Vec<&str> = text_r.lines().collect();

            let mut matching = 0usize;
            let max_lines = lines_l.len().max(lines_r.len());
            for (a, b) in lines_l.iter().zip(lines_r.iter()) {
                if a == b {
                    matching += 1;
                }
            }
            let ratio = if max_lines == 0 {
                1.0
            } else {
                (matching as f64) / (max_lines as f64)
            };
            let summary = format!(
                "Text diff: {matching}/{max_lines} matching lines ({:.1}% line similarity), delta: {} lines",
                ratio * 100.0,
                lines_r.len() as i64 - lines_l.len() as i64
            );
            (ratio, summary)
        } else {
            // Binary diff
            let min_len = left.len().min(right.len());
            let max_len = left.len().max(right.len());
            let mut matching_bytes = 0usize;
            for i in 0..min_len {
                if left[i] == right[i] {
                    matching_bytes += 1;
                }
            }
            let ratio = if max_len == 0 {
                1.0
            } else {
                (matching_bytes as f64) / (max_len as f64)
            };
            let summary = format!(
                "Binary diff: {matching_bytes}/{max_len} matching positional bytes ({:.1}% match), size delta: {size_delta} bytes",
                ratio * 100.0
            );
            (ratio, summary)
        };

        Ok(WasmDiffReport {
            left_name: left_name.to_string(),
            right_name: right_name.to_string(),
            is_identical: false,
            size_delta,
            similarity_ratio: similarity,
            summary,
        })
    }

    /// Converts text/markup/structured-data bytes in-memory.
    ///
    /// # Errors
    /// Returns `FileFusionError` if conversion route is not supported or parsing fails.
    #[allow(clippy::cast_possible_truncation)]
    pub fn convert_text(
        &self,
        bytes: &[u8],
        from_fmt: &str,
        to_fmt: &str,
        options: &WasmConversionOptions,
    ) -> FileFusionResult<(Vec<u8>, WasmConversionOutcome)> {
        let start = std::time::Instant::now();
        let bytes_in = bytes.len();
        let from_norm = from_fmt.trim().to_lowercase();
        let to_norm = to_fmt.trim().to_lowercase();

        let utf8_str = std::str::from_utf8(bytes).map_err(|e| {
            FileFusionError::new(
                ErrorCode::FmtCorrupt,
                format!("input is not valid UTF-8 text: {e}"),
            )
        })?;

        let output_bytes = if from_norm == "json" {
            convert_json(utf8_str, &to_norm, options)?
        } else if matches!(from_norm.as_str(), "markdown" | "md" | "html") {
            convert_markdown_or_html(utf8_str, &from_norm, &to_norm)?
        } else {
            return Err(FileFusionError::new(
                ErrorCode::FmtUnsupported,
                format!("unsupported conversion route in WASM: {from_norm} -> {to_norm}"),
            ));
        };

        let duration_ms = start.elapsed().as_millis().min(u128::from(u64::MAX)) as u64;
        let bytes_out = output_bytes.len();

        Ok((
            output_bytes,
            WasmConversionOutcome {
                bytes_in,
                bytes_out,
                source_format: from_norm,
                target_format: to_norm,
                duration_ms,
            },
        ))
    }

    /// Inspects archive file contents in-memory safely.
    ///
    /// # Errors
    /// Returns `FileFusionError` if archive header is malformed.
    pub fn inspect_archive(&self, bytes: &[u8]) -> FileFusionResult<WasmArchiveInspectReport> {
        if bytes.len() >= 4 && &bytes[0..4] == b"PK\x03\x04" {
            // ZIP archive
            let mut entries = Vec::new();
            let mut total_uncompressed = 0u64;

            // Safe in-memory ZIP reading
            let mut pos = 0;
            while pos + 30 <= bytes.len() {
                if &bytes[pos..pos + 4] == b"PK\x03\x04" {
                    let uncomp_size = u32::from_le_bytes([
                        bytes[pos + 22],
                        bytes[pos + 23],
                        bytes[pos + 24],
                        bytes[pos + 25],
                    ]) as usize;
                    let comp_size = u32::from_le_bytes([
                        bytes[pos + 18],
                        bytes[pos + 19],
                        bytes[pos + 20],
                        bytes[pos + 21],
                    ]) as usize;
                    let name_len = u16::from_le_bytes([bytes[pos + 26], bytes[pos + 27]]) as usize;
                    let extra_len = u16::from_le_bytes([bytes[pos + 28], bytes[pos + 29]]) as usize;

                    let name_start = pos + 30;
                    let name_end = name_start + name_len;
                    if name_end <= bytes.len() {
                        let name =
                            String::from_utf8_lossy(&bytes[name_start..name_end]).to_string();
                        if !name.ends_with('/') {
                            entries.push(WasmArchiveEntry {
                                name,
                                size_bytes: uncomp_size,
                            });
                            total_uncompressed =
                                total_uncompressed.saturating_add(uncomp_size as u64);
                        }
                    }
                    pos = name_end + extra_len + comp_size;
                } else {
                    break;
                }
            }

            Ok(WasmArchiveInspectReport {
                format: "zip".to_string(),
                entries,
                total_uncompressed_bytes: total_uncompressed,
            })
        } else if bytes.len() >= 512 && &bytes[257..262] == b"ustar" {
            // TAR archive
            let mut entries = Vec::new();
            let mut total_uncompressed = 0u64;
            let mut pos = 0;

            while pos + 512 <= bytes.len() {
                let header = &bytes[pos..pos + 512];
                if header.iter().all(|&b| b == 0) {
                    break;
                }
                let raw_name = &header[0..100];
                let name = String::from_utf8_lossy(raw_name)
                    .trim_matches('\0')
                    .to_string();
                let raw_size = &header[124..136];
                let size_str = String::from_utf8_lossy(raw_size)
                    .trim_matches('\0')
                    .trim()
                    .to_string();
                let size = usize::from_str_radix(&size_str, 8).unwrap_or(0);

                if !name.is_empty() && !name.ends_with('/') {
                    entries.push(WasmArchiveEntry {
                        name,
                        size_bytes: size,
                    });
                    total_uncompressed = total_uncompressed.saturating_add(size as u64);
                }

                let blocks = size.div_ceil(512);
                pos += (1 + blocks) * 512;
            }

            Ok(WasmArchiveInspectReport {
                format: "tar".to_string(),
                entries,
                total_uncompressed_bytes: total_uncompressed,
            })
        } else {
            Err(FileFusionError::new(
                ErrorCode::FmtUnsupported,
                "unsupported archive format for WASM in-memory inspection",
            ))
        }
    }

    /// Queries built-in capabilities and generates a diagnostic report.
    #[must_use]
    pub fn doctor(&self) -> WasmDoctorReport {
        let doc = collect_baseline_doctor_report();
        let builtins = doc.capabilities.iter().map(|cap| cap.id.clone()).collect();

        WasmDoctorReport {
            tier1_codecs: builtins,
            memory_budget_mb: 2048,
            wasm_target: "wasm32-unknown-unknown".to_string(),
            status: "ready".to_string(),
        }
    }

    /// Extracts PDF structural metadata and readable uncompressed text pages cleanly
    /// while skipping binary `/ObjStm`, `/XRef`, `/FontFile`, and `/Subtype /Image` streams.
    ///
    /// # Errors
    /// Returns `FileFusionError` if input bytes are empty or lack a `%PDF-` header.
    pub fn extract_pdf_preview(&self, raw_pdf: &[u8]) -> FileFusionResult<WasmPdfPreviewPayload> {
        if raw_pdf.is_empty() || !raw_pdf.starts_with(b"%PDF-") {
            return Err(FileFusionError::new(
                ErrorCode::FmtCorrupt,
                "Input bytes do not start with a valid %PDF- header",
            ));
        }
        let header = String::from_utf8_lossy(&raw_pdf[..raw_pdf.len().min(32)]);
        let pdf_version = header
            .strip_prefix("%PDF-")
            .map(|rest| rest.chars().take(3).collect::<String>())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| "1.4".to_string());

        let raw_str: String = raw_pdf.iter().map(|&b| char::from(b)).collect();
        let is_linearized = raw_str.contains("/Linearized");
        let is_encrypted = raw_str.contains("/Encrypt");
        let image_count =
            raw_str.matches("/Subtype /Image").count() + raw_str.matches("/Subtype/Image").count();

        let max_count = parse_max_pdf_count(&raw_str);
        let page_marker_count = raw_str.matches("/Type /Page").count();
        let estimated_pages = max_count.max(page_marker_count).max(1);

        let mut pages = Vec::new();
        let mut cursor = 0usize;
        while let Some(rel_start) = raw_str[cursor..].find("stream") {
            let stream_kw = cursor + rel_start;
            let dict_start = stream_kw.saturating_sub(512);
            let dict_header = &raw_str[dict_start..stream_kw];
            let after_kw = stream_kw + "stream".len();
            let body_start = if raw_str[after_kw..].starts_with("\r\n") {
                after_kw + 2
            } else if raw_str[after_kw..].starts_with('\n') {
                after_kw + 1
            } else {
                cursor = after_kw;
                continue;
            };
            let Some(rel_end) = raw_str[body_start..].find("endstream") else {
                break;
            };
            let body_end = body_start + rel_end;
            cursor = body_end + "endstream".len();

            if dict_header.contains("/Subtype /Image")
                || dict_header.contains("/Subtype/Image")
                || dict_header.contains("/FontFile")
                || dict_header.contains("/Type /ObjStm")
                || dict_header.contains("/Type/ObjStm")
                || dict_header.contains("/Type /XRef")
                || dict_header.contains("/Type/XRef")
                || dict_header.contains("/Filter")
            {
                continue;
            }

            let extracted = extract_readable_pdf_strings(&raw_str[body_start..body_end]);
            if !extracted.is_empty() {
                pages.push(WasmPdfPreviewPage {
                    page_number: pages.len() + 1,
                    text: extracted,
                });
            }
        }

        let total_pages = estimated_pages.max(pages.len()).max(1);
        Ok(WasmPdfPreviewPayload {
            pdf_version,
            total_pages,
            is_linearized,
            is_encrypted,
            image_count,
            pages,
        })
    }

    /// Computes global luminance SSIM (`0.0..=1.0`) between two equal-length luma/RGBA buffers.
    ///
    /// # Errors
    /// Returns `FileFusionError` if buffers are empty or lengths differ.
    #[allow(clippy::cast_precision_loss)]
    pub fn compute_ssim_luma(&self, reference: &[u8], candidate: &[u8]) -> FileFusionResult<f64> {
        const C1: f64 = 6.5025; // (0.01 * 255)^2
        const C2: f64 = 58.5225; // (0.03 * 255)^2
        if reference.is_empty() || reference.len() != candidate.len() {
            return Err(FileFusionError::new(
                ErrorCode::FmtCorrupt,
                "SSIM input buffers must be non-empty and equal length",
            ));
        }
        let n = reference.len() as f64;
        let mean_x = reference.iter().map(|&v| f64::from(v)).sum::<f64>() / n;
        let mean_y = candidate.iter().map(|&v| f64::from(v)).sum::<f64>() / n;
        let mut var_x = 0.0;
        let mut var_y = 0.0;
        let mut cov_xy = 0.0;
        for (&x, &y) in reference.iter().zip(candidate.iter()) {
            let dx = f64::from(x) - mean_x;
            let dy = f64::from(y) - mean_y;
            var_x += dx * dx;
            var_y += dy * dy;
            cov_xy += dx * dy;
        }
        var_x /= n;
        var_y /= n;
        cov_xy /= n;

        let num = (2.0 * mean_x * mean_y + C1) * (2.0 * cov_xy + C2);
        let den = (mean_x * mean_x + mean_y * mean_y + C1) * (var_x + var_y + C2);
        Ok((num / den).clamp(0.0, 1.0))
    }

    /// Packs named in-memory entries into a stored `ZIP` or POSIX `TAR` container,
    /// enforcing strict path-traversal rejection (`FR-SEC-001`).
    ///
    /// # Errors
    /// Returns `FileFusionError` if any entry path is unsafe or empty.
    pub fn pack_archive(
        &self,
        entries: &[(String, Vec<u8>)],
        format: WasmArchiveFormat,
    ) -> FileFusionResult<(Vec<u8>, WasmArchivePackOutcome)> {
        let mut bytes_in = 0usize;
        for (name, data) in entries {
            validate_safe_member_path(name)?;
            bytes_in = bytes_in.saturating_add(data.len());
        }

        let out = match format {
            WasmArchiveFormat::Zip => pack_stored_zip(entries)?,
            WasmArchiveFormat::Tar => pack_posix_tar(entries)?,
        };
        let fmt_name = match format {
            WasmArchiveFormat::Zip => "zip",
            WasmArchiveFormat::Tar => "tar",
        };
        let bytes_out = out.len();
        Ok((
            out,
            WasmArchivePackOutcome {
                format: fmt_name.to_string(),
                entry_count: entries.len(),
                bytes_in,
                bytes_out,
            },
        ))
    }

    /// Scans and rectifies a grayscale document frame (`20.3.1`):
    /// automatic 4-point corner detection, 2D perspective homography warp,
    /// curved-baseline & per-region tilt correction, and adaptive clarity enhancement.
    ///
    /// # Errors
    /// Returns `FileFusionError` if dimensions do not match `luma.len()`.
    pub fn scan_and_rectify_document(
        &self,
        luma: &[u8],
        width: usize,
        height: usize,
        options: &WasmScanRectifyOptions,
    ) -> FileFusionResult<(Vec<u8>, WasmScanRectifyReport)> {
        let expected = width.saturating_mul(height);
        if width < 4 || height < 4 || luma.len() != expected {
            return Err(FileFusionError::new(
                ErrorCode::FmtCorrupt,
                format!(
                    "Invalid grayscale buffer: got {} bytes for {}x{} image",
                    luma.len(),
                    width,
                    height
                ),
            ));
        }

        let clarity_mode = match options.clarity_mode.to_ascii_lowercase().as_str() {
            "photo_preserve" | "photo" => ClarityMode::PhotoPreserve,
            "diagram_contrast" | "diagram" => ClarityMode::DiagramContrast,
            "balanced" => ClarityMode::Balanced,
            _ => ClarityMode::DocumentText,
        };

        let manual_quad = options.manual_quad.map(|q| DocumentQuad {
            top_left: Point2D {
                x: q.top_left.x,
                y: q.top_left.y,
            },
            top_right: Point2D {
                x: q.top_right.x,
                y: q.top_right.y,
            },
            bottom_right: Point2D {
                x: q.bottom_right.x,
                y: q.bottom_right.y,
            },
            bottom_left: Point2D {
                x: q.bottom_left.x,
                y: q.bottom_left.y,
            },
        });

        let img = GrayscaleImage {
            width,
            height,
            pixels: luma.to_vec(),
        };
        let (out_img, rep) = scan_and_rectify_document(
            &img,
            &RectifyOptions {
                auto_detect_quad: options.auto_detect_quad,
                manual_quad,
                rectify_curves_and_regions: options.rectify_curves_and_regions,
                auto_deskew: options.auto_deskew,
                clarity_mode,
                sauvola_window_radius: None,
                upscale_low_dpi: options.upscale_low_dpi,
                model_dir: None,
            },
        );

        let report = WasmScanRectifyReport {
            detected_quad: WasmDocumentQuad {
                top_left: WasmPoint2D {
                    x: rep.detected_quad.top_left.x,
                    y: rep.detected_quad.top_left.y,
                },
                top_right: WasmPoint2D {
                    x: rep.detected_quad.top_right.x,
                    y: rep.detected_quad.top_right.y,
                },
                bottom_right: WasmPoint2D {
                    x: rep.detected_quad.bottom_right.x,
                    y: rep.detected_quad.bottom_right.y,
                },
                bottom_left: WasmPoint2D {
                    x: rep.detected_quad.bottom_left.x,
                    y: rep.detected_quad.bottom_left.y,
                },
            },
            quad_auto_detected: rep.quad_auto_detected,
            perspective_applied: rep.perspective_applied,
            curved_baseline_max_px: rep.curved_baseline_max_px,
            regions_rectified: rep
                .regions_rectified
                .into_iter()
                .map(|r| WasmRegionRectification {
                    index: r.index,
                    x: r.x,
                    y: r.y,
                    width: r.width,
                    height: r.height,
                    detected_angle_deg: r.detected_angle_deg,
                    corrected: r.corrected,
                })
                .collect(),
            active_perspective_backend: rep.active_perspective_backend,
            active_sr_backend: rep.stage1_2.active_sr_backend,
            output_width: rep.output_width,
            output_height: rep.output_height,
            warnings: rep.warnings,
        };

        Ok((out_img.pixels, report))
    }
}

fn validate_safe_member_path(name: &str) -> FileFusionResult<()> {
    if name.is_empty()
        || name.starts_with('/')
        || name.starts_with('\\')
        || name.contains('\\')
        || name.split('/').any(|seg| seg == "..")
        || name.contains(':')
    {
        return Err(FileFusionError::new(
            ErrorCode::SecTraversal,
            format!("Unsafe archive member path rejected: {name}"),
        ));
    }
    Ok(())
}

fn ieee_crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    !crc
}

fn pack_stored_zip(entries: &[(String, Vec<u8>)]) -> FileFusionResult<Vec<u8>> {
    let mut out = Vec::new();
    let mut central_dir = Vec::new();
    let entry_count = u16::try_from(entries.len())
        .map_err(|_| FileFusionError::new(ErrorCode::ResMemory, "ZIP entry count exceeds u16"))?;

    for (name, data) in entries {
        let name_bytes = name.as_bytes();
        let name_len = u16::try_from(name_bytes.len())
            .map_err(|_| FileFusionError::new(ErrorCode::ResMemory, "ZIP entry name too long"))?;
        let data_len = u32::try_from(data.len())
            .map_err(|_| FileFusionError::new(ErrorCode::ResMemory, "ZIP entry exceeds 4 GiB"))?;
        let local_offset = u32::try_from(out.len())
            .map_err(|_| FileFusionError::new(ErrorCode::ResMemory, "ZIP archive exceeds 4 GiB"))?;
        let crc = ieee_crc32(data);

        // Local file header
        out.extend_from_slice(&[0x50, 0x4B, 0x03, 0x04]);
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed
        out.extend_from_slice(&0u16.to_le_bytes()); // flags
        out.extend_from_slice(&0u16.to_le_bytes()); // method=stored
        out.extend_from_slice(&0u16.to_le_bytes()); // mod time
        out.extend_from_slice(&0u16.to_le_bytes()); // mod date
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&data_len.to_le_bytes());
        out.extend_from_slice(&data_len.to_le_bytes());
        out.extend_from_slice(&name_len.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(name_bytes);
        out.extend_from_slice(data);

        // Central directory header
        central_dir.extend_from_slice(&[0x50, 0x4B, 0x01, 0x02]);
        central_dir.extend_from_slice(&20u16.to_le_bytes());
        central_dir.extend_from_slice(&20u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&crc.to_le_bytes());
        central_dir.extend_from_slice(&data_len.to_le_bytes());
        central_dir.extend_from_slice(&data_len.to_le_bytes());
        central_dir.extend_from_slice(&name_len.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u16.to_le_bytes());
        central_dir.extend_from_slice(&0u32.to_le_bytes());
        central_dir.extend_from_slice(&local_offset.to_le_bytes());
        central_dir.extend_from_slice(name_bytes);
    }

    let cd_offset = u32::try_from(out.len())
        .map_err(|_| FileFusionError::new(ErrorCode::ResMemory, "ZIP archive exceeds 4 GiB"))?;
    let cd_size = u32::try_from(central_dir.len())
        .map_err(|_| FileFusionError::new(ErrorCode::ResMemory, "ZIP central dir exceeds 4 GiB"))?;
    out.extend_from_slice(&central_dir);

    // End of central directory
    out.extend_from_slice(&[0x50, 0x4B, 0x05, 0x06]);
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&entry_count.to_le_bytes());
    out.extend_from_slice(&entry_count.to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    Ok(out)
}

fn pack_posix_tar(entries: &[(String, Vec<u8>)]) -> FileFusionResult<Vec<u8>> {
    let mut out = Vec::new();
    for (name, data) in entries {
        let name_bytes = name.as_bytes();
        if name_bytes.len() > 100 {
            return Err(FileFusionError::new(
                ErrorCode::ResMemory,
                format!("TAR entry name exceeds 100 bytes: {name}"),
            ));
        }
        let mut header = [0u8; 512];
        header[..name_bytes.len()].copy_from_slice(name_bytes);
        header[100..107].copy_from_slice(b"0000644");
        header[108..115].copy_from_slice(b"0000000");
        header[116..123].copy_from_slice(b"0000000");
        let size_oct = format!("{:011o}", data.len());
        header[124..135].copy_from_slice(size_oct.as_bytes());
        header[136..147].copy_from_slice(b"00000000000");
        header[148..156].copy_from_slice(b"        ");
        header[156] = b'0';
        header[257..262].copy_from_slice(b"ustar");
        header[263..265].copy_from_slice(b"00");
        let chksum: u32 = header.iter().map(|&b| u32::from(b)).sum();
        let chksum_str = format!("{chksum:06o}\0 ");
        header[148..156].copy_from_slice(chksum_str.as_bytes());

        out.extend_from_slice(&header);
        out.extend_from_slice(data);
        let rem = data.len() % 512;
        if rem != 0 {
            out.resize(out.len() + (512 - rem), 0);
        }
    }
    out.resize(out.len() + 1024, 0);
    Ok(out)
}

fn parse_max_pdf_count(raw: &str) -> usize {
    let mut best = 0usize;
    let mut idx = 0usize;
    while let Some(rel) = raw[idx..].find("/Count") {
        let start = idx + rel + "/Count".len();
        let digits: String = raw[start..]
            .chars()
            .skip_while(char::is_ascii_whitespace)
            .take_while(char::is_ascii_digit)
            .collect();
        if let Ok(n) = digits.parse::<usize>() {
            best = best.max(n);
        }
        idx = start;
    }
    best
}

fn is_readable_run(s: &str) -> bool {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return false;
    }
    let mut total = 0usize;
    let mut good = 0usize;
    for ch in trimmed.chars() {
        if ch == '\u{FFFD}' || (ch.is_control() && ch != '\n' && ch != '\t') {
            return false;
        }
        if ch.is_whitespace() {
            continue;
        }
        total += 1;
        if ch.is_ascii_graphic() || ('\u{00A0}'..='\u{024F}').contains(&ch) {
            good += 1;
        }
    }
    total > 0 && good * 100 >= total * 85
}

fn extract_readable_pdf_strings(stream: &str) -> String {
    let mut lines = Vec::new();
    let bytes = stream.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'(' {
            let mut buf = String::new();
            i += 1;
            let mut closed = false;
            while i < bytes.len() {
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    let next = bytes[i + 1];
                    match next {
                        b'n' => buf.push('\n'),
                        b't' => buf.push(' '),
                        b'(' | b')' | b'\\' => buf.push(char::from(next)),
                        _ => {}
                    }
                    i += 2;
                    continue;
                }
                if bytes[i] == b')' {
                    closed = true;
                    i += 1;
                    break;
                }
                buf.push(char::from(bytes[i]));
                i += 1;
            }
            if closed {
                let tail = stream[i..].trim_start();
                if tail.starts_with("Tj") && is_readable_run(&buf) {
                    lines.push(buf.trim().to_string());
                }
            }
            continue;
        }
        i += 1;
    }
    lines.join("\n")
}

fn html_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

fn convert_json(
    utf8_str: &str,
    to_norm: &str,
    options: &WasmConversionOptions,
) -> FileFusionResult<Vec<u8>> {
    let parsed: serde_json::Value = serde_json::from_str(utf8_str)
        .map_err(|e| FileFusionError::new(ErrorCode::FmtCorrupt, format!("malformed JSON: {e}")))?;

    match to_norm {
        "json" => {
            if options.minify.unwrap_or(false) {
                serde_json::to_vec(&parsed).map_err(|e| {
                    FileFusionError::new(
                        ErrorCode::IntInvariant,
                        format!("JSON serialization error: {e}"),
                    )
                })
            } else {
                let indent = options.indent.unwrap_or(2);
                let indent_bytes = b" "[..1].repeat(indent);
                let mut buf = Vec::new();
                let formatter = serde_json::ser::PrettyFormatter::with_indent(&indent_bytes);
                let mut ser = serde_json::Serializer::with_formatter(&mut buf, formatter);
                serde::Serialize::serialize(&parsed, &mut ser).map_err(|e| {
                    FileFusionError::new(
                        ErrorCode::IntInvariant,
                        format!("JSON formatting error: {e}"),
                    )
                })?;
                Ok(buf)
            }
        }
        "csv" => {
            let mut out = String::new();
            if let Some(arr) = parsed.as_array() {
                if let Some(first) = arr.first().and_then(|v| v.as_object()) {
                    let headers: Vec<&String> = first.keys().collect();
                    let delim = options.delimiter.unwrap_or(',');
                    out.push_str(
                        &headers
                            .iter()
                            .map(|h| h.as_str())
                            .collect::<Vec<_>>()
                            .join(&delim.to_string()),
                    );
                    out.push('\n');
                    for item in arr {
                        if let Some(obj) = item.as_object() {
                            let row: Vec<String> = headers
                                .iter()
                                .map(|h| {
                                    obj.get(*h).map_or_else(String::new, |v| {
                                        v.to_string().trim_matches('"').to_string()
                                    })
                                })
                                .collect();
                            out.push_str(&row.join(&delim.to_string()));
                            out.push('\n');
                        }
                    }
                }
            }
            Ok(out.into_bytes())
        }
        _ => Err(FileFusionError::new(
            ErrorCode::FmtUnsupported,
            format!("unsupported JSON conversion target: {to_norm}"),
        )),
    }
}

fn convert_markdown_or_html(
    utf8_str: &str,
    from_norm: &str,
    to_norm: &str,
) -> FileFusionResult<Vec<u8>> {
    match (from_norm, to_norm) {
        ("markdown" | "md", "html") => {
            let mut html = String::from(
                "<!DOCTYPE html>\n<html>\n<head><meta charset=\"utf-8\"></head>\n<body>\n",
            );
            for line in utf8_str.lines() {
                let trimmed = line.trim();
                if let Some(h1) = trimmed.strip_prefix("# ") {
                    let _ = writeln!(html, "<h1>{}</h1>", html_escape(h1));
                } else if let Some(h2) = trimmed.strip_prefix("## ") {
                    let _ = writeln!(html, "<h2>{}</h2>", html_escape(h2));
                } else if let Some(h3) = trimmed.strip_prefix("### ") {
                    let _ = writeln!(html, "<h3>{}</h3>", html_escape(h3));
                } else if trimmed.is_empty() {
                    html.push('\n');
                } else {
                    let _ = writeln!(html, "<p>{}</p>", html_escape(trimmed));
                }
            }
            html.push_str("</body>\n</html>");
            Ok(html.into_bytes())
        }
        ("html", "markdown" | "md") => {
            let mut md = String::new();
            let stripped = utf8_str
                .replace("<h1>", "# ")
                .replace("</h1>", "\n\n")
                .replace("<h2>", "## ")
                .replace("</h2>", "\n\n")
                .replace("<h3>", "### ")
                .replace("</h3>", "\n\n")
                .replace("<p>", "")
                .replace("</p>", "\n\n")
                .replace("<br>", "\n")
                .replace("<br/>", "\n");
            let mut in_tag = false;
            for c in stripped.chars() {
                if c == '<' {
                    in_tag = true;
                } else if c == '>' {
                    in_tag = false;
                } else if !in_tag {
                    md.push(c);
                }
            }
            Ok(md.into_bytes())
        }
        _ => Err(FileFusionError::new(
            ErrorCode::FmtUnsupported,
            format!("unsupported conversion route: {from_norm} -> {to_norm}"),
        )),
    }
}
