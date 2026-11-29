//! In-memory thread-safe API key and tenant quota store (`PLAT-API`, `FR-CLD-001`, `ADR-010`).

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;

use tokio::sync::RwLock;

use crate::jobs::{current_iso_timestamp, format_unix_to_iso};
use crate::models::{
    ApiKeyScope, ApiKeySummary, CreateApiKeyResponse, TenantQuota, UpdateTenantQuotaRequest,
};

/// Authenticated tenant identity injected into request extensions.
#[derive(Debug, Clone)]
pub struct AuthenticatedTenant {
    /// Active tenant identifier.
    pub tenant_id: String,
    /// Identifier of the API key used for authentication.
    pub key_id: String,
    /// Friendly name of the API key.
    pub key_name: String,
    /// Permitted capability scopes.
    pub scopes: Vec<ApiKeyScope>,
    /// Active tenant resource quota limits.
    pub quota: TenantQuota,
}

impl AuthenticatedTenant {
    /// Checks if the tenant key holds the requested scope.
    #[must_use]
    pub fn has_scope(&self, scope: ApiKeyScope) -> bool {
        self.scopes.contains(&ApiKeyScope::All)
            || self.scopes.contains(&scope)
            || (scope == ApiKeyScope::Read && self.scopes.contains(&ApiKeyScope::Write))
    }

    /// Checks if the tenant is authorized to execute the specified engine action.
    #[must_use]
    pub fn can_execute_action(&self, action: &str) -> bool {
        let action_clean = action.to_lowercase();
        self.quota
            .allowed_actions
            .iter()
            .any(|a| a == "*" || a.to_lowercase() == action_clean)
    }
}

/// In-memory stored record for an API key.
#[derive(Debug, Clone)]
pub struct ApiKeyRecord {
    /// Unique identifier of the key record.
    pub key_id: String,
    /// Human-readable label for the key.
    pub name: String,
    /// Tenant identity owning this key.
    pub tenant_id: String,
    /// Display prefix for the key (e.g. `ff_live_4f8a...`).
    pub prefix: String,
    /// BLAKE3 hash digest of the full secret token.
    pub key_hash: String,
    /// Permission scopes granted to this key.
    pub scopes: Vec<ApiKeyScope>,
    /// ISO 8601 creation timestamp.
    pub created_at: String,
    /// Optional ISO 8601 expiration timestamp.
    pub expires_at: Option<String>,
    /// Optional expiration UNIX timestamp in seconds.
    pub expires_at_secs: Option<u64>,
    /// Optional ISO 8601 revocation timestamp.
    pub revoked_at: Option<String>,
    /// Optional ISO 8601 timestamp of last usage.
    pub last_used_at: Option<String>,
}

impl ApiKeyRecord {
    /// Checks whether the key is active (not revoked and not expired).
    #[must_use]
    pub fn is_active(&self) -> bool {
        if self.revoked_at.is_some() {
            return false;
        }

        if let Some(exp_secs) = self.expires_at_secs {
            let now_secs = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            if now_secs > exp_secs {
                return false;
            }
        }

        true
    }

    /// Converts the record to an API summary (without secret hash).
    #[must_use]
    pub fn to_summary(&self) -> ApiKeySummary {
        ApiKeySummary {
            key_id: self.key_id.clone(),
            name: self.name.clone(),
            tenant_id: self.tenant_id.clone(),
            prefix: self.prefix.clone(),
            scopes: self.scopes.clone(),
            is_active: self.is_active(),
            created_at: self.created_at.clone(),
            expires_at: self.expires_at.clone(),
            revoked_at: self.revoked_at.clone(),
            last_used_at: self.last_used_at.clone(),
        }
    }
}

/// Thread-safe in-memory store for API keys and tenant resource quotas.
#[derive(Debug)]
pub struct ApiKeyStore {
    keys_by_id: RwLock<HashMap<String, ApiKeyRecord>>,
    hash_to_id: RwLock<HashMap<String, String>>,
    tenants: RwLock<HashMap<String, TenantQuota>>,
    counter: AtomicU64,
}

impl Default for ApiKeyStore {
    fn default() -> Self {
        Self::new()
    }
}

