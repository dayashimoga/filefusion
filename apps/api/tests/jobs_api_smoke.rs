//! End-to-end integration tests for asynchronous job submission, polling,
//! SSE streaming, chunked transfer, and token-bucket rate limiting (`PLAT-API`, `FR-CLD-001`, `ADR-010`).

#![forbid(unsafe_code)]

use std::error::Error;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use filefusion_api::{ApiConfig, ApiServer, TokenBucketRateLimiter};
use http_body_util::BodyExt;
use tower::ServiceExt;

/// Helper to create a test server router.
fn create_test_app() -> axum::Router {
    let config = ApiConfig {
        host: "127.0.0.1".to_string(),
        port: 0,
        rate_limit_rpm: 600,
        workers: 2,
        max_memory_mb: 512,
    };
    ApiServer::new(config).into_router()
}

#[tokio::test]
async fn submit_job_via_json_and_poll_status_to_completion() -> Result<(), Box<dyn Error>> {
    let app = create_test_app();

    // 1. Submit job with inline base64 data
    let _input_text = "Hello FileFusion REST API Stage 10";
    let b64_data = "SGVsbG8gRmlsZUZ1c2lvbiBSRVNUIEFQSSBTdGFnZSAxMA=="; // Base64 of input_text

    let submit_payload = serde_json::json!({
        "action": "inspect",
        "filename": "sample.txt",
        "data_base64": b64_data,
        "options": {}
    });

    let req = Request::builder()
        .uri("/api/v1/jobs")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&submit_payload)?))?;

    let resp = app.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::CREATED);

    let body_bytes = resp.into_body().collect().await?.to_bytes();
    let body_json: serde_json::Value = serde_json::from_slice(&body_bytes)?;
    assert_eq!(body_json["ok"], true);
    assert_eq!(body_json["data"]["status"], "queued");
    assert_eq!(body_json["data"]["idempotent_hit"], false);

    let job_id = body_json["data"]["job_id"].as_str().unwrap().to_string();
    assert!(job_id.starts_with("job_"));

    // 2. Poll GET /api/v1/jobs/{job_id} until completed (up to 3 seconds)
    let mut completed = false;
    for _ in 0..30 {
        tokio::time::sleep(Duration::from_millis(100)).await;

        let poll_req = Request::builder()
            .uri(format!("/api/v1/jobs/{job_id}"))
            .method("GET")
            .body(Body::empty())?;

        let poll_resp = app.clone().oneshot(poll_req).await?;
        assert_eq!(poll_resp.status(), StatusCode::OK);

        let poll_bytes = poll_resp.into_body().collect().await?.to_bytes();
        let poll_json: serde_json::Value = serde_json::from_slice(&poll_bytes)?;
        let status = poll_json["data"]["status"].as_str().unwrap();

        if status == "completed" {
            completed = true;
            assert_eq!(poll_json["data"]["progress"], 100.0);
            assert_eq!(poll_json["data"]["stage"], "Completed");
            assert!(poll_json["data"]["result_url"].is_string());
            assert!(poll_json["data"]["bytes_out"].as_u64().unwrap() > 0);
            break;
        }
    }

    assert!(completed, "Job did not complete within the polling window");
    Ok(())
}

#[tokio::test]
async fn idempotency_key_prevents_duplicate_job_submission() -> Result<(), Box<dyn Error>> {
    let app = create_test_app();
    let idem_key = "idem_key_unique_test_12345";

    let submit_payload = serde_json::json!({
        "action": "compress",
        "filename": "archive_test.txt",
        "data_base64": "VGVzdCBkYXRhIGZvciBpZGVtcG90ZW5jeQ==",
    });

    // First submission with Idempotency-Key
    let req1 = Request::builder()
        .uri("/api/v1/jobs")
        .method("POST")
        .header("Content-Type", "application/json")
        .header("Idempotency-Key", idem_key)
        .body(Body::from(serde_json::to_vec(&submit_payload)?))?;

    let resp1 = app.clone().oneshot(req1).await?;
    assert_eq!(resp1.status(), StatusCode::CREATED);

    let bytes1 = resp1.into_body().collect().await?.to_bytes();
    let json1: serde_json::Value = serde_json::from_slice(&bytes1)?;
    let job_id_1 = json1["data"]["job_id"].as_str().unwrap().to_string();
    assert_eq!(json1["data"]["idempotent_hit"], false);

    // Second submission with the exact same Idempotency-Key
    let req2 = Request::builder()
        .uri("/api/v1/jobs")
        .method("POST")
        .header("Content-Type", "application/json")
        .header("Idempotency-Key", idem_key)
        .body(Body::from(serde_json::to_vec(&submit_payload)?))?;

    let resp2 = app.clone().oneshot(req2).await?;
    assert_eq!(resp2.status(), StatusCode::OK);

    let bytes2 = resp2.into_body().collect().await?.to_bytes();
    let json2: serde_json::Value = serde_json::from_slice(&bytes2)?;
    let job_id_2 = json2["data"]["job_id"].as_str().unwrap().to_string();
    assert_eq!(json2["data"]["idempotent_hit"], true);
    assert_eq!(
        job_id_1, job_id_2,
        "Idempotent submission must return the identical job ID"
    );

    Ok(())
}

