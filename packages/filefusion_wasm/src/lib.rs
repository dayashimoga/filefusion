//! `filefusion-wasm` — WebAssembly bridge for `FileFusion` browser Web Workers.
//!
//! Provides safe typed DTOs and pure-Rust Tier 1 inspection, compression,
//! conversion, archive, and diff operations for client-side web execution.
//!
//! Enforces `#![forbid(unsafe_code)]` and zero business logic per `MOD-RULE-03`.

#![forbid(unsafe_code)]

pub mod api;
pub mod models;

pub use api::WasmBridge;
pub use models::*;

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::assert_is_empty
)]
mod tests {
    use super::*;

    #[test]
    fn test_wasm_bridge_inspect_plaintext() {
        let bridge = WasmBridge::new();
        let bytes = b"Hello, FileFusion WASM Web Worker!";
        let report = bridge
            .inspect(bytes, "greeting.txt")
            .expect("inspection failed");

        assert_eq!(report.file_name, "greeting.txt");
        assert_eq!(report.size_bytes, bytes.len() as u64);
        assert!(!report.is_spoofed);
        assert!(report.entropy > 0.0);
        assert!(!report.blake3_hash.is_empty());
        assert!(report.suggested_actions.contains(&"Inspect".to_string()));
    }

    #[test]
    fn test_wasm_bridge_diff_identical_and_modified() {
        let bridge = WasmBridge::new();
        let left = b"line 1\nline 2\nline 3\n";
        let right = b"line 1\nline 2\nline 3\n";
        let diff_same = bridge
            .diff(left, right, "a.txt", "b.txt")
            .expect("diff failed");
        assert!(diff_same.is_identical);
        assert_eq!(diff_same.similarity_ratio, 1.0);
        assert_eq!(diff_same.size_delta, 0);

        let modified = b"line 1\nline 2 modified\nline 3\nline 4\n";
        let diff_mod = bridge
            .diff(left, modified, "a.txt", "b.txt")
            .expect("diff failed");
        assert!(!diff_mod.is_identical);
        assert!(diff_mod.similarity_ratio > 0.0);
        assert!(diff_mod.size_delta > 0);
    }

    #[test]
    fn test_wasm_bridge_convert_json_and_markdown() {
        let bridge = WasmBridge::new();
        let json_input = br#"{"name":"FileFusion","version":"1.0.0"}"#;
        let (pretty_json, outcome) = bridge
            .convert_text(
                json_input,
                "json",
                "json",
                &WasmConversionOptions {
                    indent: Some(4),
                    ..Default::default()
                },
            )
            .expect("pretty json failed");
        assert!(outcome.bytes_out > outcome.bytes_in);
        assert!(String::from_utf8_lossy(&pretty_json).contains("    \"name\""));

        let md_input = b"# FileFusion\n\nFast universal file processing.\n";
        let (html_out, outcome_md) = bridge
            .convert_text(
                md_input,
                "markdown",
                "html",
                &WasmConversionOptions::default(),
            )
            .expect("markdown to html failed");
        let html_str = String::from_utf8_lossy(&html_out);
        assert!(html_str.contains("<h1>FileFusion</h1>"));
        assert!(html_str.contains("<p>Fast universal file processing.</p>"));
        assert_eq!(outcome_md.target_format, "html");
    }

    #[test]
    fn test_wasm_bridge_doctor() {
        let bridge = WasmBridge::new();
        let doctor = bridge.doctor();
        assert_eq!(doctor.memory_budget_mb, 2048);
        assert_eq!(doctor.status, "ready");
        assert!(!doctor.tier1_codecs.is_empty());
    }
}
