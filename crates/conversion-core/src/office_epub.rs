//! Pure-Rust Tier 1 native conversion engines for `OOXML` (`DOCX`, `XLSX`),
//! `OpenDocument` (`ODT`, `ODS`), and `EPUB` 2/3 containers (`FR-DOC-002`..`003`, `FR-SEC-001`).

use std::collections::HashMap;
use std::fmt::Write as _;

use compression_office::{
    extract_visible_xml_text, is_optimizable_xml_entry, read_validated_zip_entries,
    write_office_container_entries,
};
use file_core::{
    ErrorCode, FileFusionError, FileFusionResult, FormatId, JobContext, ResourceLimits,
};
use lopdf::{Document, Object, ObjectId, Stream, dictionary};
use serde_json::{Map, Value};

use crate::markup::{
    BlockNode, InlineNode, MarkupDocument, escape_html_text, flatten_inlines_plain,
    parse_markup_document, render_markup_document,
};
use crate::tabular::{convert_structured_data, parse_structured_value};

/// Returns `true` for container-based document formats (`Docx`, `Xlsx`, `Odt`, `Ods`, `Epub`)
/// supported by pure-Rust Tier 1 container conversion.
#[must_use]
pub const fn is_native_office_or_epub(fmt: FormatId) -> bool {
    matches!(
        fmt,
        FormatId::Docx | FormatId::Xlsx | FormatId::Odt | FormatId::Ods | FormatId::Epub
    )
}

/// Returns `true` for spreadsheet/workbook formats (`Xlsx`, `Ods`).
#[must_use]
pub const fn is_spreadsheet_format(fmt: FormatId) -> bool {
    matches!(fmt, FormatId::Xlsx | FormatId::Ods)
}

/// Converts between `Xlsx`, `Ods`, and structured/tabular formats (`Csv`, `Json`, `Yaml`, `Xml`,
/// `Markdown`, `Html`, `PlainText`) without spawning external binaries.
///
/// # Errors
/// Returns [`FileFusionError`] on ZIP corruption, Zip-Slip/bomb violations, invalid XML, or
/// unsupported source/target pairs.
pub fn convert_spreadsheet_container(
    raw_bytes: &[u8],
    source: FormatId,
    target: FormatId,
    strip_metadata: bool,
    limits: &ResourceLimits,
    ctx: &JobContext,
) -> FileFusionResult<Vec<u8>> {
    ctx.check_cancelled()?;
    let rows = match source {
        FormatId::Xlsx => parse_xlsx_rows(raw_bytes, limits, ctx)?,
        FormatId::Ods => parse_ods_rows(raw_bytes, limits, ctx)?,
        FormatId::Csv | FormatId::Json | FormatId::Yaml | FormatId::Xml => {
            let text = std::str::from_utf8(raw_bytes).map_err(|err| {
                FileFusionError::new(
                    ErrorCode::FmtCorrupt,
                    format!("spreadsheet source text is invalid UTF-8: {err}"),
                )
            })?;
            let val = parse_structured_value(text, source)?;
            value_to_string_matrix(&val)
        }
        other => {
            return Err(FileFusionError::new(
                ErrorCode::FmtUnsupported,
                format!("unsupported spreadsheet conversion source {other:?}"),
            ));
        }
    };

    match target {
        FormatId::Xlsx => build_xlsx_container(&rows, strip_metadata, ctx),
        FormatId::Ods => build_ods_container(&rows, strip_metadata, ctx),
        FormatId::Csv => Ok(matrix_to_csv_string(&rows).into_bytes()),
        FormatId::Json
        | FormatId::Yaml
        | FormatId::Xml
        | FormatId::Markdown
        | FormatId::Html
        | FormatId::PlainText => {
            let csv = matrix_to_csv_string(&rows);
            let converted = convert_structured_data(&csv, FormatId::Csv, target, strip_metadata)?;
            Ok(converted.into_bytes())
        }
        other => Err(FileFusionError::new(
            ErrorCode::FmtUnsupported,
            format!("unsupported spreadsheet conversion target {other:?}"),
        )),
    }
}

/// Converts between prose document/ebook containers (`Docx`, `Odt`, `Epub`) and markup formats
/// (`Markdown`, `Html`, `PlainText`) natively in pure Rust (`FR-DOC-002`..`003`).
///
/// # Errors
/// Returns [`FileFusionError`] on container security failure, invalid ZIP/XML, or unsupported route.
pub fn convert_document_container(
    raw_bytes: &[u8],
    source: FormatId,
    target: FormatId,
    strip_metadata: bool,
    limits: &ResourceLimits,
    ctx: &JobContext,
) -> FileFusionResult<Vec<u8>> {
    ctx.check_cancelled()?;
    let doc = match source {
        FormatId::Docx => parse_docx_document(raw_bytes, limits, ctx)?,
        FormatId::Odt => parse_odt_document(raw_bytes, limits, ctx)?,
        FormatId::Epub => parse_epub_document(raw_bytes, limits, ctx)?,
        FormatId::Markdown | FormatId::Html | FormatId::PlainText => {
            let text = std::str::from_utf8(raw_bytes).map_err(|err| {
                FileFusionError::new(
                    ErrorCode::FmtCorrupt,
                    format!("document source text is invalid UTF-8: {err}"),
                )
            })?;
            parse_markup_document(text, source)?
        }
        other => {
            return Err(FileFusionError::new(
                ErrorCode::FmtUnsupported,
                format!("unsupported document container source {other:?}"),
            ));
        }
    };

    match target {
        FormatId::Docx => build_docx_container(&doc, strip_metadata, ctx),
        FormatId::Odt => build_odt_container(&doc, strip_metadata, ctx),
        FormatId::Epub => build_epub_container(&doc, strip_metadata, ctx),
        FormatId::Markdown | FormatId::Html | FormatId::PlainText => {
            render_markup_document(&doc, target, strip_metadata).map(String::into_bytes)
        }
        FormatId::Pdf => build_pdf_document(&doc, strip_metadata, ctx),
        other => Err(FileFusionError::new(
            ErrorCode::FmtUnsupported,
            format!("unsupported document container target {other:?}"),
        )),
    }
}

/// Inspects a ZIP container's textual/XML markup to estimate [`crate::preflight::StructuralInventory`]
/// before or after OOXML/ODF/EPUB conversion (`FR-FID-001`).
#[must_use]
pub fn extract_container_markdown_preview(
    raw_bytes: &[u8],
    format: FormatId,
    limits: &ResourceLimits,
    ctx: &JobContext,
) -> Option<String> {
    let doc = match format {
        FormatId::Docx => parse_docx_document(raw_bytes, limits, ctx).ok()?,
        FormatId::Odt => parse_odt_document(raw_bytes, limits, ctx).ok()?,
        FormatId::Epub => parse_epub_document(raw_bytes, limits, ctx).ok()?,
        _ => return None,
    };
    render_markup_document(&doc, FormatId::Markdown, true).ok()
}

// =========================================================================
// XLSX & ODS Parsers / Builders
// =========================================================================

fn find_zip_entry_text<'a>(entries: &'a [(String, Vec<u8>)], name: &str) -> Option<&'a str> {
    entries
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(name))
        .and_then(|(_, v)| std::str::from_utf8(v).ok())
}

fn parse_xlsx_rows(
    raw_zip: &[u8],
    limits: &ResourceLimits,
    ctx: &JobContext,
) -> FileFusionResult<Vec<Vec<String>>> {
    let entries = read_validated_zip_entries(raw_zip, limits, ctx)?;
    reject_xml_entity_bombs(&entries)?;

    let shared_strings = find_zip_entry_text(&entries, "xl/sharedStrings.xml")
        .map(parse_xlsx_shared_strings)
        .unwrap_or_default();

    let Some(sheet_xml) = entries
        .iter()
        .find(|(k, _)| {
            k.to_ascii_lowercase().starts_with("xl/worksheets/sheet")
                && std::path::Path::new(k)
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("xml"))
        })
        .and_then(|(_, v)| std::str::from_utf8(v).ok())
    else {
        return Err(FileFusionError::new(
            ErrorCode::FmtCorrupt,
            "XLSX container is missing worksheet XML",
        ));
    };

    let mut rows = Vec::new();
    for row_inner in iter_xml_blocks(sheet_xml, "row") {
        let mut cells: Vec<String> = Vec::new();
        for (cell_attrs, cell_inner) in iter_xml_tags_with_attrs(row_inner, "c") {
            let cell_ref = extract_attr_value(cell_attrs, "r").unwrap_or_default();
            let cell_type = extract_attr_value(cell_attrs, "t").unwrap_or_default();
            let val = if cell_type == "inlineStr" {
                iter_xml_blocks(cell_inner, "t")
                    .map(decode_xml_entities_basic)
                    .collect::<String>()
            } else {
                let raw_v = iter_xml_blocks(cell_inner, "v")
                    .next()
                    .map(decode_xml_entities_basic)
                    .unwrap_or_default();
                if cell_type == "s" {
                    raw_v
                        .trim()
                        .parse::<usize>()
                        .ok()
                        .and_then(|idx| shared_strings.get(idx).cloned())
                        .unwrap_or(raw_v)
                } else if cell_type == "b" {
                    if raw_v.trim() == "1" {
                        String::from("true")
                    } else {
                        String::from("false")
                    }
                } else {
                    raw_v
                }
            };

            let col_idx = col_index_from_cell_ref(&cell_ref).unwrap_or(cells.len());
            if col_idx >= cells.len() && col_idx < 1024 {
                cells.resize(col_idx + 1, String::new());
            }
            if col_idx < cells.len() {
                cells[col_idx] = val;
            }
        }
        if !cells.is_empty() {
            rows.push(cells);
        }
    }
    Ok(rows)
}

fn parse_xlsx_shared_strings(xml: &str) -> Vec<String> {
    iter_xml_blocks(xml, "si")
        .map(|si_inner| {
            let parts: Vec<String> = iter_xml_blocks(si_inner, "t")
                .map(decode_xml_entities_basic)
                .collect();
            if parts.is_empty() {
                decode_xml_entities_basic(&extract_visible_xml_text(si_inner.as_bytes()))
            } else {
                parts.join("")
            }
        })
        .collect()
}

fn parse_ods_rows(
    raw_zip: &[u8],
    limits: &ResourceLimits,
    ctx: &JobContext,
) -> FileFusionResult<Vec<Vec<String>>> {
    let entries = read_validated_zip_entries(raw_zip, limits, ctx)?;
    reject_xml_entity_bombs(&entries)?;
    let Some(content_xml) = find_zip_entry_text(&entries, "content.xml") else {
        return Err(FileFusionError::new(
            ErrorCode::FmtCorrupt,
            "ODS container is missing content.xml",
        ));
    };

    let mut rows = Vec::new();
    for row_inner in iter_xml_blocks(content_xml, "table:table-row") {
        let mut cells = Vec::new();
        for (attrs, cell_inner) in iter_xml_tags_with_attrs(row_inner, "table:table-cell") {
            let repeat = extract_attr_value(attrs, "table:number-columns-repeated")
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(1)
                .min(256);
            let txt = iter_xml_blocks(cell_inner, "text:p")
                .map(decode_xml_entities_basic)
                .collect::<Vec<_>>()
                .join(" ");
            let val = if txt.is_empty() {
                extract_attr_value(attrs, "office:value").unwrap_or_default()
            } else {
                txt
            };
            for _ in 0..repeat {
                cells.push(val.clone());
            }
        }
        while cells.last().is_some_and(String::is_empty) {
            cells.pop();
        }
        if !cells.is_empty() {
            rows.push(cells);
        }
    }
    Ok(rows)
}

fn value_to_string_matrix(val: &Value) -> Vec<Vec<String>> {
    match val {
        Value::Array(items) => {
            if items.is_empty() {
                return Vec::new();
            }
            if items.iter().all(Value::is_object) {
                let mut cols: Vec<String> = Vec::new();
                for item in items {
                    if let Some(map) = item.as_object() {
                        for k in map.keys() {
                            if !cols.contains(k) {
                                cols.push(k.clone());
                            }
                        }
                    }
                }
                cols.sort();
                let mut rows = vec![cols.clone()];
                for item in items {
                    let row = cols
                        .iter()
                        .map(|c| {
                            item.as_object()
                                .and_then(|m| m.get(c))
                                .map(json_scalar_string)
                                .unwrap_or_default()
                        })
                        .collect();
                    rows.push(row);
                }
                return rows;
            }
            let mut rows = vec![vec![String::from("value")]];
            for item in items {
                rows.push(vec![json_scalar_string(item)]);
            }
            rows
        }
        Value::Object(map) => {
            let mut rows = vec![vec![String::from("key"), String::from("value")]];
            for (k, v) in map {
                rows.push(vec![k.clone(), json_scalar_string(v)]);
            }
            rows
        }
        other => vec![vec![String::from("value")], vec![json_scalar_string(other)]],
    }
}

fn json_scalar_string(val: &Value) -> String {
    match val {
        Value::Null => String::new(),
        Value::Bool(b) => b.to_string(),
        Value::Number(n) => n.to_string(),
        Value::String(s) => s.clone(),
        Value::Array(_) | Value::Object(_) => serde_json::to_string(val).unwrap_or_default(),
    }
}

fn matrix_to_csv_string(rows: &[Vec<String>]) -> String {
    let mut out = String::new();
    for row in rows {
        let cells: Vec<String> = row
            .iter()
            .map(|cell| {
                if cell.contains([',', '"', '\n', '\r']) {
                    format!("\"{}\"", cell.replace('"', "\"\""))
                } else {
                    cell.clone()
                }
            })
            .collect();
        out.push_str(&cells.join(","));
        out.push('\n');
    }
    out
}

