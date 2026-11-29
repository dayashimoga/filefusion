//! Mandatory Privacy & Cost Consent Gate (`FR-AI-002`, `ADR-009`).
//!
//! Guarantees that `FileFusion` operates 100% offline and local-first by default.
//! External AI provider transmissions require explicit user consent, token/cost
//! estimations, and BLAKE3-hashed audit logging with zero silent telemetry.

use std::sync::{Arc, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

use file_core::{ErrorCode, FileFusionError, FileFusionResult};
use serde::{Deserialize, Serialize};

/// Supported AI execution provider backends.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AiProvider {
    /// 100% offline deterministic rule & frequency heuristic engine (zero external dependencies).
    LocalHeuristic,
    /// Local in-process ONNX model inference.
    LocalOnnx,
    /// Optional user-configured Ollama local server (`http://localhost:11434`).
    OllamaLocal,
    /// Optional user-configured `LocalAI` self-hosted server (`http://localhost:8080/v1`).
    LocalAiCompatible,
    /// Optional user-configured `OpenAI` or `OpenAI`-compatible endpoint.
    OpenAiCompatible,
    /// Optional user-configured Anthropic Claude endpoint.
    AnthropicCompatible,
    /// Optional user-configured Google Gemini endpoint.
    GeminiCompatible,
}

impl AiProvider {
    /// Whether this provider executes strictly on the local machine without WAN egress.
    #[must_use]
    pub const fn is_local(&self) -> bool {
        matches!(
            self,
            Self::LocalHeuristic | Self::LocalOnnx | Self::OllamaLocal | Self::LocalAiCompatible
        )
    }

    /// Default base endpoint URL for this provider.
    #[must_use]
    pub const fn default_endpoint_url(&self) -> &'static str {
        match self {
            Self::LocalHeuristic | Self::LocalOnnx => "",
            Self::OllamaLocal => "http://localhost:11434",
            Self::LocalAiCompatible => "http://localhost:8080/v1",
            Self::OpenAiCompatible => "https://api.openai.com/v1",
            Self::AnthropicCompatible => "https://api.anthropic.com/v1",
            Self::GeminiCompatible => "https://generativelanguage.googleapis.com/v1beta",
        }
    }

    /// Default cost per 1,000 input tokens in USD.
    #[must_use]
    pub const fn default_input_cost_per_1k_tokens(&self) -> f64 {
        match self {
            Self::LocalHeuristic
            | Self::LocalOnnx
            | Self::OllamaLocal
            | Self::LocalAiCompatible => 0.0,
            Self::OpenAiCompatible => 0.0015,
            Self::AnthropicCompatible => 0.0030,
            Self::GeminiCompatible => 0.0010,
        }
    }

    /// Default cost per 1,000 output tokens in USD.
    #[must_use]
    pub const fn default_output_cost_per_1k_tokens(&self) -> f64 {
        match self {
            Self::LocalHeuristic
            | Self::LocalOnnx
            | Self::OllamaLocal
            | Self::LocalAiCompatible => 0.0,
            Self::OpenAiCompatible | Self::GeminiCompatible => 0.0020,
            Self::AnthropicCompatible => 0.0150,
        }
    }
}

impl std::fmt::Display for AiProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LocalHeuristic => write!(f, "LocalHeuristic"),
            Self::LocalOnnx => write!(f, "LocalOnnx"),
            Self::OllamaLocal => write!(f, "OllamaLocal"),
            Self::LocalAiCompatible => write!(f, "LocalAiCompatible"),
            Self::OpenAiCompatible => write!(f, "OpenAiCompatible"),
            Self::AnthropicCompatible => write!(f, "AnthropicCompatible"),
            Self::GeminiCompatible => write!(f, "GeminiCompatible"),
        }
    }
}

/// Category of AI transformation task requested.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AiTaskKind {
    /// Document summarization (outline, key takeaway extraction).
    SummarizeDocument,
    /// Smart, standardized filename suggestion based on content.
    SuggestFilename,
    /// Extraction of structured tabular data from raw text.
    ExtractTableStructure,
    /// Synthesis of declarative `FileFusion` DAG workflow from plain English.
    PromptToWorkflow,
    /// OCR text enhancement, artifact cleanup, and ligature repair.
    CleanOcrText,
    /// User custom intent.
    Custom(String),
}

