//! End-to-end integration tests for multi-tenant auth, API key lifecycle management,
//! and resource quotas (`PLAT-API`, `FR-CLD-001`, `ADR-010`).

#![forbid(unsafe_code)]

use std::error::Error;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use filefusion_api::{ApiConfig, ApiKeyStore, ApiServer};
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
async fn unauthenticated_request_to_auth_keys_fails_401() -> Result<(), Box<dyn Error>> {
    let app = create_test_app();

    let req = Request::builder()
        .uri("/api/v1/auth/keys")
        .method("GET")
        .body(Body::empty())?;

    let resp = app.oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    let body_bytes = resp.into_body().collect().await?.to_bytes();
    let body_json: serde_json::Value = serde_json::from_slice(&body_bytes)?;
    assert_eq!(body_json["ok"], false);
    assert_eq!(body_json["error"]["code"], "FF-ERR-AUTH-REQUIRED");

    Ok(())
}

#[tokio::test]
async fn invalid_api_key_fails_401() -> Result<(), Box<dyn Error>> {
    let app = create_test_app();

    let req = Request::builder()
        .uri("/api/v1/auth/keys")
        .method("GET")
        .header(
            "Authorization",
            "Bearer ff_live_invalid_nonexistent_key_token",
        )
        .body(Body::empty())?;

    let resp = app.oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    let body_bytes = resp.into_body().collect().await?.to_bytes();
    let body_json: serde_json::Value = serde_json::from_slice(&body_bytes)?;
    assert_eq!(body_json["ok"], false);
    assert_eq!(body_json["error"]["code"], "FF-ERR-AUTH-INVALID");

    Ok(())
}

#[tokio::test]
async fn enforce_auth_header_blocks_unauthenticated_job_endpoints_401() -> Result<(), Box<dyn Error>>
{
    let app = create_test_app();

    let req = Request::builder()
        .uri("/api/v1/jobs")
        .method("GET")
        .header("X-Enforce-Auth", "true")
        .body(Body::empty())?;

    let resp = app.oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    let body_bytes = resp.into_body().collect().await?.to_bytes();
    let body_json: serde_json::Value = serde_json::from_slice(&body_bytes)?;
    assert_eq!(body_json["ok"], false);
    assert_eq!(body_json["error"]["code"], "FF-ERR-AUTH-REQUIRED");

    Ok(())
}

#[tokio::test]
async fn master_admin_key_creates_tenant_keys_and_lists_them() -> Result<(), Box<dyn Error>> {
    let app = create_test_app();

    // 1. Create API key for tenant_alpha using master admin key
    let create_payload = serde_json::json!({
        "name": "Alpha Service Key",
        "tenant_id": "tenant_alpha",
        "scopes": ["read", "write"],
        "expires_in_days": 30
    });

    let req = Request::builder()
        .uri("/api/v1/auth/keys")
        .method("POST")
        .header(
            "Authorization",
            format!("Bearer {}", ApiKeyStore::DEFAULT_MASTER_KEY),
        )
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&create_payload)?))?;

    let resp = app.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::CREATED);

    let body_bytes = resp.into_body().collect().await?.to_bytes();
    let body_json: serde_json::Value = serde_json::from_slice(&body_bytes)?;
    assert_eq!(body_json["ok"], true);

    let raw_key = body_json["data"]["raw_key"].as_str().unwrap().to_string();
    let key_id = body_json["data"]["key_id"].as_str().unwrap().to_string();
    assert!(raw_key.starts_with("ff_live_"));
    assert!(key_id.starts_with("key_"));
    assert_eq!(body_json["data"]["tenant_id"], "tenant_alpha");

    // 2. Query key details by key_id
    let req = Request::builder()
        .uri(format!("/api/v1/auth/keys/{key_id}"))
        .method("GET")
        .header("Authorization", format!("Bearer {raw_key}"))
        .body(Body::empty())?;

    let resp = app.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::OK);

    let body_bytes = resp.into_body().collect().await?.to_bytes();
    let body_json: serde_json::Value = serde_json::from_slice(&body_bytes)?;
    assert_eq!(body_json["ok"], true);
    assert_eq!(body_json["data"]["key_id"], key_id);
    assert_eq!(body_json["data"]["is_active"], true);
    // Raw key must never be exposed on GET
    assert!(body_json["data"].get("raw_key").is_none());

    // 3. List keys for tenant_alpha
    let req = Request::builder()
        .uri("/api/v1/auth/keys")
        .method("GET")
        .header("Authorization", format!("Bearer {raw_key}"))
        .body(Body::empty())?;

    let resp = app.oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::OK);

    let body_bytes = resp.into_body().collect().await?.to_bytes();
    let body_json: serde_json::Value = serde_json::from_slice(&body_bytes)?;
    assert_eq!(body_json["ok"], true);
    let keys = body_json["data"].as_array().unwrap();
    assert_eq!(keys.len(), 1);
    assert_eq!(keys[0]["key_id"], key_id);

    Ok(())
}

