//! External AI provider adapters behind explicit consent gate (`FR-AI-001`, `FR-AI-002`, `ADR-009`).
//!
//! Provides protocol adapters and response parsing for:
//! - `OpenAI` / `OpenAI`-compatible (`/v1/chat/completions`)
//! - Anthropic Claude (`/v1/messages`)
//! - Google Gemini (`models/{model}:generateContent`)
//! - Ollama Local daemon (`/api/chat`)
//! - `LocalAI` Local daemon (`/v1/chat/completions`)
//!
//! # Safety
//! Enforces `#![forbid(unsafe_code)]`, zero panics, and strict API key redaction.

use std::fmt;
use std::sync::Arc;

use file_core::{ErrorCode, FileFusionError, FileFusionResult};
use serde::{Deserialize, Serialize};

use crate::consent::AiProvider;
use crate::transport::{HttpRequest, HttpResponse, HttpTransport};

/// Configuration options for connecting to an AI provider.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderConfig {
    /// Provider kind.
    pub provider: AiProvider,
    /// Base URL (e.g. `https://api.openai.com/v1`, `http://localhost:11434`).
    pub base_url: String,
    /// API authentication key or token (if required).
    pub api_key: Option<String>,
    /// Target model identifier (e.g. `gpt-4o-mini`, `claude-3-5-haiku-20241022`, `llama3.2`).
    pub model_name: String,
    /// Request timeout in milliseconds.
    pub timeout_ms: u64,
}

impl ProviderConfig {
    /// Creates a default configuration for a given provider and model name.
    #[must_use]
    pub fn new(provider: AiProvider, model_name: impl Into<String>) -> Self {
        let base_url = provider.default_endpoint_url().to_string();
        Self {
            provider,
            base_url,
            api_key: None,
            model_name: model_name.into(),
            timeout_ms: 30_000,
        }
    }

    /// Sets the base URL override.
    #[must_use]
    pub fn with_base_url(mut self, url: impl Into<String>) -> Self {
        self.base_url = url.into();
        self
    }

    /// Sets the API key.
    #[must_use]
    pub fn with_api_key(mut self, key: impl Into<String>) -> Self {
        self.api_key = Some(key.into());
        self
    }

    /// Sets the timeout in milliseconds.
    #[must_use]
    pub const fn with_timeout_ms(mut self, timeout_ms: u64) -> Self {
        self.timeout_ms = timeout_ms;
        self
    }
}

impl fmt::Debug for ProviderConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ProviderConfig")
            .field("provider", &self.provider)
            .field("base_url", &self.base_url)
            .field(
                "api_key",
                &self.api_key.as_ref().map(|k| {
                    if k.len() > 8 {
                        format!("{}...[REDACTED]", &k[..4])
                    } else {
                        "[REDACTED]".to_string()
                    }
                }),
            )
            .field("model_name", &self.model_name)
            .field("timeout_ms", &self.timeout_ms)
            .finish()
    }
}

/// Normalized successful response returned by any AI provider adapter.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderResponse {
    /// Generated output text.
    pub text: String,
    /// Number of input prompt tokens billed/consumed.
    pub input_tokens: usize,
    /// Number of generated output tokens billed/consumed.
    pub output_tokens: usize,
    /// Actual model name reported by the backend.
    pub model_used: String,
}

/// High-level client orchestrating external provider requests over an [`HttpTransport`].
#[derive(Debug, Clone)]
pub struct ExternalAiClient {
    config: ProviderConfig,
    transport: Arc<dyn HttpTransport>,
}

impl ExternalAiClient {
    /// Creates a new client with the specified configuration and HTTP transport.
    #[must_use]
    pub fn new(config: ProviderConfig, transport: Arc<dyn HttpTransport>) -> Self {
        Self { config, transport }
    }

    /// Returns a reference to the active provider configuration.
    #[must_use]
    pub const fn config(&self) -> &ProviderConfig {
        &self.config
    }

