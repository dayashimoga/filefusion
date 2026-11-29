//! Integration tests for `filefusion sbom` CLI commands (`NFR-QA-001`, `ADR-002`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::process::Command;

fn cli_binary_path() -> std::path::PathBuf {
    let mut path = std::env::current_exe().expect("current test binary path");
    path.pop();
    if path.ends_with("deps") {
        path.pop();
    }
    path.push("filefusion.exe");
    if !path.exists() {
        path.set_extension("");
    }
    path
}

#[test]
fn test_sbom_audit_cli_text_and_json() {
    let bin = cli_binary_path();

    // 1. Human-readable text audit
    let output = Command::new(&bin)
        .args(["sbom", "audit"])
        .output()
        .expect("failed to execute sbom audit");
    assert!(output.status.success());
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("FileFusion License Compliance Audit"));
    assert!(stdout.contains("PASS (100% Compliant)"));
    assert!(stdout.contains("Zero GPL/AGPL/SSPL copyleft dependencies"));

    // 2. Machine-readable JSON audit
    let json_output = Command::new(&bin)
        .args(["sbom", "audit", "--json"])
        .output()
        .expect("failed to execute sbom audit --json");
    assert!(json_output.status.success());
    let json_str = String::from_utf8_lossy(&json_output.stdout);
    let val: serde_json::Value = serde_json::from_str(&json_str).expect("parse audit json");
    assert_eq!(val["is_compliant"], true);
    assert!(val["total_packages"].as_u64().unwrap_or(0) >= 20);
    assert_eq!(val["unapproved_packages"].as_array().map(Vec::len), Some(0));
}

#[test]
fn test_sbom_generate_cyclonedx_and_spdx() {
    let bin = cli_binary_path();
    let tmp_dir = std::env::temp_dir().join(format!("filefusion_sbom_test_{}", std::process::id()));
    let _ = fs::create_dir_all(&tmp_dir);

    // 1. CycloneDX generate to stdout
    let cdx_out = Command::new(&bin)
        .args(["sbom", "generate", "--format", "cyclonedx"])
        .output()
        .expect("generate cyclonedx");
    assert!(cdx_out.status.success());
    let cdx_str = String::from_utf8_lossy(&cdx_out.stdout);
    let cdx_val: serde_json::Value = serde_json::from_str(&cdx_str).expect("parse cdx json");
    assert_eq!(cdx_val["bomFormat"], "CycloneDX");
    assert_eq!(cdx_val["specVersion"], "1.5");
    assert!(
        cdx_val["components"]
            .as_array()
            .expect("components array")
            .len()
            >= 20
    );

    // 2. SPDX generate to stdout
    let spdx_out = Command::new(&bin)
        .args(["sbom", "generate", "--format", "spdx"])
        .output()
        .expect("generate spdx");
    assert!(spdx_out.status.success());
    let spdx_str = String::from_utf8_lossy(&spdx_out.stdout);
    let spdx_val: serde_json::Value = serde_json::from_str(&spdx_str).expect("parse spdx json");
    assert_eq!(spdx_val["spdxVersion"], "SPDX-2.3");
    assert_eq!(spdx_val["dataLicense"], "CC0-1.0");
    assert!(
        spdx_val["packages"]
            .as_array()
            .expect("packages array")
            .len()
            >= 20
    );

    // 3. CycloneDX generate to file destination
    let cdx_file = tmp_dir.join("sbom.cdx.json");
    let cdx_file_out = Command::new(&bin)
        .args([
            "sbom",
            "generate",
            "--format",
            "cyclonedx",
            "-o",
            cdx_file.to_str().unwrap(),
        ])
        .output()
        .expect("generate cdx to file");
    assert!(cdx_file_out.status.success());
    assert!(cdx_file.exists());
    let cdx_file_content = fs::read_to_string(&cdx_file).expect("read cdx file");
    let cdx_file_val: serde_json::Value =
        serde_json::from_str(&cdx_file_content).expect("parse cdx file json");
    assert_eq!(cdx_file_val["bomFormat"], "CycloneDX");

    // 4. SPDX generate to file destination
    let spdx_file = tmp_dir.join("sbom.spdx.json");
    let spdx_file_out = Command::new(&bin)
        .args([
            "sbom",
            "generate",
            "--format",
            "spdx",
            "-o",
            spdx_file.to_str().unwrap(),
        ])
        .output()
        .expect("generate spdx to file");
    assert!(spdx_file_out.status.success());
    assert!(spdx_file.exists());
    let spdx_file_content = fs::read_to_string(&spdx_file).expect("read spdx file");
    let spdx_file_val: serde_json::Value =
        serde_json::from_str(&spdx_file_content).expect("parse spdx file json");
    assert_eq!(spdx_file_val["spdxVersion"], "SPDX-2.3");

    let _ = fs::remove_dir_all(&tmp_dir);
}
