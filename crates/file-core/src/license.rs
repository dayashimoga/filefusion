//! Offline license key verification and modular commercial feature gates (`18.1.1`).
//!
//! Strictly local-first: zero telemetry, zero network calls, zero phone-home behavior.
//! Supports canonical `FFLIC1.<base64url-toml-claims>.<sig-hex>` envelopes verified
//! via a pluggable [`LicenseSignatureVerifier`] (defaulting to keyed `BLAKE3` MAC using
//! existing workspace crypto; `Ed25519` drops directly into the same trait once approved).

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// Envelope prefix identifying `FileFusion` offline license tokens.
pub const LICENSE_ENVELOPE_PREFIX: &str = "FFLIC1";

/// Commercial licensing tier (`Stage 18` / `Stage 19`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LicenseTier {
    /// Free local tier covering inspection and core single-file transforms.
    CoreFree,
    /// Standalone / add-on tier unlocking the 5-stage local Document Restoration pipeline.
    RestoreAddon,
    /// Individual creator tier unlocking PDF Studio, Privacy Vault, and Batch Workflows.
    Pro,
    /// Multi-seat team tier unlocking Pro, Document Restoration, and shared recipes.
    Teams,
    /// Organization tier unlocking all modules including REST API Engine and enterprise seats.
    Enterprise,
    /// Headless server/automation tier for REST API & CI engine licensing.
    EngineApi,
}

/// Standalone sellable feature module decoupled behind offline entitlements.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FeatureModule {
    /// Magic-byte inspection, entropy, digests, spoof checks.
    CoreInspection,
    /// Single-file compress/convert basics.
    BasicTransform,
    /// Standalone PDF Studio (merge, split, OCR, watermark, sign).
    PdfStudio,
    /// 5-stage local Intelligent Document Restoration pipeline (`Stage 16`).
    DocumentRestore,
    /// Sanitize & Lock Privacy Vault (EXIF scrub, bomb quarantine, `.ffenc`).
    SanitizeVault,
    /// Multi-step visual DAG workflows & scheduled batch queues.
    BatchWorkflows,
    /// Axum REST API / headless engine server.
    RestApi,
}

impl LicenseTier {
    /// Returns default modules granted to this tier when no custom module list overrides it.
    #[must_use]
    pub fn default_modules(self) -> BTreeSet<FeatureModule> {
        let mut set = BTreeSet::new();
        set.insert(FeatureModule::CoreInspection);
        set.insert(FeatureModule::BasicTransform);
        match self {
            Self::CoreFree => {}
            Self::RestoreAddon => {
                set.insert(FeatureModule::DocumentRestore);
            }
            Self::Pro => {
                set.insert(FeatureModule::PdfStudio);
                set.insert(FeatureModule::SanitizeVault);
                set.insert(FeatureModule::BatchWorkflows);
            }
            Self::Teams => {
                set.insert(FeatureModule::PdfStudio);
                set.insert(FeatureModule::DocumentRestore);
                set.insert(FeatureModule::SanitizeVault);
                set.insert(FeatureModule::BatchWorkflows);
            }
            Self::Enterprise => {
                set.insert(FeatureModule::PdfStudio);
                set.insert(FeatureModule::DocumentRestore);
                set.insert(FeatureModule::SanitizeVault);
                set.insert(FeatureModule::BatchWorkflows);
                set.insert(FeatureModule::RestApi);
            }
            Self::EngineApi => {
                set.insert(FeatureModule::BatchWorkflows);
                set.insert(FeatureModule::RestApi);
            }
        }
        set
    }
}

/// Canonical offline license claims serialized inside a signed `FFLIC1` envelope.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LicenseClaims {
    /// Unique license identifier (e.g. `"FF-PRO-2026-0001"`).
    pub license_id: String,
    /// Licensee organization or individual name.
    pub holder: String,
    /// Commercial tier granted by this license.
    pub tier: LicenseTier,
    /// Signature algorithm tag (`"ed25519"` or `"blake3-mac"`).
    pub algorithm: String,
    /// Optional explicit module grants overriding tier defaults.
    #[serde(default)]
    pub modules: Vec<FeatureModule>,
    /// Unix timestamp (seconds) when the license was issued.
    pub issued_unix_secs: u64,
    /// Optional Unix timestamp (seconds) when the license expires (`None` = perpetual).
    #[serde(default)]
    pub expires_unix_secs: Option<u64>,
    /// Maximum authorized seats (`>= 1`).
    #[serde(default = "default_seats")]
    pub max_seats: u32,
}