    /// Executes an AI generation request against the configured provider backend.
    ///
    /// # Errors
    /// Returns [`FileFusionError`] if HTTP request fails, returns an error status code,
    /// or if the response JSON cannot be decoded.
    pub fn execute(
        &self,
        system_prompt: &str,
        user_prompt: &str,
        max_tokens: Option<usize>,
    ) -> FileFusionResult<ProviderResponse> {
        let request = match self.config.provider {
            AiProvider::OpenAiCompatible => {
                self.format_openai_request(system_prompt, user_prompt, max_tokens)?
            }
            AiProvider::AnthropicCompatible => {
                self.format_anthropic_request(system_prompt, user_prompt, max_tokens)?
            }
            AiProvider::GeminiCompatible => {
                self.format_gemini_request(system_prompt, user_prompt, max_tokens)?
            }
            AiProvider::OllamaLocal => {
                self.format_ollama_request(system_prompt, user_prompt, max_tokens)?
            }
            AiProvider::LocalAiCompatible => {
                self.format_localai_request(system_prompt, user_prompt, max_tokens)?
            }
            AiProvider::LocalHeuristic | AiProvider::LocalOnnx => {
                return Err(FileFusionError::new(
                    ErrorCode::FmtUnsupported,
                    format!(
                        "Provider '{}' does not use external HTTP transport",
                        self.config.provider
                    ),
                ));
            }
        };

        let response = self.transport.execute(&request)?;
        self.handle_response_status(&response)?;

        match self.config.provider {
            AiProvider::OpenAiCompatible | AiProvider::LocalAiCompatible => {
                self.parse_openai_response(&response)
            }
            AiProvider::AnthropicCompatible => self.parse_anthropic_response(&response),
            AiProvider::GeminiCompatible => self.parse_gemini_response(&response),
            AiProvider::OllamaLocal => self.parse_ollama_response(&response),
            AiProvider::LocalHeuristic | AiProvider::LocalOnnx => unreachable!(),
        }
    }

    fn handle_response_status(&self, response: &HttpResponse) -> FileFusionResult<()> {
        if response.is_success() {
            return Ok(());
        }

        let body_preview = response
            .text()
            .unwrap_or_else(|_| "<binary error response>".to_string());

        match response.status_code {
            401 | 403 => Err(FileFusionError::new(
                ErrorCode::AiConsentRequired,
                format!(
                    "AI provider '{}' rejected authentication (HTTP {}): {}",
                    self.config.provider, response.status_code, body_preview
                ),
            )
            .with_remediation("Check your API key configuration in FileFusion Settings.")),

            429 => Err(FileFusionError::new(
                ErrorCode::AiLimitExceeded,
                format!(
                    "AI provider '{}' rate limit or budget quota exceeded (HTTP 429): {}",
                    self.config.provider, body_preview
                ),
            )
            .with_remediation("Wait before retrying or increase quota in provider account.")),

            404 => Err(FileFusionError::new(
                ErrorCode::IoNotFound,
                format!(
                    "AI provider model '{}' or endpoint not found at '{}' (HTTP 404): {}",
                    self.config.model_name, self.config.base_url, body_preview
                ),
            )
            .with_remediation("Verify the model name and base endpoint URL in configuration.")),

            _ => Err(FileFusionError::new(
                ErrorCode::EngMissing,
                format!(
                    "AI provider '{}' returned error status HTTP {}: {}",
                    self.config.provider, response.status_code, body_preview
                ),
            )),
        }
    }

    // --- OpenAI Adapter Formatting & Parsing ---

    fn format_openai_request(
        &self,
        system_prompt: &str,
        user_prompt: &str,
        max_tokens: Option<usize>,
    ) -> FileFusionResult<HttpRequest> {
        let base = self.config.base_url.trim_end_matches('/');
        let url = if base.ends_with("/chat/completions") {
            base.to_string()
        } else {
            format!("{base}/chat/completions")
        };

        let mut payload = serde_json::json!({
            "model": self.config.model_name,
            "messages": [
                { "role": "system", "content": system_prompt },
                { "role": "user", "content": user_prompt }
            ],
            "temperature": 0.2
        });

        if let Some(tokens) = max_tokens {
            payload["max_tokens"] = serde_json::json!(tokens);
        }

        let body = serde_json::to_vec(&payload).map_err(|e| {
            FileFusionError::new(
                ErrorCode::FmtCorrupt,
                format!("Failed to serialize OpenAI request JSON: {e}"),
            )
        })?;

        let mut req = HttpRequest::post_json(url, body).with_timeout_ms(self.config.timeout_ms);
        if let Some(key) = &self.config.api_key {
            req = req.with_header("Authorization", format!("Bearer {key}"));
        }
        Ok(req)
    }