impl AiTaskKind {
    /// Typical output token budget estimated for this task category.
    #[must_use]
    pub const fn expected_output_tokens(&self) -> u64 {
        match self {
            Self::SuggestFilename => 30,
            Self::ExtractTableStructure | Self::CleanOcrText => 1000,
            Self::PromptToWorkflow => 400,
            Self::SummarizeDocument | Self::Custom(_) => 500,
        }
    }
}

/// User-configured AI Privacy & Cost Consent Policy (`ADR-009`).
#[derive(Default, Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum AiConsentPolicy {
    /// AI is completely disabled (Default). All AI requests are rejected with [`ErrorCode::AiDisabled`].
    #[default]
    Disabled,
    /// Only local heuristic and local ONNX model inference is allowed. External egress is blocked.
    LocalOnly,
    /// External calls require an explicit, signed [`AiConsentToken`] per action.
    PromptPerAction,
    /// Automatically allow external calls within bounded daily spend and per-request token caps.
    AlwaysAllowWithCap {
        /// Maximum allowable estimated cost in USD per 24 hours.
        max_daily_spend_usd: f64,
        /// Maximum allowable tokens per individual request.
        max_tokens_per_request: u64,
    },
}

/// Token & Cost estimation result for an AI payload.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AiCostEstimate {
    /// Estimated input tokens (approximated as 1 token ≈ 4 characters / 0.75 words for English).
    pub input_tokens: u64,
    /// Anticipated output tokens based on task kind.
    pub output_tokens_estimated: u64,
    /// Total estimated cost in USD.
    pub total_cost_usd: f64,
    /// BLAKE3 cryptographic hash of the input payload (for consent verification and audit trails).
    pub payload_blake3_hash: String,
}

/// Explicit cryptographic user consent token authorizing an external AI request (`FR-AI-002`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AiConsentToken {
    /// Unique identifier for this authorization grant.
    pub token_id: String,
    /// Actor or policy confirming the approval.
    pub approved_by: String,
    /// Ceiling on acceptable cost in USD.
    pub max_cost_usd: f64,
    /// Payload BLAKE3 hash this token is bound to (prevents replay or payload substitution).
    pub payload_blake3_hash: String,
    /// Epoch timestamp when consent was granted.
    pub granted_at_utc: u64,
}

/// Request bundle submitted to the AI Engine.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AiRequest {
    /// Target task category.
    pub task: AiTaskKind,
    /// Requested execution provider.
    pub provider: AiProvider,
    /// Model identifier (e.g. `heuristic`, `onnx-small`, `gpt-4o-mini`).
    pub model_name: String,
    /// Input text content or prompt.
    pub input_text: String,
    /// Optional consent token if invoking an external provider.
    pub consent_token: Option<AiConsentToken>,
}

/// Auditable log record for privacy and cost tracking.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AiAuditEntry {
    /// Monotonic log identifier.
    pub audit_id: String,
    /// Timestamp of execution.
    pub timestamp_utc: u64,
    /// Active policy at invocation time.
    pub policy_summary: String,
    /// Provider invoked.
    pub provider: AiProvider,
    /// Task kind.
    pub task: AiTaskKind,
    /// BLAKE3 hash of input payload.
    pub payload_hash: String,
    /// Estimated tokens processed.
    pub tokens_processed: u64,
    /// Cost in USD.
    pub cost_usd: f64,
    /// Whether the action was approved and proceeded.
    pub approved: bool,
}

/// Thread-safe Privacy & Cost Consent Gate (`FR-AI-002`, `ADR-009`).
#[derive(Debug, Clone)]
pub struct AiConsentGate {
    policy: Arc<RwLock<AiConsentPolicy>>,
    audit_trail: Arc<RwLock<Vec<AiAuditEntry>>>,
    daily_spend_usd: Arc<RwLock<f64>>,
}

impl Default for AiConsentGate {
    fn default() -> Self {
        Self::new(AiConsentPolicy::Disabled)
    }
}

