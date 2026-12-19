//! Safe WebAssembly API coordinator for browser Web Workers.

use std::fmt::Write as _;

use crate::models::{
    WasmArchiveEntry, WasmArchiveInspectReport, WasmConversionOptions, WasmConversionOutcome,
    WasmDiffReport, WasmDoctorReport, WasmInspectionReport,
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