const fn default_seats() -> u32 {
    1
}

/// Resolved runtime entitlements returned to UI and CLI callers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LicenseEntitlements {
    /// Effective active tier.
    pub tier: LicenseTier,
    /// Verification outcome status.
    pub status: LicenseVerificationStatus,
    /// Exact enabled feature module set.
    pub enabled_modules: BTreeSet<FeatureModule>,
    /// Licensed holder display name when valid.
    pub holder: Option<String>,
    /// Optional expiration timestamp when present.
    pub expires_unix_secs: Option<u64>,
    /// Human-readable status explanation (never leaks keys/secrets).
    pub message: String,
}

impl LicenseEntitlements {
    /// Free community fallback entitlements (always usable offline).
    #[must_use]
    pub fn community_free(status: LicenseVerificationStatus, message: impl Into<String>) -> Self {
        Self {
            tier: LicenseTier::CoreFree,
            status,
            enabled_modules: LicenseTier::CoreFree.default_modules(),
            holder: None,
            expires_unix_secs: None,
            message: message.into(),
        }
    }

    /// Returns `true` if `module` is unlocked by the active offline entitlements.
    #[must_use]
    pub fn has_module(&self, module: FeatureModule) -> bool {
        self.enabled_modules.contains(&module)
    }
}

/// Outcome of offline license verification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LicenseVerificationStatus {
    /// No license key configured; running on `CoreFree`.
    CommunityFree,
    /// Cryptographic signature verified and license is within validity window.
    Valid,
    /// Signature matched, but `now_unix_secs > expires_unix_secs`.
    Expired,
    /// Envelope decoded cleanly, but cryptographic signature failed verification.
    InvalidSignature,
    /// Envelope prefix, encoding, or TOML claims failed parsing.
    Malformed,
}

/// Pluggable offline signature verification contract (`ed25519-dalek` or `blake3` keyed MAC).
pub trait LicenseSignatureVerifier: Send + Sync {
    /// Expected algorithm identifier matching `LicenseClaims::algorithm`.
    fn algorithm_id(&self) -> &'static str;

    /// Verifies `signature_hex` against raw `payload` bytes in constant time.
    fn verify(&self, payload: &[u8], signature_hex: &str) -> bool;
}

/// Offline constant-time keyed `BLAKE3` MAC verifier built purely on existing `file-core` deps.
#[derive(Debug, Clone)]
pub struct Blake3KeyedLicenseVerifier {
    key: [u8; 32],
}

impl Blake3KeyedLicenseVerifier {
    /// Constructs a verifier from a 32-byte key.
    #[must_use]
    pub const fn new(key: [u8; 32]) -> Self {
        Self { key }
    }

    /// Produces a signed hex MAC for `payload`.
    #[must_use]
    pub fn sign_hex(&self, payload: &[u8]) -> String {
        blake3::keyed_hash(&self.key, payload).to_hex().to_string()
    }
}

impl LicenseSignatureVerifier for Blake3KeyedLicenseVerifier {
    fn algorithm_id(&self) -> &'static str {
        "blake3-mac"
    }

    fn verify(&self, payload: &[u8], signature_hex: &str) -> bool {
        let Some(provided) = decode_hex_32(signature_hex.trim()) else {
            return false;
        };
        let expected = *blake3::keyed_hash(&self.key, payload).as_bytes();
        constant_time_eq_32(&expected, &provided)
    }
}

/// Signs `claims` into an `FFLIC1.<b64url>.<sig>` offline token using `Blake3KeyedLicenseVerifier`.
///
/// # Errors
/// Returns an error string if TOML serialization fails.
pub fn issue_blake3_license_token(claims: &LicenseClaims, key: [u8; 32]) -> Result<String, String> {
    let raw = toml::to_string(claims).map_err(|e| format!("Failed to serialize claims: {e}"))?;
    let encoded = encode_base64url(raw.as_bytes());
    let sig = Blake3KeyedLicenseVerifier::new(key).sign_hex(raw.as_bytes());
    Ok(format!("{LICENSE_ENVELOPE_PREFIX}.{encoded}.{sig}"))
}