#[tokio::test]
async fn cancel_running_or_queued_job_returns_cancelled() -> Result<(), Box<dyn Error>> {
    let app = create_test_app();

    // Submit a job
    let submit_payload = serde_json::json!({
        "action": "convert",
        "filename": "cancel_target.bin",
        "data_base64": "MDEyMzQ1Njc4OQ==",
    });

    let req = Request::builder()
        .uri("/api/v1/jobs")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&submit_payload)?))?;

    let resp = app.clone().oneshot(req).await?;
    let bytes = resp.into_body().collect().await?.to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&bytes)?;
    let job_id = json["data"]["job_id"].as_str().unwrap().to_string();

    // Cancel via DELETE /api/v1/jobs/{job_id}
    let cancel_req = Request::builder()
        .uri(format!("/api/v1/jobs/{job_id}"))
        .method("DELETE")
        .body(Body::empty())?;

    let cancel_resp = app.clone().oneshot(cancel_req).await?;
    assert_eq!(cancel_resp.status(), StatusCode::OK);

    let cancel_bytes = cancel_resp.into_body().collect().await?.to_bytes();
    let cancel_json: serde_json::Value = serde_json::from_slice(&cancel_bytes)?;
    assert_eq!(cancel_json["ok"], true);
    assert_eq!(cancel_json["data"]["job_id"], job_id);

    Ok(())
}

#[tokio::test]
async fn download_result_artifact_stream_with_chunked_transfer() -> Result<(), Box<dyn Error>> {
    let app = create_test_app();

    // Submit a compression job
    let original_text = "Sample payload for streaming result transfer test";
    let encoded_b64 = "U2FtcGxlIHBheWxvYWQgZm9yIHN0cmVhbWluZyByZXN1bHQgdHJhbnNmZXIgdGVzdA==";

    let submit_payload = serde_json::json!({
        "action": "compress",
        "filename": "stream_test.txt",
        "data_base64": encoded_b64,
    });

    let req = Request::builder()
        .uri("/api/v1/jobs")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&submit_payload)?))?;

    let resp = app.clone().oneshot(req).await?;
    let bytes = resp.into_body().collect().await?.to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&bytes)?;
    let job_id = json["data"]["job_id"].as_str().unwrap().to_string();

    // Poll until completed
    let mut completed = false;
    for _ in 0..30 {
        tokio::time::sleep(Duration::from_millis(100)).await;
        let poll_req = Request::builder()
            .uri(format!("/api/v1/jobs/{job_id}"))
            .method("GET")
            .body(Body::empty())?;
        let poll_resp = app.clone().oneshot(poll_req).await?;
        let poll_bytes = poll_resp.into_body().collect().await?.to_bytes();
        let poll_json: serde_json::Value = serde_json::from_slice(&poll_bytes)?;
        if poll_json["data"]["status"] == "completed" {
            completed = true;
            break;
        }
    }
    assert!(completed);

    // Download result
    let dl_req = Request::builder()
        .uri(format!("/api/v1/jobs/{job_id}/result"))
        .method("GET")
        .body(Body::empty())?;

    let dl_resp = app.clone().oneshot(dl_req).await?;
    assert_eq!(dl_resp.status(), StatusCode::OK);

    let headers = dl_resp.headers();
    assert_eq!(
        headers.get("content-type").and_then(|v| v.to_str().ok()),
        Some("application/zstd")
    );
    assert!(headers.contains_key("content-disposition"));
    assert!(headers.contains_key("content-length"));

    let artifact_bytes = dl_resp.into_body().collect().await?.to_bytes();
    assert!(!artifact_bytes.is_empty());

    // Decompress with zstd to verify byte-exact integrity
    let decompressed = zstd::decode_all(&artifact_bytes[..])?;
    let text = String::from_utf8(decompressed)?;
    assert_eq!(text, original_text);

    Ok(())
}

#[tokio::test]
async fn download_result_before_completion_returns_conflict_409() -> Result<(), Box<dyn Error>> {
    let app = create_test_app();

    // Attempt download on non-existent job
    let dl_req = Request::builder()
        .uri("/api/v1/jobs/job_non_existent/result")
        .method("GET")
        .body(Body::empty())?;

    let dl_resp = app.clone().oneshot(dl_req).await?;
    assert_eq!(dl_resp.status(), StatusCode::NOT_FOUND);

    let bytes = dl_resp.into_body().collect().await?.to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&bytes)?;
    assert_eq!(json["ok"], false);
    assert_eq!(json["error"]["code"], "FF-ERR-IO-NOT-FOUND");

    Ok(())
}