fn build_xlsx_container(
    rows: &[Vec<String>],
    strip_metadata: bool,
    ctx: &JobContext,
) -> FileFusionResult<Vec<u8>> {
    let content_types = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
<Default Extension=\"xml\" ContentType=\"application/xml\"/>\
<Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/>\
<Override PartName=\"/xl/worksheets/sheet1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/>\
</Types>";
    let root_rels = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/>\
</Relationships>";
    let workbook = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
<workbook xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" \
xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\">\
<sheets><sheet name=\"Sheet1\" sheetId=\"1\" r:id=\"rId1\"/></sheets>\
</workbook>";
    let wb_rels = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet1.xml\"/>\
</Relationships>";

    let mut sheet = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><sheetData>",
    );
    for (r_idx, row) in rows.iter().enumerate() {
        let r_num = r_idx + 1;
        let _ = write!(sheet, "<row r=\"{r_num}\">");
        for (c_idx, val) in row.iter().enumerate() {
            let col_ref = format!("{}{r_num}", excel_col_name(c_idx));
            if let Ok(num) = val.trim().parse::<f64>() {
                if num.is_finite() && !val.trim().starts_with('0') {
                    let _ = write!(sheet, "<c r=\"{col_ref}\"><v>{}</v></c>", val.trim());
                    continue;
                }
            }
            let _ = write!(
                sheet,
                "<c r=\"{col_ref}\" t=\"inlineStr\"><is><t>{}</t></is></c>",
                escape_html_text(val)
            );
        }
        sheet.push_str("</row>");
    }
    sheet.push_str("</sheetData></worksheet>");

    let mut entries = vec![
        (
            String::from("[Content_Types].xml"),
            content_types.as_bytes().to_vec(),
        ),
        (String::from("_rels/.rels"), root_rels.as_bytes().to_vec()),
        (
            String::from("xl/workbook.xml"),
            workbook.as_bytes().to_vec(),
        ),
        (
            String::from("xl/_rels/workbook.xml.rels"),
            wb_rels.as_bytes().to_vec(),
        ),
        (String::from("xl/worksheets/sheet1.xml"), sheet.into_bytes()),
    ];
    if !strip_metadata {
        entries.push((
            String::from("docProps/core.xml"),
            b"<?xml version=\"1.0\" encoding=\"UTF-8\"?><cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\"/>".to_vec(),
        ));
    }
    write_office_container_entries(&entries, FormatId::Xlsx, ctx)
}

fn build_ods_container(
    rows: &[Vec<String>],
    strip_metadata: bool,
    ctx: &JobContext,
) -> FileFusionResult<Vec<u8>> {
    let mut content = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
<office:document-content xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" \
xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\" \
xmlns:text=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\" office:version=\"1.2\">\
<office:body><office:spreadsheet><table:table table:name=\"Sheet1\">",
    );
    for row in rows {
        content.push_str("<table:table-row>");
        for val in row {
            if let Ok(num) = val.trim().parse::<f64>() {
                if num.is_finite() {
                    let _ = write!(
                        content,
                        "<table:table-cell office:value-type=\"float\" office:value=\"{}\"><text:p>{}</text:p></table:table-cell>",
                        val.trim(),
                        escape_html_text(val.trim())
                    );
                    continue;
                }
            }
            let _ = write!(
                content,
                "<table:table-cell office:value-type=\"string\"><text:p>{}</text:p></table:table-cell>",
                escape_html_text(val)
            );
        }
        content.push_str("</table:table-row>");
    }
    content.push_str("</table:table></office:spreadsheet></office:body></office:document-content>");

    let manifest = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
<manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\">\
<manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"application/vnd.oasis.opendocument.spreadsheet\"/>\
<manifest:file-entry manifest:full-path=\"content.xml\" manifest:media-type=\"text/xml\"/>\
</manifest:manifest>";

    let mut entries = vec![
        (
            String::from("mimetype"),
            b"application/vnd.oasis.opendocument.spreadsheet".to_vec(),
        ),
        (
            String::from("META-INF/manifest.xml"),
            manifest.as_bytes().to_vec(),
        ),
        (String::from("content.xml"), content.into_bytes()),
    ];
    if !strip_metadata {
        entries.push((
            String::from("meta.xml"),
            b"<?xml version=\"1.0\" encoding=\"UTF-8\"?><office:document-meta xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\"/>".to_vec(),
        ));
    }
    write_office_container_entries(&entries, FormatId::Ods, ctx)
}

// =========================================================================
// DOCX, ODT & EPUB Parsers / Builders
// =========================================================================

fn is_image_entry(name: &str) -> bool {
    let path = std::path::Path::new(name);
    path.extension().is_some_and(|ext| {
        ext.eq_ignore_ascii_case("png")
            || ext.eq_ignore_ascii_case("jpg")
            || ext.eq_ignore_ascii_case("jpeg")
            || ext.eq_ignore_ascii_case("gif")
            || ext.eq_ignore_ascii_case("webp")
            || ext.eq_ignore_ascii_case("svg")
    })
}

fn parse_docx_document(
    raw_zip: &[u8],
    limits: &ResourceLimits,
    ctx: &JobContext,
) -> FileFusionResult<MarkupDocument> {
    let entries = read_validated_zip_entries(raw_zip, limits, ctx)?;
    reject_xml_entity_bombs(&entries)?;
    let Some(doc_xml) = find_zip_entry_text(&entries, "word/document.xml") else {
        return Err(FileFusionError::new(
            ErrorCode::FmtCorrupt,
            "DOCX container is missing word/document.xml",
        ));
    };

    let rels_map = find_zip_entry_text(&entries, "word/_rels/document.xml.rels")
        .map(parse_rels_targets)
        .unwrap_or_default();

    let body = iter_xml_blocks(doc_xml, "w:body").next().unwrap_or(doc_xml);
    let mut blocks = Vec::new();
    let mut title = None;

    for tbl_xml in iter_xml_blocks(body, "w:tbl") {
        if let Some(table) = parse_docx_table(tbl_xml) {
            blocks.push(table);
        }
    }
    for p_xml in iter_xml_blocks(body, "w:p") {
        if let Some(block) = parse_docx_paragraph(p_xml, &rels_map, &mut title) {
            blocks.push(block);
        }
    }

    let mut images = HashMap::new();
    for (name, bytes) in &entries {
        if name.to_ascii_lowercase().starts_with("word/media/") || is_image_entry(name) {
            images.insert(name.clone(), bytes.clone());
            if let Some(base) = name.rsplit_once('/').map(|(_, b)| b) {
                images.insert(base.to_string(), bytes.clone());
            }
        }
    }

    Ok(MarkupDocument {
        title,
        blocks,
        images,
    })
}

fn parse_docx_paragraph(
    p_xml: &str,
    rels_map: &HashMap<String, String>,
    title: &mut Option<String>,
) -> Option<BlockNode> {
    let heading_level = iter_xml_tags_with_attrs(p_xml, "w:pStyle")
        .find_map(|(attrs, _)| extract_attr_value(attrs, "w:val"))
        .and_then(|val| parse_docx_heading_level(&val));

    let is_list = p_xml.contains("<w:numPr");
    let mut inlines = Vec::new();

    for (attrs, hl_inner) in iter_xml_tags_with_attrs(p_xml, "w:hyperlink") {
        let rid = extract_attr_value(attrs, "r:id").unwrap_or_default();
        let href = rels_map
            .get(&rid)
            .cloned()
            .unwrap_or_else(|| String::from("#"));
        let txt = iter_xml_blocks(hl_inner, "w:t")
            .map(decode_xml_entities_basic)
            .collect::<String>();
        if !txt.is_empty() {
            inlines.push(InlineNode::Link { text: txt, href });
        }
    }

    let direct_text = strip_tag_blocks(p_xml, "w:hyperlink");
    for run_inner in iter_xml_blocks(&direct_text, "w:r") {
        let txt = iter_xml_blocks(run_inner, "w:t")
            .map(decode_xml_entities_basic)
            .collect::<String>();
        if txt.is_empty() {
            continue;
        }
        let bold = run_inner.contains("<w:b/>") || run_inner.contains("<w:b ");
        let italic = run_inner.contains("<w:i/>") || run_inner.contains("<w:i ");
        if bold {
            inlines.push(InlineNode::Strong(txt));
        } else if italic {
            inlines.push(InlineNode::Emphasis(txt));
        } else {
            inlines.push(InlineNode::Text(txt));
        }
    }

    if inlines.is_empty() {
        return None;
    }
    if let Some(level) = heading_level {
        if title.is_none() && level == 1 {
            *title = Some(flatten_inlines_plain(&inlines));
        }
        return Some(BlockNode::Heading { level, inlines });
    }
    if is_list {
        return Some(BlockNode::List {
            ordered: false,
            items: vec![inlines],
        });
    }
    Some(BlockNode::Paragraph(inlines))
}

fn parse_docx_table(tbl_xml: &str) -> Option<BlockNode> {
    let mut all_rows: Vec<Vec<Vec<InlineNode>>> = Vec::new();
    for tr_inner in iter_xml_blocks(tbl_xml, "w:tr") {
        let mut cells = Vec::new();
        for tc_inner in iter_xml_blocks(tr_inner, "w:tc") {
            let txt = iter_xml_blocks(tc_inner, "w:t")
                .map(decode_xml_entities_basic)
                .collect::<String>();
            cells.push(vec![InlineNode::Text(txt)]);
        }
        if !cells.is_empty() {
            all_rows.push(cells);
        }
    }
    if all_rows.is_empty() {
        None
    } else {
        let headers = all_rows.remove(0);
        Some(BlockNode::Table {
            headers,
            rows: all_rows,
        })
    }
}

fn parse_odt_document(
    raw_zip: &[u8],
    limits: &ResourceLimits,
    ctx: &JobContext,
) -> FileFusionResult<MarkupDocument> {
    let entries = read_validated_zip_entries(raw_zip, limits, ctx)?;
    reject_xml_entity_bombs(&entries)?;
    let Some(content_xml) = find_zip_entry_text(&entries, "content.xml") else {
        return Err(FileFusionError::new(
            ErrorCode::FmtCorrupt,
            "ODT container is missing content.xml",
        ));
    };

    let mut blocks = Vec::new();
    let mut title = None;

    for (attrs, h_inner) in iter_xml_tags_with_attrs(content_xml, "text:h") {
        let level = extract_attr_value(attrs, "text:outline-level")
            .and_then(|s| s.parse::<u8>().ok())
            .unwrap_or(1)
            .clamp(1, 6);
        let txt = decode_xml_entities_basic(&extract_visible_xml_text(h_inner.as_bytes()));
        if !txt.is_empty() {
            if title.is_none() && level == 1 {
                title = Some(txt.clone());
            }
            blocks.push(BlockNode::Heading {
                level,
                inlines: vec![InlineNode::Text(txt)],
            });
        }
    }
    for tbl_inner in iter_xml_blocks(content_xml, "table:table") {
        let mut all_rows: Vec<Vec<Vec<InlineNode>>> = Vec::new();
        for tr_inner in iter_xml_blocks(tbl_inner, "table:table-row") {
            let cells: Vec<Vec<InlineNode>> = iter_xml_blocks(tr_inner, "table:table-cell")
                .map(|c| {
                    vec![InlineNode::Text(decode_xml_entities_basic(
                        &extract_visible_xml_text(c.as_bytes()),
                    ))]
                })
                .collect();
            if !cells.is_empty() {
                all_rows.push(cells);
            }
        }
        if !all_rows.is_empty() {
            let headers = all_rows.remove(0);
            blocks.push(BlockNode::Table {
                headers,
                rows: all_rows,
            });
        }
    }
    for p_inner in iter_xml_blocks(content_xml, "text:p") {
        let mut inlines = Vec::new();
        for (attrs, a_inner) in iter_xml_tags_with_attrs(p_inner, "text:a") {
            let href = extract_attr_value(attrs, "xlink:href").unwrap_or_default();
            let txt = decode_xml_entities_basic(&extract_visible_xml_text(a_inner.as_bytes()));
            if !txt.is_empty() {
                inlines.push(InlineNode::Link { text: txt, href });
            }
        }
        let plain = decode_xml_entities_basic(&extract_visible_xml_text(
            strip_tag_blocks(p_inner, "text:a").as_bytes(),
        ));
        if !plain.trim().is_empty() {
            inlines.insert(0, InlineNode::Text(plain.trim().to_owned()));
        }
        if !inlines.is_empty() {
            blocks.push(BlockNode::Paragraph(inlines));
        }
    }

    let mut images = HashMap::new();
    for (name, bytes) in &entries {
        if name.to_ascii_lowercase().starts_with("pictures/") || is_image_entry(name) {
            images.insert(name.clone(), bytes.clone());
            if let Some(base) = name.rsplit_once('/').map(|(_, b)| b) {
                images.insert(base.to_string(), bytes.clone());
            }
        }
    }

    Ok(MarkupDocument {
        title,
        blocks,
        images,
    })
}

fn parse_epub_document(
    raw_zip: &[u8],
    limits: &ResourceLimits,
    ctx: &JobContext,
) -> FileFusionResult<MarkupDocument> {
    let entries = read_validated_zip_entries(raw_zip, limits, ctx)?;
    reject_xml_entity_bombs(&entries)?;
    let opf_path = find_zip_entry_text(&entries, "META-INF/container.xml")
        .and_then(|c| {
            iter_xml_tags_with_attrs(c, "rootfile")
                .find_map(|(attrs, _)| extract_attr_value(attrs, "full-path"))
        })
        .unwrap_or_else(|| String::from("OEBPS/content.opf"));

    let opf_dir = opf_path.rsplit_once('/').map_or("", |(dir, _)| dir);

    let mut manifest = HashMap::new();
    let mut spine_ids = Vec::new();
    let mut title = None;

    if let Some(opf_xml) = find_zip_entry_text(&entries, &opf_path) {
        if let Some(dc_title) = iter_xml_blocks(opf_xml, "dc:title").next() {
            let t = decode_xml_entities_basic(dc_title).trim().to_owned();
            if !t.is_empty() {
                title = Some(t);
            }
        }
        for (attrs, _) in iter_xml_tags_with_attrs(opf_xml, "item") {
            if let (Some(id), Some(href)) = (
                extract_attr_value(attrs, "id"),
                extract_attr_value(attrs, "href"),
            ) {
                let resolved = if opf_dir.is_empty() {
                    href
                } else {
                    format!("{opf_dir}/{href}")
                };
                manifest.insert(id, resolved);
            }
        }
        for (attrs, _) in iter_xml_tags_with_attrs(opf_xml, "itemref") {
            if let Some(idref) = extract_attr_value(attrs, "idref") {
                spine_ids.push(idref);
            }
        }
    }

    let mut blocks = Vec::new();
    for idref in spine_ids {
        let Some(path) = manifest.get(&idref) else {
            continue;
        };
        if path.ends_with("nav.xhtml") {
            continue;
        }
        if let Some(xhtml) = find_zip_entry_text(&entries, path) {
            let parsed = parse_markup_document(xhtml, FormatId::Html)?;
            if title.is_none() {
                title = parsed.title;
            }
            blocks.extend(parsed.blocks);
        }
    }

    if blocks.is_empty() {
        for (name, bytes) in &entries {
            let is_html_entry = std::path::Path::new(name).extension().is_some_and(|ext| {
                ext.eq_ignore_ascii_case("xhtml") || ext.eq_ignore_ascii_case("html")
            });
            let is_nav = name.to_ascii_lowercase().ends_with("nav.xhtml");
            if is_html_entry && !is_nav {
                if let Ok(xhtml) = std::str::from_utf8(bytes) {
                    blocks.extend(parse_markup_document(xhtml, FormatId::Html)?.blocks);
                }
            }
        }
    }

    let mut images = HashMap::new();
    for (name, bytes) in &entries {
        if is_image_entry(name) {
            images.insert(name.clone(), bytes.clone());
            if let Some(base) = name.rsplit_once('/').map(|(_, b)| b) {
                images.insert(base.to_string(), bytes.clone());
            }
        }
    }

    Ok(MarkupDocument {
        title,
        blocks,
        images,
    })
}

