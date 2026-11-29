//! Archive member path validation and traversal prevention (`FR-SEC-001`, `NFR-SEC-001`).

use core::fmt;
use std::path::{Component, Path, PathBuf};

use file_core::{ErrorCode, FileFusionError};
use serde::{Deserialize, Serialize};

/// Reasons an archive member path is rejected by the security gate.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum PathSafetyError {
    /// Member path was empty or whitespace-only.
    EmptyPath,
    /// Member path contained an embedded null byte.
    NullByte,
    /// Member path started with `/` or `\` (absolute or root-relative) or UNC prefix.
    AbsoluteOrRooted,
    /// Member path contained a Windows drive prefix (e.g. `C:`).
    DrivePrefix,
    /// Member path contained a `..` parent traversal segment.
    ParentTraversal,
    /// Member path contained a Windows reserved DOS device name (`CON`, `PRN`, `AUX`, `NUL`, `COM1..9`, `LPT1..9`).
    ReservedDeviceName(String),
    /// Member path contained a colon `:` (NTFS Alternate Data Stream or separator).
    AlternateDataStream(String),
    /// Member path segment had trailing spaces or dots (Win32 truncation vulnerability).
    TrailingSpaceOrDot(String),
}

impl fmt::Display for PathSafetyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyPath => write!(f, "archive member path cannot be empty"),
            Self::NullByte => write!(f, "archive member path contains a null byte"),
            Self::AbsoluteOrRooted => {
                write!(f, "archive member path cannot be absolute or UNC-rooted")
            }
            Self::DrivePrefix => write!(f, "archive member path cannot include a drive prefix"),
            Self::ParentTraversal => write!(f, "archive member path attempts parent traversal"),
            Self::ReservedDeviceName(dev) => write!(
                f,
                "archive member path contains Windows reserved device name `{dev}`"
            ),
            Self::AlternateDataStream(seg) => write!(
                f,
                "archive member path segment `{seg}` contains forbidden colon (NTFS Alternate Data Stream)"
            ),
            Self::TrailingSpaceOrDot(seg) => write!(
                f,
                "archive member path segment `{seg}` contains forbidden trailing space or dot"
            ),
        }
    }
}

impl std::error::Error for PathSafetyError {}

impl From<PathSafetyError> for FileFusionError {
    fn from(err: PathSafetyError) -> Self {
        let msg = err.to_string();
        Self::new(ErrorCode::SecTraversal, msg)
            .with_remediation(
                "Archive extraction aborted; inspect archive entries before retrying.",
            )
            .with_source(err)
    }
}

/// Checks if a path segment stem matches a reserved Windows DOS device name.
#[must_use]
pub fn is_reserved_dos_device(stem: &str) -> bool {
    matches!(
        stem.to_ascii_uppercase().as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

/// Validates and normalizes an untrusted archive member path (`FR-SEC-001`, `NFR-SEC-001`).
///
/// # Errors
/// Returns [`PathSafetyError`] if the path is empty, contains null bytes,
/// is rooted/absolute/UNC, carries a Windows drive prefix, uses `..` segments,
/// references reserved DOS devices, contains colons, or ends segments with spaces/dots.
pub fn validate_archive_member_path(raw: &str) -> Result<String, PathSafetyError> {
    if raw.is_empty() || raw.chars().all(char::is_whitespace) {
        return Err(PathSafetyError::EmptyPath);
    }
    if raw.contains('\0') {
        return Err(PathSafetyError::NullByte);
    }
    if raw.starts_with('/') || raw.starts_with('\\') {
        return Err(PathSafetyError::AbsoluteOrRooted);
    }

    let normalized = raw.replace('\\', "/");
    if normalized.starts_with("//") {
        return Err(PathSafetyError::AbsoluteOrRooted);
    }

    let mut parts = Vec::new();
    for (idx, segment) in normalized.split('/').enumerate() {
        if segment.is_empty() || segment == "." {
            continue;
        }
        if segment == ".." {
            return Err(PathSafetyError::ParentTraversal);
        }
        if segment.contains(':') {
            if idx == 0 && segment.len() == 2 {
                return Err(PathSafetyError::DrivePrefix);
            }
            return Err(PathSafetyError::AlternateDataStream(segment.to_string()));
        }
        if segment.ends_with(' ') || segment.ends_with('.') {
            return Err(PathSafetyError::TrailingSpaceOrDot(segment.to_string()));
        }

        let stem = segment.split('.').next().unwrap_or(segment);
        if is_reserved_dos_device(stem) {
            return Err(PathSafetyError::ReservedDeviceName(segment.to_string()));
        }

        parts.push(segment);
    }

    if parts.is_empty() {
        return Err(PathSafetyError::EmptyPath);
    }

    Ok(parts.join("/"))
}

/// Validates that an archive extraction target strictly remains contained within `dest_dir`.
///
/// # Errors
/// Returns [`PathSafetyError`] if path validation fails or any non-normal component is detected.
pub fn validate_destination_containment(
    dest_dir: &Path,
    raw_member_path: &str,
) -> Result<PathBuf, PathSafetyError> {
    let clean_rel = validate_archive_member_path(raw_member_path)?;
    for comp in Path::new(&clean_rel).components() {
        match comp {
            Component::Normal(_) => {}
            _ => return Err(PathSafetyError::ParentTraversal),
        }
    }
    Ok(dest_dir.join(clean_rel))
}