#[tokio::test]
async fn strict_multi_tenant_job_isolation() -> Result<(), Box<dyn Error>> {
    let app = create_test_app();

    // 1. Generate key for Tenant A
    let create_payload_a = serde_json::json!({
        "name": "Tenant A Key",
        "tenant_id": "tenant_corp_a",
        "scopes": ["read", "write"]
    });
    let req = Request::builder()
        .uri("/api/v1/auth/keys")
        .method("POST")
        .header(
            "Authorization",
            format!("Bearer {}", ApiKeyStore::DEFAULT_MASTER_KEY),
        )
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&create_payload_a)?))?;
    let resp = app.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let body_json: serde_json::Value =
        serde_json::from_slice(&resp.into_body().collect().await?.to_bytes())?;
    let raw_key_a = body_json["data"]["raw_key"].as_str().unwrap().to_string();

    // 2. Generate key for Tenant B
    let create_payload_b = serde_json::json!({
        "name": "Tenant B Key",
        "tenant_id": "tenant_corp_b",
        "scopes": ["read", "write"]
    });
    let req = Request::builder()
        .uri("/api/v1/auth/keys")
        .method("POST")
        .header(
            "Authorization",
            format!("Bearer {}", ApiKeyStore::DEFAULT_MASTER_KEY),
        )
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&create_payload_b)?))?;
    let resp = app.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let body_json: serde_json::Value =
        serde_json::from_slice(&resp.into_body().collect().await?.to_bytes())?;
    let raw_key_b = body_json["data"]["raw_key"].as_str().unwrap().to_string();

    // 3. Tenant A submits Job A
    let submit_payload_a = serde_json::json!({
        "action": "inspect",
        "filename": "tenant_a_doc.txt",
        "data_base64": "VGVzdCBkYXRhIEE="
    });
    let req = Request::builder()
        .uri("/api/v1/jobs")
        .method("POST")
        .header("Authorization", format!("Bearer {raw_key_a}"))
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&submit_payload_a)?))?;
    let resp = app.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let body_json: serde_json::Value =
        serde_json::from_slice(&resp.into_body().collect().await?.to_bytes())?;
    let job_id_a = body_json["data"]["job_id"].as_str().unwrap().to_string();

    // 4. Tenant B submits Job B
    let submit_payload_b = serde_json::json!({
        "action": "inspect",
        "filename": "tenant_b_doc.txt",
        "data_base64": "VGVzdCBkYXRhIEI="
    });
    let req = Request::builder()
        .uri("/api/v1/jobs")
        .method("POST")
        .header("Authorization", format!("Bearer {raw_key_b}"))
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&submit_payload_b)?))?;
    let resp = app.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let body_json: serde_json::Value =
        serde_json::from_slice(&resp.into_body().collect().await?.to_bytes())?;
    let job_id_b = body_json["data"]["job_id"].as_str().unwrap().to_string();

    // 5. Tenant A lists jobs: must see Job A, must NOT see Job B
    let req = Request::builder()
        .uri("/api/v1/jobs")
        .method("GET")
        .header("Authorization", format!("Bearer {raw_key_a}"))
        .body(Body::empty())?;
    let resp = app.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::OK);
    let body_json: serde_json::Value =
        serde_json::from_slice(&resp.into_body().collect().await?.to_bytes())?;
    let jobs_a = body_json["data"].as_array().unwrap();
    assert_eq!(jobs_a.len(), 1);
    assert_eq!(jobs_a[0]["job_id"], job_id_a);

    // 6. Tenant B lists jobs: must see Job B, must NOT see Job A
    let req = Request::builder()
        .uri("/api/v1/jobs")
        .method("GET")
        .header("Authorization", format!("Bearer {raw_key_b}"))
        .body(Body::empty())?;
    let resp = app.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::OK);
    let body_json: serde_json::Value =
        serde_json::from_slice(&resp.into_body().collect().await?.to_bytes())?;
    let jobs_b = body_json["data"].as_array().unwrap();
    assert_eq!(jobs_b.len(), 1);
    assert_eq!(jobs_b[0]["job_id"], job_id_b);

    // 7. Tenant A attempts to fetch Tenant B's job: returns 404
    let req = Request::builder()
        .uri(format!("/api/v1/jobs/{job_id_b}"))
        .method("GET")
        .header("Authorization", format!("Bearer {raw_key_a}"))
        .body(Body::empty())?;
    let resp = app.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);

    // 8. Tenant B attempts to cancel Tenant A's job: returns 404
    let req = Request::builder()
        .uri(format!("/api/v1/jobs/{job_id_a}"))
        .method("DELETE")
        .header("Authorization", format!("Bearer {raw_key_b}"))
        .body(Body::empty())?;
    let resp = app.oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);

    Ok(())
}