fn find_matching_image<'a>(
    images: &'a HashMap<String, Vec<u8>>,
    src: &str,
) -> Option<(String, &'a [u8])> {
    if let Some(bytes) = images.get(src) {
        return Some((src.to_string(), bytes.as_slice()));
    }
    let base = src.rsplit_once('/').map_or(src, |(_, b)| b);
    if let Some(bytes) = images.get(base) {
        return Some((base.to_string(), bytes.as_slice()));
    }
    let clean = src.trim_start_matches('.').trim_start_matches('/');
    if let Some(bytes) = images.get(clean) {
        return Some((clean.to_string(), bytes.as_slice()));
    }
    let lower_base = base.to_ascii_lowercase();
    for (k, v) in images {
        let k_base = k.rsplit_once('/').map_or(k.as_str(), |(_, b)| b);
        if k_base.to_ascii_lowercase() == lower_base {
            return Some((k.clone(), v.as_slice()));
        }
    }
    None
}

fn detect_image_extension(name: &str, bytes: &[u8]) -> &'static str {
    if bytes.starts_with(b"\xFF\xD8\xFF") {
        "jpeg"
    } else if bytes.starts_with(b"\x89PNG") {
        "png"
    } else if bytes.starts_with(b"GIF8") {
        "gif"
    } else if bytes.len() > 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        "webp"
    } else {
        let path = std::path::Path::new(name);
        if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("jpg") || e.eq_ignore_ascii_case("jpeg"))
        {
            "jpeg"
        } else if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("png"))
        {
            "png"
        } else if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("gif"))
        {
            "gif"
        } else if path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("webp"))
        {
            "webp"
        } else {
            "png"
        }
    }
}

#[allow(clippy::too_many_lines)]
fn build_docx_container(
    doc: &MarkupDocument,
    strip_metadata: bool,
    ctx: &JobContext,
) -> FileFusionResult<Vec<u8>> {
    let mut body = String::new();
    let mut links: Vec<(String, String)> = Vec::new();
    let mut media_entries: Vec<(String, Vec<u8>)> = Vec::new();
    let mut image_rels: Vec<(String, String)> = Vec::new();

    for block in &doc.blocks {
        match block {
            BlockNode::Heading { level, inlines } => {
                let lvl = (*level).clamp(1, 6);
                let _ = write!(
                    body,
                    "<w:p><w:pPr><w:pStyle w:val=\"Heading{lvl}\"/><w:spacing w:before=\"240\" w:after=\"120\"/></w:pPr>{}</w:p>",
                    render_docx_inlines(
                        inlines,
                        &mut links,
                        &doc.images,
                        &mut media_entries,
                        &mut image_rels
                    )
                );
            }
            BlockNode::Paragraph(inlines) => {
                let _ = write!(
                    body,
                    "<w:p><w:pPr><w:spacing w:after=\"140\" w:line=\"276\" w:lineRule=\"auto\"/></w:pPr>{}</w:p>",
                    render_docx_inlines(
                        inlines,
                        &mut links,
                        &doc.images,
                        &mut media_entries,
                        &mut image_rels
                    )
                );
            }
            BlockNode::BlockQuote(inlines) => {
                let _ = write!(
                    body,
                    "<w:p><w:pPr><w:pBdr><w:left w:val=\"single\" w:sz=\"18\" w:space=\"12\" w:color=\"00D2B4\"/></w:pBdr><w:ind w:left=\"400\" w:right=\"400\"/><w:spacing w:before=\"120\" w:after=\"120\"/></w:pPr>{}</w:p>",
                    render_docx_inlines(
                        inlines,
                        &mut links,
                        &doc.images,
                        &mut media_entries,
                        &mut image_rels
                    )
                );
            }
            BlockNode::CodeBlock { code, .. } => {
                let _ = write!(
                    body,
                    "<w:p><w:pPr><w:shd w:val=\"clear\" w:color=\"auto\" w:fill=\"F1F5F9\"/><w:spacing w:before=\"80\" w:after=\"80\"/><w:rPr><w:rFonts w:ascii=\"Consolas\" w:hAnsi=\"Consolas\"/><w:sz w:val=\"19\"/><w:color w:val=\"0F172A\"/></w:rPr></w:pPr><w:r><w:rPr><w:rFonts w:ascii=\"Consolas\" w:hAnsi=\"Consolas\"/><w:sz w:val=\"19\"/><w:color w:val=\"0F172A\"/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>",
                    escape_html_text(code)
                );
            }
            BlockNode::List { items, .. } => {
                for item in items {
                    let _ = write!(
                        body,
                        "<w:p><w:pPr><w:numPr><w:ilvl w:val=\"0\"/><w:numId w:val=\"1\"/></w:numPr><w:spacing w:after=\"80\"/></w:pPr>{}</w:p>",
                        render_docx_inlines(
                            item,
                            &mut links,
                            &doc.images,
                            &mut media_entries,
                            &mut image_rels
                        )
                    );
                }
            }
            BlockNode::Table { headers, rows } => {
                body.push_str("<w:tbl><w:tblPr><w:tblBorders><w:top w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"CBD5E1\"/><w:bottom w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"CBD5E1\"/><w:insideH w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"E2E8F0\"/><w:insideV w:val=\"single\" w:sz=\"4\" w:space=\"0\" w:color=\"E2E8F0\"/></w:tblBorders><w:tblCellMar><w:top w:w=\"120\" w:type=\"dxa\"/><w:left w:w=\"160\" w:type=\"dxa\"/><w:bottom w:w=\"120\" w:type=\"dxa\"/><w:right w:w=\"160\" w:type=\"dxa\"/></w:tblCellMar></w:tblPr>");
                append_docx_table_row(
                    &mut body,
                    headers,
                    &mut links,
                    &doc.images,
                    &mut media_entries,
                    &mut image_rels,
                );
                for row in rows {
                    append_docx_table_row(
                        &mut body,
                        row,
                        &mut links,
                        &doc.images,
                        &mut media_entries,
                        &mut image_rels,
                    );
                }
                body.push_str("</w:tbl>");
            }
            BlockNode::ThematicBreak => {
                body.push_str("<w:p><w:pPr><w:pBdr><w:bottom w:val=\"single\" w:sz=\"6\" w:space=\"1\" w:color=\"CBD5E1\"/></w:pBdr><w:spacing w:before=\"200\" w:after=\"200\"/></w:pPr></w:p>");
            }
        }
    }

    let document_xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
<w:document xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" \
xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\" \
xmlns:wp=\"http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing\" \
xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" \
xmlns:pic=\"http://schemas.openxmlformats.org/drawingml/2006/picture\">\
<w:body>{body}<w:sectPr><w:pgSz w:w=\"12240\" w:h=\"15840\"/>\
<w:pgMar w:top=\"1440\" w:right=\"1440\" w:bottom=\"1440\" w:left=\"1440\" w:header=\"720\" w:footer=\"720\" w:gutter=\"0\"/>\
</w:sectPr></w:body></w:document>"
    );

    let mut rels_xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rIdStyles\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/>",
    );
    for (rid, href) in &links {
        let _ = write!(
            rels_xml,
            "<Relationship Id=\"{rid}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink\" Target=\"{}\" TargetMode=\"External\"/>",
            escape_html_text(href)
        );
    }
    for (rid, target) in &image_rels {
        let _ = write!(
            rels_xml,
            "<Relationship Id=\"{rid}\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/image\" Target=\"{target}\"/>"
        );
    }
    rels_xml.push_str("</Relationships>");

    let content_types = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\">\
<Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/>\
<Default Extension=\"xml\" ContentType=\"application/xml\"/>\
<Default Extension=\"png\" ContentType=\"image/png\"/>\
<Default Extension=\"jpeg\" ContentType=\"image/jpeg\"/>\
<Default Extension=\"jpg\" ContentType=\"image/jpeg\"/>\
<Default Extension=\"gif\" ContentType=\"image/gif\"/>\
<Default Extension=\"webp\" ContentType=\"image/webp\"/>\
<Override PartName=\"/word/document.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml\"/>\
<Override PartName=\"/word/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml\"/>\
</Types>";

    let styles_xml = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\
<w:styles xmlns:w=\"http://schemas.openxmlformats.org/wordprocessingml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\">\
<w:docDefaults>\
<w:rPrDefault><w:rPr><w:rFonts w:ascii=\"Calibri\" w:hAnsi=\"Calibri\" w:eastAsia=\"Calibri\" w:cs=\"Calibri\"/><w:sz w:val=\"22\"/><w:szCs w:val=\"22\"/><w:lang w:val=\"en-US\"/></w:rPr></w:rPrDefault>\
<w:pPrDefault><w:pPr><w:spacing w:after=\"140\" w:line=\"276\" w:lineRule=\"auto\"/></w:pPr></w:pPrDefault>\
</w:docDefaults>\
<w:style w:type=\"paragraph\" w:default=\"1\" w:styleId=\"Normal\"><w:name w:val=\"Normal\"/><w:qFormat/></w:style>\
<w:style w:type=\"paragraph\" w:styleId=\"Heading1\"><w:name w:val=\"heading 1\"/><w:basedOn w:val=\"Normal\"/><w:next w:val=\"Normal\"/><w:qFormat/>\
<w:pPr><w:keepNext/><w:spacing w:before=\"240\" w:after=\"120\"/></w:pPr><w:rPr><w:b/><w:color w:val=\"0F4C81\"/><w:sz w:val=\"36\"/><w:szCs w:val=\"36\"/></w:rPr></w:style>\
<w:style w:type=\"paragraph\" w:styleId=\"Heading2\"><w:name w:val=\"heading 2\"/><w:basedOn w:val=\"Normal\"/><w:next w:val=\"Normal\"/><w:qFormat/>\
<w:pPr><w:keepNext/><w:spacing w:before=\"180\" w:after=\"80\"/></w:pPr><w:rPr><w:b/><w:color w:val=\"1E293B\"/><w:sz w:val=\"28\"/><w:szCs w:val=\"28\"/></w:rPr></w:style>\
<w:style w:type=\"paragraph\" w:styleId=\"Heading3\"><w:name w:val=\"heading 3\"/><w:basedOn w:val=\"Normal\"/><w:next w:val=\"Normal\"/><w:qFormat/>\
<w:pPr><w:keepNext/><w:spacing w:before=\"120\" w:after=\"60\"/></w:pPr><w:rPr><w:b/><w:color w:val=\"334155\"/><w:sz w:val=\"24\"/><w:szCs w:val=\"24\"/></w:rPr></w:style>\
</w:styles>";

    let root_rels = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\">\
<Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"word/document.xml\"/>\
</Relationships>";

    let mut entries = vec![
        (
            String::from("[Content_Types].xml"),
            content_types.as_bytes().to_vec(),
        ),
        (String::from("_rels/.rels"), root_rels.as_bytes().to_vec()),
        (String::from("word/document.xml"), document_xml.into_bytes()),
        (
            String::from("word/_rels/document.xml.rels"),
            rels_xml.into_bytes(),
        ),
        (
            String::from("word/styles.xml"),
            styles_xml.as_bytes().to_vec(),
        ),
    ];
    for (zip_path, img_bytes) in media_entries {
        entries.push((zip_path, img_bytes));
    }
    if !strip_metadata {
        entries.push((
            String::from("docProps/core.xml"),
            b"<?xml version=\"1.0\" encoding=\"UTF-8\"?><cp:coreProperties xmlns:cp=\"http://schemas.openxmlformats.org/package/2006/metadata/core-properties\"/>".to_vec(),
        ));
    }
    write_office_container_entries(&entries, FormatId::Docx, ctx)
}

fn append_docx_table_row(
    body: &mut String,
    cells: &[Vec<InlineNode>],
    links: &mut Vec<(String, String)>,
    images: &HashMap<String, Vec<u8>>,
    media_entries: &mut Vec<(String, Vec<u8>)>,
    image_rels: &mut Vec<(String, String)>,
) {
    body.push_str("<w:tr>");
    for cell in cells {
        let _ = write!(
            body,
            "<w:tc><w:p>{}</w:p></w:tc>",
            render_docx_inlines(cell, links, images, media_entries, image_rels)
        );
    }
    body.push_str("</w:tr>");
}

fn render_docx_inlines(
    inlines: &[InlineNode],
    links: &mut Vec<(String, String)>,
    images: &HashMap<String, Vec<u8>>,
    media_entries: &mut Vec<(String, Vec<u8>)>,
    image_rels: &mut Vec<(String, String)>,
) -> String {
    let mut out = String::new();
    for node in inlines {
        match node {
            InlineNode::Text(t) | InlineNode::Code(t) => {
                let _ = write!(
                    out,
                    "<w:r><w:t xml:space=\"preserve\">{}</w:t></w:r>",
                    escape_html_text(t)
                );
            }
            InlineNode::Strong(t) => {
                let _ = write!(
                    out,
                    "<w:r><w:rPr><w:b/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r>",
                    escape_html_text(t)
                );
            }
            InlineNode::Emphasis(t) => {
                let _ = write!(
                    out,
                    "<w:r><w:rPr><w:i/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r>",
                    escape_html_text(t)
                );
            }
            InlineNode::Link { text, href } => {
                let rid = format!("rIdLink{}", links.len() + 1);
                links.push((rid.clone(), href.clone()));
                let _ = write!(
                    out,
                    "<w:hyperlink r:id=\"{rid}\"><w:r><w:t xml:space=\"preserve\">{}</w:t></w:r></w:hyperlink>",
                    escape_html_text(text)
                );
            }
            InlineNode::Image { alt, src } => {
                if let Some((img_name, img_bytes)) = find_matching_image(images, src) {
                    let ext = detect_image_extension(&img_name, img_bytes);
                    let img_idx = media_entries.len() + 1;
                    let rel_target = format!("media/image{img_idx}.{ext}");
                    let zip_path = format!("word/{rel_target}");
                    let rel_id = format!("rIdImg{img_idx}");
                    media_entries.push((zip_path, img_bytes.to_vec()));
                    image_rels.push((rel_id.clone(), rel_target));

                    let alt_esc = escape_html_text(alt);
                    let cx = 5_029_200;
                    let cy = 3_352_800;
                    let _ = write!(
                        out,
                        "<w:r><w:drawing><wp:inline distT=\"0\" distB=\"0\" distL=\"0\" distR=\"0\">\
<wp:extent cx=\"{cx}\" cy=\"{cy}\"/>\
<wp:effectExtent l=\"0\" t=\"0\" r=\"0\" b=\"0\"/>\
<wp:docPr id=\"{img_idx}\" name=\"{alt_esc}\" descr=\"{alt_esc}\"/>\
<wp:cNvGraphicFramePr><a:graphicFrameLocks xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\" noChangeAspect=\"1\"/></wp:cNvGraphicFramePr>\
<a:graphic xmlns:a=\"http://schemas.openxmlformats.org/drawingml/2006/main\">\
<a:graphicData uri=\"http://schemas.openxmlformats.org/drawingml/2006/picture\">\
<pic:pic xmlns:pic=\"http://schemas.openxmlformats.org/drawingml/2006/picture\">\
<pic:nvPicPr><pic:cNvPr id=\"{img_idx}\" name=\"{alt_esc}\"/><pic:cNvPicPr/></pic:nvPicPr>\
<pic:blipFill><a:blip r:embed=\"{rel_id}\"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill>\
<pic:spPr><a:xfrm><a:off x=\"0\" y=\"0\"/><a:ext cx=\"{cx}\" cy=\"{cy}\"/></a:xfrm><a:prstGeom prst=\"rect\"><a:avLst/></a:prstGeom></pic:spPr>\
</pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r>"
                    );
                } else {
                    let _ = write!(
                        out,
                        "<w:r><w:rPr><w:i/><w:color w:val=\"64748B\"/></w:rPr><w:t xml:space=\"preserve\">[Figure: {}]</w:t></w:r>",
                        escape_html_text(alt)
                    );
                }
            }
            InlineNode::LineBreak => out.push_str("<w:r><w:br/></w:r>"),
        }
    }
    out
}

