//! XML and SVG security hardening against Billion Laughs, quadratic blowup, and XXE (`FR-SEC-001`, `NFR-SEC-001`).

use file_core::{ErrorCode, FileFusionError, FileFusionResult, ResourceLimits};
use serde::{Deserialize, Serialize};

/// Maximum allowed element nesting depth in untrusted XML/SVG payloads.
pub const MAX_XML_ELEMENT_DEPTH: usize = 32;

/// Maximum allowed entity definitions in untrusted XML/SVG payloads.
pub const MAX_XML_ENTITIES: usize = 0;

/// Report detailing structural and security properties of scanned XML/SVG documents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct XmlSafetyReport {
    /// Number of entity declarations detected.
    pub entity_count: usize,
    /// Maximum observed element nesting depth.
    pub max_element_depth: usize,
    /// Whether a `<!DOCTYPE` preamble was present.
    pub has_doctype: bool,
    /// Total bytes scanned.
    pub bytes_scanned: usize,
}

/// Scans raw XML or SVG bytes for Billion Laughs (recursive entities), XXE, and nesting bombs.
///
/// # Errors
/// Returns [`ErrorCode::SecBomb`] if recursive/nested entities or nesting depth limits are exceeded.
/// Returns [`ErrorCode::SecTraversal`] if external entity definitions (`SYSTEM`, `PUBLIC`) are present.
#[allow(clippy::too_many_lines)]
pub fn validate_xml_svg_security(
    data: &[u8],
    limits: &ResourceLimits,
) -> FileFusionResult<XmlSafetyReport> {
    if data.len() as u64 > limits.max_uncompressed_bytes {
        return Err(FileFusionError::new(
            ErrorCode::SecBomb,
            format!(
                "XML/SVG document size ({} bytes) exceeds limit ({} bytes)",
                data.len(),
                limits.max_uncompressed_bytes
            ),
        )
        .with_remediation("Increase ResourceLimits::max_uncompressed_bytes if trusted."));
    }

    let Ok(text) = std::str::from_utf8(data) else {
        return validate_xml_svg_raw_bytes(data, limits);
    };

    let text_lower = text.to_ascii_lowercase();

    // 1. Check for XXE external entity keywords
    if (text_lower.contains("<!entity") || text_lower.contains("<!doctype"))
        && (text_lower.contains("system") || text_lower.contains("public"))
    {
        return Err(FileFusionError::new(
            ErrorCode::SecTraversal,
            "XML/SVG contains forbidden external entity declaration (XXE hazard)",
        )
        .with_remediation(
            "External entity declarations are rejected to protect host filesystem and network.",
        ));
    }

    // 2. Check for Billion Laughs / recursive entity references
    let mut entity_count = 0;
    if text_lower.contains("<!doctype") {
        let mut search_idx = 0;
        while let Some(pos) = text_lower[search_idx..].find("<!entity") {
            entity_count += 1;
            let entity_decl_start = search_idx + pos;
            if let Some(end_rel) = text_lower[entity_decl_start..].find('>') {
                let decl = &text_lower[entity_decl_start..entity_decl_start + end_rel];
                if decl.contains('&') && decl.contains(';') {
                    return Err(FileFusionError::new(
                        ErrorCode::SecBomb,
                        "XML/SVG contains recursive entity expansion (Billion Laughs bomb)",
                    )
                    .with_remediation(
                        "Recursive entity references are rejected to prevent exponential expansion bombs.",
                    ));
                }
                search_idx = entity_decl_start + end_rel + 1;
            } else {
                search_idx = entity_decl_start + 8;
            }
        }

        if entity_count > MAX_XML_ENTITIES {
            return Err(FileFusionError::new(
                ErrorCode::SecBomb,
                format!(
                    "XML/SVG contains {entity_count} custom entity declarations; ceiling is {MAX_XML_ENTITIES}"
                ),
            )
            .with_remediation("Custom DTD entity declarations are rejected in untrusted SVG/XML."));
        }
    }

    // 3. Scan element nesting depth
    let max_allowed_depth = MAX_XML_ELEMENT_DEPTH
        .min(limits.max_archive_depth as usize * 10)
        .max(10);
    let mut current_depth: usize = 0;
    let mut max_observed_depth: usize = 0;
    let mut in_comment = false;
    let mut in_cdata = false;

    let bytes = data;
    let mut i = 0;
    while i < bytes.len() {
        if in_comment {
            if i + 2 < bytes.len() && &bytes[i..i + 3] == b"-->" {
                in_comment = false;
                i += 3;
            } else {
                i += 1;
            }
            continue;
        }

        if in_cdata {
            if i + 2 < bytes.len() && &bytes[i..i + 3] == b"]]>" {
                in_cdata = false;
                i += 3;
            } else {
                i += 1;
            }
            continue;
        }

        if i + 3 < bytes.len() && &bytes[i..i + 4] == b"<!--" {
            in_comment = true;
            i += 4;
            continue;
        }

        if i + 8 < bytes.len() && &bytes[i..i + 9] == b"<![CDATA[" {
            in_cdata = true;
            i += 9;
            continue;
        }

        if bytes[i] == b'<' && i + 1 < bytes.len() {
            match bytes[i + 1] {
                b'?' | b'!' => {
                    while i < bytes.len() && bytes[i] != b'>' {
                        i += 1;
                    }
                }
                b'/' => {
                    current_depth = current_depth.saturating_sub(1);
                    while i < bytes.len() && bytes[i] != b'>' {
                        i += 1;
                    }
                }
                _ => {
                    let start = i;
                    while i < bytes.len() && bytes[i] != b'>' {
                        i += 1;
                    }
                    if i > start && i < bytes.len() {
                        let tag_slice = &bytes[start..=i];
                        let is_self_closing = tag_slice.ends_with(b"/>")
                            || (tag_slice.len() >= 2 && tag_slice[tag_slice.len() - 2] == b'/');
                        if !is_self_closing {
                            current_depth = current_depth.saturating_add(1);
                            if current_depth > max_observed_depth {
                                max_observed_depth = current_depth;
                            }
                            if current_depth > max_allowed_depth {
                                return Err(FileFusionError::new(
                                    ErrorCode::SecBomb,
                                    format!(
                                        "XML/SVG nesting depth {current_depth} exceeds limit {max_allowed_depth}"
                                    ),
                                )
                                .with_remediation(
                                    "Deeply nested XML/SVG structures are rejected to prevent parser stack overflow.",
                                ));
                            }
                        }
                    }
                }
            }
        }
        i += 1;
    }

    Ok(XmlSafetyReport {
        entity_count,
        max_element_depth: max_observed_depth,
        has_doctype: text_lower.contains("<!doctype"),
        bytes_scanned: data.len(),
    })
}

