//! Request ID generation and propagation middleware (`PLAT-API`, `FR-CLD-001`).

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;

use axum::extract::Request;
use axum::http::HeaderValue;
use axum::middleware::Next;
use axum::response::Response;

static REQUEST_COUNTER: AtomicU64 = AtomicU64::new(1);

/// Type stored in request extensions containing the resolved request ID.
#[derive(Debug, Clone)]
pub struct RequestId(pub String);

/// Generates or propagates `X-Request-Id` across incoming requests and outgoing responses.
pub async fn request_id_middleware(mut req: Request, next: Next) -> Response {
    let req_id = req
        .headers()
        .get("x-request-id")
        .and_then(|h| h.to_str().ok())
        .map_or_else(
            || {
                let count = REQUEST_COUNTER.fetch_add(1, Ordering::Relaxed);
                let now = SystemTime::now()
                    .duration_since(SystemTime::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos();
                let seed = format!("{now}_{count}");
                let hash = blake3::hash(seed.as_bytes()).to_hex();
                format!("req_{}", &hash[..16])
            },
            |s| s.to_string(),
        );

    req.extensions_mut().insert(RequestId(req_id.clone()));

    let mut resp = next.run(req).await;

    if let Ok(val) = HeaderValue::from_str(&req_id) {
        resp.headers_mut().insert("x-request-id", val);
    }

    resp
}
