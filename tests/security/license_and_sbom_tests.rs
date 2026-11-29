//! Security, license compliance, and SBOM specification integration tests (`NFR-QA-001`, `ADR-002`, `MOD-RULE-05`).

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stderr
)]

use std::fs;
use std::path::PathBuf;
use validation_engine::license_guard::{
    ALLOWED_LICENSES, FORBIDDEN_COPYLEFT_LICENSES, LicenseSafetyError, PackageLicenseRecord,
    audit_packages, validate_license_expression,
};

fn workspace_root() -> PathBuf {
    let mut root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    // If in crates/validation-engine, pop up two levels
    if root.ends_with("validation-engine") {
        root.pop();
        root.pop();
    }
    root
}

#[test]
fn test_workspace_cargo_lock_license_compliance() {
    let root = workspace_root();
    let cdx_path = root.join("sbom/filefusion.cyclonedx.json");
    assert!(
        cdx_path.exists(),
        "Missing generated CycloneDX SBOM at {}",
        cdx_path.display()
    );

    let content = fs::read_to_string(&cdx_path).expect("read cyclonedx sbom");
    let cdx: serde_json::Value = serde_json::from_str(&content).expect("parse cyclonedx sbom");
    let components = cdx["components"].as_array().expect("components array");

    let mut records = Vec::new();
    for comp in components {
        let name = comp["name"].as_str().expect("name").to_string();
        let version = comp["version"].as_str().expect("version").to_string();
        let license = comp["licenses"][0]["expression"]
            .as_str()
            .expect("license expression")
            .to_string();
        let is_workspace = comp["type"].as_str() == Some("application");
        records.push(PackageLicenseRecord::new(
            name,
            version,
            license,
            is_workspace,
        ));
    }

    assert!(
        records.len() >= 380,
        "Expected >= 380 total packages in workspace dependency graph"
    );

    let audit = audit_packages(&records);
    if !audit.is_compliant {
        eprintln!("Unapproved packages detected:");
        for p in &audit.unapproved_packages {
            eprintln!("  - {} v{} (License: {})", p.name, p.version, p.license);
        }
    }

    assert!(
        audit.is_compliant,
        "Audit failed with {} unapproved packages",
        audit.unapproved_packages.len()
    );
    assert_eq!(audit.unapproved_packages.len(), 0);
}

#[test]
fn test_cyclonedx_sbom_specification_conformance() {
    let root = workspace_root();
    let cdx_path = root.join("sbom/filefusion.cyclonedx.json");
    let content = fs::read_to_string(&cdx_path).expect("read cyclonedx sbom");
    let cdx: serde_json::Value = serde_json::from_str(&content).expect("parse cyclonedx sbom");

    assert_eq!(cdx["bomFormat"], "CycloneDX");
    assert_eq!(cdx["specVersion"], "1.5");
    assert!(
        cdx["serialNumber"]
            .as_str()
            .unwrap()
            .starts_with("urn:uuid:")
    );
    assert_eq!(cdx["metadata"]["component"]["name"], "filefusion");
    assert_eq!(cdx["metadata"]["component"]["type"], "application");
    assert_eq!(
        cdx["metadata"]["component"]["licenses"][0]["expression"],
        "Apache-2.0 OR MIT"
    );

    let components = cdx["components"].as_array().expect("components");
    for comp in components {
        assert!(comp["name"].is_string());
        assert!(comp["version"].is_string());
        assert!(comp["purl"].as_str().unwrap().starts_with("pkg:cargo/"));
        assert!(comp["licenses"][0]["expression"].is_string());
    }
}

#[test]
fn test_spdx_sbom_specification_conformance() {
    let root = workspace_root();
    let spdx_path = root.join("sbom/filefusion.spdx.json");
    assert!(
        spdx_path.exists(),
        "Missing generated SPDX SBOM at {}",
        spdx_path.display()
    );

    let content = fs::read_to_string(&spdx_path).expect("read spdx sbom");
    let spdx: serde_json::Value = serde_json::from_str(&content).expect("parse spdx sbom");

    assert_eq!(spdx["spdxVersion"], "SPDX-2.3");
    assert_eq!(spdx["dataLicense"], "CC0-1.0");
    assert_eq!(spdx["SPDXID"], "SPDXRef-DOCUMENT");
    assert_eq!(spdx["name"], "filefusion-0.1.0-alpha.1");

    let packages = spdx["packages"].as_array().expect("packages");
    assert!(packages.len() >= 380);

    // Root package verification
    let root_pkg = &packages[0];
    assert_eq!(root_pkg["name"], "filefusion");
    assert_eq!(root_pkg["licenseConcluded"], "Apache-2.0 OR MIT");

    // Dependency packages verification
    for pkg in &packages[1..] {
        assert!(pkg["name"].is_string());
        assert!(pkg["versionInfo"].is_string());
        assert!(
            pkg["SPDXID"]
                .as_str()
                .unwrap()
                .starts_with("SPDXRef-Package-")
        );
        assert!(pkg["licenseConcluded"].is_string());
        assert!(pkg["downloadLocation"].is_string());
    }
}

#[test]
fn test_copyleft_and_proprietary_rejection() {
    for forbidden in FORBIDDEN_COPYLEFT_LICENSES {
        let res = validate_license_expression(forbidden);
        assert!(
            res.is_err(),
            "Expected forbidden copyleft license `{forbidden}` to be rejected"
        );
        match res {
            Err(LicenseSafetyError::CopyleftContamination { license }) => {
                assert!(license.eq_ignore_ascii_case(forbidden));
            }
            other => panic!("Expected CopyleftContamination, got: {other:?}"),
        }
    }

    assert!(validate_license_expression("Proprietary-Commercial").is_err());
    assert!(validate_license_expression("").is_err());
    assert!(validate_license_expression("UNKNOWN").is_err());
}

#[test]
fn test_permissive_license_allowlist_coverage() {
    for allowed in ALLOWED_LICENSES {
        let res = validate_license_expression(allowed);
        assert!(
            res.is_ok(),
            "Expected allowed permissive license `{allowed}` to be accepted, got: {res:?}"
        );
    }
}

#[test]
fn test_sevenz_rust_advisory_isolation_invariant() {
    let root = workspace_root();
    let deny_path = root.join("deny.toml");
    let deny_content = fs::read_to_string(&deny_path).expect("read deny.toml");
    assert!(
        deny_content.contains("RUSTSEC-2026-0245"),
        "deny.toml must explicitly document RUSTSEC-2026-0245 architectural isolation"
    );
    assert!(
        deny_content.contains("validate_destination_containment"),
        "deny.toml must document the destination containment guard rationale"
    );
}

#[test]
fn test_zip_version_upgrade_mitigation() {
    let root = workspace_root();
    let lock_path = root.join("Cargo.lock");
    let lock_content = fs::read_to_string(&lock_path).expect("read Cargo.lock");

    // Verify zip version in Cargo.lock is >= 9.0.0
    let zip_entry = lock_content
        .split("[[package]]")
        .find(|pkg| pkg.contains("name = \"zip\""))
        .expect("zip package in Cargo.lock");

    assert!(
        zip_entry.contains("version = \"9."),
        "zip crate must be upgraded to >= 9.0.0 to eliminate RUSTSEC-2026-0367..0548 advisories"
    );
}
