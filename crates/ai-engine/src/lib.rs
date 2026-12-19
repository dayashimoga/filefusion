//! `FileFusion` L4 AI Intelligence Engine (`FR-AI-001`, `FR-AI-002`, `ADR-009`).
//!
//! Provides strictly opt-in, privacy-gated file intelligence:
//! - Mandatory Privacy & Cost Consent Gate (`consent.rs`) ensuring 100% offline-first operation by default.
//! - Deterministic local heuristic intelligence (`heuristic.rs`) for extractive summarization, smart filename suggestion, tabular parsing, and prompt-to-workflow DAG synthesis.
//! - Local ONNX runtime adapter (`onnx.rs`) with memory bounds checking and seamless automatic heuristic fallback.
//! - External AI provider adapters (`provider.rs`, `transport.rs`) for `OpenAI`, Anthropic, Gemini, Ollama, and `LocalAI`.
//!
//! # Safety
//! This crate strictly enforces `#![forbid(unsafe_code)]` and zero panics in production code paths.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod consent;
pub mod heuristic;
pub mod layout;
pub mod onnx;
pub mod provider;
pub mod reconstruct;
pub mod restoration;
pub mod transport;

use std::path::PathBuf;

pub use consent::{
    AiAuditEntry, AiConsentGate, AiConsentPolicy, AiConsentToken, AiCostEstimate, AiProvider,
    AiRequest, AiTaskKind,
};
use file_core::{ErrorCode, FileFusionError, FileFusionResult};
pub use heuristic::{
    LocalHeuristicEngine, SynthesizedWorkflowPipeline, SynthesizedWorkflowStep,
    format_table_as_csv, format_table_as_json,
};
pub use layout::{
    LayoutRegion, LayoutRegionKind, LayoutSegmentationReport, NormalizedBBox,
    segment_document_layout, sort_reading_order,
};
pub use onnx::{OnnxModelMetadata, OnnxRuntimeAdapter, OnnxStatus};
pub use provider::{ExternalAiClient, ProviderConfig, ProviderResponse};
pub use reconstruct::{
    RestoredDocumentOutput, RestoredLayerArtifact, build_minimal_pdfa1b_bytes,
    denoise_photo_region, detect_local_ocr_backend, reconstruct_markdown,
    run_full_restoration_pipeline, vectorize_diagram_to_svg,
};
pub use restoration::{
    ClarityMode, DocumentQuad, GrayscaleImage, LocalModelStatus, Point2D,
    RESTORATION_MODEL_CATALOG, RectifyOptions, RegionRectification, RestorationModelId,
    RestorationModelSpec, SauvolaOptions, ScanRectifyReport, Stage12Options, Stage12Report,
    apply_adaptive_clarity, apply_sauvola_binarization, deskew_grayscale, detect_document_quad,
    estimate_skew_angle_deg, probe_restoration_models, rectify_curved_baselines,
    rectify_tilted_regions, run_restoration_stage1_2, scan_and_rectify_document,
    solve_homography_3x3, upscale_bilinear_2x, warp_perspective_quad,
};
pub use transport::{
    HttpMethod, HttpRequest, HttpResponse, HttpTransport, MockHttpTransport, TcpHttpTransport,
};

/// Unified high-level facade for `FileFusion` AI Intelligence.
#[derive(Debug, Clone)]
pub struct AiEngine {
    consent_gate: AiConsentGate,
    heuristic_engine: LocalHeuristicEngine,
    onnx_adapter: OnnxRuntimeAdapter,
    external_client: Option<ExternalAiClient>,
}

impl Default for AiEngine {
    fn default() -> Self {
        Self::new(AiConsentPolicy::Disabled)
    }
}

impl AiEngine {
    /// Creates a new AI engine instance with the specified privacy consent policy.
    #[must_use]
    pub fn new(policy: AiConsentPolicy) -> Self {
        Self {
            consent_gate: AiConsentGate::new(policy),
            heuristic_engine: LocalHeuristicEngine::new(),
            onnx_adapter: OnnxRuntimeAdapter::default(),
            external_client: None,
        }
    }

    /// Creates an AI engine instance configured with an optional local ONNX model file.
    #[must_use]
    pub fn with_onnx_model(
        policy: AiConsentPolicy,
        model_path: Option<PathBuf>,
        max_memory_bytes: u64,
    ) -> Self {
        Self {
            consent_gate: AiConsentGate::new(policy),
            heuristic_engine: LocalHeuristicEngine::new(),
            onnx_adapter: OnnxRuntimeAdapter::new(model_path, max_memory_bytes),
            external_client: None,
        }
    }

    /// Attaches an external AI client to this engine instance.
    #[must_use]
    pub fn with_external_client(mut self, client: ExternalAiClient) -> Self {
        self.external_client = Some(client);
        self
    }

    /// Returns a reference to the active Privacy & Cost Consent Gate.
    #[must_use]
    pub const fn consent_gate(&self) -> &AiConsentGate {
        &self.consent_gate
    }

    /// Returns a reference to the local heuristic intelligence engine.
    #[must_use]
    pub const fn heuristic_engine(&self) -> &LocalHeuristicEngine {
        &self.heuristic_engine
    }

