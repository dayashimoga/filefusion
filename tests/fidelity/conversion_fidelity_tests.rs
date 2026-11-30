//! End-to-end integration and fidelity verification test suite (`NFR-QA-001`, `FR-FID-001`, `FR-FID-002`).
//!
//! Validates structural fidelity preservation, pre-flight unsupported-feature warnings,
//! breaking-loss gate enforcement, perceptual quality bounds, No-Op Guard integrity,
//! and cross-platform schema stability across Rust core, CLI, API, Flutter, and Web.

#![forbid(unsafe_code)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::assert_is_empty,
    clippy::too_many_lines
)]

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use conversion_core::UniversalConversionEngine;
use conversion_core::preflight::analyze_markup_structure;
use file_core::{
    CORE_SCHEMA_VERSION, CollisionPolicy, ConversionEngine, ConversionFidelityReport,
    ConversionRequest, ConversionRoute, DigestSet, ErrorCode, FidelitySeverity,
    FileInspectionReport, FormatId, MetadataSummary, PreflightAssessment, PreflightWarning,
    QualityMetrics,
};
use job_manager::JobManager;
use quality_engine::{
    LOSSLESS_PSNR_CEILING_DB, compute_psnr_db, compute_ssim, diff_pixel_buffers,
    files_are_bit_exact,
};

fn temp_test_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "filefusion_fidelity_test_{label}_{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("Failed to create temporary test directory");
    dir
}

fn dummy_inspection(source: FormatId, size: u64, is_encrypted: bool) -> FileInspectionReport {
    FileInspectionReport {
        schema_version: CORE_SCHEMA_VERSION,
        detected_format: source,
        mime_type: "application/octet-stream".to_string(),
        extension_claimed: Some(format!("{source:?}").to_lowercase()),
        spoofing_mismatch: false,
        byte_size: size,
        digests: DigestSet {
            blake3: "0".repeat(64),
            sha256: "0".repeat(64),
            xxhash64: "0".repeat(16),
        },
        streams: Vec::new(),
        metadata_summary: MetadataSummary {
            title: None,
            author: None,
            creator_tool: None,
            created_at: None,
            width: None,
            height: None,
            color_space: None,
            has_exif: false,
            has_xmp: false,
            has_icc_profile: false,
            has_gps_privacy_risk: false,
            has_pii_author_risk: false,
            is_encrypted,
            line_count: None,
            attributes: BTreeMap::new(),
        },
        recommended_actions: Vec::new(),
        classification: None,
    }
}

// ---------------------------------------------------------------------------
// 1. Structural Fidelity Preservation (`FR-FID-001`)
// ---------------------------------------------------------------------------