fn build_odt_container(
    doc: &MarkupDocument,
    strip_metadata: bool,
    ctx: &JobContext,
) -> FileFusionResult<Vec<u8>> {
    let mut body = String::new();
    for block in &doc.blocks {
        match block {
            BlockNode::Heading { level, inlines } => {
                let lvl = (*level).clamp(1, 6);
                let _ = write!(
                    body,
                    "<text:h text:outline-level=\"{lvl}\">{}</text:h>",
                    render_odt_inlines(inlines)
                );
            }
            BlockNode::Paragraph(inlines) | BlockNode::BlockQuote(inlines) => {
                let _ = write!(body, "<text:p>{}</text:p>", render_odt_inlines(inlines));
            }
            BlockNode::CodeBlock { code, .. } => {
                let _ = write!(body, "<text:p>{}</text:p>", escape_html_text(code));
            }
            BlockNode::List { items, .. } => {
                body.push_str("<text:list>");
                for item in items {
                    let _ = write!(
                        body,
                        "<text:list-item><text:p>{}</text:p></text:list-item>",
                        render_odt_inlines(item)
                    );
                }
                body.push_str("</text:list>");
            }
            BlockNode::Table { headers, rows } => {
                body.push_str("<table:table>");
                append_odt_row(&mut body, headers);
                for row in rows {
                    append_odt_row(&mut body, row);
                }
                body.push_str("</table:table>");
            }
            BlockNode::ThematicBreak => body.push_str("<text:p>---</text:p>"),
        }
    }

    let content_xml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
<office:document-content xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\" \
xmlns:text=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\" \
xmlns:table=\"urn:oasis:names:tc:opendocument:xmlns:table:1.0\" \
xmlns:xlink=\"http://www.w3.org/1999/xlink\" office:version=\"1.2\">\
<office:body><office:text>{body}</office:text></office:body></office:document-content>"
    );
    let manifest = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\
<manifest:manifest xmlns:manifest=\"urn:oasis:names:tc:opendocument:xmlns:manifest:1.0\">\
<manifest:file-entry manifest:full-path=\"/\" manifest:media-type=\"application/vnd.oasis.opendocument.text\"/>\
<manifest:file-entry manifest:full-path=\"content.xml\" manifest:media-type=\"text/xml\"/>\
</manifest:manifest>";

    let mut entries = vec![
        (
            String::from("mimetype"),
            b"application/vnd.oasis.opendocument.text".to_vec(),
        ),
        (
            String::from("META-INF/manifest.xml"),
            manifest.as_bytes().to_vec(),
        ),
        (String::from("content.xml"), content_xml.into_bytes()),
    ];
    if !strip_metadata {
        entries.push((
            String::from("meta.xml"),
            b"<?xml version=\"1.0\" encoding=\"UTF-8\"?><office:document-meta xmlns:office=\"urn:oasis:names:tc:opendocument:xmlns:office:1.0\"/>".to_vec(),
        ));
    }
    write_office_container_entries(&entries, FormatId::Odt, ctx)
}

fn append_odt_row(body: &mut String, cells: &[Vec<InlineNode>]) {
    body.push_str("<table:table-row>");
    for cell in cells {
        let _ = write!(
            body,
            "<table:table-cell><text:p>{}</text:p></table:table-cell>",
            render_odt_inlines(cell)
        );
    }
    body.push_str("</table:table-row>");
}

fn render_odt_inlines(inlines: &[InlineNode]) -> String {
    let mut out = String::new();
    for node in inlines {
        match node {
            InlineNode::Text(t)
            | InlineNode::Strong(t)
            | InlineNode::Emphasis(t)
            | InlineNode::Code(t) => out.push_str(&escape_html_text(t)),
            InlineNode::Link { text, href } => {
                let _ = write!(
                    out,
                    "<text:a xlink:type=\"simple\" xlink:href=\"{}\">{}</text:a>",
                    escape_html_text(href),
                    escape_html_text(text)
                );
            }
            InlineNode::Image { alt, .. } => {
                let _ = write!(out, "[image: {}]", escape_html_text(alt));
            }
            InlineNode::LineBreak => out.push_str("<text:line-break/>"),
        }
    }
    out
}

#[allow(clippy::too_many_lines)]
fn build_epub_container(
    doc: &MarkupDocument,
    strip_metadata: bool,
    ctx: &JobContext,
) -> FileFusionResult<Vec<u8>> {
    let title = doc.title.as_deref().unwrap_or("FileFusion Document");
    let body_html = render_markup_document(doc, FormatId::Html, strip_metadata)?;
    let chapter_xhtml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<!DOCTYPE html>\n\
<html xmlns=\"http://www.w3.org/1999/xhtml\" lang=\"en\">\n\
<head><meta charset=\"utf-8\"/><title>{}</title><link rel=\"stylesheet\" type=\"text/css\" href=\"stylesheet.css\"/></head>\n{}\n</html>\n",
        escape_html_text(title),
        extract_body_fragment(&body_html)
    );

    let mut toc_items = String::new();
    let mut heading_idx = 0usize;
    for block in &doc.blocks {
        if let BlockNode::Heading { inlines, .. } = block {
            heading_idx += 1;
            let label = flatten_inlines_plain(inlines);
            let _ = writeln!(
                toc_items,
                "      <li><a href=\"chapter1.xhtml\">{}. {}</a></li>",
                heading_idx,
                escape_html_text(label.trim())
            );
        }
    }
    if toc_items.is_empty() {
        let _ = writeln!(
            toc_items,
            "      <li><a href=\"chapter1.xhtml\">{}</a></li>",
            escape_html_text(title)
        );
    }

    let nav_xhtml = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<!DOCTYPE html>\n\
<html xmlns=\"http://www.w3.org/1999/xhtml\" xmlns:epub=\"http://www.idpf.org/2007/ops\">\n\
<head><meta charset=\"utf-8\"/><title>Table of Contents</title><link rel=\"stylesheet\" type=\"text/css\" href=\"stylesheet.css\"/></head>\n\
<body>\n  <nav epub:type=\"toc\" id=\"toc\">\n    <h1>Table of Contents</h1>\n    <ol>\n{toc_items}    </ol>\n  </nav>\n</body>\n</html>\n"
    );

    let creator_meta = if strip_metadata {
        String::new()
    } else {
        String::from("\n    <dc:creator>FileFusion</dc:creator>")
    };

    let mut manifest_items = String::from(
        "    <item id=\"nav\" href=\"nav.xhtml\" media-type=\"application/xhtml+xml\" properties=\"nav\"/>\n\
    <item id=\"chapter1\" href=\"chapter1.xhtml\" media-type=\"application/xhtml+xml\"/>\n\
    <item id=\"css\" href=\"stylesheet.css\" media-type=\"text/css\"/>\n",
    );

    for (img_i, name) in (1usize..).zip(doc.images.keys()) {
        let ext = name.rsplit_once('.').map_or("jpg", |(_, e)| e);
        let mime = match ext {
            "png" => "image/png",
            "gif" => "image/gif",
            "webp" => "image/webp",
            "svg" => "image/svg+xml",
            _ => "image/jpeg",
        };
        let rel_href = name.strip_prefix("OEBPS/").unwrap_or(name);
        let _ = writeln!(
            manifest_items,
            "    <item id=\"img_{img_i}\" href=\"{}\" media-type=\"{mime}\"/>",
            escape_html_text(rel_href)
        );
    }

    let opf = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<package xmlns=\"http://www.idpf.org/2007/opf\" version=\"3.0\" unique-identifier=\"bookid\">\n\
  <metadata xmlns:dc=\"http://purl.org/dc/elements/1.1/\">\n\
    <dc:identifier id=\"bookid\">urn:uuid:filefusion-epub3</dc:identifier>\n\
    <dc:title>{}</dc:title>\n\
    <dc:language>en</dc:language>{creator_meta}\n\
  </metadata>\n\
  <manifest>\n\
{manifest_items}\
  </manifest>\n\
  <spine>\n\
    <itemref idref=\"chapter1\"/>\n\
  </spine>\n\
</package>\n",
        escape_html_text(title)
    );

    let container_xml = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<container version=\"1.0\" xmlns=\"urn:oasis:names:tc:opendocument:xmlns:container\">\n\
  <rootfiles>\n\
    <rootfile full-path=\"OEBPS/content.opf\" media-type=\"application/oebps-package+xml\"/>\n\
  </rootfiles>\n\
</container>\n";

    let css = "body {\n\
  font-family: -apple-system, BlinkMacSystemFont, \"Segoe UI\", Roboto, \"Helvetica Neue\", Arial, sans-serif;\n\
  line-height: 1.65;\n\
  margin: 1.5rem auto;\n\
  max-width: 48rem;\n\
  padding: 0 1rem;\n\
  color: #1a202c;\n\
  background-color: #ffffff;\n\
}\n\
h1, h2, h3, h4, h5, h6 {\n\
  color: #0f4c81;\n\
  font-weight: 700;\n\
  line-height: 1.3;\n\
  margin-top: 1.75rem;\n\
  margin-bottom: 0.75rem;\n\
}\n\
h1 { font-size: 2rem; border-bottom: 2px solid #e2e8f0; padding-bottom: 0.5rem; }\n\
h2 { font-size: 1.5rem; }\n\
h3 { font-size: 1.25rem; }\n\
p { margin: 0.85rem 0; text-align: justify; }\n\
img {\n\
  max-width: 100%;\n\
  height: auto;\n\
  display: block;\n\
  margin: 1.5rem auto;\n\
  border-radius: 6px;\n\
}\n\
pre, code {\n\
  font-family: Consolas, \"Courier New\", monospace;\n\
  background-color: #f7fafc;\n\
  border-radius: 4px;\n\
}\n\
pre {\n\
  padding: 1rem;\n\
  overflow-x: auto;\n\
  border: 1px solid #e2e8f0;\n\
  font-size: 0.9em;\n\
}\n\
blockquote {\n\
  border-left: 4px solid #00d2b4;\n\
  padding-left: 1rem;\n\
  margin: 1rem 0;\n\
  color: #4a5568;\n\
  font-style: italic;\n\
}\n\
hr {\n\
  border: 0;\n\
  height: 1px;\n\
  background: #e2e8f0;\n\
  margin: 2rem 0;\n\
}\n\
table {\n\
  width: 100%;\n\
  border-collapse: collapse;\n\
  margin: 1.5rem 0;\n\
}\n\
th, td {\n\
  border: 1px solid #e2e8f0;\n\
  padding: 0.75rem;\n\
  text-align: left;\n\
}\n\
th {\n\
  background-color: #f8fafc;\n\
  font-weight: 600;\n\
}\n";

    let mut entries = vec![
        (String::from("mimetype"), b"application/epub+zip".to_vec()),
        (
            String::from("META-INF/container.xml"),
            container_xml.as_bytes().to_vec(),
        ),
        (String::from("OEBPS/content.opf"), opf.into_bytes()),
        (String::from("OEBPS/nav.xhtml"), nav_xhtml.into_bytes()),
        (
            String::from("OEBPS/stylesheet.css"),
            css.as_bytes().to_vec(),
        ),
        (
            String::from("OEBPS/chapter1.xhtml"),
            chapter_xhtml.into_bytes(),
        ),
    ];
    for (name, bytes) in &doc.images {
        let rel_href = name.strip_prefix("OEBPS/").unwrap_or(name);
        entries.push((format!("OEBPS/{rel_href}"), bytes.clone()));
    }
    write_office_container_entries(&entries, FormatId::Epub, ctx)
}

fn extract_body_fragment(full_html: &str) -> &str {
    let lower = full_html.to_ascii_lowercase();
    if let (Some(start), Some(end)) = (lower.find("<body>"), lower.rfind("</body>")) {
        &full_html[start..end + 7]
    } else {
        full_html
    }
}

// =========================================================================
// Lightweight Security-Hardened XML Scanning Helpers
// =========================================================================

fn reject_xml_entity_bombs(entries: &[(String, Vec<u8>)]) -> FileFusionResult<()> {
    for (name, bytes) in entries {
        if is_optimizable_xml_entry(name) {
            if let Ok(text) = std::str::from_utf8(bytes) {
                let low = text.to_ascii_lowercase();
                if low.contains("<!entity") {
                    return Err(FileFusionError::new(
                        ErrorCode::SecBomb,
                        format!(
                            "XML DTD ENTITY declaration blocked in entry `{name}` (NFR-SEC-001)"
                        ),
                    ));
                }
            }
        }
    }
    Ok(())
}

