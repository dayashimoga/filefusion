//! Comprehensive adversarial security & malformed corpus integration test suite (`FR-SEC-001`, `FR-SEC-002`, `NFR-SEC-001`).

#![forbid(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs::{self, File};
use std::io::Write;
use std::path::PathBuf;

use compression_archive::container::extract_archive_safely;
use compression_archive::ffenc::{
    FfencCipherSuite, FfencKdfParams, decrypt_ffenc_bytes, encrypt_ffenc_bytes,
};
use file_core::{
    CliExitCode, ErrorCode, FileFusionError, FormatId, JobContext, OutputValidator, ResourceLimits,
    detect_signature_from_path,
};
use tar::{Builder as TarBuilder, Header as TarHeader};
use validation_engine::{
    BombGuardError, MagicByteOutputValidator, validate_expansion_budget, validate_xml_svg_security,
};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

struct TestEnv {
    root: PathBuf,
}

impl TestEnv {
    fn new(name: &str) -> Self {
        let root =
            std::env::temp_dir().join(format!("ff_sec_test_{}_{}", name, std::process::id()));
        if root.exists() {
            let _ = fs::remove_dir_all(&root);
        }
        fs::create_dir_all(&root).expect("failed creating test env dir");
        Self { root }
    }

    fn path(&self, rel: &str) -> PathBuf {
        self.root.join(rel)
    }
}

