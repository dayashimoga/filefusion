//! Middleware implementations for FileFusion REST API (`PLAT-API`).

pub mod auth;
pub mod rate_limit;
pub mod request_id;
pub mod security_headers;
pub mod token_bucket;

pub use auth::{auth_middleware, default_tenant_identity, extract_token};
pub use rate_limit::{RateLimiter, rate_limit_middleware};
pub use request_id::{RequestId, request_id_middleware};
pub use security_headers::security_headers_middleware;
pub use token_bucket::{TokenBucketRateLimiter, TokenBucketVerdict, token_bucket_middleware};
