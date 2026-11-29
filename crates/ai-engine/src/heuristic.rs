//! Local Offline Heuristic Intelligence Engine (`FR-AI-001`).
//!
//! Provides deterministic, 100% offline text summarization, smart filename generation,
//! tabular structure extraction, and plain-English prompt-to-workflow DAG synthesis
//! without requiring any external model weights, runtime downloads, or network calls.

use std::collections::{BTreeMap, HashSet};

use file_core::{ErrorCode, FileFusionError, FileFusionResult};
use serde::{Deserialize, Serialize};

/// Common English stop words filtered out during extractive frequency scoring.
const STOP_WORDS: &[&str] = &[
    "a",
    "about",
    "above",
    "after",
    "again",
    "against",
    "all",
    "am",
    "an",
    "and",
    "any",
    "are",
    "aren't",
    "as",
    "at",
    "be",
    "because",
    "been",
    "before",
    "being",
    "below",
    "between",
    "both",
    "but",
    "by",
    "can't",
    "cannot",
    "could",
    "couldn't",
    "did",
    "didn't",
    "do",
    "does",
    "doesn't",
    "doing",
    "don't",
    "down",
    "during",
    "each",
    "few",
    "for",
    "from",
    "further",
    "had",
    "hadn't",
    "has",
    "hasn't",
    "have",
    "haven't",
    "having",
    "he",
    "he'd",
    "he'll",
    "he's",
    "her",
    "here",
    "here's",
    "hers",
    "herself",
    "him",
    "himself",
    "his",
    "how",
    "how's",
    "i",
    "i'd",
    "i'll",
    "i'm",
    "i've",
    "if",
    "in",
    "into",
    "is",
    "isn't",
    "it",
    "it's",
    "its",
    "itself",
    "let's",
    "me",
    "more",
    "most",
    "mustn't",
    "my",
    "myself",
    "no",
    "nor",
    "not",
    "of",
    "off",
    "on",
    "once",
    "only",
    "or",
    "other",
    "ought",
    "our",
    "ours",
    "ourselves",
    "out",
    "over",
    "own",
    "same",
    "shan't",
    "she",
    "she'd",
    "she'll",
    "she's",
    "should",
    "shouldn't",
    "so",
    "some",
    "such",
    "than",
    "that",
    "that's",
    "the",
    "their",
    "theirs",
    "them",
    "themselves",
    "then",
    "there",
    "there's",
    "these",
    "they",
    "they'd",
    "they'll",
    "they're",
    "they've",
    "this",
    "those",
    "through",
    "to",
    "too",
    "under",
    "until",
    "up",
    "very",
    "was",
    "wasn't",
    "we",
    "we'd",
    "we'll",
    "we're",
    "we've",
    "were",
    "weren't",
    "what",
    "what's",
    "when",
    "when's",
    "where",
    "where's",
    "which",
    "while",
    "who",
    "who's",
    "whom",
    "why",
    "why's",
    "with",
    "won't",
    "would",
    "wouldn't",
    "you",
    "you'd",
    "you'll",
    "you're",
    "you've",
    "your",
    "yours",
    "yourself",
    "yourselves",
];

/// A synthesized workflow step generated from natural language intent (`FR-WFL-002`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SynthesizedWorkflowStep {
    /// Step identifier (e.g. `step_filter_0`).
    pub id: String,
    /// Human-readable step name.
    pub name: String,
    /// Action identifier matching the 10 core engine actions.
    pub action: String,
    /// Upstream dependency parent step IDs.
    pub parents: Vec<String>,
    /// Configured parameter key-value pairs.
    pub parameters: BTreeMap<String, String>,
}

/// A complete synthesized workflow pipeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SynthesizedWorkflowPipeline {
    /// Pipeline ID.
    pub id: String,
    /// Title.
    pub title: String,
    /// Natural language prompt origin.
    pub prompt: String,
    /// Ordered steps forming a strictly acyclic DAG.
    pub steps: Vec<SynthesizedWorkflowStep>,
}

