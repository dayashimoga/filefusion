//! Stage 9 CLI subcommands (`filefusion ai`) delegated cleanly
//! through L4 `ai-engine` (`MOD-RULE-03`, `FR-AI-001`, `FR-AI-002`, `ADR-009`).

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use ai_engine::{
    AiConsentPolicy, AiEngine, AiProvider, AiRequest, AiTaskKind, ClarityMode, GrayscaleImage,
    RectifyOptions, format_table_as_csv, scan_and_rectify_document,
};
use clap::{Subcommand, ValueEnum};
use file_core::{CliExitCode, ErrorCode, FileFusionError, FileFusionResult};
use serde::Serialize;

use crate::{emit_json_stdout, emit_text_stdout, report_cli_error};

/// AI privacy & consent policy selection for CLI commands.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub(crate) enum CliAiPolicy {
    /// AI features are disabled (core `FileFusion` offline operation only).
    Disabled,
    /// 100% offline local inference (heuristics / local ONNX / local daemons).
    LocalOnly,
    /// Prompt per action requiring explicit confirmation and spend authorization.
    PromptPerAction,
}

impl From<CliAiPolicy> for AiConsentPolicy {
    fn from(value: CliAiPolicy) -> Self {
        match value {
            CliAiPolicy::Disabled => Self::Disabled,
            CliAiPolicy::LocalOnly => Self::LocalOnly,
            CliAiPolicy::PromptPerAction => Self::PromptPerAction,
        }
    }
}

/// AI provider selection for CLI commands.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub(crate) enum CliAiProvider {
    /// 100% offline deterministic rule and TF-IDF heuristic engine.
    Heuristic,
    /// Local in-process ONNX model inference.
    Onnx,
    /// Local Ollama daemon (`http://localhost:11434`).
    Ollama,
    /// Local self-hosted `LocalAI` server (`http://localhost:8080/v1`).
    Localai,
    /// `OpenAI` cloud API.
    Openai,
    /// Anthropic Claude cloud API.
    Anthropic,
    /// Google Gemini cloud API.
    Gemini,
}

impl From<CliAiProvider> for AiProvider {
    fn from(value: CliAiProvider) -> Self {
        match value {
            CliAiProvider::Heuristic => Self::LocalHeuristic,
            CliAiProvider::Onnx => Self::LocalOnnx,
            CliAiProvider::Ollama => Self::OllamaLocal,
            CliAiProvider::Localai => Self::LocalAiCompatible,
            CliAiProvider::Openai => Self::OpenAiCompatible,
            CliAiProvider::Anthropic => Self::AnthropicCompatible,
            CliAiProvider::Gemini => Self::GeminiCompatible,
        }
    }
}

/// Table output formatting selector for `filefusion ai table`.
#[derive(Debug, Clone, Copy, ValueEnum)]
pub(crate) enum CliTableFormat {
    /// Plaintext aligned terminal table.
    Table,
    /// Standard comma-separated values (CSV).
    Csv,
    /// Structured JSON array of row arrays.
    Json,
}