#[test]
fn test_fidelity_markup_hierarchy_and_element_preservation() {
    let test_dir = temp_test_dir("markup_elements");
    let input_path = test_dir.join("input.md");
    let output_html_path = test_dir.join("output.html");

    let source_md = "# Main Architecture Title\n\n\
        Introduction paragraph with [Primary Link](https://filefusion.dev/docs).\n\n\
        ## Feature Specifications\n\n\
        | Capability | Status | Priority |\n\
        | --- | --- | --- |\n\
        | Structural Preservation | Verified | P0 |\n\
        | No-Op Guard | Verified | P0 |\n\n\
        ### Visual Assets\n\n\
        Here is the architecture overview diagram:\n\n\
        ![Architecture Diagram](https://filefusion.dev/assets/diagram.png)\n\n\
        Concluding notes for the verification suite.\n";

    fs::write(&input_path, source_md).expect("Write source markdown");

    // 1. Structural inventory verification on source
    let source_inv = analyze_markup_structure(source_md, FormatId::Markdown);
    assert_eq!(source_inv.headings, 3, "Source should have 3 ATX headings");
    assert_eq!(source_inv.tables, 1, "Source should have 1 GFM table");
    assert_eq!(source_inv.links, 1, "Source should have 1 markdown link");
    assert_eq!(source_inv.images, 1, "Source should have 1 markdown image");

    // 2. Execute conversion via JobManager
    let manager = JobManager::default();
    let ctx = manager.create_context("fidelity_md_html");
    let req = ConversionRequest {
        target_format: FormatId::Html,
        strip_metadata: false,
        preserve_structure: true,
        fail_on_breaking_loss: false,
        page_range: None,
    };

    let report = manager
        .convert_file(
            &input_path,
            &output_html_path,
            &req,
            CollisionPolicy::OverwriteWithBackup,
            &ctx,
        )
        .expect("Conversion from Markdown to HTML must succeed");

    assert_eq!(report.detected_format, FormatId::Markdown);
    assert_eq!(report.target_format, FormatId::Html);
    assert!(report.bytes_out > 0);

    // 3. Inspect generated HTML content
    let html_content = fs::read_to_string(&output_html_path).expect("Read generated HTML");
    assert!(html_content.contains("<h1"), "HTML must contain <h1>");
    assert!(html_content.contains("<h2"), "HTML must contain <h2>");
    assert!(html_content.contains("<h3"), "HTML must contain <h3>");
    assert!(html_content.contains("<table"), "HTML must contain <table>");
    assert!(html_content.contains("<a "), "HTML must contain <a href=>");
    assert!(
        html_content.contains("<img "),
        "HTML must contain <img src=>"
    );

    // 4. Verify post-conversion structural inventory parity
    let target_inv = analyze_markup_structure(&html_content, FormatId::Html);
    assert_eq!(
        target_inv.headings, 3,
        "HTML output must preserve 3 headings"
    );
    assert_eq!(target_inv.tables, 1, "HTML output must preserve 1 table");
    assert!(
        target_inv.links >= 1,
        "HTML output must preserve hyperlinks"
    );
    assert_eq!(
        target_inv.images, 1,
        "HTML output must preserve embedded image references"
    );

    // 5. Verify quantitative ConversionFidelityReport
    assert_eq!(report.fidelity.headings_preserved, Some(3));
    assert_eq!(report.fidelity.tables_preserved, Some(1));
    assert!(report.fidelity.links_preserved.is_some_and(|l| l >= 1));
    assert_eq!(report.fidelity.images_preserved, Some(1));

    let _ = fs::remove_dir_all(&test_dir);
}

// ---------------------------------------------------------------------------
// 2. Pre-Flight Unsupported-Feature Warnings Matrix (`FR-FID-002`)
// ---------------------------------------------------------------------------