/// Offline deterministic heuristic intelligence engine.
#[derive(Debug, Clone)]
pub struct LocalHeuristicEngine {
    stop_word_set: HashSet<&'static str>,
}

impl Default for LocalHeuristicEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl LocalHeuristicEngine {
    /// Creates a new heuristic engine instance.
    #[must_use]
    pub fn new() -> Self {
        Self {
            stop_word_set: STOP_WORDS.iter().copied().collect(),
        }
    }

    /// Performs extractive multi-sentence summarization using TF frequency and lead-sentence weighting.
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn summarize_text(&self, text: &str, max_sentences: usize) -> String {
        let trimmed = text.trim();
        if trimmed.is_empty() {
            return String::new();
        }

        // Split text into candidate sentences by terminal punctuation (. ! ?)
        let raw_sentences: Vec<&str> = trimmed
            .split(['.', '!', '?'])
            .map(str::trim)
            .filter(|s| !s.is_empty() && s.len() > 10)
            .collect();

        if raw_sentences.len() <= max_sentences {
            return raw_sentences.join(". ") + ".";
        }

        // Build word frequency distribution
        let mut word_freq: BTreeMap<String, usize> = BTreeMap::new();
        for sentence in &raw_sentences {
            for word in sentence.split_whitespace() {
                let clean: String = word
                    .to_lowercase()
                    .chars()
                    .filter(|c| c.is_alphanumeric())
                    .collect();

                if clean.len() > 2 && !self.stop_word_set.contains(clean.as_str()) {
                    *word_freq.entry(clean).or_insert(0) += 1;
                }
            }
        }

        // Score each sentence
        let mut scored_sentences: Vec<(usize, f64, &str)> = Vec::new();
        for (idx, sentence) in raw_sentences.iter().enumerate() {
            let mut score = 0.0;
            let words: Vec<&str> = sentence.split_whitespace().collect();
            if words.is_empty() {
                continue;
            }

            for word in &words {
                let clean: String = word
                    .to_lowercase()
                    .chars()
                    .filter(|c| c.is_alphanumeric())
                    .collect();

                if let Some(freq) = word_freq.get(&clean) {
                    score += *freq as f64;
                }
            }

            // Normalize by length to prevent bias toward run-on sentences
            score /= words.len() as f64;

            // Position bias: first sentence of document and paragraph headers carry higher weight
            if idx == 0 {
                score *= 2.0;
            } else if idx < 3 {
                score *= 1.4;
            }

            scored_sentences.push((idx, score, sentence));
        }

        // Select top N scoring sentences
        scored_sentences.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        let mut top_sentences: Vec<(usize, &str)> = scored_sentences
            .into_iter()
            .take(max_sentences)
            .map(|(idx, _, s)| (idx, s))
            .collect();

        // Restore original chronological sequence for coherent reading order
        top_sentences.sort_by_key(|(idx, _)| *idx);

        let summary_text = top_sentences
            .into_iter()
            .map(|(_, s)| s)
            .collect::<Vec<&str>>()
            .join(". ");

        if summary_text.is_empty() {
            String::new()
        } else {
            summary_text + "."
        }
    }