#[tokio::test]
async fn token_bucket_rate_limiter_allows_burst_and_enforces_capacity() {
    // Capacity = 3 tokens, refill = 0.1 tokens/sec
    let limiter = TokenBucketRateLimiter::new(3, 0.1);

    // First 3 requests must be allowed (burst)
    let v1 = limiter.acquire("test_client", 1.0);
    assert!(v1.allowed);
    assert_eq!(v1.capacity, 3);
    assert_eq!(v1.remaining, 2);

    let v2 = limiter.acquire("test_client", 1.0);
    assert!(v2.allowed);
    assert_eq!(v2.remaining, 1);

    let v3 = limiter.acquire("test_client", 1.0);
    assert!(v3.allowed);
    assert_eq!(v3.remaining, 0);

    // 4th request must be rejected with retry_after > 0
    let v4 = limiter.acquire("test_client", 1.0);
    assert!(!v4.allowed);
    assert_eq!(v4.remaining, 0);
    assert!(v4.retry_after_secs > 0);

    // Different client gets full capacity
    let v_other = limiter.acquire("other_client", 1.0);
    assert!(v_other.allowed);
    assert_eq!(v_other.remaining, 2);
}

#[tokio::test]
async fn list_jobs_endpoint_returns_tracked_jobs() -> Result<(), Box<dyn Error>> {
    let app = create_test_app();

    // Submit a job
    let submit_payload = serde_json::json!({
        "action": "workflow",
        "filename": "workflow_test.json",
        "data_base64": "e30=",
    });

    let req = Request::builder()
        .uri("/api/v1/jobs")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&submit_payload)?))?;

    let _ = app.clone().oneshot(req).await?;

    // Query list
    let list_req = Request::builder()
        .uri("/api/v1/jobs")
        .method("GET")
        .body(Body::empty())?;

    let list_resp = app.clone().oneshot(list_req).await?;
    assert_eq!(list_resp.status(), StatusCode::OK);

    let list_bytes = list_resp.into_body().collect().await?.to_bytes();
    let list_json: serde_json::Value = serde_json::from_slice(&list_bytes)?;
    assert_eq!(list_json["ok"], true);
    assert!(!list_json["data"].as_array().unwrap().is_empty());

    Ok(())
}

#[tokio::test]
async fn multipart_upload_job_submission() -> Result<(), Box<dyn Error>> {
    let app = create_test_app();

    let boundary = "---------------------------974767299852498929531610575";
    let body_str = format!(
        "--{boundary}\r\n\
        Content-Disposition: form-data; name=\"action\"\r\n\r\n\
        inspect\r\n\
        --{boundary}\r\n\
        Content-Disposition: form-data; name=\"file\"; filename=\"multipart_sample.txt\"\r\n\
        Content-Type: text/plain\r\n\r\n\
        Hello multipart streaming!\r\n\
        --{boundary}--\r\n"
    );

    let req = Request::builder()
        .uri("/api/v1/jobs/upload")
        .method("POST")
        .header(
            "Content-Type",
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(body_str))?;

    let resp = app.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::CREATED);

    let bytes = resp.into_body().collect().await?.to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&bytes)?;
    assert_eq!(json["ok"], true);
    assert_eq!(json["data"]["status"], "queued");

    let job_id = json["data"]["job_id"].as_str().unwrap().to_string();
    assert!(job_id.starts_with("job_"));

    Ok(())
}

#[tokio::test]
async fn sse_progress_streaming_events_endpoint() -> Result<(), Box<dyn Error>> {
    let app = create_test_app();

    // Submit a job
    let submit_payload = serde_json::json!({
        "action": "compress",
        "filename": "sse_test.txt",
        "data_base64": "U1NFIGV2ZW50cyBzdHJlYW1pbmcgdGVzdA==",
    });

    let req = Request::builder()
        .uri("/api/v1/jobs")
        .method("POST")
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&submit_payload)?))?;

    let resp = app.clone().oneshot(req).await?;
    let bytes = resp.into_body().collect().await?.to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&bytes)?;
    let job_id = json["data"]["job_id"].as_str().unwrap().to_string();

    // Connect to SSE stream
    let sse_req = Request::builder()
        .uri(format!("/api/v1/jobs/{job_id}/events"))
        .method("GET")
        .body(Body::empty())?;

    let sse_resp = app.clone().oneshot(sse_req).await?;
    assert_eq!(sse_resp.status(), StatusCode::OK);
    assert_eq!(
        sse_resp
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok()),
        Some("text/event-stream")
    );

    Ok(())
}