    #[allow(clippy::cast_possible_truncation)]
    fn parse_openai_response(&self, response: &HttpResponse) -> FileFusionResult<ProviderResponse> {
        let json: serde_json::Value = serde_json::from_slice(&response.body).map_err(|e| {
            FileFusionError::new(
                ErrorCode::FmtCorrupt,
                format!("Failed to parse OpenAI JSON response: {e}"),
            )
        })?;

        let text = json["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .to_string();

        let input_tokens = json["usage"]["prompt_tokens"].as_u64().unwrap_or(0) as usize;
        let output_tokens = json["usage"]["completion_tokens"].as_u64().unwrap_or(0) as usize;
        let model_used = json["model"]
            .as_str()
            .unwrap_or(&self.config.model_name)
            .to_string();

        Ok(ProviderResponse {
            text,
            input_tokens,
            output_tokens,
            model_used,
        })
    }

    // --- Anthropic Adapter Formatting & Parsing ---

    fn format_anthropic_request(
        &self,
        system_prompt: &str,
        user_prompt: &str,
        max_tokens: Option<usize>,
    ) -> FileFusionResult<HttpRequest> {
        let base = self.config.base_url.trim_end_matches('/');
        let url = if base.ends_with("/messages") {
            base.to_string()
        } else {
            format!("{base}/messages")
        };

        let mut payload = serde_json::json!({
            "model": self.config.model_name,
            "system": system_prompt,
            "messages": [
                { "role": "user", "content": user_prompt }
            ],
            "max_tokens": max_tokens.unwrap_or(1024),
            "temperature": 0.2
        });

        if let Some(tokens) = max_tokens {
            payload["max_tokens"] = serde_json::json!(tokens);
        }

        let body = serde_json::to_vec(&payload).map_err(|e| {
            FileFusionError::new(
                ErrorCode::FmtCorrupt,
                format!("Failed to serialize Anthropic request JSON: {e}"),
            )
        })?;

        let mut req = HttpRequest::post_json(url, body)
            .with_header("anthropic-version", "2023-06-01")
            .with_timeout_ms(self.config.timeout_ms);

        if let Some(key) = &self.config.api_key {
            req = req.with_header("x-api-key", key.clone());
        }

        Ok(req)
    }

    #[allow(clippy::cast_possible_truncation)]
    fn parse_anthropic_response(
        &self,
        response: &HttpResponse,
    ) -> FileFusionResult<ProviderResponse> {
        let json: serde_json::Value = serde_json::from_slice(&response.body).map_err(|e| {
            FileFusionError::new(
                ErrorCode::FmtCorrupt,
                format!("Failed to parse Anthropic JSON response: {e}"),
            )
        })?;

        let mut text = String::new();
        if let Some(contents) = json["content"].as_array() {
            for block in contents {
                if block["type"] == "text" {
                    if let Some(t) = block["text"].as_str() {
                        text.push_str(t);
                    }
                }
            }
        }

        let input_tokens = json["usage"]["input_tokens"].as_u64().unwrap_or(0) as usize;
        let output_tokens = json["usage"]["output_tokens"].as_u64().unwrap_or(0) as usize;
        let model_used = json["model"]
            .as_str()
            .unwrap_or(&self.config.model_name)
            .to_string();

        Ok(ProviderResponse {
            text: text.trim().to_string(),
            input_tokens,
            output_tokens,
            model_used,
        })
    }

    // --- Google Gemini Adapter Formatting & Parsing ---

    fn format_gemini_request(
        &self,
        system_prompt: &str,
        user_prompt: &str,
        max_tokens: Option<usize>,
    ) -> FileFusionResult<HttpRequest> {
        let base = self.config.base_url.trim_end_matches('/');
        let model = &self.config.model_name;
        let url = if let Some(key) = &self.config.api_key {
            format!("{base}/models/{model}:generateContent?key={key}")
        } else {
            format!("{base}/models/{model}:generateContent")
        };

        let mut payload = serde_json::json!({
            "contents": [
                {
                    "role": "user",
                    "parts": [{ "text": user_prompt }]
                }
            ],
            "generationConfig": {
                "temperature": 0.2
            }
        });

        if !system_prompt.is_empty() {
            payload["systemInstruction"] = serde_json::json!({
                "parts": [{ "text": system_prompt }]
            });
        }

        if let Some(tokens) = max_tokens {
            payload["generationConfig"]["maxOutputTokens"] = serde_json::json!(tokens);
        }

        let body = serde_json::to_vec(&payload).map_err(|e| {
            FileFusionError::new(
                ErrorCode::FmtCorrupt,
                format!("Failed to serialize Gemini request JSON: {e}"),
            )
        })?;

        Ok(HttpRequest::post_json(url, body).with_timeout_ms(self.config.timeout_ms))
    }

    #[allow(clippy::cast_possible_truncation)]
    fn parse_gemini_response(&self, response: &HttpResponse) -> FileFusionResult<ProviderResponse> {
        let json: serde_json::Value = serde_json::from_slice(&response.body).map_err(|e| {
            FileFusionError::new(
                ErrorCode::FmtCorrupt,
                format!("Failed to parse Gemini JSON response: {e}"),
            )
        })?;

        let text = json["candidates"][0]["content"]["parts"][0]["text"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .to_string();

        let input_tokens = json["usageMetadata"]["promptTokenCount"]
            .as_u64()
            .unwrap_or(0) as usize;
        let output_tokens = json["usageMetadata"]["candidatesTokenCount"]
            .as_u64()
            .unwrap_or(0) as usize;

        Ok(ProviderResponse {
            text,
            input_tokens,
            output_tokens,
            model_used: self.config.model_name.clone(),
        })
    }

    // --- Ollama Adapter Formatting & Parsing ---

    fn format_ollama_request(
        &self,
        system_prompt: &str,
        user_prompt: &str,
        max_tokens: Option<usize>,
    ) -> FileFusionResult<HttpRequest> {
        let base = self.config.base_url.trim_end_matches('/');
        let url = if base.ends_with("/api/chat") {
            base.to_string()
        } else {
            format!("{base}/api/chat")
        };

        let mut payload = serde_json::json!({
            "model": self.config.model_name,
            "messages": [
                { "role": "system", "content": system_prompt },
                { "role": "user", "content": user_prompt }
            ],
            "stream": false,
            "options": {
                "temperature": 0.2
            }
        });

        if let Some(tokens) = max_tokens {
            payload["options"]["num_predict"] = serde_json::json!(tokens);
        }

        let body = serde_json::to_vec(&payload).map_err(|e| {
            FileFusionError::new(
                ErrorCode::FmtCorrupt,
                format!("Failed to serialize Ollama request JSON: {e}"),
            )
        })?;

        Ok(HttpRequest::post_json(url, body).with_timeout_ms(self.config.timeout_ms))
    }

    #[allow(clippy::cast_possible_truncation)]
    fn parse_ollama_response(&self, response: &HttpResponse) -> FileFusionResult<ProviderResponse> {
        let json: serde_json::Value = serde_json::from_slice(&response.body).map_err(|e| {
            FileFusionError::new(
                ErrorCode::FmtCorrupt,
                format!("Failed to parse Ollama JSON response: {e}"),
            )
        })?;

        let text = json["message"]["content"]
            .as_str()
            .unwrap_or_default()
            .trim()
            .to_string();

        let input_tokens = json["prompt_eval_count"].as_u64().unwrap_or(0) as usize;
        let output_tokens = json["eval_count"].as_u64().unwrap_or(0) as usize;
        let model_used = json["model"]
            .as_str()
            .unwrap_or(&self.config.model_name)
            .to_string();

        Ok(ProviderResponse {
            text,
            input_tokens,
            output_tokens,
            model_used,
        })
    }

    // --- LocalAI Adapter Formatting & Parsing ---

    fn format_localai_request(
        &self,
        system_prompt: &str,
        user_prompt: &str,
        max_tokens: Option<usize>,
    ) -> FileFusionResult<HttpRequest> {
        // LocalAI natively supports the standard OpenAI chat completions endpoint
        self.format_openai_request(system_prompt, user_prompt, max_tokens)
    }
}
