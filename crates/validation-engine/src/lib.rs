//! `validation-engine`: L1 untrusted-input security and integrity gate.
//!
//! Enforces path-traversal rejection, decompression-bomb ceilings, XML/SVG entity safety,
//! and staged output verification defined in `docs/CONTRACTS.md` and `SECURITY.md`.

#![forbid(unsafe_code)]

pub mod bomb_guard;
pub mod license_guard;
pub mod path_guard;
pub mod xml_guard;

use std::fs;
use std::path::Path;

use file_core::{
    ErrorCode, FileFusionError, FileFusionResult, FormatId, OutputValidator, ResourceLimits,
    ValidationOutcome, detect_signature_from_path,
};

pub use bomb_guard::{BombGuardError, StreamingExpansionGuard, validate_expansion_budget};
pub use license_guard::{
    ALLOWED_LICENSES, FORBIDDEN_COPYLEFT_LICENSES, LicenseAuditReport, LicenseSafetyError,
    PackageLicenseRecord, audit_packages, generate_cyclonedx_sbom, generate_spdx_sbom,
    validate_license_expression,
};
pub use path_guard::{
    PathSafetyError, is_reserved_dos_device, validate_archive_member_path,
    validate_destination_containment,
};
pub use xml_guard::{
    MAX_XML_ELEMENT_DEPTH, MAX_XML_ENTITIES, XmlSafetyReport, validate_xml_svg_security,
};

/// Default L1 [`OutputValidator`] verifying file non-emptiness, size ceiling, and
/// magic-byte signature conformance before atomic destination promote (`FR-VAL-001`).
#[derive(Debug, Clone, Copy, Default)]
pub struct MagicByteOutputValidator;