    /// Generates a standardized, semantic filename from document text (`<date>_<title>.<ext>`).
    #[must_use]
    pub fn suggest_filename(&self, text: &str, extension: &str) -> String {
        let clean_ext = extension.trim_start_matches('.').to_lowercase();
        let fallback = if clean_ext.is_empty() {
            "document.dat".to_string()
        } else {
            format!("document.{clean_ext}")
        };

        let trimmed = text.trim();
        if trimmed.is_empty() {
            return fallback;
        }

        // 1. Detect date pattern (e.g. YYYY-MM-DD or YYYYMMDD)
        let mut detected_date: Option<String> = None;
        for line in trimmed.lines().take(20) {
            if let Some(date_str) = extract_iso_date(line) {
                detected_date = Some(date_str);
                break;
            }
        }

        // 2. Detect title or heading
        let mut detected_title: Option<String> = None;
        for line in trimmed.lines().take(15) {
            let l = line.trim();
            if l.starts_with('#') {
                let heading = l.trim_start_matches('#').trim();
                if !heading.is_empty() {
                    detected_title = Some(sanitize_slug(heading));
                    break;
                }
            } else if l.len() > 4 && l.len() < 80 && !l.ends_with('.') {
                // Potential title line
                detected_title = Some(sanitize_slug(l));
                break;
            }
        }

        let title = detected_title.unwrap_or_else(|| {
            // Fallback: extract top 2 highest-frequency significant words
            let summary = self.summarize_text(trimmed, 1);
            let first_words: String = summary
                .split_whitespace()
                .filter(|w| !self.stop_word_set.contains(w.to_lowercase().as_str()))
                .take(3)
                .collect::<Vec<&str>>()
                .join("-");
            if first_words.is_empty() {
                "file".to_string()
            } else {
                sanitize_slug(&first_words)
            }
        });

        let ext = if clean_ext.is_empty() {
            "bin"
        } else {
            &clean_ext
        };

        match detected_date {
            Some(date) => format!("{date}_{title}.{ext}"),
            None => format!("{title}.{ext}"),
        }
    }

    /// Extracts structured tabular rows and columns from delimited or markdown text.
    #[must_use]
    pub fn extract_table(&self, text: &str) -> Vec<Vec<String>> {
        let mut rows = Vec::new();

        for line in text.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }

            // Check if Markdown pipe table
            if trimmed.starts_with('|') && trimmed.ends_with('|') {
                // Skip separator rows (|---|---|)
                if trimmed.contains("---") {
                    continue;
                }
                let cells: Vec<String> = trimmed
                    .split('|')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(ToString::to_string)
                    .collect();

                if !cells.is_empty() {
                    rows.push(cells);
                }
                continue;
            }

            // Check if comma or tab separated
            let delimiter = if trimmed.contains('\t') {
                '\t'
            } else if trimmed.contains(',') {
                ','
            } else {
                continue;
            };

            let cells: Vec<String> = trimmed
                .split(delimiter)
                .map(str::trim)
                .map(ToString::to_string)
                .collect();

