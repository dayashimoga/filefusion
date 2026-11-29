//! Decompression bomb protection and streaming expansion budget enforcement (`FR-SEC-001`, `NFR-SEC-001`).

use core::fmt;
use file_core::{ErrorCode, FileFusionError, ResourceLimits};
use serde::{Deserialize, Serialize};

/// Reasons a decompression or nested container payload violates [`ResourceLimits`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BombGuardError {
    /// Container nesting exceeded `max_archive_depth`.
    DepthExceeded {
        /// Observed nesting depth.
        depth: u8,
        /// Configured ceiling.
        max_depth: u8,
    },
    /// Uncompressed payload exceeded `max_uncompressed_bytes`.
    UncompressedSizeExceeded {
        /// Observed uncompressed bytes.
        bytes: u64,
        /// Configured ceiling.
        max_bytes: u64,
    },
    /// Compression ratio exceeded `max_expansion_ratio`.
    ExpansionRatioExceeded {
        /// Observed expansion ratio (`uncompressed / max(1, compressed)`).
        ratio: u64,
        /// Configured ceiling.
        max_ratio: u32,
    },
}

impl fmt::Display for BombGuardError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DepthExceeded { depth, max_depth } => {
                write!(f, "archive nesting depth {depth} exceeds limit {max_depth}")
            }
            Self::UncompressedSizeExceeded { bytes, max_bytes } => {
                write!(
                    f,
                    "uncompressed size {bytes} bytes exceeds limit {max_bytes}"
                )
            }
            Self::ExpansionRatioExceeded { ratio, max_ratio } => {
                write!(f, "expansion ratio {ratio}:1 exceeds ceiling {max_ratio}:1")
            }
        }
    }
}

impl std::error::Error for BombGuardError {}

impl From<BombGuardError> for FileFusionError {
    fn from(err: BombGuardError) -> Self {
        let msg = err.to_string();
        Self::new(ErrorCode::SecBomb, msg)
            .with_remediation(
                "Reject untrusted bomb payload or explicitly increase ResourceLimits if trusted.",
            )
            .with_source(err)
    }
}

/// Validates container depth, uncompressed size, and expansion ratio against [`ResourceLimits`].
///
/// # Errors
/// Returns [`BombGuardError`] if any resource ceiling is exceeded.
pub fn validate_expansion_budget(
    compressed_bytes: u64,
    uncompressed_bytes: u64,
    depth: u8,
    limits: &ResourceLimits,
) -> Result<(), BombGuardError> {
    if depth > limits.max_archive_depth {
        return Err(BombGuardError::DepthExceeded {
            depth,
            max_depth: limits.max_archive_depth,
        });
    }
    if uncompressed_bytes > limits.max_uncompressed_bytes {
        return Err(BombGuardError::UncompressedSizeExceeded {
            bytes: uncompressed_bytes,
            max_bytes: limits.max_uncompressed_bytes,
        });
    }
    if uncompressed_bytes > 0 {
        let denom = compressed_bytes.max(1);
        let ratio = uncompressed_bytes.div_ceil(denom);
        if ratio > u64::from(limits.max_expansion_ratio) {
            return Err(BombGuardError::ExpansionRatioExceeded {
                ratio,
                max_ratio: limits.max_expansion_ratio,
            });
        }
    }
    Ok(())
}

/// Stateful tracker that checks decompression budgets continuously on streaming chunk arrivals.
#[derive(Debug)]
pub struct StreamingExpansionGuard<'a> {
    limits: &'a ResourceLimits,
    compressed_bytes: u64,
    uncompressed_bytes: u64,
    depth: u8,
}

impl<'a> StreamingExpansionGuard<'a> {
    /// Initializes a streaming guard with initial compressed hint and nesting depth.
    ///
    /// # Errors
    /// Returns [`BombGuardError`] if depth already exceeds limits.
    pub fn new(
        limits: &'a ResourceLimits,
        compressed_bytes: u64,
        depth: u8,
    ) -> Result<Self, BombGuardError> {
        let guard = Self {
            limits,
            compressed_bytes: compressed_bytes.max(1),
            uncompressed_bytes: 0,
            depth,
        };
        validate_expansion_budget(guard.compressed_bytes, 0, depth, limits)?;
        Ok(guard)
    }

    /// Observes an additional chunk of uncompressed data, validating current budgets.
    ///
    /// # Errors
    /// Returns [`BombGuardError`] if cumulative bytes or expansion ratio exceeds configured limits.
    pub fn observe_chunk(&mut self, chunk_len: usize) -> Result<(), BombGuardError> {
        self.uncompressed_bytes = self.uncompressed_bytes.saturating_add(chunk_len as u64);
        validate_expansion_budget(
            self.compressed_bytes,
            self.uncompressed_bytes,
            self.depth,
            self.limits,
        )
    }

    /// Returns cumulative observed uncompressed bytes.
    #[must_use]
    pub fn total_uncompressed(&self) -> u64 {
        self.uncompressed_bytes
    }

    /// Returns current computed expansion ratio.
    #[must_use]
    pub fn current_ratio(&self) -> u64 {
        self.uncompressed_bytes.div_ceil(self.compressed_bytes)
    }
}
