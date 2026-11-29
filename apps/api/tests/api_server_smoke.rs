//! End-to-end integration test suite for FileFusion REST API server (`apps/api`, `PLAT-API`, `FR-CLD-001`, `ADR-010`).

#![forbid(unsafe_code)]

use std::error::Error;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use filefusion_api::{ApiConfig, ApiServer};
use http_body_util::BodyExt;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tower::ServiceExt;

#[tokio::test]
async fn health_and_doctor_endpoints_return_standard_envelope() -> Result<(), Box<dyn Error>> {
    let config = ApiConfig {
        host: "127.0.0.1".to_string(),
        port: 0,
        rate_limit_rpm: 100,
        workers: 2,
        max_memory_mb: 1024,
    };

    let server = ApiServer::new(config);
    let app = server.into_router();

    // 1. GET /health
    let req = Request::builder()
        .uri("/health")
        .method("GET")
        .body(Body::empty())?;

    let resp = app.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::OK);

    // Verify security headers & request ID
    let headers = resp.headers();
    assert_eq!(
        headers
            .get("x-content-type-options")
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    assert_eq!(
        headers.get("x-frame-options").and_then(|v| v.to_str().ok()),
        Some("DENY")
    );
    assert!(headers.contains_key("x-request-id"));
    assert!(headers.contains_key("x-ratelimit-remaining"));

    let body_bytes = resp.into_body().collect().await?.to_bytes();
    let body_json: serde_json::Value = serde_json::from_slice(&body_bytes)?;
    assert_eq!(body_json["ok"], true);
    assert_eq!(body_json["schema_version"], 1);
    assert_eq!(body_json["data"]["status"], "UP");
    assert_eq!(body_json["error"], serde_json::Value::Null);

    // 2. GET /api/v1/doctor
    let doc_req = Request::builder()
        .uri("/api/v1/doctor")
        .method("GET")
        .body(Body::empty())?;

    let doc_resp = app.clone().oneshot(doc_req).await?;
    assert_eq!(doc_resp.status(), StatusCode::OK);
    let doc_bytes = doc_resp.into_body().collect().await?.to_bytes();
    let doc_json: serde_json::Value = serde_json::from_slice(&doc_bytes)?;
    assert_eq!(doc_json["ok"], true);
    assert!(doc_json["data"]["logical_cpus"].as_u64().unwrap_or(0) >= 1);
    assert!(
        doc_json["data"]["capabilities"]
            .as_array()
            .is_some_and(|a| !a.is_empty())
    );

    Ok(())
}

#[tokio::test]
async fn metrics_endpoint_tracks_telemetry_counters() -> Result<(), Box<dyn Error>> {
    let config = ApiConfig::default();
    let server = ApiServer::new(config);
    let app = server.into_router();

    let req = Request::builder()
        .uri("/api/v1/metrics")
        .method("GET")
        .body(Body::empty())?;

    let resp = app.oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::OK);

    let body_bytes = resp.into_body().collect().await?.to_bytes();
    let body_json: serde_json::Value = serde_json::from_slice(&body_bytes)?;
    assert_eq!(body_json["ok"], true);
    assert!(body_json["data"]["logical_cpus"].as_u64().unwrap_or(0) >= 1);
    assert_eq!(body_json["data"]["max_memory_mb"], 2048);

    Ok(())
}

#[tokio::test]
async fn openapi_specification_generates_valid_schema() -> Result<(), Box<dyn Error>> {
    let config = ApiConfig::default();
    let server = ApiServer::new(config);
    let app = server.into_router();

    let req = Request::builder()
        .uri("/api/v1/openapi.json")
        .method("GET")
        .body(Body::empty())?;

    let resp = app.oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(
        resp.headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok()),
        Some("application/json")
    );

    let body_bytes = resp.into_body().collect().await?.to_bytes();
    let schema_json: serde_json::Value = serde_json::from_slice(&body_bytes)?;
    assert_eq!(schema_json["info"]["title"], "FileFusion REST API");
    assert!(schema_json["paths"]["/api/v1/health"].is_object());
    assert!(schema_json["paths"]["/api/v1/doctor"].is_object());
    assert!(schema_json["paths"]["/api/v1/metrics"].is_object());

    Ok(())
}

