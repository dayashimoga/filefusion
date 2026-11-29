//! API key lifecycle and tenant resource quota route handlers (`PLAT-API`, `FR-CLD-001`, `ADR-010`).

use axum::Extension;
use axum::extract::{Path as AxumPath, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Json, Response};

use crate::auth::AuthenticatedTenant;
use crate::middleware::RequestId;
use crate::models::{
    ApiEnvelope, ApiErrorEnvelope, ApiKeyScope, ApiKeySummary, CreateApiKeyRequest,
    CreateApiKeyResponse, RevokeApiKeyResponse, TenantQuota, TenantUsageResponse,
    UpdateTenantQuotaRequest,
};
use crate::state::AppState;

/// Generate a new API key endpoint (`POST /api/v1/auth/keys`).
#[utoipa::path(
    post,
    path = "/api/v1/auth/keys",
    request_body = CreateApiKeyRequest,
    responses(
        (status = 201, description = "API key created successfully", body = ApiEnvelope<CreateApiKeyResponse>),
        (status = 403, description = "Admin permissions required", body = ApiErrorEnvelope)
    ),
    tag = "Authentication & Quotas"
)]
pub async fn create_api_key_handler(
    State(state): State<AppState>,
    Extension(req_id): Extension<RequestId>,
    Extension(tenant): Extension<AuthenticatedTenant>,
    Json(payload): Json<CreateApiKeyRequest>,
) -> Response {
    if !tenant.has_scope(ApiKeyScope::Admin) && tenant.key_id != "key_default_local" {
        let err_body = ApiErrorEnvelope::new(
            req_id.0,
            "FF-ERR-AUTH-FORBIDDEN",
            "Admin permissions required to generate API keys",
            "Authorization",
            Some("Use an API key with 'admin' scope or use the local master key.".to_string()),
        );
        return (StatusCode::FORBIDDEN, Json(err_body)).into_response();
    }

    let target_tenant = payload
        .tenant_id
        .unwrap_or_else(|| tenant.tenant_id.clone());

    let scopes = payload
        .scopes
        .unwrap_or_else(|| vec![ApiKeyScope::Read, ApiKeyScope::Write]);

    let (_raw_key, response_data) = state
        .api_key_store
        .create_key(payload.name, target_tenant, scopes, payload.expires_in_days)
        .await;

    (
        StatusCode::CREATED,
        Json(ApiEnvelope::success(req_id.0, response_data)),
    )
        .into_response()
}

/// List API keys endpoint (`GET /api/v1/auth/keys`).
#[utoipa::path(
    get,
    path = "/api/v1/auth/keys",
    responses(
        (status = 200, description = "List of API keys belonging to the tenant", body = ApiEnvelope<Vec<ApiKeySummary>>)
    ),
    tag = "Authentication & Quotas"
)]
pub async fn list_api_keys_handler(
    State(state): State<AppState>,
    Extension(req_id): Extension<RequestId>,
    Extension(tenant): Extension<AuthenticatedTenant>,
) -> Json<ApiEnvelope<Vec<ApiKeySummary>>> {
    let keys = state
        .api_key_store
        .list_keys_for_tenant(&tenant.tenant_id)
        .await;
    Json(ApiEnvelope::success(req_id.0, keys))
}

/// Get API key details endpoint (`GET /api/v1/auth/keys/{id}`).
#[utoipa::path(
    get,
    path = "/api/v1/auth/keys/{id}",
    responses(
        (status = 200, description = "API key summary details", body = ApiEnvelope<ApiKeySummary>),
        (status = 404, description = "Key not found", body = ApiErrorEnvelope)
    ),
    params(
        ("id" = String, Path, description = "API key identifier")
    ),
    tag = "Authentication & Quotas"
)]
pub async fn get_api_key_handler(
    State(state): State<AppState>,
    Extension(req_id): Extension<RequestId>,
    Extension(tenant): Extension<AuthenticatedTenant>,
    AxumPath(key_id): AxumPath<String>,
) -> Response {
    match state.api_key_store.get_key(&key_id).await {
        Some(key) if key.tenant_id == tenant.tenant_id || tenant.has_scope(ApiKeyScope::Admin) => {
            Json(ApiEnvelope::success(req_id.0, key)).into_response()
        }
        _ => {
            let err_body = ApiErrorEnvelope::new(
                req_id.0,
                "FF-ERR-IO-NOT-FOUND",
                format!("API key '{key_id}' not found"),
                "NotFound",
                Some("Verify the key identifier.".to_string()),
            );
            (StatusCode::NOT_FOUND, Json(err_body)).into_response()
        }
    }
}