fn iter_xml_blocks<'a>(xml: &'a str, tag: &str) -> impl Iterator<Item = &'a str> {
    let open_prefix = format!("<{tag}");
    let close_tag = format!("</{tag}>");
    let mut pos = 0usize;
    std::iter::from_fn(move || {
        while pos < xml.len() {
            let rel = xml[pos..].find(&open_prefix)?;
            let start = pos + rel;
            let after_name = xml[start + open_prefix.len()..].chars().next()?;
            if after_name != '>' && !after_name.is_whitespace() && after_name != '/' {
                pos = start + open_prefix.len();
                continue;
            }
            let gt_rel = xml[start..].find('>')?;
            if xml[start..start + gt_rel].trim_end().ends_with('/') {
                pos = start + gt_rel + 1;
                return Some("");
            }
            let inner_start = start + gt_rel + 1;
            let close_rel = xml[inner_start..].find(&close_tag)?;
            pos = inner_start + close_rel + close_tag.len();
            return Some(&xml[inner_start..inner_start + close_rel]);
        }
        None
    })
}

fn iter_xml_tags_with_attrs<'a>(
    xml: &'a str,
    tag: &str,
) -> impl Iterator<Item = (&'a str, &'a str)> {
    let open_prefix = format!("<{tag}");
    let close_tag = format!("</{tag}>");
    let mut pos = 0usize;
    std::iter::from_fn(move || {
        while pos < xml.len() {
            let rel = xml[pos..].find(&open_prefix)?;
            let start = pos + rel;
            let after_name = xml[start + open_prefix.len()..].chars().next()?;
            if after_name != '>' && !after_name.is_whitespace() && after_name != '/' {
                pos = start + open_prefix.len();
                continue;
            }
            let gt_rel = xml[start..].find('>')?;
            let attrs = xml[start + open_prefix.len()..start + gt_rel]
                .trim()
                .trim_end_matches('/');
            if xml[start..start + gt_rel].trim_end().ends_with('/') {
                pos = start + gt_rel + 1;
                return Some((attrs, ""));
            }
            let inner_start = start + gt_rel + 1;
            let close_rel = xml[inner_start..].find(&close_tag)?;
            pos = inner_start + close_rel + close_tag.len();
            return Some((attrs, &xml[inner_start..inner_start + close_rel]));
        }
        None
    })
}

fn extract_attr_value(attrs: &str, key: &str) -> Option<String> {
    for quote in ['"', '\''] {
        let pat = format!("{key}={quote}");
        if let Some(pos) = attrs.find(&pat) {
            let rest = &attrs[pos + pat.len()..];
            if let Some(end) = rest.find(quote) {
                return Some(decode_xml_entities_basic(&rest[..end]));
            }
        }
    }
    None
}

fn strip_tag_blocks(xml: &str, tag: &str) -> String {
    let mut out = xml.to_owned();
    let open_prefix = format!("<{tag}");
    let close_tag = format!("</{tag}>");
    while let Some(start) = out.find(&open_prefix) {
        if let Some(close_rel) = out[start..].find(&close_tag) {
            out.replace_range(start..start + close_rel + close_tag.len(), "");
        } else {
            break;
        }
    }
    out
}

fn parse_docx_heading_level(style_val: &str) -> Option<u8> {
    let lower = style_val.to_ascii_lowercase();
    lower
        .strip_prefix("heading")
        .and_then(|s| s.trim().parse::<u8>().ok())
        .map(|lvl| lvl.clamp(1, 6))
}

fn parse_rels_targets(rels_xml: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    for (attrs, _) in iter_xml_tags_with_attrs(rels_xml, "Relationship") {
        if let (Some(id), Some(target)) = (
            extract_attr_value(attrs, "Id"),
            extract_attr_value(attrs, "Target"),
        ) {
            map.insert(id, target);
        }
    }
    map
}

fn col_index_from_cell_ref(cell_ref: &str) -> Option<usize> {
    let letters: String = cell_ref
        .chars()
        .take_while(char::is_ascii_alphabetic)
        .collect();
    if letters.is_empty() {
        return None;
    }
    let mut col = 0usize;
    for b in letters.bytes() {
        let upper = b.to_ascii_uppercase();
        if !upper.is_ascii_uppercase() {
            return None;
        }
        col = col * 26 + usize::from(upper - b'A' + 1);
    }
    col.checked_sub(1)
}

fn excel_col_name(mut col_idx: usize) -> String {
    let mut chars = Vec::new();
    loop {
        let rem = col_idx % 26;
        chars.push((b'A' + u8::try_from(rem).unwrap_or(0)) as char);
        if col_idx < 26 {
            break;
        }
        col_idx = (col_idx / 26) - 1;
    }
    chars.into_iter().rev().collect()
}

fn decode_xml_entities_basic(input: &str) -> String {
    input
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// Builds a clean standard PDF document from a [`MarkupDocument`] in pure Rust (`FR-DOC-003`).
///
/// Uses standard Type 1 fonts (`Helvetica`, `Helvetica-Bold`, `Courier`, `Helvetica-Oblique`),
/// standard Letter geometry (612x792 pt, 0.75" margins), automatic line-wrapping, block formatting,
/// page headers/footers with dynamic page counts, and stream compression.
///
/// # Errors
/// Returns [`FileFusionError`] if cancellation is triggered or stream serialization fails.
#[allow(
    clippy::too_many_lines,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_possible_wrap
)]
pub fn build_pdf_document(
    doc: &MarkupDocument,
    strip_metadata: bool,
    ctx: &JobContext,
) -> FileFusionResult<Vec<u8>> {
    const PAGE_WIDTH: f32 = 612.0;
    const PAGE_HEIGHT: f32 = 792.0;
    const MARGIN_LEFT: f32 = 54.0;
    const MARGIN_RIGHT: f32 = 54.0;
    const PRINTABLE_WIDTH: f32 = PAGE_WIDTH - MARGIN_LEFT - MARGIN_RIGHT;
    const MARGIN_TOP: f32 = 54.0;
    const MARGIN_BOTTOM: f32 = 54.0;
    const TOP_Y: f32 = PAGE_HEIGHT - MARGIN_TOP;
    const BOTTOM_Y: f32 = MARGIN_BOTTOM;

    ctx.check_cancelled()?;

    let mut doc_out = Document::with_version("1.5");
    let root_pages_id = doc_out.new_object_id();

    let font_helvetica = doc_out.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica",
    });
    let font_helvetica_bold = doc_out.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica-Bold",
    });
    let font_courier = doc_out.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Courier",
    });
    let font_helvetica_oblique = doc_out.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => "Helvetica-Oblique",
    });

    let res_dict = dictionary! {
        "Font" => dictionary! {
            "F1" => font_helvetica,
            "F2" => font_helvetica_bold,
            "F3" => font_courier,
            "F4" => font_helvetica_oblique,
        },
    };
    let res_id = doc_out.add_object(res_dict);

    let mut pages_ops: Vec<Vec<String>> = Vec::new();
    let mut current_ops: Vec<String> = Vec::new();
    let mut cursor_y = TOP_Y;

    let mut push_page = |ops: &mut Vec<String>, cur_y: &mut f32| {
        pages_ops.push(std::mem::take(ops));
        *cur_y = TOP_Y;
    };

    if let Some(title) = &doc.title {
        let trimmed_title = title.trim();
        if !trimmed_title.is_empty() {
            let wrapped_title = wrap_text_lines(trimmed_title, 42);
            for line in wrapped_title {
                cursor_y -= 22.0;
                current_ops.push(format!(
                    "BT /F2 18.0 Tf 1 0 0 1 {MARGIN_LEFT:.2} {cursor_y:.2} Tm ({}) Tj ET\n",
                    escape_pdf_string(&line)
                ));
            }
            cursor_y -= 8.0;
            current_ops.push(format!(
                "q 0.5 0.5 0.5 RG 1.0 w {MARGIN_LEFT:.2} {cursor_y:.2} m {:.2} {cursor_y:.2} l S Q\n",
                PAGE_WIDTH - MARGIN_RIGHT
            ));
            cursor_y -= 14.0;
        }
    }

    for block in &doc.blocks {
        ctx.check_cancelled()?;

        match block {
            BlockNode::Heading { level, inlines } => {
                let text = flatten_inlines_plain(inlines);
                let trimmed = text.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let (font_size, line_height, max_chars, space_before, space_after) = match *level {
                    1 => (16.0f32, 20.0f32, 50usize, 16.0f32, 8.0f32),
                    2 => (13.5, 18.0, 60, 12.0, 6.0),
                    3 => (12.0, 16.0, 70, 10.0, 4.0),
                    _ => (10.5, 14.0, 80, 8.0, 4.0),
                };
                let lines = wrap_text_lines(trimmed, max_chars);
                let total_h = space_before + (lines.len() as f32 * line_height) + space_after;
                if cursor_y - total_h < BOTTOM_Y && !current_ops.is_empty() {
                    push_page(&mut current_ops, &mut cursor_y);
                }
                cursor_y -= space_before;
                for line in lines {
                    cursor_y -= line_height;
                    current_ops.push(format!(
                        "BT /F2 {font_size:.1} Tf 1 0 0 1 {MARGIN_LEFT:.2} {cursor_y:.2} Tm ({}) Tj ET\n",
                        escape_pdf_string(&line)
                    ));
                }
                cursor_y -= space_after;
            }

            BlockNode::Paragraph(inlines) => {
                let text = flatten_inlines_plain(inlines);
                let trimmed = text.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let lines = wrap_text_lines(trimmed, 85);
                for line in lines {
                    if cursor_y - 14.0 < BOTTOM_Y && !current_ops.is_empty() {
                        push_page(&mut current_ops, &mut cursor_y);
                    }
                    cursor_y -= 14.0;
                    current_ops.push(format!(
                        "BT /F1 10.5 Tf 1 0 0 1 {MARGIN_LEFT:.2} {cursor_y:.2} Tm ({}) Tj ET\n",
                        escape_pdf_string(&line)
                    ));
                }
                cursor_y -= 6.0;
            }

            BlockNode::BlockQuote(inlines) => {
                let text = flatten_inlines_plain(inlines);
                let trimmed = text.trim();
                if trimmed.is_empty() {
                    continue;
                }
                let lines = wrap_text_lines(trimmed, 78);
                let quote_start_y = cursor_y;
                for line in &lines {
                    if cursor_y - 13.5 < BOTTOM_Y && !current_ops.is_empty() {
                        push_page(&mut current_ops, &mut cursor_y);
                    }
                    cursor_y -= 13.5;
                    current_ops.push(format!(
                        "BT /F4 10.0 Tf 1 0 0 1 70.00 {cursor_y:.2} Tm ({}) Tj ET\n",
                        escape_pdf_string(line)
                    ));
                }
                current_ops.push(format!(
                    "q 0.6 0.6 0.6 RG 1.5 w 60.00 {quote_start_y:.2} m 60.00 {cursor_y:.2} l S Q\n"
                ));
                cursor_y -= 6.0;
            }

            BlockNode::CodeBlock { code, .. } => {
                let raw_lines = code.lines().collect::<Vec<_>>();
                for raw in raw_lines {
                    let wrapped = if raw.len() > 95 {
                        wrap_text_lines(raw, 95)
                    } else {
                        vec![raw.to_string()]
                    };
                    for line in wrapped {
                        if cursor_y - 11.5 < BOTTOM_Y && !current_ops.is_empty() {
                            push_page(&mut current_ops, &mut cursor_y);
                        }
                        cursor_y -= 11.5;
                        current_ops.push(format!(
                            "BT /F3 8.5 Tf 1 0 0 1 64.00 {cursor_y:.2} Tm ({}) Tj ET\n",
                            escape_pdf_string(&line)
                        ));
                    }
                }
                cursor_y -= 6.0;
            }

            BlockNode::List { ordered, items } => {
                for (item_idx, item_inlines) in items.iter().enumerate() {
                    let text = flatten_inlines_plain(item_inlines);
                    let trimmed = text.trim();
                    if trimmed.is_empty() {
                        continue;
                    }
                    let prefix = if *ordered {
                        format!("{}. ", item_idx + 1)
                    } else {
                        String::from("* ")
                    };
                    let lines = wrap_text_lines(trimmed, 80);
                    for (line_idx, line) in lines.iter().enumerate() {
                        if cursor_y - 14.0 < BOTTOM_Y && !current_ops.is_empty() {
                            push_page(&mut current_ops, &mut cursor_y);
                        }
                        cursor_y -= 14.0;
                        if line_idx == 0 {
                            current_ops.push(format!(
                                "BT /F2 10.0 Tf 1 0 0 1 {MARGIN_LEFT:.2} {cursor_y:.2} Tm ({}) Tj ET\n",
                                escape_pdf_string(&prefix)
                            ));
                        }
                        current_ops.push(format!(
                            "BT /F1 10.5 Tf 1 0 0 1 70.00 {cursor_y:.2} Tm ({}) Tj ET\n",
                            escape_pdf_string(line)
                        ));
                    }
                    cursor_y -= 3.0;
                }
                cursor_y -= 3.0;
            }

            BlockNode::Table { headers, rows } => {
                let col_count = headers
                    .len()
                    .max(rows.first().map_or(1, std::vec::Vec::len))
                    .max(1);
                let col_width = PRINTABLE_WIDTH / (col_count as f32);
                let max_cell_chars = (col_width / 5.5).floor() as usize;

                if !headers.is_empty() {
                    if cursor_y - 18.0 < BOTTOM_Y && !current_ops.is_empty() {
                        push_page(&mut current_ops, &mut cursor_y);
                    }
                    cursor_y -= 15.0;
                    for (c_idx, h_inlines) in headers.iter().enumerate() {
                        let text = flatten_inlines_plain(h_inlines);
                        let cell_x = MARGIN_LEFT + (c_idx as f32 * col_width);
                        let clipped = if text.len() > max_cell_chars && max_cell_chars > 3 {
                            format!("{}...", &text[..max_cell_chars - 3])
                        } else {
                            text
                        };
                        current_ops.push(format!(
                            "BT /F2 9.5 Tf 1 0 0 1 {cell_x:.2} {cursor_y:.2} Tm ({}) Tj ET\n",
                            escape_pdf_string(&clipped)
                        ));
                    }
                    cursor_y -= 4.0;
                    current_ops.push(format!(
                        "q 0.5 0.5 0.5 RG 0.75 w {MARGIN_LEFT:.2} {cursor_y:.2} m {:.2} {cursor_y:.2} l S Q\n",
                        PAGE_WIDTH - MARGIN_RIGHT
                    ));
                }

                for row in rows {
                    if cursor_y - 15.0 < BOTTOM_Y && !current_ops.is_empty() {
                        push_page(&mut current_ops, &mut cursor_y);
                    }
                    cursor_y -= 14.0;
                    for (c_idx, cell_inlines) in row.iter().enumerate() {
                        let text = flatten_inlines_plain(cell_inlines);
                        let cell_x = MARGIN_LEFT + (c_idx as f32 * col_width);
                        let clipped = if text.len() > max_cell_chars && max_cell_chars > 3 {
                            format!("{}...", &text[..max_cell_chars - 3])
                        } else {
                            text
                        };
                        current_ops.push(format!(
                            "BT /F1 9.0 Tf 1 0 0 1 {cell_x:.2} {cursor_y:.2} Tm ({}) Tj ET\n",
                            escape_pdf_string(&clipped)
                        ));
                    }
                }
                cursor_y -= 8.0;
            }

            BlockNode::ThematicBreak => {
                if cursor_y - 16.0 < BOTTOM_Y && !current_ops.is_empty() {
                    push_page(&mut current_ops, &mut cursor_y);
                }
                cursor_y -= 8.0;
                current_ops.push(format!(
                    "q 0.75 0.75 0.75 RG 0.5 w {MARGIN_LEFT:.2} {cursor_y:.2} m {:.2} {cursor_y:.2} l S Q\n",
                    PAGE_WIDTH - MARGIN_RIGHT
                ));
                cursor_y -= 8.0;
            }
        }
    }

    if !current_ops.is_empty() || pages_ops.is_empty() {
        pages_ops.push(current_ops);
    }

    let total_pages = pages_ops.len().max(1);
    let mut page_ids = Vec::new();

    for (p_idx, mut page_ops) in pages_ops.into_iter().enumerate() {
        let page_num = p_idx + 1;
        page_ops.push(format!(
            "BT /F1 9.0 Tf 0.45 0.45 0.45 rg 1 0 0 1 {:.2} 30.00 Tm ({page_num} / {total_pages}) Tj ET\n",
            PAGE_WIDTH - MARGIN_RIGHT - 40.0
        ));
        let content_bytes = page_ops.concat().into_bytes();
        let content_id = doc_out.add_object(Stream::new(dictionary! {}, content_bytes));
        let page_id = doc_out.add_object(dictionary! {
            "Type" => "Page",
            "Parent" => root_pages_id,
            "MediaBox" => vec![0.into(), 0.into(), Object::Real(PAGE_WIDTH), Object::Real(PAGE_HEIGHT)],
            "Resources" => res_id,
            "Contents" => Object::Reference(content_id),
        });
        page_ids.push(page_id);
    }

    doc_out.objects.insert(
        root_pages_id,
        Object::Dictionary(dictionary! {
            "Type" => "Pages",
            "Kids" => page_ids.into_iter().map(Object::Reference).collect::<Vec<_>>(),
            "Count" => total_pages as i64,
        }),
    );

    let catalog_id = doc_out.add_object(dictionary! {
        "Type" => "Catalog",
        "Pages" => root_pages_id,
    });
    doc_out.trailer.set("Root", catalog_id);

    if !strip_metadata {
        if let Some(title) = &doc.title {
            let info_id = doc_out.add_object(dictionary! {
                "Title" => Object::String(title.as_bytes().to_vec(), lopdf::StringFormat::Literal),
                "Producer" => Object::String(b"FileFusion Pure-Rust Engine".to_vec(), lopdf::StringFormat::Literal),
            });
            doc_out.trailer.set("Info", info_id);
        }
    }

    doc_out.compress();
    let mut out_bytes = Vec::new();
    if doc_out.save_modern(&mut out_bytes).is_ok() && !out_bytes.is_empty() {
        return Ok(out_bytes);
    }
    out_bytes.clear();
    doc_out.save_to(&mut out_bytes).map_err(|err| {
        FileFusionError::new(
            ErrorCode::FmtCorrupt,
            format!("failed to serialize PDF document: {err}"),
        )
    })?;

    Ok(out_bytes)
}