    /// Returns a reference to the local ONNX runtime adapter.
    #[must_use]
    pub const fn onnx_adapter(&self) -> &OnnxRuntimeAdapter {
        &self.onnx_adapter
    }

    /// Returns a reference to the optional external AI client.
    #[must_use]
    pub const fn external_client(&self) -> Option<&ExternalAiClient> {
        self.external_client.as_ref()
    }

    /// Executes an external model completion after evaluating the consent gate.
    ///
    /// # Errors
    /// Returns [`FileFusionError`] if consent is denied, if no client is configured,
    /// or if the external provider returns an error.
    pub fn execute_completion(
        &self,
        request: &AiRequest,
        system_prompt: &str,
        max_tokens: Option<usize>,
    ) -> FileFusionResult<ProviderResponse> {
        self.consent_gate.evaluate_request(request)?;

        let Some(client) = &self.external_client else {
            return Err(FileFusionError::new(
                ErrorCode::EngMissing,
                format!(
                    "No external AI client configured for requested provider '{}'",
                    request.provider
                ),
            )
            .with_remediation("Configure provider credentials and transport in AiEngine."));
        };

        client.execute(system_prompt, &request.input_text, max_tokens)
    }

    /// Summarizes a document after verifying the Privacy & Cost Consent Gate.
    ///
    /// # Errors
    /// Returns [`FileFusionError`] if AI is disabled by policy, if consent
    /// is required, or if token/cost limits are exceeded.
    pub fn summarize_document(
        &self,
        request: &AiRequest,
        max_sentences: usize,
    ) -> FileFusionResult<String> {
        self.consent_gate.evaluate_request(request)?;

        if request.provider == AiProvider::LocalOnnx {
            Ok(self
                .onnx_adapter
                .summarize(&request.input_text, max_sentences))
        } else if !request.provider.is_local()
            || request.provider == AiProvider::OllamaLocal
            || request.provider == AiProvider::LocalAiCompatible
        {
            if let Some(client) = &self.external_client {
                if client.config().provider == request.provider {
                    let system = format!(
                        "Summarize the provided document concisely in no more than {max_sentences} sentences."
                    );
                    if let Ok(resp) = client.execute(&system, &request.input_text, Some(256)) {
                        if !resp.text.is_empty() {
                            return Ok(resp.text);
                        }
                    }
                }
            }
            Ok(self
                .heuristic_engine
                .summarize_text(&request.input_text, max_sentences))
        } else {
            Ok(self
                .heuristic_engine
                .summarize_text(&request.input_text, max_sentences))
        }
    }

    /// Suggests a standardized, semantic filename from document text.
    ///
    /// # Errors
    /// Returns [`FileFusionError`] if AI processing is rejected by consent policy.
    pub fn suggest_filename(
        &self,
        request: &AiRequest,
        extension: &str,
    ) -> FileFusionResult<String> {
        self.consent_gate.evaluate_request(request)?;

        if request.provider == AiProvider::LocalOnnx {
            Ok(self
                .onnx_adapter
                .suggest_filename(&request.input_text, extension))
        } else if !request.provider.is_local()
            || request.provider == AiProvider::OllamaLocal
            || request.provider == AiProvider::LocalAiCompatible
        {
            if let Some(client) = &self.external_client {
                if client.config().provider == request.provider {
                    let system = format!(
                        "Generate a short, standardized filename for the document without spaces, using format YYYY-MM-DD_title.{extension}. Output ONLY the filename."
                    );
                    if let Ok(resp) = client.execute(&system, &request.input_text, Some(64)) {
                        let cleaned = resp.text.trim().trim_matches('`').trim();
                        if !cleaned.is_empty() && cleaned.contains('.') {
                            return Ok(cleaned.to_string());
                        }
                    }
                }
            }
            Ok(self
                .heuristic_engine
                .suggest_filename(&request.input_text, extension))
        } else {
            Ok(self
                .heuristic_engine
                .suggest_filename(&request.input_text, extension))
        }
    }

    /// Extracts structured table rows from text.
    ///
    /// # Errors
    /// Returns [`FileFusionError`] if AI processing is rejected by consent policy.
    pub fn extract_table(&self, request: &AiRequest) -> FileFusionResult<Vec<Vec<String>>> {
        self.consent_gate.evaluate_request(request)?;
        Ok(self.heuristic_engine.extract_table(&request.input_text))
    }

    /// Synthesizes a valid `FileFusion` DAG workflow pipeline from natural language prompt.
    ///
    /// # Errors
    /// Returns [`FileFusionError`] if AI processing is rejected by consent policy
    /// or if the prompt is invalid.
    pub fn prompt_to_workflow(
        &self,
        request: &AiRequest,
    ) -> FileFusionResult<SynthesizedWorkflowPipeline> {
        self.consent_gate.evaluate_request(request)?;
        self.heuristic_engine
            .prompt_to_workflow(&request.input_text)
    }

    /// Enhances raw OCR text by repairing linebreaks, cleaning artifacts, and standardizing typography.
    ///
    /// # Errors
    /// Returns [`FileFusionError`] if AI processing is rejected by consent policy.
    pub fn clean_ocr_text(&self, request: &AiRequest) -> FileFusionResult<String> {
        self.consent_gate.evaluate_request(request)?;
        Ok(self.heuristic_engine.clean_ocr_text(&request.input_text))
    }
}
