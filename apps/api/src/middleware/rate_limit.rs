//! In-memory sliding-window token-bucket rate limiter middleware (`PLAT-API`, `FR-CLD-001`, `ADR-010`).

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use axum::extract::Request;
use axum::http::{HeaderValue, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use crate::models::ApiErrorEnvelope;
use crate::state::AppState;

/// Client rate limit window record.
#[derive(Debug, Clone)]
struct ClientWindow {
    window_start: Instant,
    count: u32,
}

/// Thread-safe sliding window rate limiter.
#[derive(Debug)]
pub struct RateLimiter {
    requests_per_minute: u32,
    windows: Mutex<HashMap<String, ClientWindow>>,
}

impl RateLimiter {
    /// Creates a new RateLimiter with the specified requests per minute ceiling.
    pub fn new(requests_per_minute: u32) -> Self {
        Self {
            requests_per_minute,
            windows: Mutex::new(HashMap::new()),
        }
    }

    /// Evaluates rate limit for a client key, returning (allowed, remaining, reset_secs).
    pub fn check(&self, key: &str) -> (bool, u32, u64) {
        let now = Instant::now();
        let window_duration = Duration::from_secs(60);

        let mut windows = match self.windows.lock() {
            Ok(g) => g,
            Err(poisoned) => poisoned.into_inner(),
        };

        let entry = windows
            .entry(key.to_string())
            .or_insert_with(|| ClientWindow {
                window_start: now,
                count: 0,
            });

        let elapsed = now.duration_since(entry.window_start);
        if elapsed >= window_duration {
            entry.window_start = now;
            entry.count = 1;
            let remaining = self.requests_per_minute.saturating_sub(1);
            (true, remaining, 60)
        } else {
            entry.count += 1;
            let reset_secs = window_duration.saturating_sub(elapsed).as_secs().max(1);
            if entry.count <= self.requests_per_minute {
                let remaining = self.requests_per_minute.saturating_sub(entry.count);
                (true, remaining, reset_secs)
            } else {
                (false, 0, reset_secs)
            }
        }
    }
}

/// Rate limiting middleware function for Axum routes.
pub async fn rate_limit_middleware(
    state: axum::extract::State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    // Determine client identifier: use peer header or fallback to "global"
    let client_key = req
        .headers()
        .get("x-forwarded-for")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.split(',').next())
        .map_or_else(|| "127.0.0.1".to_string(), |ip| ip.trim().to_string());

    let (allowed, remaining, reset_secs) = state.rate_limiter.check(&client_key);
    let limit_str = state.config.rate_limit_rpm.to_string();

    if !allowed {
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
                "Rate limit of {} requests per minute exceeded. Retry in {} seconds.",
                state.config.rate_limit_rpm, reset_secs
            ),
            "ResourceLimit",
            Some("Reduce request frequency or increase rate limit ceiling.".to_string()),
        );

        let json_str = serde_json::to_string(&err_body).unwrap_or_else(|_| "{}".to_string());

        let mut resp = (StatusCode::TOO_MANY_REQUESTS, json_str).into_response();
        let headers = resp.headers_mut();
        if let Ok(v) = HeaderValue::from_str(&limit_str) {
            headers.insert("x-ratelimit-limit", v);
        }
        if let Ok(v) = HeaderValue::from_str("0") {
            headers.insert("x-ratelimit-remaining", v);
        }
        if let Ok(v) = HeaderValue::from_str(&reset_secs.to_string()) {
            headers.insert("x-ratelimit-reset", v);
            headers.insert(
                "retry-after",
                HeaderValue::from_str(&reset_secs.to_string())
                    .unwrap_or(HeaderValue::from_static("60")),
            );
        }
        headers.insert(
            axum::http::header::CONTENT_TYPE,
            HeaderValue::from_static("application/json"),
        );
        return resp;
    }

    state.metrics.record_request_start();
    let mut resp = next.run(req).await;
    state.metrics.record_request_end();

    let headers = resp.headers_mut();
    if let Ok(v) = HeaderValue::from_str(&limit_str) {
        headers.insert("x-ratelimit-limit", v);
    }
    if let Ok(v) = HeaderValue::from_str(&remaining.to_string()) {
        headers.insert("x-ratelimit-remaining", v);
    }
    if let Ok(v) = HeaderValue::from_str(&reset_secs.to_string()) {
        headers.insert("x-ratelimit-reset", v);
    }

    resp
}