#[tokio::test]
async fn api_key_revocation_immediately_disables_key() -> Result<(), Box<dyn Error>> {
    let app = create_test_app();

    // 1. Create a key
    let create_payload = serde_json::json!({
        "name": "Ephemeral Key",
        "tenant_id": "tenant_ephemeral",
        "scopes": ["read", "write"]
    });
    let req = Request::builder()
        .uri("/api/v1/auth/keys")
        .method("POST")
        .header(
            "Authorization",
            format!("Bearer {}", ApiKeyStore::DEFAULT_MASTER_KEY),
        )
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&create_payload)?))?;
    let resp = app.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let body_json: serde_json::Value =
        serde_json::from_slice(&resp.into_body().collect().await?.to_bytes())?;
    let raw_key = body_json["data"]["raw_key"].as_str().unwrap().to_string();
    let key_id = body_json["data"]["key_id"].as_str().unwrap().to_string();

    // 2. Test key works
    let req = Request::builder()
        .uri("/api/v1/auth/keys")
        .method("GET")
        .header("Authorization", format!("Bearer {raw_key}"))
        .body(Body::empty())?;
    let resp = app.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::OK);

    // 3. Revoke key
    let req = Request::builder()
        .uri(format!("/api/v1/auth/keys/{key_id}"))
        .method("DELETE")
        .header("Authorization", format!("Bearer {raw_key}"))
        .body(Body::empty())?;
    let resp = app.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::OK);
    let body_json: serde_json::Value =
        serde_json::from_slice(&resp.into_body().collect().await?.to_bytes())?;
    assert_eq!(body_json["ok"], true);
    assert_eq!(body_json["data"]["revoked"], true);

    // 4. Subsequent request with the revoked key must be rejected with 401
    let req = Request::builder()
        .uri("/api/v1/auth/keys")
        .method("GET")
        .header("Authorization", format!("Bearer {raw_key}"))
        .body(Body::empty())?;
    let resp = app.oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
    let body_json: serde_json::Value =
        serde_json::from_slice(&resp.into_body().collect().await?.to_bytes())?;
    assert_eq!(body_json["error"]["code"], "FF-ERR-AUTH-INVALID");

    Ok(())
}

#[tokio::test]
async fn tenant_quota_active_jobs_rejection_429() -> Result<(), Box<dyn Error>> {
    let app = create_test_app();

    // 1. Admin sets max_active_jobs: 0 for tenant_capped
    let quota_payload = serde_json::json!({
        "tenant_id": "tenant_capped",
        "max_active_jobs": 0
    });
    let req = Request::builder()
        .uri("/api/v1/auth/tenant/quota")
        .method("PUT")
        .header(
            "Authorization",
            format!("Bearer {}", ApiKeyStore::DEFAULT_MASTER_KEY),
        )
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&quota_payload)?))?;
    let resp = app.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::OK);

    // 2. Create key for tenant_capped
    let create_payload = serde_json::json!({
        "name": "Capped Tenant Key",
        "tenant_id": "tenant_capped",
        "scopes": ["read", "write"]
    });
    let req = Request::builder()
        .uri("/api/v1/auth/keys")
        .method("POST")
        .header(
            "Authorization",
            format!("Bearer {}", ApiKeyStore::DEFAULT_MASTER_KEY),
        )
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&create_payload)?))?;
    let resp = app.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let body_json: serde_json::Value =
        serde_json::from_slice(&resp.into_body().collect().await?.to_bytes())?;
    let raw_key = body_json["data"]["raw_key"].as_str().unwrap().to_string();

    // 3. Submitting job should fail with 429 Too Many Requests (max_active_jobs quota reached)
    let submit_payload = serde_json::json!({
        "action": "inspect",
        "filename": "test.txt",
        "data_base64": "SGVsbG8="
    });
    let req = Request::builder()
        .uri("/api/v1/jobs")
        .method("POST")
        .header("Authorization", format!("Bearer {raw_key}"))
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&submit_payload)?))?;
    let resp = app.oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::TOO_MANY_REQUESTS);
    let body_json: serde_json::Value =
        serde_json::from_slice(&resp.into_body().collect().await?.to_bytes())?;
    assert_eq!(body_json["error"]["code"], "FF-ERR-RES-LIMIT-EXCEEDED");

    Ok(())
}