#[tokio::test]
async fn rate_limiting_middleware_rejects_exceeded_budget_with_429() -> Result<(), Box<dyn Error>> {
    // Configure tight rate limit of 3 requests per minute
    let config = ApiConfig {
        host: "127.0.0.1".to_string(),
        port: 0,
        rate_limit_rpm: 3,
        workers: 1,
        max_memory_mb: 512,
    };

    let server = ApiServer::new(config);
    let app = server.into_router();

    // Requests 1, 2, 3 should succeed
    for remaining_expected in [2, 1, 0] {
        let req = Request::builder()
            .uri("/health")
            .method("GET")
            .body(Body::empty())?;

        let resp = app.clone().oneshot(req).await?;
        assert_eq!(resp.status(), StatusCode::OK);
        assert_eq!(
            resp.headers()
                .get("x-ratelimit-remaining")
                .and_then(|v| v.to_str().ok()),
            Some(remaining_expected.to_string().as_str())
        );
    }

    // Request 4 must be rejected with HTTP 429
    let req4 = Request::builder()
        .uri("/health")
        .method("GET")
        .body(Body::empty())?;

    let resp4 = app.clone().oneshot(req4).await?;
    assert_eq!(resp4.status(), StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(
        resp4
            .headers()
            .get("x-ratelimit-remaining")
            .and_then(|v| v.to_str().ok()),
        Some("0")
    );
    assert!(resp4.headers().contains_key("retry-after"));

    let body_bytes = resp4.into_body().collect().await?.to_bytes();
    let err_json: serde_json::Value = serde_json::from_slice(&body_bytes)?;
    assert_eq!(err_json["ok"], false);
    assert_eq!(err_json["error"]["code"], "FF-ERR-RES-LIMIT-EXCEEDED");
    assert_eq!(err_json["error"]["category"], "ResourceLimit");

    Ok(())
}

#[tokio::test]
async fn request_id_header_is_propagated_and_reflected() -> Result<(), Box<dyn Error>> {
    let config = ApiConfig::default();
    let server = ApiServer::new(config);
    let app = server.into_router();

    let custom_trace_id = "test-custom-trace-id-998877";
    let req = Request::builder()
        .uri("/health")
        .method("GET")
        .header("x-request-id", custom_trace_id)
        .body(Body::empty())?;

    let resp = app.oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(
        resp.headers()
            .get("x-request-id")
            .and_then(|v| v.to_str().ok()),
        Some(custom_trace_id)
    );

    let body_bytes = resp.into_body().collect().await?.to_bytes();
    let body_json: serde_json::Value = serde_json::from_slice(&body_bytes)?;
    assert_eq!(body_json["request_id"], custom_trace_id);

    Ok(())
}

#[tokio::test]
async fn live_tcp_listener_ephemeral_socket_end_to_end() -> Result<(), Box<dyn Error>> {
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let local_addr = listener.local_addr()?;

    let config = ApiConfig {
        host: local_addr.ip().to_string(),
        port: local_addr.port(),
        rate_limit_rpm: 100,
        workers: 1,
        max_memory_mb: 512,
    };

    let server = ApiServer::new(config);

    // Spawn server in background task
    let server_handle = tokio::spawn(async move {
        let _ = server.run_with_listener(listener).await;
    });

    // Small delay to ensure listener is accepting
    tokio::time::sleep(Duration::from_millis(50)).await;

    // Connect via real TCP stream
    let mut stream = TcpStream::connect(local_addr).await?;
    let raw_http = "GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n";
    stream.write_all(raw_http.as_bytes()).await?;

    let mut response_buf = Vec::new();
    stream.read_to_end(&mut response_buf).await?;

    let response_str = String::from_utf8_lossy(&response_buf);
    assert!(response_str.contains("HTTP/1.1 200 OK"));
    assert!(response_str.contains("\"ok\":true"));
    assert!(response_str.contains("\"status\":\"UP\""));

    server_handle.abort();
    Ok(())
}