impl OutputValidator for MagicByteOutputValidator {
    fn validator_id(&self) -> &'static str {
        "validation-engine-magic-byte"
    }

    fn validate_staged(
        &self,
        staged_path: &Path,
        expected_format: FormatId,
        limits: &ResourceLimits,
    ) -> FileFusionResult<ValidationOutcome> {
        let meta = fs::metadata(staged_path)?;
        if !meta.is_file() {
            return Err(FileFusionError::new(
                ErrorCode::FmtCorrupt,
                "staged output path is not a regular file",
            )
            .with_remediation("Aborted atomic commit to preserve destination integrity."));
        }
        if meta.len() == 0 {
            return Err(FileFusionError::new(
                ErrorCode::FmtCorrupt,
                "staged output is empty (0 bytes)",
            )
            .with_remediation("Aborted commit; source file remains untouched."));
        }
        if meta.len() > limits.max_uncompressed_bytes {
            return Err(FileFusionError::new(
                ErrorCode::SecBomb,
                format!(
                    "staged output ({} bytes) exceeds limit ({} bytes)",
                    meta.len(),
                    limits.max_uncompressed_bytes
                ),
            ));
        }

        let sig = detect_signature_from_path(staged_path)?;
        let compatible = sig.detected_format == expected_format
            || (expected_format == FormatId::Unknown
                && sig.detected_format != FormatId::Executable);
        if !compatible {
            return Err(FileFusionError::new(
                ErrorCode::FmtCorrupt,
                format!(
                    "staged output signature {:?} does not match expected format {:?}",
                    sig.detected_format, expected_format
                ),
            )
            .with_remediation("OutputValidator rejected corrupt or misencoded staged artifact."));
        }

        Ok(ValidationOutcome {
            valid: true,
            validator_id: String::from(self.validator_id()),
            detail: format!(
                "Verified {:?} ({}) staged output ({} bytes)",
                sig.detected_format,
                sig.mime_type,
                meta.len()
            ),
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use file_core::CliExitCode;

    #[test]
    fn rejects_zip_slip_and_unsafe_paths() {
        assert_eq!(
            validate_archive_member_path(""),
            Err(PathSafetyError::EmptyPath)
        );
        assert_eq!(
            validate_archive_member_path("foo\0bar"),
            Err(PathSafetyError::NullByte)
        );
        assert_eq!(
            validate_archive_member_path("/etc/passwd"),
            Err(PathSafetyError::AbsoluteOrRooted)
        );
        assert_eq!(
            validate_archive_member_path("\\\\server\\share\\file"),
            Err(PathSafetyError::AbsoluteOrRooted)
        );
        assert_eq!(
            validate_archive_member_path("//server/share/file"),
            Err(PathSafetyError::AbsoluteOrRooted)
        );
        assert_eq!(
            validate_archive_member_path("C:\\Windows\\System32\\cmd.exe"),
            Err(PathSafetyError::DrivePrefix)
        );
        assert_eq!(
            validate_archive_member_path("../../evil.sh"),
            Err(PathSafetyError::ParentTraversal)
        );
        assert_eq!(
            validate_archive_member_path("sub\\..\\..\\evil.sh"),
            Err(PathSafetyError::ParentTraversal)
        );
        assert_eq!(
            validate_archive_member_path("folder/nul"),
            Err(PathSafetyError::ReservedDeviceName("nul".to_string()))
        );
        assert_eq!(
            validate_archive_member_path("CON.txt"),
            Err(PathSafetyError::ReservedDeviceName("CON.txt".to_string()))
        );
        assert_eq!(
            validate_archive_member_path("folder/file.txt:stream"),
            Err(PathSafetyError::AlternateDataStream(
                "file.txt:stream".to_string()
            ))
        );
        assert_eq!(
            validate_archive_member_path("folder/file.txt "),
            Err(PathSafetyError::TrailingSpaceOrDot("file.txt ".to_string()))
        );
    }

    #[test]
    fn normalizes_safe_relative_paths() {
        assert_eq!(
            validate_archive_member_path("./docs\\reports/q1.pdf"),
            Ok(String::from("docs/reports/q1.pdf"))
        );
        let dest = Path::new("/tmp/extract");
        let target = validate_destination_containment(dest, "docs/sub/report.pdf").unwrap();
        assert_eq!(target, dest.join("docs/sub/report.pdf"));
    }

    #[test]
    fn enforces_bomb_ratio_size_and_depth_limits() {
        let limits = ResourceLimits::default();
        assert_eq!(validate_expansion_budget(1024, 10_240, 1, &limits), Ok(()));
        assert!(matches!(
            validate_expansion_budget(1024, 10_240, 4, &limits),
            Err(BombGuardError::DepthExceeded {
                depth: 4,
                max_depth: 3
            })
        ));
        assert!(matches!(
            validate_expansion_budget(10, 50_000, 1, &limits),
            Err(BombGuardError::ExpansionRatioExceeded { .. })
        ));
        assert!(matches!(
            validate_expansion_budget(
                limits.max_uncompressed_bytes,
                limits.max_uncompressed_bytes + 1,
                1,
                &limits
            ),
            Err(BombGuardError::UncompressedSizeExceeded { .. })
        ));
    }

    #[test]
    fn streaming_expansion_guard_tracks_and_enforces_budget() {
        let limits = ResourceLimits::default();
        let mut guard = StreamingExpansionGuard::new(&limits, 1000, 1).unwrap();
        assert_eq!(guard.observe_chunk(5000), Ok(()));
        assert_eq!(guard.total_uncompressed(), 5000);
        assert_eq!(guard.current_ratio(), 5);

        // Exceeding 100:1 ratio ceiling
        assert!(matches!(
            guard.observe_chunk(200_000),
            Err(BombGuardError::ExpansionRatioExceeded { .. })
        ));
    }

    #[test]
    fn xml_security_rejects_billion_laughs_and_xxe() {
        let limits = ResourceLimits::default();

        let safe_svg =
            b"<svg xmlns=\"http://www.w3.org/2000/svg\"><rect width=\"100\" height=\"100\"/></svg>";
        let res = validate_xml_svg_security(safe_svg, &limits).unwrap();
        assert_eq!(res.entity_count, 0);
        assert_eq!(res.max_element_depth, 1);

        let nested_svg = b"<svg><g id=\"layer1\"><rect width=\"10\" height=\"10\"/></g></svg>";
        let res_nested = validate_xml_svg_security(nested_svg, &limits).unwrap();
        assert_eq!(res_nested.max_element_depth, 2);

        let billion_laughs = b"<?xml version=\"1.0\"?>\n<!DOCTYPE lolz [\n <!ENTITY lol \"lol\">\n <!ENTITY lol2 \"&lol;&lol;\">\n]>\n<lolz>&lol2;</lolz>";
        let err = validate_xml_svg_security(billion_laughs, &limits).unwrap_err();
        assert_eq!(err.diagnostic.code, ErrorCode::SecBomb);

        let xxe = b"<?xml version=\"1.0\"?>\n<!DOCTYPE foo [\n<!ENTITY xxe SYSTEM \"file:///etc/passwd\">\n]>\n<foo>&xxe;</foo>";
        let err = validate_xml_svg_security(xxe, &limits).unwrap_err();
        assert_eq!(err.diagnostic.code, ErrorCode::SecTraversal);
    }

    #[test]
    fn security_errors_convert_to_canonical_file_fusion_errors() {
        let trav = FileFusionError::from(PathSafetyError::ParentTraversal);
        assert_eq!(trav.diagnostic.code, ErrorCode::SecTraversal);
        assert_eq!(trav.exit_code(), CliExitCode::SecurityRejection);

        let bomb = FileFusionError::from(BombGuardError::DepthExceeded {
            depth: 5,
            max_depth: 3,
        });
        assert_eq!(bomb.diagnostic.code, ErrorCode::SecBomb);
        assert_eq!(bomb.exit_code(), CliExitCode::SecurityRejection);
    }

    #[test]
    fn magic_byte_output_validator_accepts_valid_png_and_rejects_corrupt_or_empty()
    -> Result<(), Box<dyn std::error::Error>> {
        let dir =
            std::env::temp_dir().join(format!("filefusion_val_staged_{}", std::process::id()));
        if dir.exists() {
            fs::remove_dir_all(&dir)?;
        }
        fs::create_dir_all(&dir)?;

        let validator = MagicByteOutputValidator;
        let limits = ResourceLimits::default();

        let valid_png = dir.join("ok.tmp");
        fs::write(&valid_png, b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR")?;
        let ok = validator.validate_staged(&valid_png, FormatId::Png, &limits)?;
        assert!(ok.valid);

        let mismatch = validator.validate_staged(&valid_png, FormatId::Pdf, &limits);
        assert!(mismatch.is_err());
        if let Err(err) = mismatch {
            assert_eq!(err.diagnostic.code, ErrorCode::FmtCorrupt);
        }

        let empty = dir.join("empty.tmp");
        fs::write(&empty, b"")?;
        assert!(
            validator
                .validate_staged(&empty, FormatId::Png, &limits)
                .is_err()
        );

        let _ = fs::remove_dir_all(&dir);
        Ok(())
    }

    #[test]
    fn license_expression_validator_accepts_permissive_and_rejects_copyleft() {
        assert!(validate_license_expression("MIT").is_ok());
        assert!(validate_license_expression("Apache-2.0").is_ok());
        assert!(validate_license_expression("MIT OR Apache-2.0").is_ok());
        assert!(validate_license_expression("Apache-2.0 / MIT").is_ok());
        assert!(validate_license_expression("BSD-3-Clause").is_ok());
        assert!(validate_license_expression("MPL-2.0").is_ok());
        assert!(validate_license_expression("CC0-1.0").is_ok());
        assert!(validate_license_expression("(Apache-2.0 OR MIT) AND BSD-3-Clause").is_ok());
        assert!(validate_license_expression("(MIT OR Apache-2.0) AND Unicode-3.0").is_ok());
        assert!(
            validate_license_expression("Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT")
                .is_ok()
        );

        // Rejection of copyleft
        let gpl = validate_license_expression("GPL-3.0");
        assert!(gpl.is_err());
        if let Err(LicenseSafetyError::CopyleftContamination { license }) = gpl {
            assert_eq!(license, "GPL-3.0");
        } else {
            panic!("expected copyleft contamination");
        }

        let agpl = validate_license_expression("AGPL-3.0-only");
        assert!(agpl.is_err());

        // Rejection of unknown / proprietary
        let unknown = validate_license_expression("Proprietary-Commercial-Only");
        assert!(unknown.is_err());
    }

    #[test]
    fn audit_packages_and_sbom_generation_cyclonedx_and_spdx() {
        let pkgs = vec![
            PackageLicenseRecord::new("file-core", "0.1.0", "Apache-2.0 OR MIT", true),
            PackageLicenseRecord::new("blake3", "1.8.8", "CC0-1.0 OR Apache-2.0", false),
            PackageLicenseRecord::new("zstd", "0.14.0", "MIT", false),
        ];

        let audit = audit_packages(&pkgs);
        assert!(audit.is_compliant);
        assert_eq!(audit.total_packages, 3);
        assert_eq!(audit.unapproved_packages, Vec::new());

        let cdx = generate_cyclonedx_sbom(&pkgs, "test-uuid-1234", "2026-11-29T00:00:00Z");
        assert_eq!(cdx["bomFormat"], "CycloneDX");
        assert_eq!(cdx["specVersion"], "1.5");
        let comps = cdx["components"].as_array().expect("components array");
        assert_eq!(comps.len(), 3);
        assert_eq!(comps[1]["name"], "blake3");
        assert_eq!(comps[1]["purl"], "pkg:cargo/blake3@1.8.8");

        let spdx = generate_spdx_sbom(&pkgs, "2026-11-29T00:00:00Z");
        assert_eq!(spdx["spdxVersion"], "SPDX-2.3");
        let spdx_pkgs = spdx["packages"].as_array().expect("packages array");
        // Root package + 3 dependencies = 4
        assert_eq!(spdx_pkgs.len(), 4);
    }
}