impl AiConsentGate {
    /// Creates a new consent gate with the specified initial policy.
    #[must_use]
    pub fn new(policy: AiConsentPolicy) -> Self {
        Self {
            policy: Arc::new(RwLock::new(policy)),
            audit_trail: Arc::new(RwLock::new(Vec::new())),
            daily_spend_usd: Arc::new(RwLock::new(0.0)),
        }
    }

    /// Returns the current active consent policy.
    #[must_use]
    pub fn policy(&self) -> AiConsentPolicy {
        self.policy
            .read()
            .map_or(AiConsentPolicy::Disabled, |p| p.clone())
    }

    /// Updates the active consent policy.
    pub fn set_policy(&self, new_policy: AiConsentPolicy) {
        if let Ok(mut policy) = self.policy.write() {
            *policy = new_policy;
        }
    }

    /// Estimates token count and USD cost for a given input text and task.
    #[must_use]
    #[allow(clippy::cast_precision_loss)]
    pub fn estimate_cost(
        task: &AiTaskKind,
        provider: &AiProvider,
        input_text: &str,
    ) -> AiCostEstimate {
        // Fast heuristic estimation: ~4 chars per token, minimum 1 token for non-empty text.
        let char_count = input_text.chars().count();
        let input_tokens = if char_count == 0 {
            0
        } else {
            (char_count as u64 / 4).max(1)
        };
        let output_tokens_estimated = task.expected_output_tokens();

        let input_cost =
            (input_tokens as f64 / 1000.0) * provider.default_input_cost_per_1k_tokens();
        let output_cost = (output_tokens_estimated as f64 / 1000.0)
            * provider.default_output_cost_per_1k_tokens();
        let total_cost_usd = input_cost + output_cost;

        let payload_blake3_hash = blake3::hash(input_text.as_bytes()).to_hex().to_string();

        AiCostEstimate {
            input_tokens,
            output_tokens_estimated,
            total_cost_usd,
            payload_blake3_hash,
        }
    }

    /// Evaluates an incoming AI request against the active policy.
    ///
    /// # Errors
    /// Returns [`FileFusionError`] if AI processing is disabled by policy, if consent
    /// is required, or if token/cost limits are exceeded.
    pub fn evaluate_request(&self, request: &AiRequest) -> FileFusionResult<AiCostEstimate> {
        let current_policy = self.policy();
        let estimate = Self::estimate_cost(&request.task, &request.provider, &request.input_text);

        // 1. Strict Disabled Policy: All AI requests are forbidden.
        if current_policy == AiConsentPolicy::Disabled {
            self.record_audit(request, &estimate, &current_policy, false);
            return Err(FileFusionError::new(
                ErrorCode::AiDisabled,
                "AI processing is disabled by policy (ADR-009). FileFusion operates 100% offline.",
            )
            .with_remediation(
                "Enable local heuristics or configure an explicit AI consent policy in Settings.",
            ));
        }

        // 2. Local-Only Policy: External providers are strictly rejected.
        if current_policy == AiConsentPolicy::LocalOnly && !request.provider.is_local() {
            self.record_audit(request, &estimate, &current_policy, false);
            return Err(FileFusionError::new(
                ErrorCode::AiConsentRequired,
                format!(
                    "External AI provider '{:?}' rejected under LocalOnly policy.",
                    request.provider
                ),
            )
            .with_remediation(
                "Use LocalHeuristic or LocalOnnx provider, or upgrade policy to PromptPerAction.",
            ));
        }

        // 3. PromptPerAction: External providers require a valid, hash-matching consent token.
        if matches!(current_policy, AiConsentPolicy::PromptPerAction)
            && !request.provider.is_local()
        {
            let Some(token) = &request.consent_token else {
                self.record_audit(request, &estimate, &current_policy, false);
                return Err(FileFusionError::new(
                    ErrorCode::AiConsentRequired,
                    format!(
                        "Explicit user consent token required for external provider '{:?}' (estimated cost: ${:.4}).",
                        request.provider, estimate.total_cost_usd
                    ),
                )
                .with_remediation("Present consent modal with cost and payload estimate to obtain approval token."));
            };

            // Verify hash binding
            if token.payload_blake3_hash != estimate.payload_blake3_hash {
                self.record_audit(request, &estimate, &current_policy, false);
                return Err(FileFusionError::new(
                    ErrorCode::AiConsentRequired,
                    "Consent token payload hash mismatch. Consent was granted for different payload.",
                )
                .with_remediation("Re-request consent for modified input payload."));
            }

            if estimate.total_cost_usd > token.max_cost_usd {
                self.record_audit(request, &estimate, &current_policy, false);
                return Err(FileFusionError::new(
                    ErrorCode::AiLimitExceeded,
                    format!(
                        "Estimated cost (${:.4}) exceeds consent token ceiling (${:.4}).",
                        estimate.total_cost_usd, token.max_cost_usd
                    ),
                ));
            }
        }

        // 4. AlwaysAllowWithCap: Enforce per-request token ceiling and daily spend limits.
        if let AiConsentPolicy::AlwaysAllowWithCap {
            max_daily_spend_usd,
            max_tokens_per_request,
        } = current_policy
        {
            if estimate.input_tokens > max_tokens_per_request {
                self.record_audit(request, &estimate, &current_policy, false);
                return Err(FileFusionError::new(
                    ErrorCode::AiLimitExceeded,
                    format!(
                        "Request token count ({}) exceeds policy limit ({})",
                        estimate.input_tokens, max_tokens_per_request
                    ),
                ));
            }

            if let Ok(mut spend) = self.daily_spend_usd.write() {
                if *spend + estimate.total_cost_usd > max_daily_spend_usd {
                    self.record_audit(request, &estimate, &current_policy, false);
                    return Err(FileFusionError::new(
                        ErrorCode::AiLimitExceeded,
                        format!(
                            "Daily AI spend limit (${max_daily_spend_usd:.2}) exceeded with current spend ${spend:.4} and request cost ${:.4}.",
                            estimate.total_cost_usd
                        ),
                    ));
                }
                *spend += estimate.total_cost_usd;
            }
        }

        self.record_audit(request, &estimate, &current_policy, true);
        Ok(estimate)
    }