/// Verifies an `FFLIC1.<b64url>.<sig>` offline license key with zero network egress.
#[must_use]
pub fn verify_offline_license(
    token: Option<&str>,
    now_unix_secs: u64,
    verifier: &dyn LicenseSignatureVerifier,
) -> LicenseEntitlements {
    let Some(raw_token) = token.map(str::trim).filter(|t| !t.is_empty()) else {
        return LicenseEntitlements::community_free(
            LicenseVerificationStatus::CommunityFree,
            "Running on Core Free (offline, no telemetry).",
        );
    };

    let mut parts = raw_token.split('.');
    let (Some(prefix), Some(payload_b64), Some(sig_hex), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return LicenseEntitlements::community_free(
            LicenseVerificationStatus::Malformed,
            "Malformed license envelope (expected FFLIC1.<payload>.<signature>).",
        );
    };

    if prefix != LICENSE_ENVELOPE_PREFIX {
        return LicenseEntitlements::community_free(
            LicenseVerificationStatus::Malformed,
            "Unsupported license envelope prefix.",
        );
    }

    let Some(payload_bytes) = decode_base64url(payload_b64) else {
        return LicenseEntitlements::community_free(
            LicenseVerificationStatus::Malformed,
            "Invalid base64url license payload.",
        );
    };

    if !verifier.verify(&payload_bytes, sig_hex) {
        return LicenseEntitlements::community_free(
            LicenseVerificationStatus::InvalidSignature,
            "Offline license signature verification failed.",
        );
    }

    let Ok(payload_str) = std::str::from_utf8(&payload_bytes) else {
        return LicenseEntitlements::community_free(
            LicenseVerificationStatus::Malformed,
            "License payload is not valid UTF-8.",
        );
    };

    let Ok(claims) = toml::from_str::<LicenseClaims>(payload_str) else {
        return LicenseEntitlements::community_free(
            LicenseVerificationStatus::Malformed,
            "License claims failed schema validation.",
        );
    };

    if claims.algorithm != verifier.algorithm_id() {
        return LicenseEntitlements::community_free(
            LicenseVerificationStatus::InvalidSignature,
            format!(
                "License algorithm '{}' does not match verifier '{}'.",
                claims.algorithm,
                verifier.algorithm_id()
            ),
        );
    }

    if let Some(exp) = claims.expires_unix_secs
        && now_unix_secs > exp
    {
        return LicenseEntitlements {
            tier: LicenseTier::CoreFree,
            status: LicenseVerificationStatus::Expired,
            enabled_modules: LicenseTier::CoreFree.default_modules(),
            holder: Some(claims.holder),
            expires_unix_secs: Some(exp),
            message: "License expired; downgraded cleanly to Core Free.".to_string(),
        };
    }

    let enabled_modules = if claims.modules.is_empty() {
        claims.tier.default_modules()
    } else {
        claims.modules.into_iter().collect()
    };

    LicenseEntitlements {
        tier: claims.tier,
        status: LicenseVerificationStatus::Valid,
        enabled_modules,
        holder: Some(claims.holder),
        expires_unix_secs: claims.expires_unix_secs,
        message: "Offline license verified (zero telemetry).".to_string(),
    }
}