/// Revoke API key endpoint (`DELETE /api/v1/auth/keys/{id}`).
#[utoipa::path(
    delete,
    path = "/api/v1/auth/keys/{id}",
    responses(
        (status = 200, description = "Key revocation outcome", body = ApiEnvelope<RevokeApiKeyResponse>),
        (status = 404, description = "Key not found or not owned by tenant", body = ApiErrorEnvelope)
    ),
    params(
        ("id" = String, Path, description = "API key identifier")
    ),
    tag = "Authentication & Quotas"
)]
pub async fn revoke_api_key_handler(
    State(state): State<AppState>,
    Extension(req_id): Extension<RequestId>,
    Extension(tenant): Extension<AuthenticatedTenant>,
    AxumPath(key_id): AxumPath<String>,
) -> Response {
    if state
        .api_key_store
        .revoke_key(&key_id, &tenant.tenant_id)
        .await
    {
        let resp = RevokeApiKeyResponse {
            key_id,
            revoked: true,
            message: "API key revoked successfully. Key is permanently disabled.".to_string(),
        };
        Json(ApiEnvelope::success(req_id.0, resp)).into_response()
    } else {
        let err_body = ApiErrorEnvelope::new(
            req_id.0,
            "FF-ERR-IO-NOT-FOUND",
            format!("API key '{key_id}' not found or already revoked"),
            "NotFound",
            Some("Check key status endpoint first.".to_string()),
        );
        (StatusCode::NOT_FOUND, Json(err_body)).into_response()
    }
}

/// Tenant quota and usage telemetry endpoint (`GET /api/v1/auth/tenant/quota`).
#[utoipa::path(
    get,
    path = "/api/v1/auth/tenant/quota",
    responses(
        (status = 200, description = "Tenant resource quota limits and current consumption", body = ApiEnvelope<TenantUsageResponse>)
    ),
    tag = "Authentication & Quotas"
)]
pub async fn get_tenant_quota_handler(
    State(state): State<AppState>,
    Extension(req_id): Extension<RequestId>,
    Extension(tenant): Extension<AuthenticatedTenant>,
) -> Json<ApiEnvelope<TenantUsageResponse>> {
    let quota = state
        .api_key_store
        .get_tenant_quota(&tenant.tenant_id)
        .await;
    let (active_jobs, storage_used_bytes) =
        state.job_registry.get_tenant_usage(&tenant.tenant_id).await;

    let response_body = TenantUsageResponse {
        tenant_id: tenant.tenant_id,
        active_jobs,
        max_active_jobs: quota.max_active_jobs,
        storage_used_bytes,
        max_storage_bytes: quota.max_storage_bytes,
        rate_limit_rpm: quota.rate_limit_rpm,
        allowed_actions: quota.allowed_actions,
    };

    Json(ApiEnvelope::success(req_id.0, response_body))
}

/// Update tenant quota limits endpoint (`PUT /api/v1/auth/tenant/quota`).
#[utoipa::path(
    put,
    path = "/api/v1/auth/tenant/quota",
    request_body = UpdateTenantQuotaRequest,
    responses(
        (status = 200, description = "Updated tenant quota limits", body = ApiEnvelope<TenantQuota>),
        (status = 403, description = "Admin permissions required", body = ApiErrorEnvelope)
    ),
    tag = "Authentication & Quotas"
)]
pub async fn update_tenant_quota_handler(
    State(state): State<AppState>,
    Extension(req_id): Extension<RequestId>,
    Extension(tenant): Extension<AuthenticatedTenant>,
    Json(payload): Json<UpdateTenantQuotaRequest>,
) -> Response {
    if !tenant.has_scope(ApiKeyScope::Admin) && tenant.key_id != "key_default_local" {
        let err_body = ApiErrorEnvelope::new(
            req_id.0,
            "FF-ERR-AUTH-FORBIDDEN",
            "Admin permissions required to modify tenant quotas",
            "Authorization",
            Some("Use an API key with 'admin' scope.".to_string()),
        );
        return (StatusCode::FORBIDDEN, Json(err_body)).into_response();
    }

    let target_tenant = if tenant.has_scope(ApiKeyScope::Admin) {
        payload
            .tenant_id
            .clone()
            .unwrap_or_else(|| tenant.tenant_id.clone())
    } else {
        tenant.tenant_id.clone()
    };

    let updated = state
        .api_key_store
        .update_tenant_quota(&target_tenant, payload)
        .await;

    Json(ApiEnvelope::success(req_id.0, updated)).into_response()
}