/// Subcommands under `filefusion ai`.
#[derive(Debug, Clone, Subcommand)]
pub(crate) enum AiAction {
    /// Summarize a document using local-first extractive heuristics or consented AI models.
    Summarize {
        /// Path to target text or document file.
        #[arg(value_name = "FILE")]
        file: PathBuf,
        /// Maximum number of summary sentences to generate (default: 3).
        #[arg(short, long, default_value = "3")]
        sentences: usize,
        /// Privacy consent policy to enforce.
        #[arg(long, value_enum, default_value = "local-only")]
        policy: CliAiPolicy,
        /// Execution provider backend.
        #[arg(long, value_enum, default_value = "heuristic")]
        provider: CliAiProvider,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Suggest a standardized, semantic filename based on document headings and dates.
    Filename {
        /// Path to target text or document file.
        #[arg(value_name = "FILE")]
        file: PathBuf,
        /// Target file extension (e.g. `pdf`, `docx`, `webp`).
        #[arg(short, long, default_value = "pdf")]
        extension: String,
        /// Privacy consent policy to enforce.
        #[arg(long, value_enum, default_value = "local-only")]
        policy: CliAiPolicy,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Extract structured tabular data from unformatted text or Markdown.
    Table {
        /// Path to target file containing tabular data.
        #[arg(value_name = "FILE")]
        file: PathBuf,
        /// Output format (table, csv, json).
        #[arg(long, value_enum, default_value = "table")]
        format: CliTableFormat,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Clean up noisy OCR scans, repair broken linebreaks, and eliminate scanner artifacts.
    OcrClean {
        /// Path to file containing raw or noisy OCR text.
        #[arg(value_name = "FILE")]
        file: PathBuf,
        /// Optional destination path to write cleaned text.
        #[arg(short, long, value_name = "OUT")]
        out: Option<PathBuf>,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Synthesize an acyclic `FileFusion` DAG workflow pipeline from a natural language prompt.
    Workflow {
        /// Plain-English prompt describing workflow steps.
        #[arg(value_name = "PROMPT")]
        prompt: String,
        /// Optional file path to save the generated workflow (JSON/YAML).
        #[arg(short, long, value_name = "OUT")]
        out: Option<PathBuf>,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// View or audit the active Privacy & Cost Consent Gate status.
    Consent {
        /// Display recent in-memory audit log entries.
        #[arg(long)]
        audit: bool,
        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
    /// Scan and rectify a PGM (P5) grayscale document image (`20.3.1`).
    ScanRectify {
        /// Path to input binary PGM (P5) grayscale scan.
        #[arg(value_name = "INPUT")]
        input: PathBuf,
        /// Optional output path for rectified PGM (P5) image.
        #[arg(short, long, value_name = "OUT")]
        out: Option<PathBuf>,
        /// Adaptive clarity enhancement mode (`balanced`, `document-text`, `photo-preserve`, `diagram-contrast`).
        #[arg(long, default_value = "document-text")]
        clarity: String,
        /// Disable curved-baseline and per-region tilt rectification.
        #[arg(long)]
        no_curves: bool,
        /// Enable deterministic 2x low-DPI upscaling.
        #[arg(long)]
        upscale: bool,
        /// Optional local directory containing opt-in `.onnx` restoration weights.
        #[arg(long, value_name = "DIR")]
        model_dir: Option<PathBuf>,
        /// Emit machine-readable JSON telemetry report.
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug, Serialize)]
struct AiSummarizeReport {
    file: String,
    sentences_requested: usize,
    provider: String,
    policy: String,
    summary: String,
}

#[derive(Debug, Serialize)]
struct AiFilenameReport {
    file: String,
    target_extension: String,
    suggested_filename: String,
}

#[derive(Debug, Serialize)]
struct AiTableReport {
    file: String,
    row_count: usize,
    column_count: usize,
    rows: Vec<Vec<String>>,
}

#[derive(Debug, Serialize)]
struct AiOcrCleanReport {
    file: String,
    original_bytes: usize,
    cleaned_bytes: usize,
    out_file: Option<String>,
    cleaned_text: String,
}

#[derive(Debug, Serialize)]
struct AiConsentStatusReport {
    default_policy: String,
    offline_guarantee: bool,
    wan_egress_blocked_by_default: bool,
    audit_entries_count: usize,
}

/// Dispatches `filefusion ai` subcommands.
pub(crate) fn handle_ai_command(action: AiAction) -> CliExitCode {
    match action {
        AiAction::Summarize {
            file,
            sentences,
            policy,
            provider,
            json,
        } => run_ai_summarize(&file, sentences, policy, provider, json),

        AiAction::Filename {
            file,
            extension,
            policy,
            json,
        } => run_ai_filename(&file, &extension, policy, json),

        AiAction::Table { file, format, json } => run_ai_table(&file, format, json),

        AiAction::OcrClean { file, out, json } => run_ai_ocr_clean(&file, out.as_deref(), json),

        AiAction::Workflow { prompt, out, json } => run_ai_workflow(&prompt, out.as_deref(), json),

        AiAction::Consent { audit, json } => run_ai_consent(audit, json),
        AiAction::ScanRectify {
            input,
            out,
            clarity,
            no_curves,
            upscale,
            model_dir,
            json,
        } => run_ai_scan_rectify(
            &input,
            out.as_deref(),
            &clarity,
            !no_curves,
            upscale,
            model_dir,
            json,
        ),
    }
}

fn parse_pgm_p5(bytes: &[u8]) -> FileFusionResult<GrayscaleImage> {
    let mut idx = 0usize;
    let mut tokens: Vec<String> = Vec::with_capacity(4);
    while tokens.len() < 4 {
        while idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
            idx += 1;
        }
        if idx < bytes.len() && bytes[idx] == b'#' {
            while idx < bytes.len() && bytes[idx] != b'\n' {
                idx += 1;
            }
            continue;
        }
        let start = idx;
        while idx < bytes.len() && !bytes[idx].is_ascii_whitespace() {
            idx += 1;
        }
        if start == idx {
            return Err(FileFusionError::new(
                ErrorCode::FmtCorrupt,
                "Incomplete PGM (P5) header",
            ));
        }
        let tok = std::str::from_utf8(&bytes[start..idx]).map_err(|_| {
            FileFusionError::new(ErrorCode::FmtCorrupt, "Non-UTF-8 token in PGM header")
        })?;
        tokens.push(tok.to_string());
    }
    if tokens.first().map(String::as_str) != Some("P5") {
        return Err(FileFusionError::new(
            ErrorCode::FmtUnsupported,
            "Only binary grayscale PGM (P5) inputs are supported directly by CLI scan-rectify",
        ));
    }
    let width: usize = tokens[1]
        .parse()
        .map_err(|_| FileFusionError::new(ErrorCode::FmtCorrupt, "Invalid PGM width"))?;
    let height: usize = tokens[2]
        .parse()
        .map_err(|_| FileFusionError::new(ErrorCode::FmtCorrupt, "Invalid PGM height"))?;
    let _maxval: u32 = tokens[3]
        .parse()
        .map_err(|_| FileFusionError::new(ErrorCode::FmtCorrupt, "Invalid PGM maxval"))?;
    if idx < bytes.len() && bytes[idx].is_ascii_whitespace() {
        idx += 1;
    }
    let expected = width.saturating_mul(height);
    if bytes.len().saturating_sub(idx) < expected {
        return Err(FileFusionError::new(
            ErrorCode::FmtCorrupt,
            "PGM pixel payload shorter than declared dimensions",
        ));
    }
    Ok(GrayscaleImage {
        width,
        height,
        pixels: bytes[idx..idx + expected].to_vec(),
    })
}

fn encode_pgm_p5(img: &GrayscaleImage) -> Vec<u8> {
    let header = format!("P5\n{} {}\n255\n", img.width, img.height);
    let mut buf = Vec::with_capacity(header.len() + img.pixels.len());
    buf.extend_from_slice(header.as_bytes());
    buf.extend_from_slice(&img.pixels);
    buf
}

fn run_ai_scan_rectify(
    input: &Path,
    out: Option<&Path>,
    clarity: &str,
    rectify_curves_and_regions: bool,
    upscale_low_dpi: bool,
    model_dir: Option<PathBuf>,
    json: bool,
) -> CliExitCode {
    let raw = match fs::read(input) {
        Ok(b) => b,
        Err(e) => {
            let err = FileFusionError::new(
                ErrorCode::IoNotFound,
                format!("Failed to read '{}': {e}", input.display()),
            );
            return report_cli_error(&err, json);
        }
    };
    let img = match parse_pgm_p5(&raw) {
        Ok(g) => g,
        Err(err) => return report_cli_error(&err, json),
    };
    let clarity_mode = match clarity.to_ascii_lowercase().as_str() {
        "photo-preserve" | "photo_preserve" | "photo" => ClarityMode::PhotoPreserve,
        "diagram-contrast" | "diagram_contrast" | "diagram" => ClarityMode::DiagramContrast,
        "balanced" => ClarityMode::Balanced,
        _ => ClarityMode::DocumentText,
    };
    let (rectified, report) = scan_and_rectify_document(
        &img,
        &RectifyOptions {
            auto_detect_quad: true,
            manual_quad: None,
            rectify_curves_and_regions,
            auto_deskew: true,
            clarity_mode,
            sauvola_window_radius: None,
            upscale_low_dpi,
            model_dir,
        },
    );
    if let Some(dest) = out
        && let Err(e) = fs::write(dest, encode_pgm_p5(&rectified))
    {
        let err = FileFusionError::new(
            ErrorCode::IntInvariant,
            format!("Failed to write '{}': {e}", dest.display()),
        );
        return report_cli_error(&err, json);
    }

    if json {
        emit_json_stdout(&report)
    } else {
        let mut msg = String::new();
        let _ = writeln!(msg, "FileFusion Intelligent Scan & Rectify");
        let _ = writeln!(
            msg,
            "  Output Dimensions : {} x {}",
            report.output_width, report.output_height
        );
        let _ = writeln!(
            msg,
            "  Perspective Warp  : {} (auto-detected: {}, backend: {})",
            report.perspective_applied,
            report.quad_auto_detected,
            report.active_perspective_backend
        );
        let _ = writeln!(
            msg,
            "  Curved Baseline   : {:.1} px max correction",
            report.curved_baseline_max_px
        );
        let _ = writeln!(
            msg,
            "  Regions Checked   : {} ({} tilted corrected)",
            report.regions_rectified.len(),
            report
                .regions_rectified
                .iter()
                .filter(|r| r.corrected)
                .count()
        );
        for w in &report.warnings {
            let _ = writeln!(msg, "  Note              : {w}");
        }
        emit_text_stdout(&msg, false)
    }
}

fn read_file_string(path: &Path) -> FileFusionResult<String> {
    fs::read_to_string(path).map_err(|e| {
        FileFusionError::new(
            ErrorCode::IoNotFound,
            format!("Failed to read input file '{}': {e}", path.display()),
        )
    })
}

fn run_ai_summarize(
    file: &Path,
    sentences: usize,
    policy: CliAiPolicy,
    provider: CliAiProvider,
    json: bool,
) -> CliExitCode {
    let content = match read_file_string(file) {
        Ok(c) => c,
        Err(err) => return report_cli_error(&err, json),
    };

    let engine = AiEngine::new(policy.into());
    let req = AiRequest {
        task: AiTaskKind::SummarizeDocument,
        provider: provider.into(),
        model_name: "heuristic".to_string(),
        input_text: content,
        consent_token: None,
    };

    match engine.summarize_document(&req, sentences) {
        Ok(summary) => {
            if json {
                emit_json_stdout(&AiSummarizeReport {
                    file: file.display().to_string(),
                    sentences_requested: sentences,
                    provider: format!("{provider:?}"),
                    policy: format!("{policy:?}"),
                    summary,
                })
            } else {
                emit_text_stdout(
                    &format!("Summary ({sentences} sentences):\n\n{summary}"),
                    false,
                )
            }
        }
        Err(err) => report_cli_error(&err, json),
    }
}

fn run_ai_filename(file: &Path, extension: &str, policy: CliAiPolicy, json: bool) -> CliExitCode {
    let content = match read_file_string(file) {
        Ok(c) => c,
        Err(err) => return report_cli_error(&err, json),
    };

    let engine = AiEngine::new(policy.into());
    let req = AiRequest {
        task: AiTaskKind::SuggestFilename,
        provider: AiProvider::LocalHeuristic,
        model_name: "heuristic".to_string(),
        input_text: content,
        consent_token: None,
    };

    match engine.suggest_filename(&req, extension) {
        Ok(suggested_filename) => {
            if json {
                emit_json_stdout(&AiFilenameReport {
                    file: file.display().to_string(),
                    target_extension: extension.to_string(),
                    suggested_filename,
                })
            } else {
                emit_text_stdout(&suggested_filename, false)
            }
        }
        Err(err) => report_cli_error(&err, json),
    }
}

fn run_ai_table(file: &Path, format: CliTableFormat, json: bool) -> CliExitCode {
    let content = match read_file_string(file) {
        Ok(c) => c,
        Err(err) => return report_cli_error(&err, json),
    };

    let engine = AiEngine::new(AiConsentPolicy::LocalOnly);
    let req = AiRequest {
        task: AiTaskKind::ExtractTableStructure,
        provider: AiProvider::LocalHeuristic,
        model_name: "heuristic".to_string(),
        input_text: content,
        consent_token: None,
    };

    match engine.extract_table(&req) {
        Ok(rows) => {
            let row_count = rows.len();
            let col_count = rows.first().map_or(0, Vec::len);

            if json || matches!(format, CliTableFormat::Json) {
                emit_json_stdout(&AiTableReport {
                    file: file.display().to_string(),
                    row_count,
                    column_count: col_count,
                    rows,
                })
            } else if matches!(format, CliTableFormat::Csv) {
                emit_text_stdout(&format_table_as_csv(&rows), false)
            } else {
                // Formatted terminal table
                let mut out =
                    format!("Extracted Table ({row_count} rows x {col_count} columns):\n\n");
                for row in &rows {
                    let _ = writeln!(out, "| {} |", row.join(" | "));
                }
                emit_text_stdout(&out, false)
            }
        }
        Err(err) => report_cli_error(&err, json),
    }
}

fn run_ai_ocr_clean(file: &Path, out_file: Option<&Path>, json: bool) -> CliExitCode {
    let content = match read_file_string(file) {
        Ok(c) => c,
        Err(err) => return report_cli_error(&err, json),
    };

    let engine = AiEngine::new(AiConsentPolicy::LocalOnly);
    let req = AiRequest {
        task: AiTaskKind::CleanOcrText,
        provider: AiProvider::LocalHeuristic,
        model_name: "heuristic".to_string(),
        input_text: content.clone(),
        consent_token: None,
    };

    match engine.clean_ocr_text(&req) {
        Ok(cleaned_text) => {
            if let Some(dest) = out_file {
                if let Err(e) = fs::write(dest, &cleaned_text) {
                    let err = FileFusionError::new(
                        ErrorCode::IoNotFound,
                        format!(
                            "Failed to write cleaned OCR output to '{}': {e}",
                            dest.display()
                        ),
                    );
                    return report_cli_error(&err, json);
                }
            }

            if json {
                emit_json_stdout(&AiOcrCleanReport {
                    file: file.display().to_string(),
                    original_bytes: content.len(),
                    cleaned_bytes: cleaned_text.len(),
                    out_file: out_file.map(|p| p.display().to_string()),
                    cleaned_text,
                })
            } else {
                emit_text_stdout(&cleaned_text, false)
            }
        }
        Err(err) => report_cli_error(&err, json),
    }
}

fn run_ai_workflow(prompt: &str, out_file: Option<&Path>, json: bool) -> CliExitCode {
    let engine = AiEngine::new(AiConsentPolicy::LocalOnly);
    let req = AiRequest {
        task: AiTaskKind::PromptToWorkflow,
        provider: AiProvider::LocalHeuristic,
        model_name: "heuristic".to_string(),
        input_text: prompt.to_string(),
        consent_token: None,
    };

    match engine.prompt_to_workflow(&req) {
        Ok(pipeline) => {
            let json_str = match serde_json::to_string_pretty(&pipeline) {
                Ok(s) => s,
                Err(e) => {
                    let err = FileFusionError::new(
                        ErrorCode::FmtCorrupt,
                        format!("Failed to serialize workflow pipeline: {e}"),
                    );
                    return report_cli_error(&err, json);
                }
            };

            if let Some(dest) = out_file {
                if let Err(e) = fs::write(dest, &json_str) {
                    let err = FileFusionError::new(
                        ErrorCode::IoNotFound,
                        format!("Failed to write workflow file to '{}': {e}", dest.display()),
                    );
                    return report_cli_error(&err, json);
                }
            }

            if json {
                emit_json_stdout(&pipeline)
            } else {
                let mut out = format!(
                    "Synthesized Workflow: {}\nPipeline ID: {}\nSteps ({}):\n",
                    pipeline.title,
                    pipeline.id,
                    pipeline.steps.len()
                );
                for step in &pipeline.steps {
                    let parents = if step.parents.is_empty() {
                        "None (Root)".to_string()
                    } else {
                        step.parents.join(", ")
                    };
                    let _ = writeln!(
                        out,
                        "  [{}] Action: {} (Parents: {parents})",
                        step.id, step.action
                    );
                }
                emit_text_stdout(&out, false)
            }
        }
        Err(err) => report_cli_error(&err, json),
    }
}

fn run_ai_consent(audit: bool, json: bool) -> CliExitCode {
    let engine = AiEngine::default();
    let gate = engine.consent_gate();
    let logs = gate.audit_log();

    if json {
        if audit {
            emit_json_stdout(&logs)
        } else {
            emit_json_stdout(&AiConsentStatusReport {
                default_policy: "disabled".to_string(),
                offline_guarantee: true,
                wan_egress_blocked_by_default: true,
                audit_entries_count: logs.len(),
            })
        }
    } else if audit {
        let mut out = format!("AI Consent Audit Log ({} entries):\n", logs.len());
        for entry in &logs {
            let _ = writeln!(
                out,
                "  [{}] Provider: {}, Task: {:?}, Approved: {}, Cost: ${:.6}",
                entry.audit_id, entry.provider, entry.task, entry.approved, entry.cost_usd
            );
        }
        emit_text_stdout(&out, false)
    } else {
        emit_text_stdout(
            "FileFusion AI Privacy & Consent Gate (ADR-009):\n\
             - Default Policy: Disabled (100% Offline Core Operations)\n\
             - Cloud WAN Egress: Strictly Blocked unless user configures API key and explicit consent token\n\
             - Audit Trail: In-memory BLAKE3-hashed logging for all requests\n\
             - To run locally: use `--policy local-only --provider heuristic`",
            false,
        )
    }
}
