//! Model definitions for FileFusion REST API requests and responses.

pub mod auth;
pub mod envelope;
pub mod health;
pub mod job;
pub mod metrics;

pub use auth::{
    ApiKeyScope, ApiKeySummary, CreateApiKeyRequest, CreateApiKeyResponse, RevokeApiKeyResponse,
    TenantQuota, TenantUsageResponse, UpdateTenantQuotaRequest,
};
pub use envelope::{API_SCHEMA_VERSION, ApiEnvelope, ApiErrorDetail, ApiErrorEnvelope};
pub use health::{ApiCapabilityItem, DoctorResponse, HealthResponse};
pub use job::{
    JobCancelResponse, JobDetailResponse, JobStatus, JobSummary, SubmitJobRequest,
    SubmitJobResponse,
};
pub use metrics::MetricsResponse;