#[test]
fn test_fidelity_preflight_warnings_exhaustive_matrix() {
    let engine = UniversalConversionEngine::new_tier1();

    // Case A: Spreadsheet (XLSX) -> CSV (loss of formulas, multi-sheets)
    let xlsx_inspect = dummy_inspection(FormatId::Xlsx, 10240, false);
    let pre_xlsx = engine
        .preflight(&xlsx_inspect, FormatId::Csv)
        .expect("Preflight XLSX -> CSV");
    assert!(pre_xlsx.supported);
    let xlsx_warn = pre_xlsx
        .warnings
        .iter()
        .find(|w| w.code == "FID-XLSX-FORMULAS")
        .expect("FID-XLSX-FORMULAS warning must be emitted");
    assert_eq!(xlsx_warn.severity, FidelitySeverity::BreakingLoss);

    // Case B: Presentation (PPTX) -> PDF (loss of transitions/animations)
    let pptx_inspect = dummy_inspection(FormatId::Pptx, 20480, false);
    let pre_pptx = engine
        .preflight(&pptx_inspect, FormatId::Pdf)
        .expect("Preflight PPTX -> PDF");
    let pptx_warn = pre_pptx
        .warnings
        .iter()
        .find(|w| w.code == "FID-PPTX-ANIMATIONS")
        .expect("FID-PPTX-ANIMATIONS warning must be emitted");
    assert_eq!(pptx_warn.severity, FidelitySeverity::BreakingLoss);

    // Case C: Formatted markup (Markdown) -> PlainText (loss of styles/grid)
    let md_inspect = dummy_inspection(FormatId::Markdown, 4096, false);
    let pre_md = engine
        .preflight(&md_inspect, FormatId::PlainText)
        .expect("Preflight MD -> PlainText");
    let md_warn = pre_md
        .warnings
        .iter()
        .find(|w| w.code == "FID-MARKUP-PLAINTEXT")
        .expect("FID-MARKUP-PLAINTEXT warning must be emitted");
    assert_eq!(md_warn.severity, FidelitySeverity::Warning);

    // Case D: Structured JSON -> CSV (flattening multidimensional hierarchies)
    let json_inspect = dummy_inspection(FormatId::Json, 8192, false);
    let pre_json = engine
        .preflight(&json_inspect, FormatId::Csv)
        .expect("Preflight JSON -> CSV");
    let json_warn = pre_json
        .warnings
        .iter()
        .find(|w| w.code == "FID-CSV-FLATTEN")
        .expect("FID-CSV-FLATTEN warning must be emitted");
    assert_eq!(json_warn.severity, FidelitySeverity::Warning);

    // Case E: Encrypted / DRM protected input
    let drm_inspect = dummy_inspection(FormatId::Pdf, 65536, true);
    let pre_drm = engine
        .preflight(&drm_inspect, FormatId::PlainText)
        .expect("Preflight encrypted PDF");
    assert!(
        !pre_drm.supported,
        "Encrypted input route must not be marked supported"
    );
    let drm_warn = pre_drm
        .warnings
        .iter()
        .find(|w| w.code == "FID-DRM-ENCRYPTED")
        .expect("FID-DRM-ENCRYPTED warning must be emitted");
    assert_eq!(drm_warn.severity, FidelitySeverity::BreakingLoss);

    // Case F: Image alpha channel drop (PNG -> JPEG)
    let mut png_alpha_inspect = dummy_inspection(FormatId::Png, 16384, false);
    png_alpha_inspect.metadata_summary.color_space = Some("RGBA".to_string());
    let pre_alpha = engine
        .preflight(&png_alpha_inspect, FormatId::Jpeg)
        .expect("Preflight PNG -> JPEG");
    let alpha_warn = pre_alpha
        .warnings
        .iter()
        .find(|w| w.code == "FID-ALPHA-DROP")
        .expect("FID-ALPHA-DROP warning must be emitted");
    assert_eq!(alpha_warn.severity, FidelitySeverity::Warning);

    // Case G: Animated GIF flattening (GIF -> PNG)
    let gif_inspect = dummy_inspection(FormatId::Gif, 32768, false);
    let pre_gif = engine
        .preflight(&gif_inspect, FormatId::Png)
        .expect("Preflight GIF -> PNG");
    let gif_warn = pre_gif
        .warnings
        .iter()
        .find(|w| w.code == "FID-ANIM-FLATTEN")
        .expect("FID-ANIM-FLATTEN warning must be emitted");
    assert_eq!(gif_warn.severity, FidelitySeverity::Warning);
}

// ---------------------------------------------------------------------------
// 3. Breaking-Loss Pre-Flight Gate Enforcement (`FR-FID-002`)
// ---------------------------------------------------------------------------

