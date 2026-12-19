//! Pure-Rust PDF true content redaction and vector annotations (`15.2.2`).
//!
//! - [`redact_pdf_literal_terms`]: replaces matching literal strings inside page
//!   content streams (`Tj` / `TJ` operators) and scrubs matching Info-dictionary
//!   entries rather than merely painting opaque rectangles over live text.
//! - [`apply_pdf_vector_annotations`]: appends real PDF `/Annots` dictionaries
//!   (`/Highlight`, `/Text`, `/Square`, `/Stamp`) to target pages.

use file_core::{ErrorCode, FileFusionError, FileFusionResult};
use lopdf::{Dictionary, Document, Object, StringFormat, dictionary};
use serde::{Deserialize, Serialize};

/// Supported PDF vector annotation subtypes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PdfAnnotationKind {
    /// Text highlight markup annotation (`/Highlight`).
    Highlight,
    /// Sticky note text annotation (`/Text`).
    Note,
    /// Rectangular vector shape annotation (`/Square`).
    Square,
    /// Rubber stamp annotation (`/Stamp`).
    Stamp,
}

impl PdfAnnotationKind {
    /// Returns the PDF `/Subtype` name for this annotation kind.
    #[must_use]
    pub const fn pdf_subtype(self) -> &'static [u8] {
        match self {
            Self::Highlight => b"Highlight",
            Self::Note => b"Text",
            Self::Square => b"Square",
            Self::Stamp => b"Stamp",
        }
    }
}

/// Vector annotation descriptor attached to a 1-indexed PDF page.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PdfVectorAnnotation {
    /// 1-indexed target page number.
    pub page: u32,
    /// PDF annotation subtype.
    pub kind: PdfAnnotationKind,
    /// Bounding rectangle `[llx, lly, urx, ury]` in PDF user-space points.
    pub rect: [f32; 4],
    /// Normalized RGB color (`0.0..=1.0`).
    pub color_rgb: [f32; 3],
    /// Annotation popup content / stamp label.
    pub label: String,
}

/// Redacts literal substrings directly from PDF page content streams (`Tj`/`TJ`)
/// and matching document Info metadata fields, returning `(redacted_bytes, hit_count)`.
///
/// # Errors
/// Returns [`ErrorCode::FmtCorrupt`] if `pdf_bytes` cannot be parsed or
/// [`ErrorCode::IntInvariant`] if the redacted document fails to serialize.
pub fn redact_pdf_literal_terms(
    pdf_bytes: &[u8],
    terms: &[&str],
) -> FileFusionResult<(Vec<u8>, usize)> {
    let clean_terms: Vec<String> = terms
        .iter()
        .map(|t| t.trim())
        .filter(|t| !t.is_empty())
        .map(ToOwned::to_owned)
        .collect();

    if clean_terms.is_empty() {
        return Ok((pdf_bytes.to_vec(), 0));
    }

    let mut doc = Document::load_mem(pdf_bytes).map_err(|err| {
        FileFusionError::new(
            ErrorCode::FmtCorrupt,
            format!("Failed to parse PDF for redaction: {err}"),
        )
    })?;

    let mut total_hits = 0usize;

    // 1. Scrub matching strings in Info dictionary.
    if let Ok(info_id) = doc.trailer.get(b"Info").and_then(Object::as_reference)
        && let Ok(Object::Dictionary(info_dict)) = doc.get_object_mut(info_id)
    {
        for (_key, val) in info_dict.iter_mut() {
            if let Object::String(bytes, fmt) = val {
                let text = String::from_utf8_lossy(bytes).into_owned();
                let (replaced, hits) = replace_terms(&text, &clean_terms);
                if hits > 0 {
                    *bytes = replaced.into_bytes();
                    *fmt = StringFormat::Literal;
                    total_hits += hits;
                }
            }
        }
    }

    // 2. Strip matching literal strings inside decoded page content streams.
    let page_ids: Vec<_> = doc.get_pages().into_values().collect();
    for page_id in page_ids {
        let Ok(raw_content) = doc.get_page_content(page_id) else {
            continue;
        };
        let Ok(mut content) = lopdf::content::Content::decode(&raw_content) else {
            continue;
        };
        let mut modified = false;
        for op in &mut content.operations {
            if op.operator == "Tj" || op.operator == "TJ" {
                for operand in &mut op.operands {
                    total_hits += redact_operand(operand, &clean_terms, &mut modified);
                }
            }
        }
        if modified && let Ok(encoded) = content.encode() {
            let _ = doc.change_page_content(page_id, encoded);
        }
    }

    let mut out = Vec::new();
    doc.save_to(&mut out).map_err(|err| {
        FileFusionError::new(
            ErrorCode::IntInvariant,
            format!("Failed to serialize redacted PDF: {err}"),
        )
    })?;

    Ok((out, total_hits))
}