#[tokio::test]
async fn tenant_action_whitelist_enforces_403_for_disallowed_actions() -> Result<(), Box<dyn Error>>
{
    let app = create_test_app();

    // 1. Admin configures quota with allowed_actions: ["inspect"] for tenant_whitelisted
    let quota_payload = serde_json::json!({
        "tenant_id": "tenant_whitelisted",
        "allowed_actions": ["inspect"]
    });
    let req = Request::builder()
        .uri("/api/v1/auth/tenant/quota")
        .method("PUT")
        .header(
            "Authorization",
            format!("Bearer {}", ApiKeyStore::DEFAULT_MASTER_KEY),
        )
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&quota_payload)?))?;
    let resp = app.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::OK);

    // 2. Create key for tenant_whitelisted
    let create_payload = serde_json::json!({
        "name": "Whitelisted Tenant Key",
        "tenant_id": "tenant_whitelisted",
        "scopes": ["read", "write"]
    });
    let req = Request::builder()
        .uri("/api/v1/auth/keys")
        .method("POST")
        .header(
            "Authorization",
            format!("Bearer {}", ApiKeyStore::DEFAULT_MASTER_KEY),
        )
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&create_payload)?))?;
    let resp = app.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let body_json: serde_json::Value =
        serde_json::from_slice(&resp.into_body().collect().await?.to_bytes())?;
    let raw_key = body_json["data"]["raw_key"].as_str().unwrap().to_string();

    // 3. Attempt disallowed action "convert" -> must return 403 Forbidden
    let submit_convert = serde_json::json!({
        "action": "convert",
        "filename": "doc.pdf",
        "data_base64": "SGVsbG8="
    });
    let req = Request::builder()
        .uri("/api/v1/jobs")
        .method("POST")
        .header("Authorization", format!("Bearer {raw_key}"))
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&submit_convert)?))?;
    let resp = app.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
    let body_json: serde_json::Value =
        serde_json::from_slice(&resp.into_body().collect().await?.to_bytes())?;
    assert_eq!(body_json["error"]["code"], "FF-ERR-AUTH-FORBIDDEN");

    // 4. Attempt allowed action "inspect" -> must succeed with 201 Created
    let submit_inspect = serde_json::json!({
        "action": "inspect",
        "filename": "doc.pdf",
        "data_base64": "SGVsbG8="
    });
    let req = Request::builder()
        .uri("/api/v1/jobs")
        .method("POST")
        .header("Authorization", format!("Bearer {raw_key}"))
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&submit_inspect)?))?;
    let resp = app.oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::CREATED);

    Ok(())
}

