//! Shared thread-safe application state for Axum request handlers (`PLAT-API`).

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use job_manager::JobManager;

use crate::auth::ApiKeyStore;
use crate::config::ApiConfig;
use crate::jobs::JobRegistry;
use crate::middleware::{RateLimiter, TokenBucketRateLimiter};
use crate::models::MetricsResponse;

/// Atomic telemetry counters tracked by the API server.
#[derive(Debug, Default)]
pub struct ServerMetrics {
    total_requests: AtomicU64,
    active_requests: AtomicU64,
    rate_limited_requests: AtomicU64,
}

impl ServerMetrics {
    /// Increments total and active request counters.
    pub fn record_request_start(&self) {
        self.total_requests.fetch_add(1, Ordering::Relaxed);
        self.active_requests.fetch_add(1, Ordering::Relaxed);
    }

    /// Decrements active request counter when request completes.
    pub fn record_request_end(&self) {
        self.active_requests.fetch_sub(1, Ordering::Relaxed);
    }

    /// Increments the rate limit rejection counter.
    pub fn record_rate_limited(&self) {
        self.rate_limited_requests.fetch_add(1, Ordering::Relaxed);
    }

    /// Snapshots current metrics into a serializable report.
    pub fn snapshot(&self, uptime_seconds: u64, max_memory_mb: u64) -> MetricsResponse {
        MetricsResponse {
            uptime_seconds,
            total_requests: self.total_requests.load(Ordering::Relaxed),
            active_requests: self.active_requests.load(Ordering::Relaxed),
            rate_limited_requests: self.rate_limited_requests.load(Ordering::Relaxed),
            logical_cpus: std::thread::available_parallelism()
                .map_or(1, std::num::NonZeroUsize::get),
            max_memory_mb,
        }
    }
}

/// Cloned state accessible across all Axum request handlers.
#[derive(Debug, Clone)]
pub struct AppState {
    /// Active runtime configuration.
    pub config: Arc<ApiConfig>,
    /// Tier 5 JobManager orchestrator.
    pub job_manager: Arc<JobManager>,
    /// Thread-safe sliding window rate limiter.
    pub rate_limiter: Arc<RateLimiter>,
    /// Thread-safe token bucket rate limiter.
    pub token_bucket: Arc<TokenBucketRateLimiter>,
    /// Thread-safe asynchronous job registry.
    pub job_registry: Arc<JobRegistry>,
    /// Thread-safe API key and tenant store.
    pub api_key_store: Arc<ApiKeyStore>,
    /// In-memory telemetry metrics.
    pub metrics: Arc<ServerMetrics>,
    /// Service startup timestamp for uptime calculations.
    pub start_time: Instant,
}

impl AppState {
    /// Creates a new AppState from configuration and JobManager.
    pub fn new(config: ApiConfig, job_manager: JobManager) -> Self {
        let rate_limit_rpm = config.rate_limit_rpm;
        let staging_dir = std::env::temp_dir().join("filefusion_api_staging");
        Self {
            config: Arc::new(config),
            job_manager: Arc::new(job_manager),
            rate_limiter: Arc::new(RateLimiter::new(rate_limit_rpm)),
            token_bucket: Arc::new(TokenBucketRateLimiter::from_rpm(rate_limit_rpm)),
            job_registry: Arc::new(JobRegistry::new(staging_dir)),
            api_key_store: Arc::new(ApiKeyStore::new()),
            metrics: Arc::new(ServerMetrics::default()),
            start_time: Instant::now(),
        }
    }

    /// Returns elapsed uptime in seconds.
    pub fn uptime_seconds(&self) -> u64 {
        self.start_time.elapsed().as_secs()
    }
}