fn validate_xml_svg_raw_bytes(
    data: &[u8],
    limits: &ResourceLimits,
) -> FileFusionResult<XmlSafetyReport> {
    if data.len() as u64 > limits.max_uncompressed_bytes {
        return Err(FileFusionError::new(
            ErrorCode::SecBomb,
            "document size exceeds limit",
        ));
    }
    let lower_ascii: Vec<u8> = data.iter().map(u8::to_ascii_lowercase).collect();
    if lower_ascii.windows(8).any(|w| w == b"<!entity")
        && (lower_ascii.windows(6).any(|w| w == b"system")
            || lower_ascii.windows(6).any(|w| w == b"public"))
    {
        return Err(FileFusionError::new(
            ErrorCode::SecTraversal,
            "XML/SVG contains forbidden external entity declaration (XXE hazard)",
        ));
    }
    if lower_ascii.windows(8).any(|w| w == b"<!entity") && lower_ascii.contains(&b'&') {
        return Err(FileFusionError::new(
            ErrorCode::SecBomb,
            "XML/SVG contains recursive entity expansion (Billion Laughs bomb)",
        ));
    }
    Ok(XmlSafetyReport {
        entity_count: 0,
        max_element_depth: 0,
        has_doctype: lower_ascii.windows(9).any(|w| w == b"<!doctype"),
        bytes_scanned: data.len(),
    })
}
