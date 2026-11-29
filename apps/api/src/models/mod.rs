//! Model definitions for FileFusion REST API requests and responses.

pub mod envelope;
pub mod health;
pub mod metrics;

pub use envelope::{API_SCHEMA_VERSION, ApiEnvelope, ApiErrorDetail, ApiErrorEnvelope};
pub use health::{ApiCapabilityItem, DoctorResponse, HealthResponse};
pub use metrics::MetricsResponse;
