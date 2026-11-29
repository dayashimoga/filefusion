//! End-to-end integration test corpus for `filefusion` CLI Stage 10 server & cloud subcommands
//! (`PLAT-CLI`, `PLAT-API`, `FR-CLD-001`, `ADR-010`).

#![forbid(unsafe_code)]

use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

use filefusion_api::{ApiConfig, ApiKeyStore, ApiServer};
use tokio::net::TcpListener;

fn temp_test_dir(label: &str) -> Result<PathBuf, Box<dyn Error>> {
    let dir = std::env::temp_dir().join(format!(
        "filefusion_cli_stage10_{label}_{}",
        std::process::id()
    ));
    if dir.exists() {
        let _ = fs::remove_dir_all(&dir);
    }
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[test]
#[allow(clippy::too_many_lines, clippy::expect_used, clippy::unwrap_used)]
fn stage10_cli_server_and_cloud_subcommands_end_to_end() -> Result<(), Box<dyn Error>> {
    let exe = env!("CARGO_BIN_EXE_filefusion");
    let test_dir = temp_test_dir("corpus")?;

    // 1. Spawn REST API server on a dedicated thread with its own multi-threaded Tokio runtime
    let (tx, rx) = std::sync::mpsc::channel();
    let _server_thread = std::thread::spawn(move || {
        let rt = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("Tokio runtime must build");
        rt.block_on(async move {
            let listener = TcpListener::bind("127.0.0.1:0")
                .await
                .expect("Ephemeral socket must bind");
            let local_addr = listener.local_addr().expect("Local address must resolve");
            tx.send(local_addr).expect("Channel send must succeed");

            let api_config = ApiConfig {
                host: local_addr.ip().to_string(),
                port: local_addr.port(),
                rate_limit_rpm: 1000,
                workers: 2,
                max_memory_mb: 512,
            };

            let server = ApiServer::new(api_config);
            let _ = server.run_with_listener(listener).await;
        });
    });

    let local_addr = rx.recv()?;
    let server_url = format!("http://127.0.0.1:{}", local_addr.port());

    // Small delay to ensure server loop is ready
    std::thread::sleep(Duration::from_millis(50));

    // 2. Query server status via CLI `filefusion server status --url <server_url> --json`
    let status_out = Command::new(exe)
        .args(["server", "status", "--url", &server_url, "--json"])
        .output()?;
    assert!(status_out.status.success(), "server status must succeed");
    let status_json: serde_json::Value = serde_json::from_slice(&status_out.stdout)?;
    assert_eq!(status_json["ok"], true);
    assert_eq!(status_json["health"]["status"], "UP");

    // 3. Create tenant API key using master admin key
    let create_key_out = Command::new(exe)
        .args([
            "cloud",
            "key",
            "create",
            "CLI Integration Key",
            "--tenant",
            "tenant_cli_corpus",
            "--scopes",
            "read,write",
            "--expires-days",
            "7",
            "--url",
            &server_url,
            "--key",
            ApiKeyStore::DEFAULT_MASTER_KEY,
            "--json",
        ])
        .output()?;
    assert!(
        create_key_out.status.success(),
        "cloud key create must succeed"
    );
    let create_key_json: serde_json::Value = serde_json::from_slice(&create_key_out.stdout)?;
    assert_eq!(create_key_json["ok"], true);
    let tenant_api_key = create_key_json["data"]["raw_key"]
        .as_str()
        .unwrap()
        .to_string();
    let tenant_key_id = create_key_json["data"]["key_id"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(tenant_api_key.starts_with("ff_live_"));

    // 4. List keys using tenant API key
    let list_keys_out = Command::new(exe)
        .args([
            "cloud",
            "key",
            "list",
            "--url",
            &server_url,
            "--key",
            &tenant_api_key,
            "--json",
        ])
        .output()?;
    assert!(
        list_keys_out.status.success(),
        "cloud key list must succeed"
    );
    let list_keys_json: serde_json::Value = serde_json::from_slice(&list_keys_out.stdout)?;
    assert_eq!(list_keys_json["ok"], true);
    let keys = list_keys_json["data"].as_array().unwrap();
    assert_eq!(keys.len(), 1);
    assert_eq!(keys[0]["key_id"], tenant_key_id);

    // 5. Query tenant resource quota
    let quota_out = Command::new(exe)
        .args([
            "cloud",
            "quota",
            "--url",
            &server_url,
            "--key",
            &tenant_api_key,
            "--json",
        ])
        .output()?;
    assert!(quota_out.status.success(), "cloud quota must succeed");
    let quota_json: serde_json::Value = serde_json::from_slice(&quota_out.stdout)?;
    assert_eq!(quota_json["ok"], true);
    assert_eq!(quota_json["data"]["tenant_id"], "tenant_cli_corpus");
    assert_eq!(quota_json["data"]["active_jobs"], 0);

    // 6. Submit a sample file for remote processing and wait for download
    let input_path = test_dir.join("sample.txt");
    let output_path = test_dir.join("sample.result.txt");
    fs::write(&input_path, "Hello Stage 10 Remote Cloud Offload via CLI!")?;

    let submit_out = Command::new(exe)
        .args([
            "cloud",
            "submit",
            &input_path.to_string_lossy(),
            "--action",
            "inspect",
            "--url",
            &server_url,
            "--key",
            &tenant_api_key,
            "--wait",
            "-o",
            &output_path.to_string_lossy(),
            "--json",
        ])
        .output()?;
    assert!(submit_out.status.success(), "cloud submit must succeed");
    let submit_json: serde_json::Value = serde_json::from_slice(&submit_out.stdout)?;
    assert_eq!(submit_json["ok"], true);
    assert_eq!(submit_json["data"]["status"], "completed");
    let submitted_job_id = submit_json["data"]["job_id"].as_str().unwrap().to_string();

    // Verify downloaded artifact exists and has content
    assert!(output_path.exists(), "downloaded artifact file must exist");
    let downloaded_bytes = fs::read(&output_path)?;
    assert!(
        !downloaded_bytes.is_empty(),
        "downloaded file must not be empty"
    );

    // 7. Query job status directly
    let job_status_out = Command::new(exe)
        .args([
            "cloud",
            "status",
            &submitted_job_id,
            "--url",
            &server_url,
            "--key",
            &tenant_api_key,
            "--json",
        ])
        .output()?;
    assert!(job_status_out.status.success(), "cloud status must succeed");
    let job_status_json: serde_json::Value = serde_json::from_slice(&job_status_out.stdout)?;
    assert_eq!(job_status_json["ok"], true);
    assert_eq!(job_status_json["data"]["job_id"], submitted_job_id);
    assert_eq!(job_status_json["data"]["status"], "completed");

    // 8. List remote jobs
    let list_jobs_out = Command::new(exe)
        .args([
            "cloud",
            "list",
            "--url",
            &server_url,
            "--key",
            &tenant_api_key,
            "--json",
        ])
        .output()?;
    assert!(list_jobs_out.status.success(), "cloud list must succeed");
    let list_jobs_json: serde_json::Value = serde_json::from_slice(&list_jobs_out.stdout)?;
    assert_eq!(list_jobs_json["ok"], true);
    let jobs = list_jobs_json["data"].as_array().unwrap();
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0]["job_id"], submitted_job_id);

    // 9. Download result artifact again using explicit `cloud download`
    let redownload_path = test_dir.join("redownloaded.bin");
    let dl_out = Command::new(exe)
        .args([
            "cloud",
            "download",
            &submitted_job_id,
            "-o",
            &redownload_path.to_string_lossy(),
            "--url",
            &server_url,
            "--key",
            &tenant_api_key,
            "--json",
        ])
        .output()?;
    assert!(dl_out.status.success(), "cloud download must succeed");
    assert!(redownload_path.exists(), "redownloaded file must exist");

    // 10. Revoke API key via CLI
    let revoke_out = Command::new(exe)
        .args([
            "cloud",
            "key",
            "revoke",
            &tenant_key_id,
            "--url",
            &server_url,
            "--key",
            &tenant_api_key,
            "--json",
        ])
        .output()?;
    assert!(revoke_out.status.success(), "cloud key revoke must succeed");
    let revoke_json: serde_json::Value = serde_json::from_slice(&revoke_out.stdout)?;
    assert_eq!(revoke_json["ok"], true);

    // 11. Subsequent request with revoked key must fail with exit code != 0
    let failed_list_out = Command::new(exe)
        .args([
            "cloud",
            "list",
            "--url",
            &server_url,
            "--key",
            &tenant_api_key,
            "--json",
        ])
        .output()?;
    assert!(
        !failed_list_out.status.success(),
        "revoked key request must be rejected"
    );

    // Clean up
    let _ = fs::remove_dir_all(&test_dir);
    Ok(())
}
