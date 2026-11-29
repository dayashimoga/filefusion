//! Thread-safe token-bucket rate limiter for burst-tolerant API and transfer limiting
//! (`PLAT-API`, `FR-CLD-001`, `ADR-010`).

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Instant;

use axum::extract::Request;
use axum::http::{HeaderValue, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::models::ApiErrorEnvelope;
use crate::state::AppState;

/// State of an individual client's token bucket.
#[derive(Debug, Clone)]
struct BucketState {
    tokens: f64,
    last_refill: Instant,
}

/// Token bucket verdict containing limit metrics.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TokenBucketVerdict {
    /// Whether the tokens could be acquired.
    pub allowed: bool,
    /// Maximum capacity of the bucket.
    pub capacity: u32,
    /// Remaining whole tokens in the bucket.
    pub remaining: u32,
    /// Seconds until the bucket fully replenishes to capacity.
    pub reset_secs: u64,
    /// If rejected, seconds the client must wait before retrying.
    pub retry_after_secs: u64,
}

/// Thread-safe token-bucket rate limiter with burst tolerance.
#[derive(Debug)]
pub struct TokenBucketRateLimiter {
    capacity: f64,
    refill_rate_per_sec: f64,
    buckets: Mutex<HashMap<String, BucketState>>,
}

impl TokenBucketRateLimiter {
    /// Creates a new TokenBucketRateLimiter with the specified capacity (burst allowance)
    /// and refill rate per second.
    #[must_use]
    pub fn new(capacity: u32, refill_rate_per_sec: f64) -> Self {
        Self {
            capacity: f64::from(capacity),
            refill_rate_per_sec: refill_rate_per_sec.max(0.001),
            buckets: Mutex::new(HashMap::new()),
        }
    }

    /// Convenience constructor creating a limiter from requests per minute ceiling.
    #[must_use]
    pub fn from_rpm(rpm: u32) -> Self {
        let capacity = rpm.max(1);
        let refill_rate = f64::from(rpm) / 60.0;
        Self::new(capacity, refill_rate)
    }

    /// Attempts to consume the given token cost for `key`.
    pub fn acquire(&self, key: &str, cost: f64) -> TokenBucketVerdict {
        let now = Instant::now();
        let mut buckets = match self.buckets.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };

        let bucket = buckets
            .entry(key.to_string())
            .or_insert_with(|| BucketState {
                tokens: self.capacity,
                last_refill: now,
            });

        // Replenish tokens based on elapsed duration
        let elapsed_secs = now.duration_since(bucket.last_refill).as_secs_f64();
        bucket.tokens =
            (bucket.tokens + (elapsed_secs * self.refill_rate_per_sec)).min(self.capacity);
        bucket.last_refill = now;

        let capacity_u32 = self.capacity.round() as u32;

        if bucket.tokens >= cost {
            bucket.tokens -= cost;
            let remaining = (bucket.tokens.floor() as u32).min(capacity_u32);
            let missing = self.capacity - bucket.tokens;
            let reset_secs = (missing / self.refill_rate_per_sec).ceil() as u64;
            TokenBucketVerdict {
                allowed: true,
                capacity: capacity_u32,
                remaining,
                reset_secs: reset_secs.max(1),
                retry_after_secs: 0,
            }
        } else {
            let deficit = cost - bucket.tokens;
            let retry_after = (deficit / self.refill_rate_per_sec).ceil() as u64;
            let remaining = (bucket.tokens.floor() as u32).min(capacity_u32);
            TokenBucketVerdict {
                allowed: false,
                capacity: capacity_u32,
                remaining,
                reset_secs: retry_after.max(1),
                retry_after_secs: retry_after.max(1),
            }
        }
    }
}

/// Token bucket rate-limiting middleware for Axum routes.
pub async fn token_bucket_middleware(
    state: axum::extract::State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    let client_key = req
        .headers()
        .get("x-forwarded-for")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map_or_else(|| "127.0.0.1".to_string(), |ip| ip.trim().to_string());

    let verdict = state.token_bucket.acquire(&client_key, 1.0);

    if !verdict.allowed {
        state.metrics.record_rate_limited();

        let req_id = req
            .headers()
            .get("x-request-id")
            .and_then(|h| h.to_str().ok())
            .unwrap_or("req_unknown");

        let err_body = ApiErrorEnvelope::new(
            req_id,
            "FF-ERR-RES-LIMIT-EXCEEDED",
            format!(
                "Token-bucket rate limit exceeded. Retry in {} seconds.",
                verdict.retry_after_secs
            ),
            "ResourceExhaustion",
            Some(format!(
                "Wait {} seconds or increase your request capacity tier.",
                verdict.retry_after_secs
            )),
        );

        let mut res = (StatusCode::TOO_MANY_REQUESTS, axum::Json(err_body)).into_response();
        let headers = res.headers_mut();

        if let Ok(val) = HeaderValue::from_str(&verdict.capacity.to_string()) {
            headers.insert("X-RateLimit-Limit", val);
        }
        if let Ok(val) = HeaderValue::from_str(&verdict.remaining.to_string()) {
            headers.insert("X-RateLimit-Remaining", val);
        }
        if let Ok(val) = HeaderValue::from_str(&verdict.reset_secs.to_string()) {
            headers.insert("X-RateLimit-Reset", val);
        }
        if let Ok(val) = HeaderValue::from_str(&verdict.retry_after_secs.to_string()) {
            headers.insert("Retry-After", val);
        }

        return res;
    }

    let mut response = next.run(req).await;
    let headers = response.headers_mut();

    if let Ok(val) = HeaderValue::from_str(&verdict.capacity.to_string()) {
        headers.insert("X-RateLimit-Limit", val);
    }
    if let Ok(val) = HeaderValue::from_str(&verdict.remaining.to_string()) {
        headers.insert("X-RateLimit-Remaining", val);
    }
    if let Ok(val) = HeaderValue::from_str(&verdict.reset_secs.to_string()) {
        headers.insert("X-RateLimit-Reset", val);
    }

    response
}
