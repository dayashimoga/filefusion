//! Property-based fuzz tests for `validation-engine` security primitives (`FR-SEC-001`, `NFR-SEC-001`).

#![forbid(unsafe_code)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::single_match_else
)]

use std::path::{Component, Path};

use file_core::ResourceLimits;
use proptest::prelude::*;
use validation_engine::{
    BombGuardError, StreamingExpansionGuard, is_reserved_dos_device, validate_archive_member_path,
    validate_destination_containment, validate_expansion_budget, validate_xml_svg_security,
};

proptest! {
    #![proptest_config(ProptestConfig::with_cases(500))]

    #[test]
    fn proptest_arbitrary_path_safety_invariants(raw in "\\PC*") {
        if let Ok(sanitized) = validate_archive_member_path(&raw) {
            // Invariant 1: Non-empty and trimmed
            prop_assert!(!sanitized.is_empty(), "sanitized path must not be empty");
            prop_assert!(!sanitized.starts_with('/'), "must not start with /: {sanitized}");
            prop_assert!(!sanitized.starts_with('\\'), "must not start with \\: {sanitized}");
            prop_assert!(!sanitized.starts_with("//"), "must not start with //: {sanitized}");

            // Invariant 2: No null bytes
            prop_assert!(!sanitized.contains('\0'), "must not contain null byte");

            // Invariant 3: No colons (NTFS ADS or drive letters)
            prop_assert!(!sanitized.contains(':'), "must not contain colon: {sanitized}");

            // Invariant 4: No parent traversal components
            for comp in Path::new(&sanitized).components() {
                match comp {
                    Component::Normal(seg) => {
                        let seg_str = seg.to_string_lossy();
                        let s = seg_str.as_ref();
                        let is_dotdot = s == "..";
                        let is_dot = s == ".";
                        prop_assert!(!is_dotdot, "component must not be ..");
                        prop_assert!(!is_dot, "component must not be .");

                        // Invariant 5: No trailing spaces or dots
                        let ends_space = s.ends_with(' ');
                        let ends_dot = s.ends_with('.');
                        prop_assert!(!ends_space, "segment must not end with space: {s}");
                        prop_assert!(!ends_dot, "segment must not end with dot: {s}");

                        // Invariant 6: No DOS reserved device names
                        let stem = s.split('.').next().unwrap_or(s);
                        let is_dos = is_reserved_dos_device(stem);
                        prop_assert!(!is_dos, "segment must not be reserved DOS device: {s}");
                    }
                    _ => {
                        prop_assert!(false, "unexpected non-normal path component");
                    }
                }
            }

            // Invariant 7: Destination containment succeeds
            let base = Path::new("H:/dest/extract");
            let target = validate_destination_containment(base, &raw);
            let is_ok = target.is_ok();
            prop_assert!(is_ok, "destination containment must succeed for valid path");
            if let Ok(path) = target {
                let starts = path.starts_with(base);
                prop_assert!(starts, "target must be contained within base");
            }
        }
    }

    #[test]
    fn proptest_arbitrary_expansion_budget_invariants(
        compressed in 0u64..10_000_000,
        uncompressed in 0u64..50_000_000,
        depth in 0u8..10,
        max_ratio in 1u32..500,
        max_bytes in 100u64..100_000_000,
        max_depth in 1u8..8,
    ) {
        let limits = ResourceLimits {
            max_expansion_ratio: max_ratio,
            max_uncompressed_bytes: max_bytes,
            max_archive_depth: max_depth,
            ..ResourceLimits::default()
        };

        let result = validate_expansion_budget(compressed, uncompressed, depth, &limits);

        if depth > max_depth {
            let is_depth = matches!(result, Err(BombGuardError::DepthExceeded { .. }));
            prop_assert!(is_depth);
        } else if uncompressed > max_bytes {
            let is_size = matches!(result, Err(BombGuardError::UncompressedSizeExceeded { .. }));
            prop_assert!(is_size);
        } else if uncompressed > 0 {
            let denom = compressed.max(1);
            let ratio = uncompressed.div_ceil(denom);
            if ratio > u64::from(max_ratio) {
                let is_ratio = matches!(result, Err(BombGuardError::ExpansionRatioExceeded { .. }));
                prop_assert!(is_ratio);
            } else {
                let is_ok = result.is_ok();
                prop_assert!(is_ok);
            }
        } else {
            let is_ok = result.is_ok();
            prop_assert!(is_ok);
        }
    }

    #[test]
    fn proptest_streaming_expansion_guard_fidelity(
        compressed in 1u64..100_000,
        chunks in prop::collection::vec(1usize..50_000, 1..20),
        max_ratio in 10u32..200,
    ) {
        let limits = ResourceLimits {
            max_expansion_ratio: max_ratio,
            max_uncompressed_bytes: 10_000_000,
            max_archive_depth: 3,
            ..ResourceLimits::default()
        };

        let Ok(mut guard) = StreamingExpansionGuard::new(&limits, compressed, 1) else {
            return Ok(());
        };

        let mut cumulative: u64 = 0;
        for chunk in chunks {
            cumulative = cumulative.saturating_add(chunk as u64);
            let expected_direct = validate_expansion_budget(compressed, cumulative, 1, &limits);
            let guard_res = guard.observe_chunk(chunk);

            prop_assert_eq!(guard.total_uncompressed(), cumulative);
            prop_assert_eq!(guard_res.is_ok(), expected_direct.is_ok());

            if guard_res.is_err() {
                break;
            }
        }
    }

    #[test]
    fn proptest_xml_security_never_panics(data in prop::collection::vec(any::<u8>(), 0..8192)) {
        let limits = ResourceLimits::default();
        let _ = validate_xml_svg_security(&data, &limits);
    }
}
