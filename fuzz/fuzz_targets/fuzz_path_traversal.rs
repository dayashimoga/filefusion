#![no_main]

use libfuzzer_sys::fuzz_target;
use std::path::{Component, Path};
use validation_engine::{is_reserved_dos_device, validate_archive_member_path, validate_destination_containment};

fuzz_target!(|data: &[u8]| {
    if let Ok(raw) = std::str::from_utf8(data) {
        if let Ok(sanitized) = validate_archive_member_path(raw) {
            // Verify path invariants under fuzzing
            assert!(!sanitized.is_empty());
            assert!(!sanitized.starts_with('/'));
            assert!(!sanitized.starts_with('\\'));
            assert!(!sanitized.starts_with("//"));
            assert!(!sanitized.contains('\0'));
            assert!(!sanitized.contains(':'));

            for comp in Path::new(&sanitized).components() {
                if let Component::Normal(seg) = comp {
                    let s = seg.to_string_lossy();
                    assert_ne!(s, "..");
                    assert_ne!(s, ".");
                    assert!(!s.ends_with(' '));
                    assert!(!s.ends_with('.'));
                    let stem = s.split('.').next().unwrap_or(&s);
                    assert!(!is_reserved_dos_device(stem));
                } else {
                    panic!("non-normal component in sanitized path: {comp:?}");
                }
            }

            let base = Path::new("/var/data/extract");
            if let Ok(target) = validate_destination_containment(base, raw) {
                assert!(target.starts_with(base));
            }
        }
    }
});