fn escape_pdf_string(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '(' => out.push_str("\\("),
            ')' => out.push_str("\\)"),
            '\r' | '\n' | '\u{00A0}' => out.push(' '),
            '\u{2018}' | '\u{2019}' | '\u{2032}' => out.push('\''),
            '\u{201C}' | '\u{201D}' | '\u{2033}' => out.push('"'),
            '\u{2013}' | '\u{2014}' | '\u{2212}' => out.push('-'),
            '\u{2026}' => out.push_str("..."),
            '\u{2022}' | '\u{25CF}' => out.push('*'),
            '\u{00A9}' => out.push_str("(c)"),
            '\u{00AE}' => out.push_str("(R)"),
            '\u{2122}' => out.push_str("(TM)"),
            '\u{00D7}' => out.push('x'),
            '\u{00F7}' => out.push('/'),
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' => out.push('a'),
            'Á' | 'À' | 'Â' | 'Ä' | 'Ã' | 'Å' => out.push('A'),
            'é' | 'è' | 'ê' | 'ë' => out.push('e'),
            'É' | 'È' | 'Ê' | 'Ë' => out.push('E'),
            'í' | 'ì' | 'î' | 'ï' => out.push('i'),
            'Í' | 'Ì' | 'Î' | 'Ï' => out.push('I'),
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' => out.push('o'),
            'Ó' | 'Ò' | 'Ô' | 'Ö' | 'Õ' | 'Ø' => out.push('O'),
            'ú' | 'ù' | 'û' | 'ü' => out.push('u'),
            'Ú' | 'Ù' | 'Û' | 'Ü' => out.push('U'),
            'ñ' => out.push('n'),
            'Ñ' => out.push('N'),
            'ç' => out.push('c'),
            'Ç' => out.push('C'),
            'ß' => out.push_str("ss"),
            c if c.is_ascii() => {
                let byte = c as u8;
                if (32..=126).contains(&byte) {
                    out.push(c);
                } else {
                    out.push(' ');
                }
            }
            _ => out.push(' '),
        }
    }
    out
}

fn wrap_text_lines(text: &str, max_chars: usize) -> Vec<String> {
    let mut lines = Vec::new();
    let words = text.split_whitespace().collect::<Vec<_>>();
    if words.is_empty() {
        return lines;
    }
    let mut current_line = String::new();
    for word in words {
        if current_line.is_empty() {
            if word.len() > max_chars {
                let mut start = 0;
                while start < word.len() {
                    let end = (start + max_chars).min(word.len());
                    lines.push(word[start..end].to_string());
                    start = end;
                }
            } else {
                current_line.push_str(word);
            }
        } else if current_line.len() + 1 + word.len() <= max_chars {
            current_line.push(' ');
            current_line.push_str(word);
        } else {
            lines.push(current_line);
            current_line = String::new();
            if word.len() > max_chars {
                let mut start = 0;
                while start < word.len() {
                    let end = (start + max_chars).min(word.len());
                    lines.push(word[start..end].to_string());
                    start = end;
                }
            } else {
                current_line.push_str(word);
            }
        }
    }
    if !current_line.is_empty() {
        lines.push(current_line);
    }
    lines
}

/// Keeps `serde_json` helpers active cleanly across all build modes.
#[allow(dead_code)]
fn _unused_map_guard(_m: Map<String, Value>) {}

/// Resolves a path relative to an EPUB chapter directory to be relative to the OPF package root.
fn resolve_relative_url_to_opf(ch_sub_dir: &str, rel_url: &str) -> String {
    let trimmed = rel_url.trim();
    if trimmed.is_empty()
        || trimmed.starts_with("http://")
        || trimmed.starts_with("https://")
        || trimmed.starts_with("data:")
        || trimmed.starts_with('#')
        || trimmed.starts_with('/')
    {
        return rel_url.to_string();
    }

    let (file_part, fragment_part) = match trimmed.find('#') {
        Some(idx) => (&trimmed[..idx], &trimmed[idx..]),
        None => (trimmed, ""),
    };

    if file_part.is_empty() {
        return rel_url.to_string();
    }

    let mut parts: Vec<&str> = Vec::new();
    if !ch_sub_dir.is_empty() {
        for segment in ch_sub_dir.split('/') {
            let s = segment.trim();
            if !s.is_empty() && s != "." {
                parts.push(s);
            }
        }
    }

    for segment in file_part.split('/') {
        let s = segment.trim();
        if s == ".." {
            parts.pop();
        } else if !s.is_empty() && s != "." {
            parts.push(s);
        }
    }

    let resolved = parts.join("/");
    if fragment_part.is_empty() {
        resolved
    } else {
        format!("{resolved}{fragment_part}")
    }
}

/// Rewrites relative `src="path"`, `xlink:href="path"`, and `<image href="path"` attributes
/// in extracted chapter HTML fragments to be correctly rooted at the OPF directory.
fn rewrite_relative_urls_in_html(html: &str, ch_sub_dir: &str) -> String {
    if ch_sub_dir.is_empty() {
        return html.to_string();
    }

    let mut out = String::with_capacity(html.len() + 1024);
    let mut pos = 0usize;

    while pos < html.len() {
        let slice = &html[pos..];
        let next_match = [
            slice.find("src=").map(|i| (i, 4, "src=")),
            slice.find("xlink:href=").map(|i| (i, 11, "xlink:href=")),
            slice.find("href=").map(|i| (i, 5, "href=")),
        ]
        .into_iter()
        .flatten()
        .min_by_key(|&(idx, _, _)| idx);

        if let Some((rel_idx, attr_len, attr_prefix)) = next_match {
            let match_start = pos + rel_idx;
            out.push_str(&html[pos..match_start]);
            let after_attr = match_start + attr_len;

            if after_attr < html.len() {
                let quote_char = html[after_attr..].chars().next().unwrap_or(' ');
                if quote_char == '"' || quote_char == '\'' {
                    let val_start = after_attr + 1;
                    if let Some(val_len) = html[val_start..].find(quote_char) {
                        let original_val = &html[val_start..val_start + val_len];
                        let resolved_val = resolve_relative_url_to_opf(ch_sub_dir, original_val);
                        out.push_str(attr_prefix);
                        out.push(quote_char);
                        out.push_str(&resolved_val);
                        out.push(quote_char);
                        pos = val_start + val_len + 1;
                        continue;
                    }
                }
            }
            out.push_str(attr_prefix);
            pos = after_attr;
        } else {
            out.push_str(&html[pos..]);
            break;
        }
    }

    out
}

/// Sanitizes chapter-level `<style>` blocks, stripping body flex/overflow locks that cause pagination skipping.
fn sanitize_chapter_style(style_css: &str) -> String {
    let mut clean = String::with_capacity(style_css.len());
    for line in style_css.lines() {
        let lower = line.to_ascii_lowercase();
        if lower.contains("overflow") {
            continue;
        }
        if lower.contains("height") && (lower.contains("100%") || lower.contains("100vh")) {
            continue;
        }
        if lower.contains("display") && lower.contains("flex") {
            continue;
        }
        if lower.contains("position") && (lower.contains("fixed") || lower.contains("absolute")) {
            continue;
        }
        clean.push_str(line);
        clean.push('\n');
    }
    clean
        .replace("html, body", ".epub-chapter")
        .replace("body, html", ".epub-chapter")
        .replace("body {", ".epub-chapter {")
        .replace("body{", ".epub-chapter{")
        .replace("html {", ".epub-chapter {")
        .replace("html{", ".epub-chapter{")
}

/// Parses a 1-based page or chapter range string (e.g. "1-5", "2, 4, 7-10", "all") into 0-based unique sorted indices.
#[must_use]
pub fn parse_page_range(range_str: &str, total_items: usize) -> Vec<usize> {
    if total_items == 0 {
        return Vec::new();
    }
    let trimmed = range_str.trim();
    if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("all") {
        return (0..total_items).collect();
    }

    let mut indices = Vec::new();
    for part in trimmed.split(',') {
        let p = part.trim();
        if p.is_empty() {
            continue;
        }
        if let Some((start_s, end_s)) = p.split_once('-') {
            let start = start_s.trim().parse::<usize>().unwrap_or(1);
            let end = end_s.trim().parse::<usize>().unwrap_or(total_items);
            let s_idx = start.saturating_sub(1).min(total_items);
            let e_idx = end.min(total_items);
            if s_idx < e_idx {
                for i in s_idx..e_idx {
                    indices.push(i);
                }
            }
        } else if let Ok(num) = p.parse::<usize>() {
            if num >= 1 && num <= total_items {
                indices.push(num - 1);
            }
        }
    }

    if indices.is_empty() {
        return (0..total_items).collect();
    }

    indices.sort_unstable();
    indices.dedup();
    indices
}

/// Unpacks an EPUB container into a temporary directory and produces a single, combined,
/// print-ready HTML file referencing unpacked CSS and images with publication print styles.
///
/// # Errors
/// Returns [`FileFusionError`] on ZIP corruption, security violations, or missing OPF manifests.
pub fn unpack_epub_to_printable_html(
    raw_zip: &[u8],
    work_dir: &std::path::Path,
    limits: &ResourceLimits,
    ctx: &JobContext,
) -> FileFusionResult<std::path::PathBuf> {
    unpack_epub_to_printable_html_with_range(raw_zip, work_dir, None, limits, ctx)
        .map(|(p, _, _)| p)
}

