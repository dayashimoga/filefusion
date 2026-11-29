#![no_main]

use libfuzzer_sys::fuzz_target;
use file_core::ResourceLimits;
use validation_engine::validate_xml_svg_security;

fuzz_target!(|data: &[u8]| {
    let limits = ResourceLimits::default();
    let _ = validate_xml_svg_security(data, &limits);
});