            if cells.len() > 1 {
                rows.push(cells);
            }
        }

        rows
    }

    /// Synthesizes a valid, acyclic `FileFusion` DAG workflow pipeline from natural language prompt.
    ///
    /// # Errors
    /// Returns [`FileFusionError`] if prompt is empty or cannot be converted into valid workflow steps.
    #[allow(clippy::too_many_lines)]
    pub fn prompt_to_workflow(
        &self,
        prompt: &str,
    ) -> FileFusionResult<SynthesizedWorkflowPipeline> {
        let lower = prompt.to_lowercase();
        if lower.trim().is_empty() {
            return Err(FileFusionError::new(
                ErrorCode::FmtUnsupported,
                "Prompt cannot be empty for workflow synthesis",
            ));
        }

        let mut steps = Vec::new();
        let mut last_id: Option<String> = None;
        let mut step_idx = 1;

        // Intent Rule 1: Filtering / Ingestion bounds
        if lower.contains("filter")
            || lower.contains("only")
            || lower.contains("images")
            || lower.contains("files over")
        {
            let id = format!("step_filter_{step_idx}");
            let mut params = BTreeMap::new();
            if lower.contains("image") || lower.contains("png") || lower.contains("jpg") {
                params.insert("extensions".to_string(), "png,jpg,jpeg,webp".to_string());
            }
            if lower.contains("50mb") || lower.contains("50 mb") {
                params.insert("max_size_mb".to_string(), "50".to_string());
            }

            steps.push(SynthesizedWorkflowStep {
                id: id.clone(),
                name: "Filter Ingest Files".to_string(),
                action: "filter".to_string(),
                parents: last_id.map(|p| vec![p]).unwrap_or_default(),
                parameters: params,
            });
            last_id = Some(id);
            step_idx += 1;
        }

        // Intent Rule 2: Deep inspection / Probe
        if lower.contains("inspect")
            || lower.contains("probe")
            || lower.contains("verify magic")
            || lower.contains("hash")
        {
            let id = format!("step_inspect_{step_idx}");
            let mut params = BTreeMap::new();
            params.insert("deep_probe".to_string(), "true".to_string());
            params.insert("compute_hash".to_string(), "blake3".to_string());

            steps.push(SynthesizedWorkflowStep {
                id: id.clone(),
                name: "Inspect Container & Magic Bytes".to_string(),
                action: "inspect".to_string(),
                parents: last_id.map(|p| vec![p]).unwrap_or_default(),
                parameters: params,
            });
            last_id = Some(id);
            step_idx += 1;
        }

        // Intent Rule 3: Privacy & Metadata Scrubbing
        if lower.contains("scrub")
            || lower.contains("strip")
            || lower.contains("privacy")
            || lower.contains("exif")
        {
            let id = format!("step_scrub_{step_idx}");
            let mut params = BTreeMap::new();
            params.insert("strip_gps".to_string(), "true".to_string());
            params.insert("strip_exif".to_string(), "true".to_string());

            steps.push(SynthesizedWorkflowStep {
                id: id.clone(),
                name: "Privacy Metadata Scrub".to_string(),
                action: "metadata_scrub".to_string(),
                parents: last_id.map(|p| vec![p]).unwrap_or_default(),
                parameters: params,
            });
            last_id = Some(id);
            step_idx += 1;
        }

        // Intent Rule 4: Conversion / Transcoding
        if lower.contains("convert")
            || lower.contains("transcode")
            || lower.contains("to webp")
            || lower.contains("to pdf")
            || lower.contains("to markdown")
        {
            let id = format!("step_convert_{step_idx}");
            let mut params = BTreeMap::new();
            let target_format = if lower.contains("webp") {
                "webp"
            } else if lower.contains("pdf") {
                "pdf"
            } else if lower.contains("markdown") || lower.contains("md") {
                "md"
            } else if lower.contains("html") {
                "html"
            } else {
                "webp"
            };
            params.insert("target_format".to_string(), target_format.to_string());

            steps.push(SynthesizedWorkflowStep {
                id: id.clone(),
                name: format!("Convert Format to {target_format}"),
                action: "convert".to_string(),
                parents: last_id.map(|p| vec![p]).unwrap_or_default(),
                parameters: params,
            });
            last_id = Some(id);
            step_idx += 1;
        }

        // Intent Rule 5: Compression & Optimization
        if lower.contains("compress") || lower.contains("shrink") || lower.contains("optimize") {
            let id = format!("step_compress_{step_idx}");
            let mut params = BTreeMap::new();
            let preset = if lower.contains("lossless") {
                "lossless"
            } else if lower.contains("max") {
                "max_compression"
            } else {
                "balanced"
            };
            params.insert("preset".to_string(), preset.to_string());
            params.insert("quality".to_string(), "85".to_string());

            steps.push(SynthesizedWorkflowStep {
                id: id.clone(),
                name: "Compress & Optimize".to_string(),
                action: "compress".to_string(),
                parents: last_id.map(|p| vec![p]).unwrap_or_default(),
                parameters: params,
            });
            last_id = Some(id);
            step_idx += 1;
        }

        // Intent Rule 6: Watermark
        if lower.contains("watermark") || lower.contains("stamp") {
            let id = format!("step_watermark_{step_idx}");
            let mut params = BTreeMap::new();
            params.insert("text".to_string(), "CONFIDENTIAL".to_string());
            params.insert("opacity".to_string(), "0.25".to_string());

            steps.push(SynthesizedWorkflowStep {
                id: id.clone(),
                name: "Apply PDF Watermark".to_string(),
                action: "pdf_watermark".to_string(),
                parents: last_id.map(|p| vec![p]).unwrap_or_default(),
                parameters: params,
            });
            last_id = Some(id);
            step_idx += 1;
        }

        // Intent Rule 7: Protect / Encrypt
        if lower.contains("encrypt")
            || lower.contains("protect")
            || lower.contains("lock")
            || lower.contains("ffenc")
        {
            let action = if lower.contains("ffenc") {
                "encrypt_ffenc"
            } else {
                "pdf_protect"
            };
            let id = format!("step_protect_{step_idx}");
            let mut params = BTreeMap::new();
            params.insert("algorithm".to_string(), "aes256".to_string());

            steps.push(SynthesizedWorkflowStep {
                id: id.clone(),
                name: "Encrypt & Protect".to_string(),
                action: action.to_string(),
                parents: last_id.map(|p| vec![p]).unwrap_or_default(),
                parameters: params,
            });
            last_id = Some(id);
            step_idx += 1;
        }

        // Intent Rule 8: Archive / Packaging
        if lower.contains("archive")
            || lower.contains("pack")
            || lower.contains("zip")
            || lower.contains("tar.zst")
        {
            let id = format!("step_archive_{step_idx}");
            let mut params = BTreeMap::new();
            let format = if lower.contains("zip") {
                "zip"
            } else {
                "tar.zst"
            };
            params.insert("format".to_string(), format.to_string());
            params.insert("compression_level".to_string(), "3".to_string());

            steps.push(SynthesizedWorkflowStep {
                id,
                name: format!("Package into {format} Archive"),
                action: "archive_pack".to_string(),
                parents: last_id.map(|p| vec![p]).unwrap_or_default(),
                parameters: params,
            });
        }

        // Fallback: If no recognized keywords, generate a safe default 2-step pipeline
        if steps.is_empty() {
            let step1_id = "step_inspect_1".to_string();
            let step2_id = "step_compress_2".to_string();

            steps.push(SynthesizedWorkflowStep {
                id: step1_id.clone(),
                name: "Probe File Content".to_string(),
                action: "inspect".to_string(),
                parents: Vec::new(),
                parameters: BTreeMap::new(),
            });

            steps.push(SynthesizedWorkflowStep {
                id: step2_id,
                name: "Adaptive Optimization".to_string(),
                action: "compress".to_string(),
                parents: vec![step1_id],
                parameters: BTreeMap::new(),
            });
        }

        let hash_hex = blake3::hash(prompt.as_bytes()).to_hex();
        let pipeline_id = format!("wfl_ai_{}", &hash_hex.as_str()[..8.min(hash_hex.len())]);

        Ok(SynthesizedWorkflowPipeline {
            id: pipeline_id,
            title: format!(
                "Synthesized: {}",
                prompt.chars().take(40).collect::<String>()
            ),
            prompt: prompt.to_string(),
            steps,
        })
    }

    /// Enhances raw or noisy OCR text by de-hyphenating linebreaks, eliminating scanner speckles,
    /// and standardizing paragraph punctuation.
    #[must_use]
    pub fn clean_ocr_text(&self, text: &str) -> String {
        let mut cleaned_lines = Vec::new();
        let mut prev_hyphenated: Option<String> = None;

        for line in text.lines() {
            // Remove unprintable control characters and stray scanner artifacts
            let filtered: String = line.chars().filter(|&c| c >= ' ' || c == '\t').collect();

            let trimmed = filtered.trim();
            if trimmed.is_empty() {
                if let Some(prev) = prev_hyphenated.take() {
                    cleaned_lines.push(prev);
                }
                cleaned_lines.push(String::new());
                continue;
            }

            // Replace pipe symbols used as letters within words (e.g. "f|le" -> "file")
            let mut de_piped = String::with_capacity(trimmed.len());
            let chars: Vec<char> = trimmed.chars().collect();
            for i in 0..chars.len() {
                let c = chars[i];
                if c == '|' {
                    let prev_alpha = i > 0 && chars[i - 1].is_alphabetic();
                    let next_alpha = i + 1 < chars.len() && chars[i + 1].is_alphabetic();
                    if prev_alpha || next_alpha {
                        if i + 1 < chars.len() && (chars[i + 1] == 'l' || chars[i + 1] == 'L') {
                            de_piped.push('i');
                        } else {
                            de_piped.push('l');
                        }
                    } else {
                        de_piped.push('|');
                    }
                } else if c == '“' || c == '”' {
                    de_piped.push('"');
                } else if c == '‘' || c == '’' {
                    de_piped.push('\'');
                } else {
                    de_piped.push(c);
                }
            }

            // Collapse multiple internal spaces
            let normalized: String = de_piped.split_whitespace().collect::<Vec<&str>>().join(" ");

            // Check if previous line ended with hyphenation
            if let Some(prev) = prev_hyphenated.take() {
                if let Some((first_word, rest)) = normalized.split_once(' ') {
                    let merged = format!("{prev}{first_word} {rest}");
                    if let Some(strip) = merged.strip_suffix('-') {
                        prev_hyphenated = Some(strip.to_string());
                    } else {
                        cleaned_lines.push(merged);
                    }
                    continue;
                }
                let merged = format!("{prev}{normalized}");
                cleaned_lines.push(merged);
                continue;
            }

            if let Some(strip) = normalized.strip_suffix('-') {
                prev_hyphenated = Some(strip.to_string());
            } else {
                cleaned_lines.push(normalized);
            }
        }

        if let Some(prev) = prev_hyphenated {
            cleaned_lines.push(prev);
        }

        cleaned_lines.join("\n")
    }
}

