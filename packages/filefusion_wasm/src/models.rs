//! Typed models and DTOs for `FileFusion` WebAssembly bridge.

use serde::{Deserialize, Serialize};

/// Report returned from file inspection in WASM.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WasmInspectionReport {
    /// Original file name.
    pub file_name: String,
    /// Size in bytes.
    pub size_bytes: u64,
    /// Format identifier.
    pub format: String,
    /// Canonical MIME type.
    pub mime_type: String,
    /// Whether extension doesn't match content magic bytes.
    pub is_spoofed: bool,
    /// Shannon entropy in bits per byte (0.0 to 8.0).
    pub entropy: f64,
    /// BLAKE3 hex hash.
    pub blake3_hash: String,
    /// Recommended studios / actions for this file.
    pub suggested_actions: Vec<String>,
}

/// Options for WASM compression / optimization.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct WasmCompressionOptions {
    /// Target quality level (1..=100).
    pub quality: Option<u8>,
    /// Optimization profile name (`lossless_fast`, `balanced`, `max_compression`).
    pub profile: Option<String>,
    /// Whether to strip metadata comments/whitespace.
    pub strip_metadata: bool,
    /// Optional max dimension (width or height) in pixels.
    pub max_dimension: Option<u32>,
    /// Optional target format override.
    pub target_format: Option<String>,
}

/// Outcome of WASM compression.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WasmCompressionOutcome {
    /// Input size in bytes.
    pub bytes_in: usize,
    /// Output size in bytes.
    pub bytes_out: usize,
    /// Compression ratio (`bytes_out / bytes_in`).
    pub compression_ratio: f64,
    /// Format of the output.
    pub format: String,
    /// True if output was retained as original due to No-Op Guard.
    pub is_noop: bool,
    /// Processing duration in milliseconds.
    pub duration_ms: u64,
}

/// Options for WASM text and tabular conversion.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct WasmConversionOptions {
    /// JSON/YAML indentation spaces.
    pub indent: Option<usize>,
    /// Whether to minify (strip whitespace).
    pub minify: Option<bool>,
    /// CSV delimiter character.
    pub delimiter: Option<char>,
}

/// Outcome of WASM conversion.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WasmConversionOutcome {
    /// Input size in bytes.
    pub bytes_in: usize,
    /// Output size in bytes.
    pub bytes_out: usize,
    /// Source format name.
    pub source_format: String,
    /// Target format name.
    pub target_format: String,
    /// Processing duration in milliseconds.
    pub duration_ms: u64,
}

/// Supported archive formats in WASM.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum WasmArchiveFormat {
    /// ZIP archive container.
    Zip,
    /// POSIX TAR archive container.
    Tar,
}

/// Single file entry in an archive.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct WasmArchiveEntry {
    /// File path/name inside the archive.
    pub name: String,
    /// Uncompressed size in bytes.
    pub size_bytes: usize,
}

/// Archive inspection report.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WasmArchiveInspectReport {
    /// Container format name.
    pub format: String,
    /// Entries discovered.
    pub entries: Vec<WasmArchiveEntry>,
    /// Total uncompressed bytes across all entries.
    pub total_uncompressed_bytes: u64,
}

/// Diff report between two files in WASM.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WasmDiffReport {
    /// Left file name.
    pub left_name: String,
    /// Right file name.
    pub right_name: String,
    /// True if left and right byte contents are identical.
    pub is_identical: bool,
    /// Size delta (`right_size - left_size`).
    pub size_delta: i64,
    /// Similarity score between 0.0 and 1.0.
    pub similarity_ratio: f64,
    /// Human-readable diff summary.
    pub summary: String,
}

/// Doctor / health report for the WASM runtime.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct WasmDoctorReport {
    /// Available built-in Tier 1 codecs.
    pub tier1_codecs: Vec<String>,
    /// Web tab heap limit in MB (2048 MB).
    pub memory_budget_mb: usize,
    /// Target triple.
    pub wasm_target: String,
    /// Health status string.
    pub status: String,
}
