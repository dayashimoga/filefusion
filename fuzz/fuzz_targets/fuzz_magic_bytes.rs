#![no_main]

use libfuzzer_sys::fuzz_target;
use file_core::detect_signature_from_bytes;

fuzz_target!(|data: &[u8]| {
    // Magic byte detection must never panic on arbitrary byte inputs
    let _ = detect_signature_from_bytes(data);
});