/// Unpacks an EPUB container with an optional chapter range filter and produces a single, combined,
/// print-ready HTML file returning `(html_path, total_chapters_available, chapters_converted)`.
///
/// # Errors
/// Returns [`FileFusionError`] on ZIP corruption, security violations, or missing OPF manifests.
#[allow(clippy::too_many_lines)]
pub fn unpack_epub_to_printable_html_with_range(
    raw_zip: &[u8],
    work_dir: &std::path::Path,
    page_range: Option<&str>,
    limits: &ResourceLimits,
    ctx: &JobContext,
) -> FileFusionResult<(std::path::PathBuf, usize, usize)> {
    ctx.check_cancelled()?;
    let entries = read_validated_zip_entries(raw_zip, limits, ctx)?;
    reject_xml_entity_bombs(&entries)?;

    // 1. Write all validated entries into work_dir preserving folder structure
    for (rel_path, bytes) in &entries {
        let clean_path = rel_path.trim_start_matches('/').trim_start_matches('\\');
        if clean_path.contains("..") {
            continue;
        }
        let target_path = work_dir.join(clean_path);
        if let Some(parent) = target_path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(&target_path, bytes)?;
    }

    // 2. Locate OPF file via META-INF/container.xml
    let opf_path = find_zip_entry_text(&entries, "META-INF/container.xml")
        .and_then(|c| {
            iter_xml_tags_with_attrs(c, "rootfile")
                .find_map(|(attrs, _)| extract_attr_value(attrs, "full-path"))
        })
        .unwrap_or_else(|| String::from("OEBPS/content.opf"));

    let opf_dir = opf_path.rsplit_once('/').map_or("", |(dir, _)| dir);

    let mut manifest = HashMap::new();
    let mut spine_ids = Vec::new();
    let mut book_title = String::from("EPUB Document");

    if let Some(opf_xml) = find_zip_entry_text(&entries, &opf_path) {
        if let Some(dc_title) = iter_xml_blocks(opf_xml, "dc:title").next() {
            let t = decode_xml_entities_basic(dc_title).trim().to_owned();
            if !t.is_empty() {
                book_title = t;
            }
        }
        for (attrs, _) in iter_xml_tags_with_attrs(opf_xml, "item") {
            if let (Some(id), Some(href)) = (
                extract_attr_value(attrs, "id"),
                extract_attr_value(attrs, "href"),
            ) {
                let resolved = if opf_dir.is_empty() {
                    href
                } else {
                    format!("{opf_dir}/{href}")
                };
                manifest.insert(id, resolved);
            }
        }
        for (attrs, _) in iter_xml_tags_with_attrs(opf_xml, "itemref") {
            if let Some(idref) = extract_attr_value(attrs, "idref") {
                spine_ids.push(idref);
            }
        }
    }

    // Fallback: if spine was missing, discover all XHTML entries in manifest order
    if spine_ids.is_empty() {
        let mut xhtml_paths: Vec<_> = manifest
            .iter()
            .filter(|(_, p)| {
                std::path::Path::new(p.as_str())
                    .extension()
                    .is_some_and(|ext| {
                        ext.eq_ignore_ascii_case("xhtml") || ext.eq_ignore_ascii_case("html")
                    })
            })
            .collect();
        xhtml_paths.sort_by_key(|(_, p)| p.as_str());
        for (id, _) in xhtml_paths {
            spine_ids.push(id.clone());
        }
    }

    let total_chapters_available = spine_ids.len();
    let selected_indices = page_range.map_or_else(
        || (0..total_chapters_available).collect(),
        |r| parse_page_range(r, total_chapters_available),
    );
    let chapters_converted = selected_indices.len();

    // 3. Assemble chapters in spine order into a unified HTML document
    let mut css_links = String::new();
    let mut body_sections = String::new();

    for (idx, idref) in spine_ids.into_iter().enumerate() {
        if !selected_indices.contains(&idx) {
            continue;
        }
        let Some(path) = manifest.get(&idref) else {
            continue;
        };

        if let Some(xhtml) = find_zip_entry_text(&entries, path) {
            let ch_dir = path.rsplit_once('/').map_or("", |(d, _)| d);
            let ch_sub_dir = if ch_dir == opf_dir || ch_dir.is_empty() {
                ""
            } else if let Some(sub) = ch_dir.strip_prefix(opf_dir) {
                sub.trim_start_matches('/')
            } else {
                ch_dir
            };

            // Extract stylesheet links
            for (attrs, _) in iter_xml_tags_with_attrs(xhtml, "link") {
                if let (Some(rel), Some(href)) = (
                    extract_attr_value(attrs, "rel"),
                    extract_attr_value(attrs, "href"),
                ) {
                    if rel.eq_ignore_ascii_case("stylesheet") {
                        let rel_to_opf = resolve_relative_url_to_opf(ch_sub_dir, &href);
                        let link_tag = format!(r#"<link rel="stylesheet" href="{rel_to_opf}" />"#);
                        if !css_links.contains(&link_tag) {
                            css_links.push_str("    ");
                            css_links.push_str(&link_tag);
                            css_links.push('\n');
                        }
                    }
                }
            }

            // Extract chapter-level <style> tags (sanitized against overflow traps)
            for (_, style_body) in iter_xml_tags_with_attrs(xhtml, "style") {
                let sanitized = sanitize_chapter_style(style_body);
                if !sanitized.trim().is_empty() {
                    css_links.push_str("    <style>\n");
                    css_links.push_str(&sanitized);
                    css_links.push_str("\n    </style>\n");
                }
            }

            // Extract body content
            let body_content = if let Some(body_start) = xhtml.find("<body") {
                if let Some(tag_end) = xhtml[body_start..].find('>') {
                    let inner_start = body_start + tag_end + 1;
                    if let Some(body_end) = xhtml[inner_start..].find("</body>") {
                        &xhtml[inner_start..inner_start + body_end]
                    } else {
                        &xhtml[inner_start..]
                    }
                } else {
                    xhtml
                }
            } else {
                xhtml
            };

            // Rewrite relative image and link paths relative to OPF root
            let resolved_body = rewrite_relative_urls_in_html(body_content, ch_sub_dir);

            body_sections.push_str(r#"<div class="epub-chapter">"#);
            body_sections.push('\n');
            body_sections.push_str(&resolved_body);
            body_sections.push_str("\n</div>\n");
        }
    }

    // 4. Generate master full_book.html inside opf_dir on disk
    let full_html = format!(
        r#"<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="utf-8" />
    <title>{book_title}</title>
{css_links}
    <style>
        @page {{
            size: letter;
            margin: 15mm 15mm 15mm 15mm;
        }}
        * {{
            box-sizing: border-box !important;
        }}
        html, body {{
            margin: 0 !important;
            padding: 0 !important;
            width: 100% !important;
            height: auto !important;
            min-height: 0 !important;
            max-height: none !important;
            overflow: visible !important;
            display: block !important;
            position: static !important;
            font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Roboto, Helvetica, Arial, sans-serif;
            line-height: 1.5;
            color: #111;
        }}
        div, p, section, article {{
            break-inside: auto !important;
            page-break-inside: auto !important;
        }}
        .epub-chapter {{
            page-break-before: always !important;
            break-before: page !important;
            overflow: visible !important;
            height: auto !important;
            min-height: 0 !important;
            max-height: none !important;
            display: block !important;
            position: static !important;
            padding-bottom: 2em;
        }}
        .epub-chapter:first-child {{
            page-break-before: avoid !important;
            break-before: avoid !important;
        }}
        h1, h2, h3, h4, h5, h6 {{
            page-break-after: avoid !important;
            break-after: avoid !important;
        }}
        pre, blockquote, table, figure {{
            page-break-inside: avoid;
            break-inside: avoid;
        }}
        img {{
            max-width: 100% !important;
            max-height: 85vh !important;
            object-fit: contain !important;
            page-break-inside: avoid;
            break-inside: avoid;
        }}
        .epub-chapter:first-child img {{
            max-height: 85vh !important;
            object-fit: contain !important;
            margin: 0 auto !important;
            display: block !important;
        }}
        @media print {{
            html, body {{
                overflow: visible !important;
                height: auto !important;
                min-height: 0 !important;
                max-height: none !important;
                display: block !important;
            }}
            .epub-chapter {{
                page-break-before: always !important;
                break-before: page !important;
                overflow: visible !important;
                height: auto !important;
                display: block !important;
            }}
            .epub-chapter:first-child {{
                page-break-before: avoid !important;
                break-before: avoid !important;
            }}
        }}
    </style>
</head>
<body>
{body_sections}
</body>
</html>"#
    );

    let opf_disk_dir = work_dir.join(opf_dir);
    std::fs::create_dir_all(&opf_disk_dir)?;
    let html_path = opf_disk_dir.join("full_book.html");
    std::fs::write(&html_path, full_html.as_bytes())?;

    Ok((html_path, total_chapters_available, chapters_converted))
}

/// Converts PDF bytes into an EPUB 3 archive using `lopdf` page and text extraction (`FR-DOC-003`).
///
/// # Errors
/// Returns [`FileFusionError`] if the PDF is corrupt, encrypted, or empty.
pub fn convert_pdf_to_epub_bytes(
    raw_pdf: &[u8],
    strip_metadata: bool,
    limits: &ResourceLimits,
    ctx: &JobContext,
) -> FileFusionResult<Vec<u8>> {
    convert_pdf_to_epub_bytes_with_range(raw_pdf, strip_metadata, None, limits, ctx)
        .map(|(b, _, _)| b)
}

/// Converts PDF bytes with an optional page range filter into an EPUB 3 archive returning `(epub_bytes, total_pages, pages_converted)`.
///
/// # Errors
/// Returns [`FileFusionError`] if the PDF is corrupt, encrypted, or empty.
#[allow(clippy::too_many_lines)]
pub fn convert_pdf_to_epub_bytes_with_range(
    raw_pdf: &[u8],
    strip_metadata: bool,
    page_range: Option<&str>,
    _limits: &ResourceLimits,
    ctx: &JobContext,
) -> FileFusionResult<(Vec<u8>, usize, usize)> {
    ctx.check_cancelled()?;
    if raw_pdf.is_empty() {
        return Err(FileFusionError::new(
            ErrorCode::FmtCorrupt,
            "PDF input payload is empty",
        ));
    }

    let doc = Document::load_mem(raw_pdf).map_err(|e| {
        FileFusionError::new(
            ErrorCode::FmtCorrupt,
            format!("Failed to parse PDF document for EPUB conversion: {e}"),
        )
    })?;

    let pages = doc.get_pages();
    if pages.is_empty() {
        return Err(FileFusionError::new(
            ErrorCode::FmtCorrupt,
            "PDF document contains zero readable pages",
        ));
    }

    let total_pages = pages.len();
    let selected_indices = page_range.map_or_else(
        || (0..total_pages).collect(),
        |r| parse_page_range(r, total_pages),
    );
    let pages_converted = selected_indices.len();

    let mut blocks = Vec::new();

    // Extract title from PDF info dictionary if present
    let doc_title = doc
        .trailer
        .get(b"Info")
        .ok()
        .and_then(|info_obj| info_obj.as_reference().ok())
        .and_then(|info_id| doc.get_object(info_id).ok())
        .and_then(|dict_obj| dict_obj.as_dict().ok())
        .and_then(|dict| dict.get(b"Title").ok())
        .and_then(|t_obj| match t_obj {
            Object::String(bytes, _) => std::str::from_utf8(bytes).ok(),
            _ => None,
        })
        .unwrap_or("Converted PDF Document")
        .to_string();

    blocks.push(BlockNode::Heading {
        level: 1,
        inlines: vec![InlineNode::Text(doc_title.clone())],
    });

    let mut doc_images: HashMap<String, Vec<u8>> = HashMap::new();
    let mut page_num = 1;
    let page_keys: Vec<_> = pages.keys().copied().collect();
    for (idx, num) in page_keys.into_iter().enumerate() {
        if !selected_indices.contains(&idx) {
            continue;
        }
        ctx.check_cancelled()?;

        let mut page_has_images = false;
        let page_id = pages[&num];
        let page_img_ids = extract_page_image_ids(&doc, page_id);
        for (img_i, img_id) in page_img_ids.into_iter().enumerate() {
            if let Some(Object::Stream(stream)) = doc.objects.get(&img_id) {
                if dict_has_name(&stream.dict, b"Subtype", b"Image") {
                    let filter_name = extract_primary_filter(&stream.dict);
                    if filter_name.as_deref() == Some(b"DCTDecode")
                        && stream.content.starts_with(b"\xFF\xD8\xFF")
                    {
                        let img_rel = format!("images/page_{page_num}_img_{img_i}.jpg");
                        doc_images.insert(img_rel.clone(), stream.content.clone());
                        blocks.push(BlockNode::Paragraph(vec![InlineNode::Image {
                            alt: format!("Figure on page {page_num}"),
                            src: img_rel,
                        }]));
                        page_has_images = true;
                    } else if filter_name.as_deref() == Some(b"FlateDecode") {
                        if let Ok(decomp) = stream.decompressed_content() {
                            let w = stream
                                .dict
                                .get(b"Width")
                                .ok()
                                .and_then(|o| o.as_i64().ok())
                                .unwrap_or(0);
                            let h = stream
                                .dict
                                .get(b"Height")
                                .ok()
                                .and_then(|o| o.as_i64().ok())
                                .unwrap_or(0);
                            if w > 0 && h > 0 {
                                if let (Ok(u_w), Ok(u_h)) = (u32::try_from(w), u32::try_from(h)) {
                                    if let Some(rgb_img) =
                                        image::RgbImage::from_raw(u_w, u_h, decomp.clone())
                                    {
                                        let mut png_buf = Vec::new();
                                        if rgb_img
                                            .write_to(
                                                &mut std::io::Cursor::new(&mut png_buf),
                                                image::ImageFormat::Png,
                                            )
                                            .is_ok()
                                        {
                                            let img_rel =
                                                format!("images/page_{page_num}_img_{img_i}.png");
                                            doc_images.insert(img_rel.clone(), png_buf);
                                            blocks.push(BlockNode::Paragraph(vec![
                                                InlineNode::Image {
                                                    alt: format!("Figure on page {page_num}"),
                                                    src: img_rel,
                                                },
                                            ]));
                                            page_has_images = true;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        let page_text = doc.extract_text(&[num]).unwrap_or_default();
        let trimmed_page = page_text.trim();
        if trimmed_page.is_empty() && !page_has_images {
            page_num += 1;
            continue;
        }

        if page_num > 1 {
            blocks.push(BlockNode::ThematicBreak);
        }

        // Group lines into paragraphs and code blocks, detecting headings
        let mut para_buffer = String::new();
        for raw_line in trimmed_page.lines() {
            let line = raw_line.trim();
            if line.is_empty() {
                if !para_buffer.is_empty() {
                    blocks.push(BlockNode::Paragraph(vec![InlineNode::Text(
                        para_buffer.clone(),
                    )]));
                    para_buffer.clear();
                }
            } else if line.starts_with("CHAPTER ")
                || line.starts_with("Chapter ")
                || line.starts_with("SECTION ")
                || (line.len() <= 60
                    && line.len() > 3
                    && line.chars().all(|c| !c.is_alphabetic() || c.is_uppercase()))
            {
                if !para_buffer.is_empty() {
                    blocks.push(BlockNode::Paragraph(vec![InlineNode::Text(
                        para_buffer.clone(),
                    )]));
                    para_buffer.clear();
                }
                blocks.push(BlockNode::Heading {
                    level: 2,
                    inlines: vec![InlineNode::Text(line.to_string())],
                });
            } else if line.starts_with("    ") || line.starts_with('\t') {
                if !para_buffer.is_empty() {
                    blocks.push(BlockNode::Paragraph(vec![InlineNode::Text(
                        para_buffer.clone(),
                    )]));
                    para_buffer.clear();
                }
                blocks.push(BlockNode::CodeBlock {
                    language: None,
                    code: line.to_string(),
                });
            } else {
                if !para_buffer.is_empty() {
                    para_buffer.push(' ');
                }
                para_buffer.push_str(line);
            }
        }

        if !para_buffer.is_empty() {
            blocks.push(BlockNode::Paragraph(vec![InlineNode::Text(para_buffer)]));
        }

        page_num += 1;
    }

    let markup_doc = MarkupDocument {
        title: Some(doc_title),
        blocks,
        images: doc_images,
    };

    let epub_bytes = build_epub_container(&markup_doc, strip_metadata, ctx)?;
    Ok((epub_bytes, total_pages, pages_converted))
}

fn dict_has_name(dict: &lopdf::Dictionary, key: &[u8], expected: &[u8]) -> bool {
    matches!(dict.get(key), Ok(Object::Name(val)) if val == expected)
}

fn extract_primary_filter(dict: &lopdf::Dictionary) -> Option<Vec<u8>> {
    match dict.get(b"Filter") {
        Ok(Object::Name(name)) => Some(name.clone()),
        Ok(Object::Array(arr)) => arr.first().and_then(|obj| match obj {
            Object::Name(name) => Some(name.clone()),
            _ => None,
        }),
        _ => None,
    }
}

fn extract_page_image_ids(doc: &Document, page_id: ObjectId) -> Vec<ObjectId> {
    let mut out = Vec::new();
    let Ok(page_obj) = doc.get_object(page_id) else {
        return out;
    };
    let Ok(page_dict) = page_obj.as_dict() else {
        return out;
    };

    let resources_obj = match page_dict.get(b"Resources") {
        Ok(Object::Reference(r)) => doc.get_object(*r).ok(),
        Ok(obj) => Some(obj),
        _ => None,
    };
    let Some(res_obj) = resources_obj else {
        return out;
    };
    let Ok(res_dict) = res_obj.as_dict() else {
        return out;
    };
    let Ok(xobj) = res_dict.get(b"XObject") else {
        return out;
    };
    let xobj_dict = match xobj {
        Object::Reference(r) => doc.get_object(*r).ok().and_then(|o| o.as_dict().ok()),
        Object::Dictionary(d) => Some(d),
        _ => None,
    };
    if let Some(xdict) = xobj_dict {
        for (_, val) in xdict {
            if let Ok(id) = val.as_reference() {
                out.push(id);
            }
        }
    }
    out
}

/// Structured single-page payload returned by [`extract_pdf_preview`].
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PdfPreviewPage {
    /// 1-based page number.
    pub page_number: usize,
    /// Decoded Unicode page text.
    pub text: String,
    /// Base64-encoded raster images (`JPEG` or `PNG`) embedded on this page.
    pub images_base64: Vec<String>,
}

/// Structured full-document preview payload returned by [`extract_pdf_preview`]
/// and [`extract_pdf_preview_range`].
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct PdfPreviewPayload {
    /// PDF specification version (e.g. `"1.5"`, `"1.7"`).
    pub pdf_version: String,
    /// Total number of pages in the document.
    pub total_pages: usize,
    /// Whether the document is linearized for fast web view.
    pub is_linearized: bool,
    /// Whether the PDF contains `/Encrypt` trailer security.
    pub is_encrypted: bool,
    /// Total image `XObjects` detected in the document.
    pub image_count: usize,
    /// Active page-range filter applied (e.g. `"1-20"`), or `None` for all pages.
    #[serde(default)]
    pub range_applied: Option<String>,
    /// True when more pages exist beyond the highest page included in `pages`.
    #[serde(default)]
    pub has_more: bool,
    /// Honest host rasterizer probe (`"pdfium_dynamic"`, `"pdftoppm_cli"`, or `"lopdf_unicode"`).
    #[serde(default)]
    pub rasterizer_backend: String,
    /// Ordered per-page extracted Unicode text and images.
    pub pages: Vec<PdfPreviewPage>,
}

/// Detects the best available PDF rasterization adapter on the host machine.
#[must_use]
pub fn detect_pdf_rasterizer_backend() -> &'static str {
    let pdfium_names: &[&str] = if cfg!(target_os = "windows") {
        &["pdfium.dll"]
    } else if cfg!(target_os = "macos") {
        &["libpdfium.dylib"]
    } else {
        &["libpdfium.so"]
    };
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            for lib in pdfium_names {
                if dir.join(lib).is_file() {
                    return "pdfium_dynamic";
                }
            }
            let pdftoppm = if cfg!(target_os = "windows") {
                "pdftoppm.exe"
            } else {
                "pdftoppm"
            };
            if dir.join(pdftoppm).is_file() {
                return "pdftoppm_cli";
            }
        }
    }
    "lopdf_unicode"
}

/// Parses a 1-based comma-separated PDF page range spec (e.g. `"1-20"`, `"1-3,7,10-12"`)
/// into sorted unique 1-based page indices bounded by `total_pages`.
///
/// # Errors
/// Returns [`FileFusionError`] if the specification is empty, malformed, or yields no pages.
pub fn parse_preview_page_range(spec: &str, total_pages: usize) -> FileFusionResult<Vec<usize>> {
    if total_pages == 0 {
        return Ok(Vec::new());
    }
    let trimmed = spec.trim();
    if trimmed.is_empty() {
        return Err(FileFusionError::new(
            ErrorCode::FmtCorrupt,
            "PDF page range cannot be empty",
        ));
    }
    let mut selected = std::collections::BTreeSet::new();
    for part in trimmed.split(',') {
        let token = part.trim();
        if token.is_empty() {
            continue;
        }
        if let Some((start_s, end_s)) = token.split_once('-') {
            let start = start_s.trim().parse::<usize>().map_err(|_| {
                FileFusionError::new(
                    ErrorCode::FmtCorrupt,
                    format!("Invalid page range start: '{token}'"),
                )
            })?;
            let end = end_s.trim().parse::<usize>().map_err(|_| {
                FileFusionError::new(
                    ErrorCode::FmtCorrupt,
                    format!("Invalid page range end: '{token}'"),
                )
            })?;
            if start == 0 || end < start {
                return Err(FileFusionError::new(
                    ErrorCode::FmtCorrupt,
                    format!("Invalid ascending 1-based page range: '{token}'"),
                ));
            }
            if start <= total_pages {
                let capped_end = end.min(total_pages);
                for p in start..=capped_end {
                    selected.insert(p);
                }
            }
        } else {
            let single = token.parse::<usize>().map_err(|_| {
                FileFusionError::new(
                    ErrorCode::FmtCorrupt,
                    format!("Invalid page number: '{token}'"),
                )
            })?;
            if single == 0 {
                return Err(FileFusionError::new(
                    ErrorCode::FmtCorrupt,
                    "PDF page numbers are 1-based and must be >= 1",
                ));
            }
            if single <= total_pages {
                selected.insert(single);
            }
        }
    }
    if selected.is_empty() {
        return Err(FileFusionError::new(
            ErrorCode::FmtCorrupt,
            format!("Page range '{trimmed}' lies outside document bounds (1..={total_pages})"),
        ));
    }
    Ok(selected.into_iter().collect())
}

fn encode_base64_bytes(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = usize::from(chunk[0]);
        let b1 = usize::from(*chunk.get(1).unwrap_or(&0));
        let b2 = usize::from(*chunk.get(2).unwrap_or(&0));
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(char::from(TABLE[(triple >> 18) & 0x3F]));
        out.push(char::from(TABLE[(triple >> 12) & 0x3F]));
        out.push(if chunk.len() > 1 {
            char::from(TABLE[(triple >> 6) & 0x3F])
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            char::from(TABLE[triple & 0x3F])
        } else {
            '='
        });
    }
    out
}

fn sanitize_preview_text(raw: &str) -> String {
    let mut cleaned = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch == '\u{FFFD}' {
            continue;
        }
        if ch == '\n' || ch == '\t' {
            cleaned.push(ch);
        } else if ch == '\r' {
            cleaned.push('\n');
        } else if !ch.is_control() {
            cleaned.push(ch);
        }
    }
    cleaned.trim().to_string()
}

/// Extracts complete per-page Unicode text and embedded raster images from a PDF (`FR-DOC-003`).
///
/// Decodes PDF 1.5+ object streams (`/ObjStm`), `/XRef` streams, `FlateDecode`, and `/ToUnicode` `CMaps`
/// across all pages via `lopdf`.
///
/// # Errors
/// Returns [`FileFusionError`] if the PDF cannot be parsed.
pub fn extract_pdf_preview(
    raw_pdf: &[u8],
    ctx: &JobContext,
) -> FileFusionResult<PdfPreviewPayload> {
    extract_pdf_preview_range(raw_pdf, None, ctx)
}

/// Extracts Unicode text and embedded raster images for an optional lazy `--page-range`
/// batch (e.g. `"1-20"`, `"21-40"`) to keep memory bounded on 1,000+ page documents (`17.2.2`).
///
/// # Errors
/// Returns [`FileFusionError`] if the PDF cannot be parsed or `page_range` is malformed.
#[allow(clippy::too_many_lines)]
pub fn extract_pdf_preview_range(
    raw_pdf: &[u8],
    page_range: Option<&str>,
    ctx: &JobContext,
) -> FileFusionResult<PdfPreviewPayload> {
    ctx.check_cancelled()?;
    if raw_pdf.is_empty() {
        return Err(FileFusionError::new(
            ErrorCode::FmtCorrupt,
            "PDF input file is empty",
        ));
    }

    let doc = Document::load_mem(raw_pdf).map_err(|e| {
        FileFusionError::new(
            ErrorCode::FmtCorrupt,
            format!("Failed to parse PDF document for preview: {e}"),
        )
    })?;

    let pages_map = doc.get_pages();
    let total_pages = pages_map.len();
    let is_encrypted = doc.is_encrypted();
    let is_linearized = doc
        .objects
        .values()
        .any(|obj| obj.as_dict().is_ok_and(|d| d.get(b"Linearized").is_ok()));
    let image_count = doc
        .objects
        .values()
        .filter(
            |obj| matches!(obj, Object::Stream(s) if dict_has_name(&s.dict, b"Subtype", b"Image")),
        )
        .count();

    let all_page_nums: Vec<u32> = pages_map.keys().copied().collect();
    let selected_1based = match page_range {
        Some(spec) if !spec.trim().is_empty() => parse_preview_page_range(spec, total_pages)?,
        _ => (1..=total_pages).collect(),
    };
    let highest_selected = selected_1based.last().copied().unwrap_or(0);
    let has_more = highest_selected < total_pages;

    let mut pages_out = Vec::with_capacity(selected_1based.len());
    for page_one_based in selected_1based {
        ctx.check_cancelled()?;
        let Some(&num) = all_page_nums.get(page_one_based.saturating_sub(1)) else {
            continue;
        };
        let page_id = pages_map[&num];
        let mut images_base64 = Vec::new();
        for img_id in extract_page_image_ids(&doc, page_id).into_iter().take(4) {
            if let Some(Object::Stream(stream)) = doc.objects.get(&img_id) {
                if dict_has_name(&stream.dict, b"Subtype", b"Image") {
                    let filter_name = extract_primary_filter(&stream.dict);
                    if filter_name.as_deref() == Some(b"DCTDecode")
                        && stream.content.starts_with(b"\xFF\xD8\xFF")
                        && stream.content.len() <= 4 * 1024 * 1024
                    {
                        images_base64.push(encode_base64_bytes(&stream.content));
                    } else if filter_name.as_deref() == Some(b"FlateDecode") {
                        let w = stream
                            .dict
                            .get(b"Width")
                            .ok()
                            .and_then(|o| o.as_i64().ok())
                            .unwrap_or(0);
                        let h = stream
                            .dict
                            .get(b"Height")
                            .ok()
                            .and_then(|o| o.as_i64().ok())
                            .unwrap_or(0);
                        if w > 0 && h > 0 && w <= 4096 && h <= 4096 {
                            if let (Ok(u_w), Ok(u_h), Ok(decomp)) = (
                                u32::try_from(w),
                                u32::try_from(h),
                                stream.decompressed_content(),
                            ) {
                                if let Some(rgb_img) = image::RgbImage::from_raw(u_w, u_h, decomp) {
                                    let mut png_buf = Vec::new();
                                    if rgb_img
                                        .write_to(
                                            &mut std::io::Cursor::new(&mut png_buf),
                                            image::ImageFormat::Png,
                                        )
                                        .is_ok()
                                        && png_buf.len() <= 4 * 1024 * 1024
                                    {
                                        images_base64.push(encode_base64_bytes(&png_buf));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        let raw_text = doc.extract_text(&[num]).unwrap_or_default();
        let cleaned_text = sanitize_preview_text(&raw_text);
        pages_out.push(PdfPreviewPage {
            page_number: page_one_based,
            text: cleaned_text,
            images_base64,
        });
    }

    Ok(PdfPreviewPayload {
        pdf_version: doc.version.clone(),
        total_pages,
        is_linearized,
        is_encrypted,
        image_count,
        range_applied: page_range
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_string),
        has_more,
        rasterizer_backend: detect_pdf_rasterizer_backend().to_string(),
        pages: pages_out,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_page_range_scenarios() {
        assert_eq!(parse_page_range("", 10), (0..10).collect::<Vec<_>>());
        assert_eq!(parse_page_range("all", 5), vec![0, 1, 2, 3, 4]);
        assert_eq!(parse_page_range("1-3, 5", 8), vec![0, 1, 2, 4]);
        assert_eq!(parse_page_range("2, 4, 6", 6), vec![1, 3, 5]);
        assert_eq!(parse_page_range("5-20", 8), vec![4, 5, 6, 7]);
        assert_eq!(parse_page_range("invalid", 4), vec![0, 1, 2, 3]);
    }

    #[test]
    fn test_extract_pdf_preview_decodes_all_pages_cleanly() -> FileFusionResult<()> {
        let mut md = String::from("# Sample Book\n\nIntroductory page paragraph.\n\n");
        for section in 1..=12 {
            md.push_str("---\n\n## Section ");
            md.push_str(&section.to_string());
            md.push_str("\n\nBody paragraph for section ");
            md.push_str(&section.to_string());
            md.push_str(".\n\n");
        }
        let parsed = crate::markup::parse_markup_document(&md, FormatId::Markdown)?;
        let ctx = JobContext::new("preview-pdf-test", ResourceLimits::default());
        let pdf_bytes = build_pdf_document(&parsed, false, &ctx)?;
        let preview = extract_pdf_preview(&pdf_bytes, &ctx)?;
        assert_eq!(preview.total_pages, preview.pages.len());
        assert!(preview.total_pages >= 1);
        let combined: String = preview
            .pages
            .iter()
            .map(|p| p.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(combined.contains("Sample Book"));
        assert!(combined.contains("Body paragraph for section 12."));
        assert!(!preview.has_more);
        assert_ne!(preview.rasterizer_backend, "");

        let parsed_range = parse_preview_page_range("1-2, 1", 5)?;
        assert_eq!(parsed_range, vec![1, 2]);
        assert!(parse_preview_page_range("0-2", 5).is_err());
        assert!(parse_preview_page_range("99-100", 5).is_err());

        let paged = extract_pdf_preview_range(&pdf_bytes, Some("1-1"), &ctx)?;
        assert_eq!(paged.pages.len(), 1);
        assert_eq!(paged.pages[0].page_number, 1);
        assert_eq!(paged.range_applied.as_deref(), Some("1-1"));
        assert_eq!(paged.has_more, paged.total_pages > 1);
        Ok(())
    }
}