#[test]
fn test_fidelity_breaking_loss_gate_enforcement() {
    let test_dir = temp_test_dir("breaking_loss_gate");
    let csv_path = test_dir.join("data.csv");
    let xlsx_path = test_dir.join("spreadsheet.xlsx");
    let target_csv_path = test_dir.join("exported.csv");

    // Step 1: Create valid CSV with tabular data
    let csv_content = "id,metric,value\n1,throughput,945.2\n2,latency,12.4\n3,fidelity,1.0\n";
    fs::write(&csv_path, csv_content).expect("Write initial CSV");

    let manager = JobManager::default();
    let ctx = manager.create_context("fidelity_gate");

    // Step 2: Convert CSV -> XLSX
    let csv_to_xlsx_req = ConversionRequest {
        target_format: FormatId::Xlsx,
        strip_metadata: false,
        preserve_structure: true,
        fail_on_breaking_loss: false,
        page_range: None,
    };
    manager
        .convert_file(
            &csv_path,
            &xlsx_path,
            &csv_to_xlsx_req,
            CollisionPolicy::OverwriteWithBackup,
            &ctx,
        )
        .expect("CSV to XLSX conversion must succeed");

    assert!(xlsx_path.exists());

    // Step 3: Attempt XLSX -> CSV with fail_on_breaking_loss = true
    // This MUST trigger BreakingLoss rejection due to FID-XLSX-FORMULAS
    let strict_req = ConversionRequest {
        target_format: FormatId::Csv,
        strip_metadata: false,
        preserve_structure: true,
        fail_on_breaking_loss: true,
        page_range: None,
    };

    let result = manager.convert_file(
        &xlsx_path,
        &target_csv_path,
        &strict_req,
        CollisionPolicy::OverwriteWithBackup,
        &ctx,
    );

    assert!(
        result.is_err(),
        "Conversion must be rejected when fail_on_breaking_loss is true"
    );
    let err = result.expect_err("Error must be present");
    assert_eq!(
        err.diagnostic.code,
        ErrorCode::IntInvariant,
        "Error code must be IntInvariant for preflight gate abort"
    );
    assert!(
        err.diagnostic.message.contains("fail_on_breaking_loss"),
        "Error message must cite fail_on_breaking_loss"
    );
    assert!(
        !target_csv_path.exists(),
        "Output file must NOT be written when preflight gate fails"
    );

    // Step 4: Now execute with fail_on_breaking_loss = false (or force_loss)
    let override_req = ConversionRequest {
        target_format: FormatId::Csv,
        strip_metadata: false,
        preserve_structure: true,
        fail_on_breaking_loss: false,
        page_range: None,
    };

    let report = manager
        .convert_file(
            &xlsx_path,
            &target_csv_path,
            &override_req,
            CollisionPolicy::OverwriteWithBackup,
            &ctx,
        )
        .expect("Conversion must succeed when fail_on_breaking_loss is false");

    assert!(target_csv_path.exists());
    let exported = fs::read_to_string(&target_csv_path).expect("Read exported CSV");
    assert!(exported.contains("throughput"));
    assert!(exported.contains("945.2"));

    // Check that preflight warning was preserved in report
    assert!(
        report
            .fidelity
            .warnings
            .iter()
            .any(|w| w.code == "FID-XLSX-FORMULAS"),
        "Report must retain FID-XLSX-FORMULAS warning"
    );

    let _ = fs::remove_dir_all(&test_dir);
}

// ---------------------------------------------------------------------------
// 4. Tabular & Structured Data Roundtrip Parity
// ---------------------------------------------------------------------------

#[test]
fn test_fidelity_tabular_rfc4180_and_json_yaml_roundtrip() {
    let test_dir = temp_test_dir("tabular_roundtrip");
    let csv_file = test_dir.join("records.csv");
    let json_file = test_dir.join("records.json");
    let yaml_file = test_dir.join("records.yaml");
    let roundtrip_csv = test_dir.join("roundtrip.csv");

    // Complex RFC 4180 CSV with quotes, commas within fields, and numbers
    let original_csv = "id,name,role,department\n\
        1,\"Doe, Jane\",Principal Architect,\"Core Engineering\"\n\
        2,\"Smith, John\",Senior Engineer,\"Codec & Quality\"\n\
        3,\"Taylor, Alex\",UI Designer,\"Design Systems\"\n";

    fs::write(&csv_file, original_csv).expect("Write source CSV");

    let manager = JobManager::default();
    let ctx = manager.create_context("fidelity_tabular");

    // CSV -> JSON
    let req_json = ConversionRequest {
        target_format: FormatId::Json,
        strip_metadata: false,
        preserve_structure: true,
        fail_on_breaking_loss: false,
        page_range: None,
    };
    manager
        .convert_file(
            &csv_file,
            &json_file,
            &req_json,
            CollisionPolicy::OverwriteWithBackup,
            &ctx,
        )
        .expect("CSV -> JSON must succeed");

    let json_content = fs::read_to_string(&json_file).expect("Read JSON");
    let json_val: serde_json::Value = serde_json::from_str(&json_content).expect("Parse JSON");
    let items = json_val.as_array().expect("JSON must be array");
    assert_eq!(items.len(), 3);
    assert_eq!(items[0]["name"], "Doe, Jane");
    assert_eq!(items[1]["role"], "Senior Engineer");
    assert_eq!(items[2]["department"], "Design Systems");

    // JSON -> YAML
    let req_yaml = ConversionRequest {
        target_format: FormatId::Yaml,
        strip_metadata: false,
        preserve_structure: true,
        fail_on_breaking_loss: false,
        page_range: None,
    };
    manager
        .convert_file(
            &json_file,
            &yaml_file,
            &req_yaml,
            CollisionPolicy::OverwriteWithBackup,
            &ctx,
        )
        .expect("JSON -> YAML must succeed");

    let yaml_content = fs::read_to_string(&yaml_file).expect("Read YAML");
    assert!(yaml_content.contains("Doe, Jane"));
    assert!(yaml_content.contains("Core Engineering"));

    // YAML -> CSV
    let req_csv = ConversionRequest {
        target_format: FormatId::Csv,
        strip_metadata: false,
        preserve_structure: true,
        fail_on_breaking_loss: false,
        page_range: None,
    };
    manager
        .convert_file(
            &yaml_file,
            &roundtrip_csv,
            &req_csv,
            CollisionPolicy::OverwriteWithBackup,
            &ctx,
        )
        .expect("YAML -> CSV must succeed");

    let final_csv = fs::read_to_string(&roundtrip_csv).expect("Read final CSV");
    assert!(final_csv.contains("Doe, Jane"));
    assert!(final_csv.contains("Smith, John"));
    assert!(final_csv.contains("Taylor, Alex"));

    let _ = fs::remove_dir_all(&test_dir);
}

