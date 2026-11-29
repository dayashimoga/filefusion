//! End-to-end integration and fidelity verification test suite for `filefusion` CLI and API
//! (`PLAT-CLI`, `PLAT-API`, `FR-FID-001`, `FR-FID-002`, `NFR-QA-001`).

#![forbid(unsafe_code)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::assert_is_empty,
    clippy::too_many_lines
)]

use std::error::Error;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

use filefusion_api::{ApiConfig, ApiServer};
use tokio::net::TcpListener;

fn temp_test_dir(label: &str) -> Result<PathBuf, Box<dyn Error>> {
    let dir = std::env::temp_dir().join(format!(
        "filefusion_cli_fidelity_{label}_{}",
        std::process::id()
    ));
    if dir.exists() {
        let _ = fs::remove_dir_all(&dir);
    }
    fs::create_dir_all(&dir)?;
    Ok(dir)
}

#[test]
#[allow(clippy::too_many_lines)]
fn cli_fidelity_preflight_only_evaluates_routes_without_side_effects() -> Result<(), Box<dyn Error>>
{
    let exe = env!("CARGO_BIN_EXE_filefusion");
    let test_dir = temp_test_dir("preflight_only")?;
    let input_path = test_dir.join("sample.md");

    let md_content = "# System Overview\n\nPreserve formatting across pipelines.\n";
    fs::write(&input_path, md_content)?;

    let output = Command::new(exe)
        .args([
            "convert",
            input_path.to_str().expect("Path utf8"),
            "--to",
            "plain-text",
            "--preflight-only",
            "--json",
        ])
        .output()?;

    assert!(
        output.status.success(),
        "Preflight-only command must succeed"
    );
    let json_val: serde_json::Value = serde_json::from_slice(&output.stdout)?;

    assert_eq!(json_val["supported"], true);
    assert_eq!(json_val["route"]["from"], "markdown");
    assert_eq!(json_val["route"]["to"], "plain_text");

    // Warnings should report FID-MARKUP-PLAINTEXT
    let warnings = json_val["warnings"].as_array().expect("Warnings array");
    let has_markup_warn = warnings
        .iter()
        .any(|w| w["code"] == "FID-MARKUP-PLAINTEXT" && w["severity"] == "warning");
    assert!(has_markup_warn, "Must contain FID-MARKUP-PLAINTEXT warning");

    // Verify input file was not altered and no output files exist in test_dir
    let entries: Vec<_> = fs::read_dir(&test_dir)?.collect();
    assert_eq!(
        entries.len(),
        1,
        "Only the original input file should exist"
    );
    assert_eq!(fs::read_to_string(&input_path)?, md_content);

    let _ = fs::remove_dir_all(&test_dir);
    Ok(())
}

#[test]
#[allow(clippy::too_many_lines)]
fn cli_fidelity_structural_preservation_json_telemetry() -> Result<(), Box<dyn Error>> {
    let exe = env!("CARGO_BIN_EXE_filefusion");
    let test_dir = temp_test_dir("structural_telemetry")?;
    let input_path = test_dir.join("report.md");
    let output_path = test_dir.join("report.html");

    let source_md = "# Quarterly Quality Review\n\n\
        Review details available at [Quality Dashboard](https://filefusion.dev/qa).\n\n\
        | Module | Coverage | Status |\n\
        | --- | --- | --- |\n\
        | Core | 94% | Passed |\n\
        | Codecs | 96% | Passed |\n\n\
        Visual progress diagram:\n\n\
        ![Quality Chart](https://filefusion.dev/assets/chart.png)\n";

    fs::write(&input_path, source_md)?;

    let output = Command::new(exe)
        .args([
            "convert",
            input_path.to_str().expect("Path utf8"),
            "--to",
            "html",
            "-o",
            output_path.to_str().expect("Path utf8"),
            "--json",
        ])
        .output()?;

    assert!(output.status.success(), "Conversion command must succeed");
    let json_val: serde_json::Value = serde_json::from_slice(&output.stdout)?;

    assert_eq!(json_val["detected_format"], "markdown");
    assert_eq!(json_val["target_format"], "html");
    assert!(json_val["bytes_out"].as_u64().expect("bytes_out") > 0);

    // Verify fidelity telemetry
    let fidelity = &json_val["fidelity"];
    assert_eq!(fidelity["headings_preserved"], 1);
    assert_eq!(fidelity["tables_preserved"], 1);
    assert_eq!(fidelity["links_preserved"], 1);
    assert_eq!(fidelity["images_preserved"], 1);

    // Verify generated HTML content
    assert!(output_path.exists());
    let html_str = fs::read_to_string(&output_path)?;
    assert!(html_str.contains("<h1"));
    assert!(html_str.contains("<table"));
    assert!(html_str.contains("<a href="));
    assert!(html_str.contains("<img src="));

    let _ = fs::remove_dir_all(&test_dir);
    Ok(())
}

