//! Release Certification integration tests for `FileFusion` v1.0-GA
//! (`PLAT-WIN`, `PLAT-LIN`, `PLAT-MAC`, `PLAT-AND`, `PLAT-IOS`, `PLAT-WEB`, `PLAT-CLI`, `PLAT-API`,
//!  `FR-LOC-001`, `FR-AI-001`, `NFR-SEC-001`, `NFR-OPS-001`, `NFR-QA-001`).

#![forbid(unsafe_code)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::too_many_lines
)]

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::Command;

fn cli_binary_path() -> PathBuf {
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

fn repo_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .map(Path::to_path_buf)
        .unwrap_or(manifest_dir)
}

fn scan_source_dir(dir: &Path, banned_patterns: &[&str]) {
    if !dir.exists() {
        return;
    }
    for entry in fs::read_dir(dir).expect("Read dir").flatten() {
        let path = entry.path();
        if path.is_dir() {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name != "target" && name != ".git" && name != "fixtures" {
                scan_source_dir(&path, banned_patterns);
            }
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            // Exclude test modules from banned pattern checks
            if file_name.ends_with("_test.rs")
                || file_name.ends_with("_tests.rs")
                || file_name.ends_with("_smoke.rs")
                || path.to_str().unwrap_or("").contains("tests")
            {
                continue;
            }

            let content = fs::read_to_string(&path).unwrap_or_default();
            for banned in banned_patterns {
                assert!(
                    !content.contains(banned),
                    "Banned mock/placeholder pattern '{banned}' found in production file: {}",
                    path.display()
                );
            }
        }
    }
}

#[test]
fn release_certification_doctor_diagnostics_all_capabilities() {
    let bin = cli_binary_path();
    let output = Command::new(&bin)
        .args(["doctor", "--json"])
        .output()
        .expect("Failed to execute `filefusion doctor --json`");

    assert!(
        output.status.success(),
        "Doctor probe must exit cleanly with code 0"
    );

    let val: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("Valid JSON from doctor");
    assert_eq!(val["schema_version"], 1, "Doctor schema_version must be 1");
    assert_eq!(val["workspace_version"], "0.1.0-alpha.1");

    let capabilities = &val["capabilities"];
    assert!(capabilities.is_array(), "capabilities must be an array");
    let cap_items = capabilities.as_array().expect("array of capabilities");

    // All 10 capability engines and external adapters must be queried by the doctor
    let expected_capabilities = [
        "file-core-workspace",
        "file-core-inspection",
        "validation-engine-security",
        "tier2-ffmpeg",
        "tier2-qpdf",
        "tier2-tesseract",
        "tier2-libreoffice",
        "tier2-pandoc",
        "tier2-calibre",
        "tier2-7z",
    ];

    for cap in expected_capabilities {
        let found = cap_items
            .iter()
            .any(|item| item["id"].as_str().is_some_and(|s| s == cap));
        assert!(
            found,
            "Doctor probe must include diagnostic probe for capability '{cap}'"
        );
    }
}

#[test]
fn release_certification_distribution_bundle_and_sha256_verification() {
    let root = repo_root();
    let release_dir = root.join("dist").join("release");
    let sha_path = release_dir.join("SHA256SUMS.txt");

    assert!(
        sha_path.exists(),
        "Release digest ledger SHA256SUMS.txt must exist at {}",
        sha_path.display()
    );

    let sha_contents = fs::read_to_string(&sha_path).expect("Read SHA256SUMS.txt");
    let lines: Vec<&str> = sha_contents
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();

    assert!(
        lines.len() >= 5,
        "SHA256SUMS.txt must declare at least 5 release artifacts"
    );

    for line in lines {
        let parts: Vec<&str> = line.split_whitespace().collect();
        assert_eq!(
            parts.len(),
            2,
            "Each line in SHA256SUMS.txt must be '<hash>  <filename>'"
        );
        let expected_hash = parts[0].to_lowercase();
        let filename = parts[1];

        let artifact_path = release_dir.join(filename);
        assert!(
            artifact_path.exists(),
            "Declared release artifact '{filename}' must exist on disk"
        );

        let mut file = File::open(&artifact_path)
            .unwrap_or_else(|e| panic!("Open {}: {e}", artifact_path.display()));
        let (bytes, digests) = file_core::compute_digests_from_reader(&mut file)
            .unwrap_or_else(|e| panic!("Compute digests for {filename}: {e}"));

        assert!(
            bytes > 0,
            "Release artifact '{filename}' must have non-zero size"
        );
        assert_eq!(
            digests.sha256.to_lowercase(),
            expected_hash,
            "SHA-256 digest mismatch for release artifact '{filename}'"
        );
    }
}

#[test]
fn release_certification_sbom_compliance_and_permissive_licensing() {
    let bin = cli_binary_path();

    // 1. CLI audit verification
    let output = Command::new(&bin)
        .args(["sbom", "audit", "--json"])
        .output()
        .expect("Execute sbom audit");
    assert!(output.status.success());
    let audit_val: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("Parse sbom audit output");
    assert_eq!(
        audit_val["is_compliant"], true,
        "Workspace must be 100% license compliant"
    );
    assert_eq!(
        audit_val["unapproved_packages"].as_array().map(Vec::len),
        Some(0),
        "Must have zero unapproved or copyleft packages"
    );

    // 2. SBOM file verification
    let root = repo_root();
    let cdx_path = root.join("sbom").join("filefusion.cyclonedx.json");
    let spdx_path = root.join("sbom").join("filefusion.spdx.json");

    assert!(
        cdx_path.exists(),
        "CycloneDX SBOM must exist at {}",
        cdx_path.display()
    );
    assert!(
        spdx_path.exists(),
        "SPDX SBOM must exist at {}",
        spdx_path.display()
    );

    let cdx_content = fs::read_to_string(&cdx_path).expect("Read CycloneDX");
    let cdx_json: serde_json::Value =
        serde_json::from_str(&cdx_content).expect("Parse CycloneDX JSON");
    assert_eq!(cdx_json["bomFormat"], "CycloneDX");
    assert_eq!(cdx_json["specVersion"], "1.5");
    assert!(
        cdx_json["components"].as_array().map_or(0, Vec::len) >= 20,
        "CycloneDX must enumerate all workspace packages"
    );

    let spdx_content = fs::read_to_string(&spdx_path).expect("Read SPDX");
    let spdx_json: serde_json::Value =
        serde_json::from_str(&spdx_content).expect("Parse SPDX JSON");
    assert_eq!(spdx_json["spdxVersion"], "SPDX-2.3");
    assert!(
        spdx_json["packages"].as_array().map_or(0, Vec::len) >= 20,
        "SPDX must enumerate all workspace packages"
    );
}