// ---------------------------------------------------------------------------
// 5. Perceptual Quality Metrics & No-Op Guard Integrity (`FR-VAL-001`, `FR-OPT-001`)
// ---------------------------------------------------------------------------

#[test]
fn test_fidelity_perceptual_quality_metrics_and_noop_guard() {
    let width = 32;
    let height = 32;
    let channels = 3;
    let total_bytes = width * height * channels;

    // Buffer A: gradient pattern
    let mut buf_a = vec![0u8; total_bytes];
    for (i, byte) in buf_a.iter_mut().enumerate() {
        *byte = u8::try_from(i % 256).unwrap_or(0);
    }

    // Buffer B: identical to A
    let buf_b = buf_a.clone();

    // Verification 1: Bit-exact comparison
    let diff_identical = diff_pixel_buffers(width, height, channels, &buf_a, &buf_b)
        .expect("Diff identical buffers");
    assert!(diff_identical.bit_exact);
    assert_eq!(diff_identical.differing_pixels, 0);
    assert_eq!(diff_identical.max_channel_delta, 0);
    assert_eq!(diff_identical.mean_abs_error, 0.0);

    let psnr_identical =
        compute_psnr_db(width, height, channels, &buf_a, &buf_b).expect("PSNR identical buffers");
    assert_eq!(psnr_identical, LOSSLESS_PSNR_CEILING_DB);

    let ssim_identical =
        compute_ssim(width, height, channels, &buf_a, &buf_b).expect("SSIM identical buffers");
    assert!((ssim_identical - 1.0).abs() < f64::EPSILON);

    // Buffer C: small perceptual perturbation (+2 on a few pixels)
    let mut buf_c = buf_a.clone();
    for i in (0..total_bytes).step_by(16) {
        buf_c[i] = buf_c[i].saturating_add(2);
    }

    let diff_perturbed = diff_pixel_buffers(width, height, channels, &buf_a, &buf_c)
        .expect("Diff perturbed buffers");
    assert!(!diff_perturbed.bit_exact);
    assert!(diff_perturbed.differing_pixels > 0);
    assert!(diff_perturbed.max_channel_delta <= 2);
    assert!(diff_perturbed.mean_abs_error > 0.0);

    let psnr_perturbed =
        compute_psnr_db(width, height, channels, &buf_a, &buf_c).expect("PSNR perturbed buffers");
    assert!(
        psnr_perturbed > 35.0,
        "Subtle perturbation must have high PSNR (> 35 dB)"
    );
    assert!(psnr_perturbed < LOSSLESS_PSNR_CEILING_DB);

    let ssim_perturbed =
        compute_ssim(width, height, channels, &buf_a, &buf_c).expect("SSIM perturbed buffers");
    assert!(
        ssim_perturbed > 0.95,
        "Subtle perturbation must maintain SSIM > 0.95"
    );
    assert!(ssim_perturbed < 1.0);

    // Verification 2: Files are bit-exact helper
    let test_dir = temp_test_dir("bit_exact");
    let file1 = test_dir.join("sample1.bin");
    let file2 = test_dir.join("sample2.bin");
    let file3 = test_dir.join("sample3.bin");

    fs::write(&file1, &buf_a).expect("Write file1");
    fs::write(&file2, &buf_b).expect("Write file2");
    fs::write(&file3, &buf_c).expect("Write file3");

    let manager = JobManager::default();
    let ctx = manager.create_context("fidelity_bit_exact");

    assert!(files_are_bit_exact(&file1, &file2, &ctx).expect("Compare file1 vs file2"));
    assert!(!files_are_bit_exact(&file1, &file3, &ctx).expect("Compare file1 vs file3"));

    let _ = fs::remove_dir_all(&test_dir);
}

