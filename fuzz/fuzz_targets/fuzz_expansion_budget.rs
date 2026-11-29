#![no_main]

use libfuzzer_sys::fuzz_target;
use file_core::ResourceLimits;
use validation_engine::validate_expansion_budget;

fuzz_target!(|data: &[u8]| {
    if data.len() >= 24 {
        let compressed = u64::from_le_bytes(data[0..8].try_into().unwrap_or([0; 8]));
        let uncompressed = u64::from_le_bytes(data[8..16].try_into().unwrap_or([0; 8]));
        let depth = data[16];
        let max_ratio = u32::from_le_bytes(data[17..21].try_into().unwrap_or([100, 0, 0, 0])).max(1);
        let max_depth = data[21].max(1);

        let limits = ResourceLimits {
            max_expansion_ratio: max_ratio,
            max_uncompressed_bytes: 100_000_000,
            max_archive_depth: max_depth,
            ..ResourceLimits::default()
        };

        let _ = validate_expansion_budget(compressed, uncompressed, depth, &limits);
    }
});