impl ApiKeyStore {
    /// Default development/bootstrap master admin token.
    pub const DEFAULT_MASTER_KEY: &'static str = "ff_live_master_admin_stage10_key";

    /// Creates a new ApiKeyStore with seeded master admin key and default tenant quotas.
    #[must_use]
    pub fn new() -> Self {
        let mut keys_by_id = HashMap::new();
        let mut hash_to_id = HashMap::new();
        let mut tenants = HashMap::new();

        let master_key = match std::env::var("FILEFUSION_MASTER_KEY") {
            Ok(k) if !k.trim().is_empty() => k,
            _ => Self::DEFAULT_MASTER_KEY.to_string(),
        };
        let master_hash = Self::hash_token(&master_key);
        let key_id = "key_master_admin".to_string();
        let created_at = current_iso_timestamp();

        let master_record = ApiKeyRecord {
            key_id: key_id.clone(),
            name: "Master Admin Key".to_string(),
            tenant_id: "tenant_admin".to_string(),
            prefix: "ff_live_master_admin...".to_string(),
            key_hash: master_hash.clone(),
            scopes: vec![ApiKeyScope::All],
            created_at,
            expires_at: None,
            expires_at_secs: None,
            revoked_at: None,
            last_used_at: None,
        };

        keys_by_id.insert(key_id.clone(), master_record);
        hash_to_id.insert(master_hash, key_id);

        let admin_quota = TenantQuota {
            tenant_id: "tenant_admin".to_string(),
            max_active_jobs: 1000,
            max_storage_bytes: 100 * 1024 * 1024 * 1024,
            rate_limit_rpm: 10000,
            allowed_actions: vec!["*".to_string()],
        };
        tenants.insert("tenant_admin".to_string(), admin_quota);
        tenants.insert("tenant_default".to_string(), TenantQuota::default());

        Self {
            keys_by_id: RwLock::new(keys_by_id),
            hash_to_id: RwLock::new(hash_to_id),
            tenants: RwLock::new(tenants),
            counter: AtomicU64::new(1),
        }
    }

    /// Computes the BLAKE3 hash of an API token.
    #[must_use]
    pub fn hash_token(raw_token: &str) -> String {
        blake3::hash(raw_token.trim().as_bytes())
            .to_hex()
            .to_string()
    }

    /// Generates a new API key with the specified metadata and scopes.
    ///
    /// Returns `(raw_secret_key, CreateApiKeyResponse)`.
    pub async fn create_key(
        &self,
        name: String,
        tenant_id: String,
        scopes: Vec<ApiKeyScope>,
        expires_in_days: Option<u32>,
    ) -> (String, CreateApiKeyResponse) {
        let now_secs = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs();
        let counter_val = self.counter.fetch_add(1, Ordering::Relaxed);
        let key_id = format!("key_{}_{}", now_secs, counter_val);
        let created_at = current_iso_timestamp();

        let expires_at_secs = expires_in_days.map(|days| now_secs + (u64::from(days) * 86400));
        let expires_at = expires_at_secs.map(format_unix_to_iso);

        // Derive high-entropy raw secret token
        let entropy_input = format!(
            "{}:{}:{}:{}:{}",
            key_id, name, tenant_id, now_secs, counter_val
        );
        let secret_hash = blake3::hash(entropy_input.as_bytes()).to_hex().to_string();
        let raw_key = format!("ff_live_{secret_hash}");
        let prefix = format!("ff_live_{}...", &secret_hash[..8]);
        let key_hash = Self::hash_token(&raw_key);

        let record = ApiKeyRecord {
            key_id: key_id.clone(),
            name: name.clone(),
            tenant_id: tenant_id.clone(),
            prefix: prefix.clone(),
            key_hash: key_hash.clone(),
            scopes: scopes.clone(),
            created_at: created_at.clone(),
            expires_at: expires_at.clone(),
            expires_at_secs,
            revoked_at: None,
            last_used_at: None,
        };

        {
            let mut keys = self.keys_by_id.write().await;
            let mut hashes = self.hash_to_id.write().await;
            keys.insert(key_id.clone(), record);
            hashes.insert(key_hash, key_id.clone());
        }

        // Ensure tenant quota entry exists
        self.ensure_tenant_quota(&tenant_id).await;

        let response = CreateApiKeyResponse {
            key_id,
            name,
            tenant_id,
            raw_key: raw_key.clone(),
            prefix,
            scopes,
            created_at,
            expires_at,
        };

        (raw_key, response)
    }

