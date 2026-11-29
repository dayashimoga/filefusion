//! `FileFusion` L4 AI Intelligence Engine (`FR-AI-001`, `FR-AI-002`, `ADR-009`).
//!
//! Provides strictly opt-in, privacy-gated file intelligence:
//! - Mandatory Privacy & Cost Consent Gate (`consent.rs`) ensuring 100% offline-first operation by default.
//! - Deterministic local heuristic intelligence (`heuristic.rs`) for extractive summarization, smart filename suggestion, tabular parsing, and prompt-to-workflow DAG synthesis.
//! - Local ONNX runtime adapter (`onnx.rs`) with memory bounds checking and seamless automatic heuristic fallback.
//!
//! # Safety
//! This crate strictly enforces `#![forbid(unsafe_code)]` and zero panics in production code paths.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod consent;
pub mod heuristic;
pub mod onnx;

use std::path::PathBuf;

pub use consent::{
    AiAuditEntry, AiConsentGate, AiConsentPolicy, AiConsentToken, AiCostEstimate, AiProvider,
    AiRequest, AiTaskKind,
};
use file_core::FileFusionResult;
pub use heuristic::{LocalHeuristicEngine, SynthesizedWorkflowPipeline, SynthesizedWorkflowStep};
pub use onnx::{OnnxModelMetadata, OnnxRuntimeAdapter, OnnxStatus};

/// Unified high-level facade for `FileFusion` AI Intelligence.
#[derive(Debug, Clone)]
pub struct AiEngine {
    consent_gate: AiConsentGate,
    heuristic_engine: LocalHeuristicEngine,
    onnx_adapter: OnnxRuntimeAdapter,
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
        }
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

    /// Summarizes a document after verifying the Privacy & Cost Consent Gate.
    ///
    /// # Errors
    /// Returns [`file_core::FileFusionError`] if AI is disabled by policy, if consent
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
        } else {
            Ok(self
                .heuristic_engine
                .summarize_text(&request.input_text, max_sentences))
        }
    }

    /// Suggests a standardized, semantic filename from document text.
    ///
    /// # Errors
    /// Returns [`file_core::FileFusionError`] if AI processing is rejected by consent policy.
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
        } else {
            Ok(self
                .heuristic_engine
                .suggest_filename(&request.input_text, extension))
        }
    }

    /// Extracts structured table rows from text.
    ///
    /// # Errors
    /// Returns [`file_core::FileFusionError`] if AI processing is rejected by consent policy.
    pub fn extract_table(&self, request: &AiRequest) -> FileFusionResult<Vec<Vec<String>>> {
        self.consent_gate.evaluate_request(request)?;
        Ok(self.heuristic_engine.extract_table(&request.input_text))
    }

    /// Synthesizes a valid `FileFusion` DAG workflow pipeline from natural language prompt.
    ///
    /// # Errors
    /// Returns [`file_core::FileFusionError`] if AI processing is rejected by consent policy
    /// or if the prompt is invalid.
    pub fn prompt_to_workflow(
        &self,
        request: &AiRequest,
    ) -> FileFusionResult<SynthesizedWorkflowPipeline> {
        self.consent_gate.evaluate_request(request)?;
        self.heuristic_engine
            .prompt_to_workflow(&request.input_text)
    }
}