#[test]
fn release_certification_container_and_security_specifications() {
    let root = repo_root();

    // 1. Dockerfile checks
    let dockerfile_path = root.join("Dockerfile");
    assert!(
        dockerfile_path.exists(),
        "Dockerfile must exist at repository root"
    );
    let dockerfile = fs::read_to_string(&dockerfile_path).expect("Read Dockerfile");

    assert!(
        dockerfile.contains("FROM rust:1.85") || dockerfile.contains("AS builder"),
        "Dockerfile must use multi-stage build"
    );
    assert!(
        dockerfile.contains("USER 10001") || dockerfile.contains("USER filefusion"),
        "Dockerfile must enforce non-root user execution"
    );
    assert!(
        dockerfile.contains("EXPOSE 8080"),
        "Dockerfile must expose port 8080"
    );
    assert!(
        dockerfile.contains("HEALTHCHECK"),
        "Dockerfile must define container HEALTHCHECK"
    );

    // 2. Podman compose checks
    let compose_path = root.join("containers").join("podman-compose.yml");
    assert!(compose_path.exists(), "podman-compose.yml must exist");
    let compose = fs::read_to_string(&compose_path).expect("Read podman-compose.yml");

    assert!(
        compose.contains("1024M") || compose.contains("1024m") || compose.contains("memory:"),
        "podman-compose.yml must enforce memory limit budget"
    );
    assert!(
        compose.contains("cpus: \"2.0\"")
            || compose.contains("cpus: 2.0")
            || compose.contains("cpus:"),
        "podman-compose.yml must enforce CPU limit budget"
    );
}

#[test]
fn release_certification_local_first_offline_invariants() {
    let bin = cli_binary_path();

    // AI consent query: must enforce offline guarantee and block egress by default
    let output = Command::new(&bin)
        .args(["ai", "consent", "--json"])
        .output()
        .expect("Execute ai consent query");

    assert!(output.status.success(), "ai consent command must succeed");
    let val: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("Parse consent JSON");

    assert_eq!(
        val["offline_guarantee"], true,
        "Offline guarantee must be true by default"
    );
    assert_eq!(
        val["wan_egress_blocked_by_default"], true,
        "WAN egress must be blocked by default"
    );
}

#[test]
fn release_certification_zero_placeholder_source_audit() {
    let root = repo_root();
    let crates_dir = root.join("crates");

    let banned = [
        "fake_simulate",
        "mock_convert_result",
        "hardcoded_output_payload",
    ];

    scan_source_dir(&crates_dir, &banned);
}

#[test]
fn release_certification_version_coherence_across_targets() {
    let root = repo_root();

    // 1. Root Cargo.toml
    let cargo_toml = fs::read_to_string(root.join("Cargo.toml")).expect("Read Cargo.toml");
    let version_line = cargo_toml
        .lines()
        .find(|l| l.trim().starts_with("version = \""))
        .expect("Cargo.toml workspace version line");
    let cargo_version = version_line
        .split('"')
        .nth(1)
        .expect("Cargo.toml version string");

    // 2. packages/filefusion_wasm/package.json
    let wasm_pkg = fs::read_to_string(
        root.join("packages")
            .join("filefusion_wasm")
            .join("package.json"),
    )
    .expect("Read wasm package.json");
    let wasm_json: serde_json::Value =
        serde_json::from_str(&wasm_pkg).expect("Parse wasm package.json");
    let wasm_version = wasm_json["version"].as_str().expect("wasm version");

    // 3. apps/web/package.json
    let web_pkg = fs::read_to_string(root.join("apps").join("web").join("package.json"))
        .expect("Read web package.json");
    let web_json: serde_json::Value =
        serde_json::from_str(&web_pkg).expect("Parse web package.json");
    let web_version = web_json["version"].as_str().expect("web version");

    // 4. packages/filefusion_ui/pubspec.yaml
    let ui_pubspec = fs::read_to_string(
        root.join("packages")
            .join("filefusion_ui")
            .join("pubspec.yaml"),
    )
    .expect("Read ui pubspec.yaml");
    let ui_version_line = ui_pubspec
        .lines()
        .find(|l| l.trim().starts_with("version: "))
        .expect("pubspec version line");
    let ui_version = ui_version_line
        .split(':')
        .nth(1)
        .map(str::trim)
        .expect("pubspec version string");

    assert_eq!(
        wasm_version, cargo_version,
        "WASM package.json version must match Cargo.toml"
    );
    assert_eq!(
        web_version, cargo_version,
        "Web package.json version must match Cargo.toml"
    );
    assert_eq!(
        ui_version, cargo_version,
        "Flutter UI Kit pubspec.yaml version must match Cargo.toml"
    );
}