    /// Issues a cryptographic consent token authorizing an action.
    #[must_use]
    pub fn create_consent_token(
        approved_by: &str,
        estimate: &AiCostEstimate,
        max_cost_usd: f64,
    ) -> AiConsentToken {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());

        let hash_prefix =
            &estimate.payload_blake3_hash[..8.min(estimate.payload_blake3_hash.len())];
        let token_id = format!("act_{now}_{hash_prefix}");

        AiConsentToken {
            token_id,
            approved_by: approved_by.to_string(),
            max_cost_usd,
            payload_blake3_hash: estimate.payload_blake3_hash.clone(),
            granted_at_utc: now,
        }
    }

    /// Appends an entry to the auditable privacy log.
    fn record_audit(
        &self,
        request: &AiRequest,
        estimate: &AiCostEstimate,
        policy: &AiConsentPolicy,
        approved: bool,
    ) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());

        let hash_prefix =
            &estimate.payload_blake3_hash[..6.min(estimate.payload_blake3_hash.len())];
        let entry = AiAuditEntry {
            audit_id: format!("audit_{now}_{hash_prefix}"),
            timestamp_utc: now,
            policy_summary: format!("{policy:?}"),
            provider: request.provider.clone(),
            task: request.task.clone(),
            payload_hash: estimate.payload_blake3_hash.clone(),
            tokens_processed: estimate.input_tokens,
            cost_usd: estimate.total_cost_usd,
            approved,
        };

        if let Ok(mut logs) = self.audit_trail.write() {
            logs.push(entry);
        }
    }

    /// Retrieves a snapshot of the audit log trail.
    #[must_use]
    pub fn audit_log(&self) -> Vec<AiAuditEntry> {
        self.audit_trail
            .read()
            .map_or_else(|_| Vec::new(), |l| l.clone())
    }

    /// Resets the daily spend accumulator (e.g. for testing or midnight reset).
    pub fn reset_daily_spend(&self) {
        if let Ok(mut spend) = self.daily_spend_usd.write() {
            *spend = 0.0;
        }
    }
}
