//! Multi-tenant authentication and authorization middleware (`PLAT-API`, `FR-CLD-001`, `ADR-010`).

use axum::extract::Request;
use axum::http::{HeaderMap, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::auth::AuthenticatedTenant;
use crate::models::{ApiErrorEnvelope, ApiKeyScope, TenantQuota};
use crate::state::AppState;

/// Extracts bearer or API key token from headers.
#[must_use]
pub fn extract_token(headers: &HeaderMap) -> Option<&str> {
    if let Some(auth_val) = headers.get("authorization").and_then(|h| h.to_str().ok()) {
        let trimmed = auth_val.trim();
        if let Some(token) = trimmed.strip_prefix("Bearer ") {
            return Some(token.trim());
        }
        if let Some(token) = trimmed.strip_prefix("bearer ") {
            return Some(token.trim());
        }
        return Some(trimmed);
    }

    if let Some(key_val) = headers.get("x-api-key").and_then(|h| h.to_str().ok()) {
        return Some(key_val.trim());
    }

    None
}

/// Fallback default tenant identity for unauthenticated local requests.
#[must_use]
pub fn default_tenant_identity() -> AuthenticatedTenant {
    AuthenticatedTenant {
        tenant_id: "tenant_default".to_string(),
        key_id: "key_default_local".to_string(),
        key_name: "Default Local Tenant".to_string(),
        scopes: vec![ApiKeyScope::Read, ApiKeyScope::Write],
        quota: TenantQuota::default(),
    }
}

/// Multi-tenant authentication middleware for Axum routes.
pub async fn auth_middleware(
    state: axum::extract::State<AppState>,
    mut req: Request,
    next: Next,
) -> Response {
    let path = req.uri().path().to_string();

    // 1. Public observability and schema routes bypass authentication
    if path == "/health"
        || path == "/metrics"
        || path == "/api/v1/health"
        || path == "/api/v1/doctor"
        || path == "/api/v1/metrics"
        || path == "/api/v1/openapi.json"
    {
        return next.run(req).await;
    }

    let req_id = req
        .headers()
        .get("x-request-id")
        .and_then(|h| h.to_str().ok())
        .unwrap_or("req_unknown")
        .to_string();

    let maybe_token = extract_token(req.headers());

    // 2. Auth management endpoints strictly require valid authentication token
    let is_auth_route = path.starts_with("/api/v1/auth");
    let enforce_auth = req.headers().contains_key("x-enforce-auth");

    match maybe_token {
        Some(token) => {
            // Validate the provided token
            match state.api_key_store.validate_token(token).await {
                Some(authenticated) => {
                    req.extensions_mut().insert(authenticated);
                    next.run(req).await
                }
                None => {
                    let err_body = ApiErrorEnvelope::new(
                        &req_id,
                        "FF-ERR-AUTH-INVALID",
                        "Invalid, expired, or revoked API key token",
                        "Authentication",
                        Some("Generate or supply a valid active Bearer token in the Authorization header.".to_string()),
                    );
                    (StatusCode::UNAUTHORIZED, axum::Json(err_body)).into_response()
                }
            }
        }
        None => {
            if is_auth_route || enforce_auth {
                let err_body = ApiErrorEnvelope::new(
                    &req_id,
                    "FF-ERR-AUTH-REQUIRED",
                    "Authentication token required for this endpoint",
                    "Authentication",
                    Some(
                        "Provide 'Authorization: Bearer <key>' or 'X-Api-Key: <key>' header."
                            .to_string(),
                    ),
                );
                (StatusCode::UNAUTHORIZED, axum::Json(err_body)).into_response()
            } else {
                // Default local tenant fallback for backward-compatible offload
                req.extensions_mut().insert(default_tenant_identity());
                next.run(req).await
            }
        }
    }
}
