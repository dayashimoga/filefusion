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

    #[test]
    fn test_wasm_bridge_inspect_iso_base_media_containers() {
        let bridge = WasmBridge::new();
        let cases: &[(&[u8], &str, &str, &str, &str)] = &[
            (
                b"\x00\x00\x00\x20ftypisom\x00\x00\x02\x00isomiso2",
                "sample-5s.mp4",
                "Mp4",
                "video/mp4",
                "VideoStudio",
            ),
            (
                b"\x00\x00\x00\x18ftypmp42\x00\x00\x00\x00mp42isom",
                "video.mp4",
                "Mp4",
                "video/mp4",
                "VideoStudio",
            ),
            (
                b"\x00\x00\x00\x14ftypqt  \x20\x05\x03\x00qt  ",
                "clip.mov",
                "Mov",
                "video/quicktime",
                "VideoStudio",
            ),
            (
                b"\x00\x00\x00\x18ftypheic\x00\x00\x00\x00heicmif1",
                "photo.heic",
                "Heic",
                "image/heic",
                "Compress",
            ),
            (
                b"\x00\x00\x00\x18ftypM4A \x00\x00\x00\x00M4A mp42",
                "audio.m4a",
                "M4a",
                "audio/mp4",
                "AudioStudio",
            ),
        ];

        for (bytes, file_name, expected_fmt, expected_mime, expected_action) in cases {
            let report = bridge.inspect(bytes, file_name).expect("inspect failed");
            assert_eq!(report.format, *expected_fmt, "file={file_name}");
            assert_eq!(report.mime_type, *expected_mime, "file={file_name}");
            assert!(!report.is_spoofed, "file={file_name}");
            assert!(
                report
                    .suggested_actions
                    .contains(&(*expected_action).to_string()),
                "file={file_name}, actions={:?}",
                report.suggested_actions
            );
        }
    }

    #[test]
    fn test_wasm_bridge_extract_pdf_preview_and_rejects_binary_stream() {
        let bridge = WasmBridge::new();
        let sample = b"%PDF-1.5\n1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj\n\
            2 0 obj << /Type /Pages /Count 2 >> endobj\n\
            3 0 obj << /Length 28 >>\nstream\nBT (Hello WASM PDF!) Tj ET\nendstream\nendobj\n\
            4 0 obj << /Filter /FlateDecode /Type /ObjStm >>\nstream\n(%vat\x01\x02) Tj\nendstream\nendobj\n%%EOF";
        let preview = bridge.extract_pdf_preview(sample).expect("preview failed");
        assert_eq!(preview.pdf_version, "1.5");
        assert_eq!(preview.total_pages, 2);
        assert_eq!(preview.pages.len(), 1);
        assert_eq!(preview.pages[0].text, "Hello WASM PDF!");
    }

    #[test]
    fn test_wasm_bridge_ssim_and_archive_pack_roundtrip() {
        let bridge = WasmBridge::new();
        let img = vec![120u8; 64];
        let ssim_same = bridge.compute_ssim_luma(&img, &img).expect("ssim failed");
        assert!((ssim_same - 1.0).abs() < 1e-6);

        let entries = vec![
            ("docs/readme.txt".to_string(), b"hello world".to_vec()),
            ("data.json".to_string(), br#"{"ok":true}"#.to_vec()),
        ];
        let (zip_bytes, zip_outcome) = bridge
            .pack_archive(&entries, WasmArchiveFormat::Zip)
            .expect("zip pack failed");
        assert_eq!(zip_outcome.entry_count, 2);
        let inspected = bridge
            .inspect_archive(&zip_bytes)
            .expect("zip inspect failed");
        assert_eq!(inspected.entries.len(), 2);

        let (tar_bytes, tar_outcome) = bridge
            .pack_archive(&entries, WasmArchiveFormat::Tar)
            .expect("tar pack failed");
        assert_eq!(tar_outcome.format, "tar");
        assert_eq!(tar_bytes.len() % 512, 0);

        let traversal = vec![("../evil.txt".to_string(), b"bad".to_vec())];
        assert!(
            bridge
                .pack_archive(&traversal, WasmArchiveFormat::Zip)
                .is_err()
        );
    }

    #[test]
    #[allow(
        clippy::cast_precision_loss,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )]
    fn test_wasm_bridge_scan_and_rectify_document() {
        let bridge = WasmBridge::new();
        let w = 120usize;
        let h = 100usize;
        let mut luma = vec![28u8; w * h];
        for y in 15..85 {
            let t = (y - 15) as f64 / 70.0;
            let lx = (26.0 - 14.0 * t).round() as usize;
            let rx = (94.0 + 14.0 * t).round() as usize;
            for x in lx..=rx {
                luma[y * w + x] = 240;
            }
        }
        let (out, report) = bridge
            .scan_and_rectify_document(
                &luma,
                w,
                h,
                &WasmScanRectifyOptions {
                    clarity_mode: "balanced".to_string(),
                    ..Default::default()
                },
            )
            .expect("scan_and_rectify_document failed");
        assert!(report.quad_auto_detected);
        assert!(report.perspective_applied);
        assert_eq!(out.len(), report.output_width * report.output_height);
        assert!(
            bridge
                .scan_and_rectify_document(&luma[..10], w, h, &WasmScanRectifyOptions::default())
                .is_err()
        );
    }
}