fn constant_time_eq_32(a: &[u8; 32], b: &[u8; 32]) -> bool {
    let mut diff = 0u8;
    for (&x, &y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

fn decode_hex_32(hex: &str) -> Option<[u8; 32]> {
    if hex.len() != 64 {
        return None;
    }
    let bytes = hex.as_bytes();
    let mut out = [0u8; 32];
    for (i, slot) in out.iter_mut().enumerate() {
        let hi = hex_val(bytes[i * 2])?;
        let lo = hex_val(bytes[i * 2 + 1])?;
        *slot = (hi << 4) | lo;
    }
    Some(out)
}

const fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

fn encode_base64url(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = usize::from(chunk[0]);
        let b1 = usize::from(*chunk.get(1).unwrap_or(&0));
        let b2 = usize::from(*chunk.get(2).unwrap_or(&0));
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(char::from(TABLE[(triple >> 18) & 0x3F]));
        out.push(char::from(TABLE[(triple >> 12) & 0x3F]));
        if chunk.len() > 1 {
            out.push(char::from(TABLE[(triple >> 6) & 0x3F]));
        }
        if chunk.len() > 2 {
            out.push(char::from(TABLE[triple & 0x3F]));
        }
    }
    out
}

fn decode_base64url(input: &str) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(input.len() * 3 / 4);
    let mut buf = 0u32;
    let mut bits = 0u32;
    for b in input.bytes() {
        if b == b'=' {
            break;
        }
        let val = match b {
            b'A'..=b'Z' => u32::from(b - b'A'),
            b'a'..=b'z' => u32::from(b - b'a' + 26),
            b'0'..=b'9' => u32::from(b - b'0' + 52),
            b'-' => 62,
            b'_' => 63,
            _ => return None,
        };
        buf = (buf << 6) | val;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            if let Ok(byte) = u8::try_from((buf >> bits) & 0xFF) {
                out.push(byte);
            }
        }
    }
    Some(out)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    const TEST_KEY: [u8; 32] = [0x42; 32];

    fn sample_claims(tier: LicenseTier, expires: Option<u64>) -> LicenseClaims {
        LicenseClaims {
            license_id: "FF-TEST-001".to_string(),
            holder: "Acme Corp".to_string(),
            tier,
            algorithm: "blake3-mac".to_string(),
            modules: Vec::new(),
            issued_unix_secs: 1_700_000_000,
            expires_unix_secs: expires,
            max_seats: 5,
        }
    }

    #[test]
    fn test_community_free_and_valid_pro_license() {
        let verifier = Blake3KeyedLicenseVerifier::new(TEST_KEY);
        let free = verify_offline_license(None, 1_700_000_100, &verifier);
        assert_eq!(free.status, LicenseVerificationStatus::CommunityFree);
        assert!(free.has_module(FeatureModule::CoreInspection));
        assert!(!free.has_module(FeatureModule::PdfStudio));

        let token = issue_blake3_license_token(&sample_claims(LicenseTier::Pro, None), TEST_KEY)
            .expect("issue token");
        let pro = verify_offline_license(Some(&token), 1_700_000_100, &verifier);
        assert_eq!(pro.status, LicenseVerificationStatus::Valid);
        assert_eq!(pro.tier, LicenseTier::Pro);
        assert!(pro.has_module(FeatureModule::PdfStudio));
        assert!(pro.has_module(FeatureModule::SanitizeVault));
        assert!(pro.has_module(FeatureModule::BatchWorkflows));
        assert!(!pro.has_module(FeatureModule::RestApi));
        assert!(!pro.has_module(FeatureModule::DocumentRestore));

        let restore_token =
            issue_blake3_license_token(&sample_claims(LicenseTier::RestoreAddon, None), TEST_KEY)
                .expect("issue restore token");
        let restore = verify_offline_license(Some(&restore_token), 1_700_000_100, &verifier);
        assert_eq!(restore.tier, LicenseTier::RestoreAddon);
        assert!(restore.has_module(FeatureModule::DocumentRestore));
        assert!(!restore.has_module(FeatureModule::PdfStudio));

        let teams_token =
            issue_blake3_license_token(&sample_claims(LicenseTier::Teams, None), TEST_KEY)
                .expect("issue teams token");
        let teams = verify_offline_license(Some(&teams_token), 1_700_000_100, &verifier);
        assert_eq!(teams.tier, LicenseTier::Teams);
        assert!(teams.has_module(FeatureModule::DocumentRestore));
        assert!(teams.has_module(FeatureModule::PdfStudio));
        assert!(!teams.has_module(FeatureModule::RestApi));
    }

    #[test]
    fn test_tampered_and_expired_licenses_downgrade_cleanly() {
        let verifier = Blake3KeyedLicenseVerifier::new(TEST_KEY);
        let token = issue_blake3_license_token(
            &sample_claims(LicenseTier::Enterprise, Some(1_700_001_000)),
            TEST_KEY,
        )
        .expect("issue");

        let expired = verify_offline_license(Some(&token), 1_700_002_000, &verifier);
        assert_eq!(expired.status, LicenseVerificationStatus::Expired);
        assert_eq!(expired.tier, LicenseTier::CoreFree);
        assert!(!expired.has_module(FeatureModule::RestApi));

        let wrong_verifier = Blake3KeyedLicenseVerifier::new([0x99; 32]);
        let invalid = verify_offline_license(Some(&token), 1_700_000_500, &wrong_verifier);
        assert_eq!(invalid.status, LicenseVerificationStatus::InvalidSignature);
        assert_eq!(invalid.tier, LicenseTier::CoreFree);
    }
}