    /// Validates an incoming bearer token, returning the authenticated tenant identity if valid.
    pub async fn validate_token(&self, raw_token: &str) -> Option<AuthenticatedTenant> {
        let hash = Self::hash_token(raw_token);
        let key_id = {
            let hashes = self.hash_to_id.read().await;
            hashes.get(&hash).cloned()?
        };

        let mut keys = self.keys_by_id.write().await;
        let record = keys.get_mut(&key_id)?;

        if !record.is_active() {
            return None;
        }

        record.last_used_at = Some(current_iso_timestamp());

        let tenant_id = record.tenant_id.clone();
        let key_name = record.name.clone();
        let scopes = record.scopes.clone();

        drop(keys);

        let quota = self.get_tenant_quota(&tenant_id).await;

        Some(AuthenticatedTenant {
            tenant_id,
            key_id,
            key_name,
            scopes,
            quota,
        })
    }

    /// Ensures a default tenant quota exists for the given tenant ID.
    pub async fn ensure_tenant_quota(&self, tenant_id: &str) -> TenantQuota {
        let mut tenants = self.tenants.write().await;
        tenants
            .entry(tenant_id.to_string())
            .or_insert_with(|| TenantQuota {
                tenant_id: tenant_id.to_string(),
                ..TenantQuota::default()
            })
            .clone()
    }

    /// Fetches the current quota limits for a tenant.
    pub async fn get_tenant_quota(&self, tenant_id: &str) -> TenantQuota {
        let tenants = self.tenants.read().await;
        tenants
            .get(tenant_id)
            .cloned()
            .unwrap_or_else(|| TenantQuota {
                tenant_id: tenant_id.to_string(),
                ..TenantQuota::default()
            })
    }

    /// Updates resource quota limits for a tenant.
    pub async fn update_tenant_quota(
        &self,
        tenant_id: &str,
        update: UpdateTenantQuotaRequest,
    ) -> TenantQuota {
        let mut tenants = self.tenants.write().await;
        let quota = tenants
            .entry(tenant_id.to_string())
            .or_insert_with(|| TenantQuota {
                tenant_id: tenant_id.to_string(),
                ..TenantQuota::default()
            });

        if let Some(jobs) = update.max_active_jobs {
            quota.max_active_jobs = jobs;
        }
        if let Some(storage) = update.max_storage_bytes {
            quota.max_storage_bytes = storage;
        }
        if let Some(rpm) = update.rate_limit_rpm {
            quota.rate_limit_rpm = rpm;
        }
        if let Some(actions) = update.allowed_actions {
            quota.allowed_actions = actions;
        }

        quota.clone()
    }

    /// Lists all API keys associated with a tenant.
    pub async fn list_keys_for_tenant(&self, tenant_id: &str) -> Vec<ApiKeySummary> {
        let keys = self.keys_by_id.read().await;
        let mut list: Vec<ApiKeySummary> = keys
            .values()
            .filter(|k| k.tenant_id == tenant_id)
            .map(ApiKeyRecord::to_summary)
            .collect();

        list.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        list
    }

    /// Gets details for a single key by ID.
    pub async fn get_key(&self, key_id: &str) -> Option<ApiKeySummary> {
        let keys = self.keys_by_id.read().await;
        keys.get(key_id).map(ApiKeyRecord::to_summary)
    }

    /// Revokes an API key, preventing any subsequent authentication.
    pub async fn revoke_key(&self, key_id: &str, tenant_id: &str) -> bool {
        let mut keys = self.keys_by_id.write().await;
        if let Some(record) = keys.get_mut(key_id) {
            if record.tenant_id == tenant_id && record.revoked_at.is_none() {
                record.revoked_at = Some(current_iso_timestamp());
                return true;
            }
        }
        false
    }
}
