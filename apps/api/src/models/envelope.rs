//! Canonical JSON envelope for all FileFusion REST API responses (`FF-CTR-001` §5.4).

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Global API schema version constant.
pub const API_SCHEMA_VERSION: u32 = 1;

/// Standard successful response envelope.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ApiEnvelope<T> {
    /// API contract schema version.
    pub schema_version: u32,
    /// Indicates successful request execution.
    pub ok: bool,
    /// Unique request identifier for traceability.
    pub request_id: String,
    /// Payload data.
    pub data: T,
    /// Error field (always null for successful responses).
    pub error: Option<ApiErrorDetail>,
}

impl<T> ApiEnvelope<T> {
    /// Wraps payload in a standard success envelope.
    pub fn success(request_id: impl Into<String>, data: T) -> Self {
        Self {
            schema_version: API_SCHEMA_VERSION,
            ok: true,
            request_id: request_id.into(),
            data,
            error: None,
        }
    }
}

/// Detailed error diagnostic matching canonical FileFusion errors.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ApiErrorDetail {
    /// Canonical error code (e.g. `FF-ERR-RES-LIMIT-EXCEEDED`).
    pub code: String,
    /// Human-readable explanation.
    pub message: String,
    /// Error category (e.g. `Security`, `ResourceLimit`).
    pub category: String,
    /// Actionable remediation hint if available.
    pub remediation: Option<String>,
}

/// Standard error response envelope.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ApiErrorEnvelope {
    /// API contract schema version.
    pub schema_version: u32,
    /// Always false for error responses.
    pub ok: bool,
    /// Unique request identifier for traceability.
    pub request_id: String,
    /// Null data payload on error.
    pub data: Option<serde_json::Value>,
    /// Detailed error diagnostics.
    pub error: ApiErrorDetail,
}

impl ApiErrorEnvelope {
    /// Creates an error envelope from code and message.
    pub fn new(
        request_id: impl Into<String>,
        code: impl Into<String>,
        message: impl Into<String>,
        category: impl Into<String>,
        remediation: Option<String>,
    ) -> Self {
        Self {
            schema_version: API_SCHEMA_VERSION,
            ok: false,
            request_id: request_id.into(),
            data: None,
            error: ApiErrorDetail {
                code: code.into(),
                message: message.into(),
                category: category.into(),
                remediation,
            },
        }
    }
}