#[tokio::test]
async fn read_only_key_cannot_submit_jobs_403() -> Result<(), Box<dyn Error>> {
    let app = create_test_app();

    // 1. Create key with only "read" scope
    let create_payload = serde_json::json!({
        "name": "Read-Only Key",
        "tenant_id": "tenant_readonly",
        "scopes": ["read"]
    });
    let req = Request::builder()
        .uri("/api/v1/auth/keys")
        .method("POST")
        .header(
            "Authorization",
            format!("Bearer {}", ApiKeyStore::DEFAULT_MASTER_KEY),
        )
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&create_payload)?))?;
    let resp = app.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let body_json: serde_json::Value =
        serde_json::from_slice(&resp.into_body().collect().await?.to_bytes())?;
    let raw_key = body_json["data"]["raw_key"].as_str().unwrap().to_string();

    // 2. Submit job -> rejected with 403 Forbidden (Write scope required)
    let submit_payload = serde_json::json!({
        "action": "inspect",
        "filename": "doc.txt",
        "data_base64": "SGVsbG8="
    });
    let req = Request::builder()
        .uri("/api/v1/jobs")
        .method("POST")
        .header("Authorization", format!("Bearer {raw_key}"))
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&submit_payload)?))?;
    let resp = app.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
    let body_json: serde_json::Value =
        serde_json::from_slice(&resp.into_body().collect().await?.to_bytes())?;
    assert_eq!(body_json["error"]["code"], "FF-ERR-AUTH-FORBIDDEN");

    // 3. List jobs -> succeeds with 200 OK (Read scope held)
    let req = Request::builder()
        .uri("/api/v1/jobs")
        .method("GET")
        .header("Authorization", format!("Bearer {raw_key}"))
        .body(Body::empty())?;
    let resp = app.oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::OK);

    Ok(())
}

#[tokio::test]
async fn tenant_quota_usage_telemetry_endpoint() -> Result<(), Box<dyn Error>> {
    let app = create_test_app();

    // 1. Create key for tenant_telemetry
    let create_payload = serde_json::json!({
        "name": "Telemetry Tenant Key",
        "tenant_id": "tenant_telemetry",
        "scopes": ["read", "write"]
    });
    let req = Request::builder()
        .uri("/api/v1/auth/keys")
        .method("POST")
        .header(
            "Authorization",
            format!("Bearer {}", ApiKeyStore::DEFAULT_MASTER_KEY),
        )
        .header("Content-Type", "application/json")
        .body(Body::from(serde_json::to_vec(&create_payload)?))?;
    let resp = app.clone().oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::CREATED);
    let body_json: serde_json::Value =
        serde_json::from_slice(&resp.into_body().collect().await?.to_bytes())?;
    let raw_key = body_json["data"]["raw_key"].as_str().unwrap().to_string();

    // 2. Query quota telemetry
    let req = Request::builder()
        .uri("/api/v1/auth/tenant/quota")
        .method("GET")
        .header("Authorization", format!("Bearer {raw_key}"))
        .body(Body::empty())?;
    let resp = app.oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::OK);
    let body_json: serde_json::Value =
        serde_json::from_slice(&resp.into_body().collect().await?.to_bytes())?;
    assert_eq!(body_json["ok"], true);
    assert_eq!(body_json["data"]["tenant_id"], "tenant_telemetry");
    assert_eq!(body_json["data"]["active_jobs"], 0);
    assert!(body_json["data"]["max_active_jobs"].as_u64().unwrap() > 0);
    assert!(body_json["data"]["max_storage_bytes"].as_u64().unwrap() > 0);

    Ok(())
}

#[tokio::test]
async fn openapi_spec_exposes_auth_and_quota_schemas() -> Result<(), Box<dyn Error>> {
    let app = create_test_app();

    let req = Request::builder()
        .uri("/api/v1/openapi.json")
        .method("GET")
        .body(Body::empty())?;
    let resp = app.oneshot(req).await?;
    assert_eq!(resp.status(), StatusCode::OK);

    let body_bytes = resp.into_body().collect().await?.to_bytes();
    let spec_json: serde_json::Value = serde_json::from_slice(&body_bytes)?;

    // Verify paths include auth routes
    let paths = spec_json["paths"].as_object().unwrap();
    assert!(paths.contains_key("/api/v1/auth/keys"));
    assert!(paths.contains_key("/api/v1/auth/keys/{id}"));
    assert!(paths.contains_key("/api/v1/auth/tenant/quota"));

    // Verify components include schemas
    let schemas = spec_json["components"]["schemas"].as_object().unwrap();
    assert!(schemas.contains_key("CreateApiKeyRequest"));
    assert!(schemas.contains_key("CreateApiKeyResponse"));
    assert!(schemas.contains_key("ApiKeySummary"));
    assert!(schemas.contains_key("RevokeApiKeyResponse"));
    assert!(schemas.contains_key("TenantQuota"));
    assert!(schemas.contains_key("TenantUsageResponse"));
    assert!(schemas.contains_key("UpdateTenantQuotaRequest"));

    Ok(())
}