fn redact_operand(operand: &mut Object, terms: &[String], modified: &mut bool) -> usize {
    match operand {
        Object::String(bytes, fmt) => {
            let text = String::from_utf8_lossy(bytes).into_owned();
            let (replaced, hits) = replace_terms(&text, terms);
            if hits > 0 {
                *bytes = replaced.into_bytes();
                *fmt = StringFormat::Literal;
                *modified = true;
            }
            hits
        }
        Object::Array(items) => {
            let mut sum = 0usize;
            for item in items {
                sum += redact_operand(item, terms, modified);
            }
            sum
        }
        _ => 0,
    }
}

fn replace_terms(input: &str, terms: &[String]) -> (String, usize) {
    let mut text = input.to_string();
    let mut hits = 0usize;
    for term in terms {
        let count = text.matches(term.as_str()).count();
        if count > 0 {
            let mask = "[REDACTED]".to_string();
            text = text.replace(term.as_str(), &mask);
            hits += count;
        }
    }
    (text, hits)
}

/// Appends real PDF `/Annots` vector dictionaries to the requested 1-indexed pages.
///
/// # Errors
/// Returns [`ErrorCode::FmtCorrupt`] if `pdf_bytes` cannot be parsed or
/// [`ErrorCode::IntInvariant`] if the annotated document fails to serialize.
pub fn apply_pdf_vector_annotations(
    pdf_bytes: &[u8],
    annotations: &[PdfVectorAnnotation],
) -> FileFusionResult<Vec<u8>> {
    if annotations.is_empty() {
        return Ok(pdf_bytes.to_vec());
    }

    let mut doc = Document::load_mem(pdf_bytes).map_err(|err| {
        FileFusionError::new(
            ErrorCode::FmtCorrupt,
            format!("Failed to parse PDF for annotations: {err}"),
        )
    })?;

    let pages = doc.get_pages();
    for ann in annotations {
        let Some(&page_id) = pages.get(&ann.page) else {
            continue;
        };
        let annot_dict: Dictionary = dictionary! {
            "Type" => "Annot",
            "Subtype" => Object::Name(ann.kind.pdf_subtype().to_vec()),
            "Rect" => vec![
                Object::Real(ann.rect[0]),
                Object::Real(ann.rect[1]),
                Object::Real(ann.rect[2]),
                Object::Real(ann.rect[3]),
            ],
            "C" => vec![
                Object::Real(ann.color_rgb[0].clamp(0.0, 1.0)),
                Object::Real(ann.color_rgb[1].clamp(0.0, 1.0)),
                Object::Real(ann.color_rgb[2].clamp(0.0, 1.0)),
            ],
            "Contents" => Object::string_literal(ann.label.as_str()),
        };
        let annot_id = doc.add_object(Object::Dictionary(annot_dict));

        if let Ok(Object::Dictionary(page_dict)) = doc.get_object_mut(page_id) {
            match page_dict.get_mut(b"Annots") {
                Ok(Object::Array(arr)) => arr.push(Object::Reference(annot_id)),
                _ => {
                    page_dict.set("Annots", Object::Array(vec![Object::Reference(annot_id)]));
                }
            }
        }
    }

    let mut out = Vec::new();
    doc.save_to(&mut out).map_err(|err| {
        FileFusionError::new(
            ErrorCode::IntInvariant,
            format!("Failed to serialize annotated PDF: {err}"),
        )
    })?;

    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::studio::build_simple_text_pdf_bytes;

    #[test]
    fn redacts_underlying_text_and_applies_vector_annotations()
    -> Result<(), Box<dyn std::error::Error>> {
        let src = build_simple_text_pdf_bytes(&["Confidential SSN 123-45-6789 Report"]);
        let (redacted, hits) = redact_pdf_literal_terms(&src, &["123-45-6789"])?;
        assert_eq!(hits, 1);

        let check_doc = Document::load_mem(&redacted)?;
        let text = check_doc.extract_text(&[1]).unwrap_or_default();
        assert!(!text.contains("123-45-6789"));
        assert!(text.contains("[REDACTED]"));

        let annotated = apply_pdf_vector_annotations(
            &redacted,
            &[PdfVectorAnnotation {
                page: 1,
                kind: PdfAnnotationKind::Highlight,
                rect: [72.0, 700.0, 300.0, 720.0],
                color_rgb: [1.0, 0.9, 0.2],
                label: "Verified redaction".to_string(),
            }],
        )?;
        let ann_doc = Document::load_mem(&annotated)?;
        let page_id = ann_doc.get_pages()[&1];
        let page_dict = ann_doc.get_dictionary(page_id)?;
        let annots = page_dict.get(b"Annots")?.as_array()?;
        assert_eq!(annots.len(), 1);
        Ok(())
    }
}