// ---------------------------------------------------------------------------
// 6. Cross-Platform Contract Schemas Stability (Rust, Flutter, Web WASM)
// ---------------------------------------------------------------------------

#[test]
fn test_cross_platform_fidelity_and_preflight_schema_stability() {
    let fidelity_report = ConversionFidelityReport {
        schema_version: CORE_SCHEMA_VERSION,
        source_format: FormatId::Markdown,
        target_format: FormatId::Html,
        warnings: vec![PreflightWarning {
            code: "FID-MARKUP-PLAINTEXT".to_string(),
            severity: FidelitySeverity::Warning,
            message: "Formatting stripped in PlainText".to_string(),
        }],
        headings_preserved: Some(4),
        tables_preserved: Some(2),
        links_preserved: Some(6),
        images_preserved: Some(1),
        total_pages_available: None,
        pages_converted: None,
        quality: Some(QualityMetrics {
            ssim: Some(0.998),
            psnr_db: Some(48.5),
            vmaf: None,
            bit_exact_lossless: Some(false),
        }),
    };

    // Serialize to JSON string
    let json_str = serde_json::to_string_pretty(&fidelity_report)
        .expect("Fidelity report must serialize to JSON");

    let val: serde_json::Value =
        serde_json::from_str(&json_str).expect("Serialized JSON must parse");

    // Assert exact key names matching docs/CONTRACTS.md §3.2 and TypeScript / Flutter models
    assert_eq!(val["schema_version"], CORE_SCHEMA_VERSION);
    assert_eq!(val["source_format"], "markdown");
    assert_eq!(val["target_format"], "html");
    assert_eq!(val["headings_preserved"], 4);
    assert_eq!(val["tables_preserved"], 2);
    assert_eq!(val["links_preserved"], 6);
    assert_eq!(val["images_preserved"], 1);
    assert_eq!(val["quality"]["ssim"], 0.998);
    assert_eq!(val["quality"]["psnr_db"], 48.5);
    assert_eq!(val["quality"]["bit_exact_lossless"], false);

    assert_eq!(val["warnings"][0]["code"], "FID-MARKUP-PLAINTEXT");
    assert_eq!(val["warnings"][0]["severity"], "warning");
    assert_eq!(
        val["warnings"][0]["message"],
        "Formatting stripped in PlainText"
    );

    // Deserialize round-trip
    let deserialized: ConversionFidelityReport = serde_json::from_value(val)
        .expect("Deserialization back to ConversionFidelityReport must succeed");
    assert_eq!(deserialized, fidelity_report);

    // Test PreflightAssessment schema
    let preflight = PreflightAssessment {
        supported: true,
        route: Some(ConversionRoute {
            from: FormatId::Docx,
            to: FormatId::Pdf,
            is_lossless_direct: false,
            requires_tier2_tool: Some("tier2-libreoffice".to_string()),
        }),
        warnings: vec![PreflightWarning {
            code: "FID-TIER2-REQUIRED".to_string(),
            severity: FidelitySeverity::Info,
            message: "Route executes via isolated Tier 2 tool".to_string(),
        }],
        estimated_memory_mb: 128,
    };

    let pre_json = serde_json::to_string_pretty(&preflight).expect("Preflight serialize");
    let pre_val: serde_json::Value = serde_json::from_str(&pre_json).expect("Preflight parse");
    assert_eq!(pre_val["supported"], true);
    assert_eq!(pre_val["estimated_memory_mb"], 128);
    assert_eq!(pre_val["route"]["from"], "docx");
    assert_eq!(pre_val["route"]["to"], "pdf");
    assert_eq!(pre_val["route"]["is_lossless_direct"], false);
    assert_eq!(pre_val["route"]["requires_tier2_tool"], "tier2-libreoffice");
    assert_eq!(pre_val["warnings"][0]["code"], "FID-TIER2-REQUIRED");
    assert_eq!(pre_val["warnings"][0]["severity"], "info");
}