/// Formats a 2D matrix of extracted table cells into standard CSV format.
#[must_use]
pub fn format_table_as_csv(rows: &[Vec<String>]) -> String {
    let mut out = String::new();
    for row in rows {
        let escaped: Vec<String> = row
            .iter()
            .map(|cell| {
                if cell.contains(',') || cell.contains('"') || cell.contains('\n') {
                    format!("\"{}\"", cell.replace('"', "\"\""))
                } else {
                    cell.clone()
                }
            })
            .collect();
        out.push_str(&escaped.join(","));
        out.push('\n');
    }
    out
}

/// Formats a 2D matrix of extracted table cells into JSON format.
#[must_use]
pub fn format_table_as_json(rows: &[Vec<String>]) -> String {
    if rows.is_empty() {
        return "[]".to_string();
    }
    serde_json::to_string_pretty(rows).unwrap_or_else(|_| "[]".to_string())
}

/// Helper to extract ISO date strings (`YYYY-MM-DD` or `YYYYMMDD`) from a line.
fn extract_iso_date(line: &str) -> Option<String> {
    for part in line.split([' ', ',', ':', ';', '(', ')', '[', ']']) {
        let p = part.trim();
        // Check YYYY-MM-DD
        if p.len() == 10 {
            let bytes = p.as_bytes();
            if bytes[0].is_ascii_digit()
                && bytes[1].is_ascii_digit()
                && bytes[2].is_ascii_digit()
                && bytes[3].is_ascii_digit()
                && bytes[4] == b'-'
                && bytes[5].is_ascii_digit()
                && bytes[6].is_ascii_digit()
                && bytes[7] == b'-'
                && bytes[8].is_ascii_digit()
                && bytes[9].is_ascii_digit()
            {
                return Some(p.to_string());
            }
        }
    }
    None
}

/// Helper to sanitize a string into a clean lowercase slug (`[a-z0-9-_]`).
fn sanitize_slug(input: &str) -> String {
    let mut result = String::new();
    let mut last_dash = false;

    for ch in input.chars() {
        if ch.is_alphanumeric() {
            result.push(ch.to_ascii_lowercase());
            last_dash = false;
        } else if (ch == ' ' || ch == '-' || ch == '_') && !last_dash && !result.is_empty() {
            result.push('-');
            last_dash = true;
        }
    }

    result.trim_matches('-').to_string()
}