impl Drop for TestEnv {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

// ---------------------------------------------------------------------------
// 1. Path Traversal & Zip-Slip Adversarial Suite
// ---------------------------------------------------------------------------

#[test]
fn test_zip_slip_relative_dotdot_rejected() {
    let env = TestEnv::new("zip_slip_dotdot");
    let zip_path = env.path("traversal_dotdot.zip");
    let dest_dir = env.path("extracted");

    // Create a hostile ZIP with ../../ parent traversal entry
    {
        let file = File::create(&zip_path).expect("failed to create zip");
        let mut writer = ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        writer
            .start_file("../../evil_escaped.txt", options)
            .expect("start_file");
        writer
            .write_all(b"malicious payload")
            .expect("write payload");
        writer.finish().expect("finish zip");
    }

    let limits = ResourceLimits::default();
    let ctx = JobContext::new("sec_dotdot", limits);
    let res = extract_archive_safely(&zip_path, &dest_dir, &limits, &ctx);

    assert!(res.is_err(), "zip-slip relative traversal must be rejected");
    let err = res.unwrap_err();
    assert_eq!(err.diagnostic.code, ErrorCode::SecTraversal);
    assert_eq!(err.exit_code(), CliExitCode::SecurityRejection);

    // Verify zero file escape outside destination directory
    let outside_escape = env.root.parent().unwrap().join("evil_escaped.txt");
    assert!(
        !outside_escape.exists(),
        "malicious file must not be written outside extraction root"
    );
    let local_escape = env.root.join("evil_escaped.txt");
    assert!(
        !local_escape.exists(),
        "malicious file must not be written in test root"
    );
}

#[test]
fn test_zip_slip_backslash_traversal_rejected() {
    let env = TestEnv::new("zip_slip_backslash");
    let zip_path = env.path("traversal_backslash.zip");
    let dest_dir = env.path("extracted");

    {
        let file = File::create(&zip_path).expect("create zip");
        let mut writer = ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        writer
            .start_file("..\\..\\evil_backslash.txt", options)
            .expect("start_file");
        writer
            .write_all(b"malicious backslash payload")
            .expect("write payload");
        writer.finish().expect("finish");
    }

    let limits = ResourceLimits::default();
    let ctx = JobContext::new("sec_backslash", limits);
    let res = extract_archive_safely(&zip_path, &dest_dir, &limits, &ctx);

    assert!(
        res.is_err(),
        "zip-slip backslash traversal must be rejected"
    );
    let err = res.unwrap_err();
    assert_eq!(err.diagnostic.code, ErrorCode::SecTraversal);
}

#[test]
fn test_zip_slip_absolute_paths_rejected() {
    let env = TestEnv::new("zip_slip_absolute");
    let zip_path = env.path("traversal_absolute.zip");
    let dest_dir = env.path("extracted");

    {
        let file = File::create(&zip_path).expect("create zip");
        let mut writer = ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        writer
            .start_file("/etc/shadow_fake.txt", options)
            .expect("start_file");
        writer
            .write_all(b"root-relative attempt")
            .expect("write payload");
        writer.finish().expect("finish");
    }

    let limits = ResourceLimits::default();
    let ctx = JobContext::new("sec_abs", limits);
    let res = extract_archive_safely(&zip_path, &dest_dir, &limits, &ctx);

    assert!(res.is_err(), "absolute paths must be rejected");
    let err = res.unwrap_err();
    assert_eq!(err.diagnostic.code, ErrorCode::SecTraversal);
}

#[test]
fn test_zip_slip_drive_prefix_and_ntfs_ads_rejected() {
    let env = TestEnv::new("zip_slip_drive_ads");
    let zip_path = env.path("traversal_drive_ads.zip");
    let dest_dir = env.path("extracted");

    // 1. Drive prefix
    {
        let file = File::create(&zip_path).expect("create zip");
        let mut writer = ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        writer
            .start_file("C:\\Windows\\evil.dll", options)
            .expect("start_file");
        writer.write_all(b"drive injection").expect("write payload");
        writer.finish().expect("finish");
    }

    let limits = ResourceLimits::default();
    let ctx = JobContext::new("sec_drive", limits);
    let res = extract_archive_safely(&zip_path, &dest_dir, &limits, &ctx);
    assert!(res.is_err(), "drive prefix must be rejected");
    assert_eq!(res.unwrap_err().diagnostic.code, ErrorCode::SecTraversal);

    // 2. NTFS Alternate Data Stream (ADS)
    let ads_path = env.path("traversal_ads.zip");
    {
        let file = File::create(&ads_path).expect("create ads zip");
        let mut writer = ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        writer
            .start_file("folder/file.txt:stream", options)
            .expect("start_file ads");
        writer.write_all(b"hidden ads payload").expect("write ads");
        writer.finish().expect("finish ads");
    }

    let ctx_ads = JobContext::new("sec_ads", limits);
    let res_ads = extract_archive_safely(&ads_path, &dest_dir, &limits, &ctx_ads);
    assert!(res_ads.is_err(), "NTFS ADS path must be rejected");
    assert_eq!(
        res_ads.unwrap_err().diagnostic.code,
        ErrorCode::SecTraversal
    );
}

#[test]
fn test_zip_slip_reserved_dos_devices_and_trailing_characters_rejected() {
    let env = TestEnv::new("zip_slip_dos_devices");
    let limits = ResourceLimits::default();
    let dest_dir = env.path("extracted");

    // Test DOS reserved names: NUL, CON, AUX, COM1
    for dev in &["nul", "CON.txt", "aux.tar", "COM1.dat", "LPT2"] {
        let zip_path = env.path(&format!("dev_{dev}.zip"));
        {
            let file = File::create(&zip_path).expect("create dev zip");
            let mut writer = ZipWriter::new(file);
            let options =
                SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
            writer
                .start_file(format!("safe_dir/{dev}"), options)
                .expect("start_file");
            writer
                .write_all(b"dos device write")
                .expect("write payload");
            writer.finish().expect("finish");
        }

        let ctx = JobContext::new("sec_dos", limits);
        let res = extract_archive_safely(&zip_path, &dest_dir, &limits, &ctx);
        assert!(res.is_err(), "DOS device name `{dev}` must be rejected");
        assert_eq!(res.unwrap_err().diagnostic.code, ErrorCode::SecTraversal);
    }

    // Test trailing space / dot truncation
    let trailing_path = env.path("trailing_char.zip");
    {
        let file = File::create(&trailing_path).expect("create trailing zip");
        let mut writer = ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        writer
            .start_file("folder/malicious.exe ", options)
            .expect("start_file trailing");
        writer
            .write_all(b"trailing space payload")
            .expect("write payload");
        writer.finish().expect("finish");
    }
    let ctx_trail = JobContext::new("sec_trail", limits);
    let res_trailing = extract_archive_safely(&trailing_path, &dest_dir, &limits, &ctx_trail);
    assert!(
        res_trailing.is_err(),
        "trailing space segment must be rejected"
    );
    assert_eq!(
        res_trailing.unwrap_err().diagnostic.code,
        ErrorCode::SecTraversal
    );
}

#[test]
fn test_tar_slip_and_forbidden_symlinks_rejected() {
    let env = TestEnv::new("tar_security");
    let dest_dir = env.path("extracted");
    let limits = ResourceLimits::default();

    // 1. Tar slip with parent traversal
    let tar_slip = env.path("tar_slip.tar");
    {
        let file = File::create(&tar_slip).expect("create tar");
        let mut builder = TarBuilder::new(file);
        let mut header = TarHeader::new_gnu();
        let payload = b"tar slip evil content";
        let raw_name = b"../../evil_tar.txt\0";
        header.as_mut_bytes()[..raw_name.len()].copy_from_slice(raw_name);
        header.set_size(payload.len() as u64);
        header.set_mode(0o644);
        header.set_cksum();
        builder
            .append(&header, &payload[..])
            .expect("append raw tar");
        builder.finish().expect("finish tar");
    }

    let ctx_slip = JobContext::new("sec_tar_slip", limits);
    let res_slip = extract_archive_safely(&tar_slip, &dest_dir, &limits, &ctx_slip);
    assert!(res_slip.is_err(), "tar-slip must be rejected");
    assert_eq!(
        res_slip.unwrap_err().diagnostic.code,
        ErrorCode::SecTraversal
    );

    // 2. Tar symlink escape
    let tar_symlink = env.path("tar_symlink.tar");
    {
        let file = File::create(&tar_symlink).expect("create tar symlink");
        let mut builder = TarBuilder::new(file);
        let mut header = TarHeader::new_gnu();
        header.set_entry_type(tar::EntryType::Symlink);
        header.set_size(0);
        header.set_mode(0o777);
        builder
            .append_link(&mut header, "evil_link", "/etc/passwd")
            .expect("append link");
        builder.finish().expect("finish tar link");
    }

    let ctx_sym = JobContext::new("sec_tar_sym", limits);
    let res_sym = extract_archive_safely(&tar_symlink, &dest_dir, &limits, &ctx_sym);
    assert!(res_sym.is_err(), "tar symlink must be rejected");
    assert_eq!(
        res_sym.unwrap_err().diagnostic.code,
        ErrorCode::SecTraversal
    );
}

// ---------------------------------------------------------------------------
// 2. Decompression Bomb & Resource Ceiling Suite
// ---------------------------------------------------------------------------

#[test]
fn test_decompression_bomb_ratio_limit_enforced() {
    let env = TestEnv::new("bomb_ratio");
    let bomb_path = env.path("ratio_bomb.zip");
    let dest_dir = env.path("extracted");

    // Construct a zip bomb: 500 KB of zeroes compressed with Deflate down to ~500 bytes (ratio ~1000:1)
    {
        let file = File::create(&bomb_path).expect("create bomb zip");
        let mut writer = ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        writer
            .start_file("huge_zeroes.dat", options)
            .expect("start_file");
        let zeroes = vec![0u8; 500 * 1024];
        writer.write_all(&zeroes).expect("write zeroes");
        writer.finish().expect("finish bomb zip");
    }

    // Default max_expansion_ratio is 100:1. The payload is ~1000:1.
    let limits = ResourceLimits {
        max_expansion_ratio: 100,
        ..ResourceLimits::default()
    };
    let ctx = JobContext::new("sec_bomb_ratio", limits);
    let res = extract_archive_safely(&bomb_path, &dest_dir, &limits, &ctx);

    assert!(res.is_err(), "high-ratio zip bomb must be rejected");
    let err = res.unwrap_err();
    assert_eq!(err.diagnostic.code, ErrorCode::SecBomb);
    assert_eq!(err.exit_code(), CliExitCode::SecurityRejection);
}

#[test]
fn test_decompression_bomb_uncompressed_ceiling_enforced() {
    let env = TestEnv::new("bomb_uncompressed_ceiling");
    let bomb_path = env.path("uncompressed_ceiling.zip");
    let dest_dir = env.path("extracted");

    {
        let file = File::create(&bomb_path).expect("create zip");
        let mut writer = ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        writer
            .start_file("sample.dat", options)
            .expect("start_file");
        let data = vec![b'A'; 20_000];
        writer.write_all(&data).expect("write data");
        writer.finish().expect("finish");
    }

    // Ceiling set strictly below payload size
    let limits = ResourceLimits {
        max_uncompressed_bytes: 10_000,
        ..ResourceLimits::default()
    };
    let ctx = JobContext::new("sec_bomb_size", limits);
    let res = extract_archive_safely(&bomb_path, &dest_dir, &limits, &ctx);

    assert!(
        res.is_err(),
        "exceeding uncompressed byte ceiling must be rejected"
    );
    assert_eq!(res.unwrap_err().diagnostic.code, ErrorCode::SecBomb);
}

#[test]
fn test_nested_archive_depth_limit_enforced() {
    let limits = ResourceLimits {
        max_archive_depth: 3,
        ..ResourceLimits::default()
    };
    let err = validate_expansion_budget(1000, 10_000, 4, &limits).unwrap_err();
    assert!(matches!(
        err,
        BombGuardError::DepthExceeded {
            depth: 4,
            max_depth: 3
        }
    ));
    let ff_err = FileFusionError::from(err);
    assert_eq!(ff_err.diagnostic.code, ErrorCode::SecBomb);
}

// ---------------------------------------------------------------------------
// 3. XML / SVG Billion Laughs & XXE Suite
// ---------------------------------------------------------------------------

#[test]
fn test_xml_svg_billion_laughs_and_quadratic_expansion_rejected() {
    let limits = ResourceLimits::default();

    // Classical recursive Billion Laughs SVG
    let billion_laughs_svg = br#"<?xml version="1.0"?>
<!DOCTYPE svg [
 <!ELEMENT svg ANY>
 <!ENTITY lol "lol">
 <!ENTITY lol1 "&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;">
 <!ENTITY lol2 "&lol1;&lol1;&lol1;&lol1;&lol1;&lol1;&lol1;&lol1;&lol1;&lol1;">
 <!ENTITY lol3 "&lol2;&lol2;&lol2;&lol2;&lol2;&lol2;&lol2;&lol2;&lol2;&lol2;">
]>
<svg viewBox="0 0 100 100">&lol3;</svg>"#;

    let res = validate_xml_svg_security(billion_laughs_svg, &limits);
    assert!(
        res.is_err(),
        "Billion Laughs recursive entity SVG must be rejected"
    );
    assert_eq!(res.unwrap_err().diagnostic.code, ErrorCode::SecBomb);
}

#[test]
fn test_xml_svg_xxe_external_entities_rejected() {
    let limits = ResourceLimits::default();

    // XXE local file disclosure attempt
    let xxe_local_svg = br#"<?xml version="1.0"?>
<!DOCTYPE svg [
 <!ENTITY xxe SYSTEM "file:///etc/passwd">
]>
<svg>&xxe;</svg>"#;

    let res_local = validate_xml_svg_security(xxe_local_svg, &limits);
    assert!(res_local.is_err(), "XXE local file entity must be rejected");
    assert_eq!(
        res_local.unwrap_err().diagnostic.code,
        ErrorCode::SecTraversal
    );

    // XXE SSRF attempt
    let xxe_ssrf_svg = br#"<?xml version="1.0"?>
<!DOCTYPE svg [
 <!ENTITY xxe SYSTEM "http://169.254.169.254/latest/meta-data/">
]>
<svg>&xxe;</svg>"#;

    let res_ssrf = validate_xml_svg_security(xxe_ssrf_svg, &limits);
    assert!(res_ssrf.is_err(), "XXE SSRF entity must be rejected");
    assert_eq!(
        res_ssrf.unwrap_err().diagnostic.code,
        ErrorCode::SecTraversal
    );
}

#[test]
fn test_xml_svg_deep_nesting_bomb_rejected() {
    let limits = ResourceLimits {
        max_archive_depth: 2, // max element depth = 20
        ..ResourceLimits::default()
    };

    let mut deep_svg = String::from("<svg>");
    for _ in 0..40 {
        deep_svg.push_str("<g>");
    }
    deep_svg.push_str("<rect/>");
    for _ in 0..40 {
        deep_svg.push_str("</g>");
    }
    deep_svg.push_str("</svg>");

    let res = validate_xml_svg_security(deep_svg.as_bytes(), &limits);
    assert!(res.is_err(), "deep element nesting bomb must be rejected");
    assert_eq!(res.unwrap_err().diagnostic.code, ErrorCode::SecBomb);
}

#[test]
fn test_xml_svg_valid_clean_document_accepted() {
    let limits = ResourceLimits::default();
    let safe_svg = br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">
  <!-- Safe SVG comment -->
  <g id="layer1" fill="none" stroke="currentColor">
    <circle cx="50" cy="50" r="40" stroke-width="3" />
    <path d="M 30,50 L 50,70 L 70,30" />
  </g>
</svg>"#;

    let res = validate_xml_svg_security(safe_svg, &limits);
    assert!(res.is_ok(), "valid safe SVG must be accepted");
    let report = res.unwrap();
    assert_eq!(report.entity_count, 0);
    assert_eq!(report.max_element_depth, 2);
    assert!(!report.has_doctype);
}

// ---------------------------------------------------------------------------
// 4. Spoofing, Corruption & Cryptographic Tamper Suite
// ---------------------------------------------------------------------------

#[test]
fn test_extension_spoofing_detected_and_rejected() {
    let env = TestEnv::new("spoofing");
    let spoofed_path = env.path("innocent_avatar.png");

    // Write a PE executable header into a file named .png (requires >= 64 bytes for MZ detection)
    let mut pe_payload = vec![0u8; 128];
    pe_payload[0] = b'M';
    pe_payload[1] = b'Z';
    pe_payload[2] = 0x90;
    fs::write(&spoofed_path, pe_payload).expect("write spoofed");

    let sig = detect_signature_from_path(&spoofed_path).expect("detect sig");
    assert_eq!(sig.detected_format, FormatId::Executable);
    assert_eq!(sig.mime_type, "application/x-executable");
    assert!(sig.spoofing_mismatch);

    // Enforce spoofing policy returns SecSpoofed
    let spoof_res = file_core::enforce_spoofing_policy(&sig, true);
    assert!(spoof_res.is_err());
    assert_eq!(
        spoof_res.unwrap_err().diagnostic.code,
        ErrorCode::SecSpoofed
    );

    // OutputValidator must reject when expecting PNG
    let validator = MagicByteOutputValidator;
    let limits = ResourceLimits::default();
    let res = validator.validate_staged(&spoofed_path, FormatId::Png, &limits);

    assert!(
        res.is_err(),
        "spoofed executable must be rejected when expecting PNG"
    );
    assert_eq!(res.unwrap_err().diagnostic.code, ErrorCode::FmtCorrupt);
}

#[test]
fn test_truncated_and_corrupt_files_rejected() {
    let env = TestEnv::new("corrupt_files");
    let limits = ResourceLimits::default();
    let ctx = JobContext::new("sec_empty", limits);

    // 1. Zero-byte file
    let empty_path = env.path("empty.zip");
    fs::write(&empty_path, b"").expect("write empty");
    let res_empty = extract_archive_safely(&empty_path, &env.path("out"), &limits, &ctx);
    assert!(res_empty.is_err(), "empty archive must be rejected");

    // 2. Truncated ZIP header
    let trunc_path = env.path("truncated.zip");
    fs::write(&trunc_path, b"PK\x03").expect("write trunc");
    let ctx_trunc = JobContext::new("sec_trunc", limits);
    let res_trunc = extract_archive_safely(&trunc_path, &env.path("out"), &limits, &ctx_trunc);
    assert!(res_trunc.is_err(), "truncated archive must be rejected");
    assert!(matches!(
        res_trunc.unwrap_err().diagnostic.code,
        ErrorCode::FmtCorrupt | ErrorCode::FmtUnsupported
    ));
}

#[test]
fn test_ffenc_tampered_ciphertext_mac_verification_failure() {
    let limits = ResourceLimits::default();
    let passphrase = b"super_secure_passphrase_stage11";
    let plaintext = b"Classified FileFusion Payload to Protect";

    // Create valid container
    let container = encrypt_ffenc_bytes(
        plaintext,
        passphrase,
        FfencCipherSuite::Aes256Gcm,
        FfencKdfParams::default(),
    )
    .expect("encrypt");

    // Tamper with the ciphertext (flip one bit in the middle of payload)
    let mut tampered = container.clone();
    let tamper_idx = tampered.len() - 10;
    tampered[tamper_idx] ^= 0x01;

    let res = decrypt_ffenc_bytes(&tampered, passphrase, &limits);
    assert!(res.is_err(), "tampered ciphertext must fail authentication");
    let err = res.unwrap_err();
    assert_eq!(err.diagnostic.code, ErrorCode::FmtDrm);
}

#[test]
fn test_ffenc_corrupt_magic_or_salt_rejected() {
    let limits = ResourceLimits::default();
    let passphrase = b"super_secure_passphrase_stage11";
    let plaintext = b"Classified FileFusion Payload to Protect";

    let mut container = encrypt_ffenc_bytes(
        plaintext,
        passphrase,
        FfencCipherSuite::ChaCha20Poly1305,
        FfencKdfParams::default(),
    )
    .expect("encrypt");

    // Corrupt magic header (first 5 bytes)
    container[0] = b'X';
    container[1] = b'X';

    let res = decrypt_ffenc_bytes(&container, passphrase, &limits);
    assert!(res.is_err(), "corrupt magic header must be rejected");
    assert_eq!(res.unwrap_err().diagnostic.code, ErrorCode::FmtCorrupt);
}