#[test]
#[allow(clippy::too_many_lines)]
fn cli_fidelity_inspect_and_doctor_regression() -> Result<(), Box<dyn Error>> {
    let exe = env!("CARGO_BIN_EXE_filefusion");
    let test_dir = temp_test_dir("inspect_doctor")?;
    let sample_csv = test_dir.join("sample.csv");

    fs::write(&sample_csv, "id,key,value\n1,alpha,42\n2,beta,84\n")?;

    // 1. Doctor probe
    let doc_out = Command::new(exe).args(["doctor", "--json"]).output()?;
    assert!(doc_out.status.success(), "Doctor probe must succeed");
    let doc_json: serde_json::Value = serde_json::from_slice(&doc_out.stdout)?;
    assert_eq!(doc_json["schema_version"], 1);
    assert!(doc_json["logical_cpus"].as_u64().unwrap_or(0) >= 1);
    assert!(doc_json["tool_availability"].is_array());

    // 2. Inspect probe
    let insp_out = Command::new(exe)
        .args(["inspect", sample_csv.to_str().expect("Path utf8"), "--json"])
        .output()?;
    assert!(insp_out.status.success(), "Inspect probe must succeed");
    let insp_json: serde_json::Value = serde_json::from_slice(&insp_out.stdout)?;
    assert_eq!(insp_json["detected_format"], "csv");
    assert_eq!(insp_json["mime_type"], "text/csv");
    assert_eq!(insp_json["spoofing_mismatch"], false);
    assert!(insp_json["byte_size"].as_u64().expect("byte_size") > 0);

    let _ = fs::remove_dir_all(&test_dir);
    Ok(())
}

#[test]
#[allow(clippy::too_many_lines)]
fn cli_fidelity_api_server_e2e_conversion_job() -> Result<(), Box<dyn Error>> {
    let test_dir = temp_test_dir("api_conversion")?;

    // 1. Spawn REST API server on dedicated thread with ephemeral port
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
    std::thread::sleep(Duration::from_millis(50));

    // 2. Probe server health over HTTP
    let client = std::net::TcpStream::connect(local_addr)?;
    client.set_read_timeout(Some(Duration::from_secs(5)))?;
    drop(client);

    // 3. Submit conversion job via HTTP request: markdown -> html
    let source_md = "# REST API Fidelity\n\nStructured conversion via cloud server.\n";
    let b64_payload = base64_simd(source_md.as_bytes());

    let req_body = serde_json::json!({
        "action": "convert",
        "filename": "api_test.md",
        "data_base64": b64_payload,
        "options": {
            "target_format": "html",
            "strip_metadata": false,
            "preserve_structure": true
        }
    })
    .to_string();

    let http_req = format!(
        "POST /api/v1/jobs HTTP/1.1\r\n\
        Host: 127.0.0.1:{}\r\n\
        Content-Type: application/json\r\n\
        Content-Length: {}\r\n\
        Connection: close\r\n\r\n{}",
        local_addr.port(),
        req_body.len(),
        req_body
    );

    let mut stream = std::net::TcpStream::connect(local_addr)?;
    std::io::Write::write_all(&mut stream, http_req.as_bytes())?;

    let mut response_bytes = Vec::new();
    std::io::Read::read_to_end(&mut stream, &mut response_bytes)?;
    let response_str = String::from_utf8_lossy(&response_bytes);

    assert!(response_str.starts_with("HTTP/1.1 200") || response_str.starts_with("HTTP/1.1 201"));
    let body_start = response_str.find("\r\n\r\n").expect("HTTP headers end") + 4;
    let submit_json: serde_json::Value = serde_json::from_str(&response_str[body_start..])?;

    assert_eq!(submit_json["ok"], true);
    let job_id = submit_json["data"]["job_id"]
        .as_str()
        .expect("Job ID must be string");
    assert!(!job_id.is_empty());

    // 4. Poll job status until Completed
    let mut completed = false;
    for _ in 0..30 {
        std::thread::sleep(Duration::from_millis(100));

        let poll_req = format!(
            "GET /api/v1/jobs/{} HTTP/1.1\r\n\
            Host: 127.0.0.1:{}\r\n\
            Connection: close\r\n\r\n",
            job_id,
            local_addr.port()
        );
        let mut poll_stream = std::net::TcpStream::connect(local_addr)?;
        std::io::Write::write_all(&mut poll_stream, poll_req.as_bytes())?;

        let mut poll_resp = Vec::new();
        std::io::Read::read_to_end(&mut poll_stream, &mut poll_resp)?;
        let poll_str = String::from_utf8_lossy(&poll_resp);

        if let Some(pos) = poll_str.find("\r\n\r\n") {
            if let Ok(poll_json) = serde_json::from_str::<serde_json::Value>(&poll_str[pos + 4..]) {
                if poll_json["data"]["status"] == "completed" {
                    completed = true;
                    break;
                }
            }
        }
    }

    assert!(completed, "Conversion job must reach Completed state");

    // 5. Download result artifact
    let dl_req = format!(
        "GET /api/v1/jobs/{}/result HTTP/1.1\r\n\
        Host: 127.0.0.1:{}\r\n\
        Connection: close\r\n\r\n",
        job_id,
        local_addr.port()
    );
    let mut dl_stream = std::net::TcpStream::connect(local_addr)?;
    std::io::Write::write_all(&mut dl_stream, dl_req.as_bytes())?;

    let mut dl_resp = Vec::new();
    std::io::Read::read_to_end(&mut dl_stream, &mut dl_resp)?;
    let dl_str = String::from_utf8_lossy(&dl_resp);

    assert!(dl_str.starts_with("HTTP/1.1 200 OK"));
    let dl_body_start = dl_str.find("\r\n\r\n").expect("HTTP headers end") + 4;
    let result_content = &dl_str[dl_body_start..];

    assert!(result_content.contains("FileFusion Transformed Document"));
    assert!(result_content.contains("REST API Fidelity"));

    let _ = fs::remove_dir_all(&test_dir);
    Ok(())
}

fn base64_simd(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0];
        let b1 = if chunk.len() > 1 { chunk[1] } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] } else { 0 };

        out.push(TABLE[(b0 >> 2) as usize] as char);
        out.push(TABLE[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[(((b1 & 0x0f) << 2) | (b2 >> 6)) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(b2 & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}
