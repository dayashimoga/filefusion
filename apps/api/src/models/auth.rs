//! Multi-tenant authentication, API key lifecycle, and resource quota schemas
//! (`PLAT-API`, `FR-CLD-001`, `ADR-010`).

use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Scope permissions attached to an API key.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum ApiKeyScope {
    /// Read-only access: query jobs, inspect signatures, fetch telemetry.
    Read,
    /// Write access: submit jobs, stream uploads, trigger cancellations.
    Write,
    /// Administrative access: create/revoke API keys, update tenant quotas.
    Admin,
    /// Wildcard access to all capabilities.
    All,
}

impl ApiKeyScope {
    /// Returns the string representation.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Write => "write",
            Self::Admin => "admin",
            Self::All => "all",
        }
    }
}

/// Request payload to generate a new tenant API key.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateApiKeyRequest {
    /// Friendly label or purpose for the API key.
    #[schema(example = "Production Cloud Client")]
    pub name: String,

    /// Target tenant identifier. If omitted, assigned to the caller's tenant.
    #[serde(default)]
    pub tenant_id: Option<String>,

    /// Granular permissions scopes. Defaults to `["read", "write"]`.
    #[serde(default)]
    pub scopes: Option<Vec<ApiKeyScope>>,

    /// Expiration window in days from creation. `None` indicates non-expiring key.
    #[serde(default)]
    pub expires_in_days: Option<u32>,
}

/// Response returned immediately upon API key generation.
///
/// Contains the raw secret key. This is returned **only once** at creation.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct CreateApiKeyResponse {
    /// Unique key identifier.
    #[schema(example = "key_1700000000_1")]
    pub key_id: String,

    /// Friendly name.
    pub name: String,

    /// Owning tenant identifier.
    #[schema(example = "tenant_default")]
    pub tenant_id: String,

    /// Raw Bearer token for client authentication (`ff_live_...`).
    #[schema(example = "ff_live_4f8a...")]
    pub raw_key: String,

    /// Safe redacted prefix for UI display and auditing (`ff_live_4f8a...`).
    pub prefix: String,

    /// Assigned capability scopes.
    pub scopes: Vec<ApiKeyScope>,

    /// ISO 8601 creation timestamp.
    pub created_at: String,

    /// ISO 8601 expiration timestamp, if configured.
    pub expires_at: Option<String>,
}

/// Summary of an existing API key for listing endpoints (never exposes the raw secret).
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct ApiKeySummary {
    /// Unique key identifier.
    pub key_id: String,

    /// Friendly name.
    pub name: String,

    /// Owning tenant identifier.
    pub tenant_id: String,

    /// Safe redacted display prefix.
    pub prefix: String,

    /// Assigned capability scopes.
    pub scopes: Vec<ApiKeyScope>,

    /// Whether the key is currently active and unrevoked.
    pub is_active: bool,

    /// ISO 8601 creation timestamp.
    pub created_at: String,

    /// ISO 8601 expiration timestamp, if any.
    pub expires_at: Option<String>,

    /// ISO 8601 revocation timestamp, if revoked.
    pub revoked_at: Option<String>,

    /// ISO 8601 timestamp of last authenticated request.
    pub last_used_at: Option<String>,
}

/// Response returned when revoking an API key.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct RevokeApiKeyResponse {
    /// Key identifier that was revoked.
    pub key_id: String,

    /// True if the key was active and now revoked.
    pub revoked: bool,

    /// Human-readable outcome message.
    pub message: String,
}

/// Resource quota boundaries assigned to a tenant.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TenantQuota {
    /// Tenant identifier.
    pub tenant_id: String,

    /// Maximum concurrent queued or running jobs allowed.
    pub max_active_jobs: usize,

    /// Maximum total storage bytes allowed for staged artifacts.
    pub max_storage_bytes: u64,

    /// Tenant request rate limit per minute.
    pub rate_limit_rpm: u32,

    /// Whitelisted engine actions (e.g. `["*"]` or `["inspect", "compress"]`).
    pub allowed_actions: Vec<String>,
}

impl Default for TenantQuota {
    fn default() -> Self {
        Self {
            tenant_id: "tenant_default".to_string(),
            max_active_jobs: 10,
            max_storage_bytes: 1024 * 1024 * 1024, // 1 GB
            rate_limit_rpm: 300,
            allowed_actions: vec!["*".to_string()],
        }
    }
}

/// Current quota utilization and remaining capacity for a tenant.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct TenantUsageResponse {
    /// Tenant identifier.
    pub tenant_id: String,

    /// Current number of queued or running jobs.
    pub active_jobs: usize,

    /// Maximum concurrent jobs quota.
    pub max_active_jobs: usize,

    /// Current total disk storage used by tenant artifacts in bytes.
    pub storage_used_bytes: u64,

    /// Maximum storage quota in bytes.
    pub max_storage_bytes: u64,

    /// Configured requests-per-minute ceiling.
    pub rate_limit_rpm: u32,

    /// Whitelisted actions.
    pub allowed_actions: Vec<String>,
}

/// Request payload to update resource quota limits for a tenant.
#[derive(Debug, Clone, Serialize, Deserialize, ToSchema)]
pub struct UpdateTenantQuotaRequest {
    /// Optional target tenant identifier (admin-only). If omitted, targets caller tenant.
    #[serde(default)]
    pub tenant_id: Option<String>,

    /// New maximum active jobs limit.
    pub max_active_jobs: Option<usize>,

    /// New maximum storage ceiling in bytes.
    pub max_storage_bytes: Option<u64>,

    /// New request rate limit per minute.
    pub rate_limit_rpm: Option<u32>,

    /// New whitelisted action list.
    pub allowed_actions: Option<Vec<String>>,
}
