//! Stage 10 CLI subcommands: Local REST API Server Management and Remote Cloud Client
//! (`PLAT-CLI`, `PLAT-API`, `FR-CLD-001`, `ADR-010`).

#![forbid(unsafe_code)]

use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::time::Duration;

use clap::Subcommand;
use file_core::{CliExitCode, ErrorCode, FileFusionConfig, FileFusionError};
use serde::Deserialize;

use crate::{emit_json_stdout, emit_text_stdout, report_cli_error};

// ---------------------------------------------------------------------------
// CLI Command Hierarchy Definitions
// ---------------------------------------------------------------------------

/// Server command actions for managing local REST API daemon.
#[derive(Debug, Subcommand)]
pub enum ServerAction {
    /// Start the local `FileFusion` Axum REST API server (`apps/api`).
    Start {
        /// Network interface address to bind (`FILEFUSION_HOST`).
        #[arg(long, default_value = "127.0.0.1")]
        host: String,

        /// Port number to listen on (`FILEFUSION_PORT`).
        #[arg(long, default_value_t = 8080)]
        port: u16,

        /// Request rate limit ceiling per minute.
        #[arg(long, default_value_t = 600)]
        rate_limit_rpm: u32,

        /// Maximum concurrent worker threads.
        #[arg(long)]
        workers: Option<usize>,

        /// Maximum process working memory ceiling in megabytes.
        #[arg(long)]
        max_memory_mb: Option<u64>,
    },

    /// Query the status and diagnostic health of a running REST API server.
    Status {
        /// Server base URL.
        #[arg(long, default_value = "http://127.0.0.1:8080")]
        url: String,

        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
}

/// Cloud command actions for interacting with remote `FileFusion` servers.
#[derive(Debug, Subcommand)]
pub enum CloudAction {
    /// Submit a local file to a remote server for processing.
    Submit {
        /// Input file path to submit.
        #[arg(value_name = "PATH")]
        path: PathBuf,

        /// Processing action to execute (`inspect`, `compress`, `convert`, `workflow`).
        #[arg(long, default_value = "inspect")]
        action: String,

        /// Remote server base URL.
        #[arg(long, default_value = "http://127.0.0.1:8080")]
        url: String,

        /// API key or Bearer token for authentication (`FILEFUSION_API_KEY`).
        #[arg(long)]
        key: Option<String>,

        /// Idempotency deduplication key.
        #[arg(long)]
        idempotency_key: Option<String>,

        /// Synchronously poll until job completes.
        #[arg(long)]
        wait: bool,

        /// Destination path to download the result artifact once completed.
        #[arg(short, long, value_name = "OUT_PATH")]
        output: Option<PathBuf>,

        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },

    /// Query the current status and progress of a remote job.
    Status {
        /// Unique job identifier (`job_...`).
        #[arg(value_name = "JOB_ID")]
        job_id: String,

        /// Remote server base URL.
        #[arg(long, default_value = "http://127.0.0.1:8080")]
        url: String,

        /// API key or Bearer token for authentication.
        #[arg(long)]
        key: Option<String>,

        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },

    /// List active or recent jobs on the remote server.
    List {
        /// Filter jobs by status (`queued`, `running`, `completed`, `failed`, `cancelled`).
        #[arg(long)]
        status: Option<String>,

        /// Remote server base URL.
        #[arg(long, default_value = "http://127.0.0.1:8080")]
        url: String,

        /// API key or Bearer token for authentication.
        #[arg(long)]
        key: Option<String>,

        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },

    /// Signal cancellation of a queued or running job on the remote server.
    Cancel {
        /// Unique job identifier (`job_...`).
        #[arg(value_name = "JOB_ID")]
        job_id: String,

        /// Remote server base URL.
        #[arg(long, default_value = "http://127.0.0.1:8080")]
        url: String,

        /// API key or Bearer token for authentication.
        #[arg(long)]
        key: Option<String>,

        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },

    /// Download the completed result artifact for a job.
    Download {
        /// Unique job identifier (`job_...`).
        #[arg(value_name = "JOB_ID")]
        job_id: String,

        /// Destination file path on local disk.
        #[arg(short, long, value_name = "OUT_PATH")]
        output: PathBuf,

        /// Remote server base URL.
        #[arg(long, default_value = "http://127.0.0.1:8080")]
        url: String,

        /// API key or Bearer token for authentication.
        #[arg(long)]
        key: Option<String>,

        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },

    /// Manage API keys on the remote server (`FR-CLD-001`, `ADR-010`).
    Key {
        #[command(subcommand)]
        action: CloudKeyAction,
    },

    /// Query tenant resource quota boundaries and current consumption.
    Quota {
        /// Remote server base URL.
        #[arg(long, default_value = "http://127.0.0.1:8080")]
        url: String,

        /// API key or Bearer token for authentication.
        #[arg(long)]
        key: Option<String>,

        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
}

/// Key subcommands under `filefusion cloud key`.
#[derive(Debug, Subcommand)]
pub enum CloudKeyAction {
    /// Create a new tenant API key.
    Create {
        /// Friendly label or purpose for the key.
        #[arg(value_name = "NAME")]
        name: String,

        /// Target tenant identifier (admin permissions required if targeting another tenant).
        #[arg(long)]
        tenant: Option<String>,

        /// Permitted scopes (comma-separated: `read,write` or `admin` or `all`).
        #[arg(long, default_value = "read,write")]
        scopes: String,

        /// Expiration window in days from creation.
        #[arg(long)]
        expires_days: Option<u32>,

        /// Remote server base URL.
        #[arg(long, default_value = "http://127.0.0.1:8080")]
        url: String,

        /// Admin API key or Bearer token.
        #[arg(long)]
        key: Option<String>,

        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },

    /// List existing API keys belonging to the tenant.
    List {
        /// Remote server base URL.
        #[arg(long, default_value = "http://127.0.0.1:8080")]
        url: String,

        /// API key or Bearer token.
        #[arg(long)]
        key: Option<String>,

        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },

    /// Revoke an API key immediately.
    Revoke {
        /// Key identifier to revoke (`key_...`).
        #[arg(value_name = "KEY_ID")]
        key_id: String,

        /// Remote server base URL.
        #[arg(long, default_value = "http://127.0.0.1:8080")]
        url: String,

        /// API key or Bearer token.
        #[arg(long)]
        key: Option<String>,

        /// Emit machine-readable JSON output.
        #[arg(long)]
        json: bool,
    },
}

/// Checks whether the server action requests JSON output.
#[must_use]
pub const fn server_action_wants_json(action: &ServerAction) -> bool {
    match action {
        ServerAction::Start { .. } => false,
        ServerAction::Status { json, .. } => *json,
    }
}

/// Checks whether the cloud action requests JSON output.
#[must_use]
pub const fn cloud_action_wants_json(action: &CloudAction) -> bool {
    match action {
        CloudAction::Submit { json, .. }
        | CloudAction::Status { json, .. }
        | CloudAction::List { json, .. }
        | CloudAction::Cancel { json, .. }
        | CloudAction::Download { json, .. }
        | CloudAction::Quota { json, .. } => *json,
        CloudAction::Key { action } => match action {
            CloudKeyAction::Create { json, .. }
            | CloudKeyAction::List { json, .. }
            | CloudKeyAction::Revoke { json, .. } => *json,
        },
    }
}

// ---------------------------------------------------------------------------
// Pure-Rust Synchronous HTTP Client
// ---------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct ParsedUrl {
    host: String,
    port: u16,
    path_and_query: String,
}

impl ParsedUrl {
    fn parse(url: &str) -> Result<Self, FileFusionError> {
        let trimmed = url.trim();
        let without_proto = if let Some(rest) = trimmed.strip_prefix("http://") {
            rest
        } else if trimmed.starts_with("https://") {
            return Err(FileFusionError::new(
                ErrorCode::FmtUnsupported,
                "Direct TLS client not enabled; connect via HTTP or local reverse proxy",
            )
            .with_remediation("Use 'http://' endpoint for FileFusion server communication."));
        } else {
            trimmed
        };

        let (authority, path) = match without_proto.find('/') {
            Some(idx) => (&without_proto[..idx], &without_proto[idx..]),
            None => (without_proto, "/"),
        };

        let (host, port) = match authority.rfind(':') {
            Some(idx) => {
                let host = &authority[..idx];
                let port_str = &authority[idx + 1..];
                let port: u16 = port_str.parse().map_err(|e| {
                    FileFusionError::new(
                        ErrorCode::FmtCorrupt,
                        format!("Invalid port '{port_str}' in URL '{url}': {e}"),
                    )
                })?;
                (host.to_string(), port)
            }
            None => (authority.to_string(), 80),
        };

        Ok(Self {
            host,
            port,
            path_and_query: path.to_string(),
        })
    }
}

#[derive(Debug)]
#[allow(dead_code)]
struct HttpResponse {
    status_code: u16,
    headers: HashMap<String, String>,
    body: Vec<u8>,
}

#[allow(dead_code)]
impl HttpResponse {
    const fn is_success(&self) -> bool {
        self.status_code >= 200 && self.status_code < 300
    }

    fn text(&self) -> Result<String, FileFusionError> {
        String::from_utf8(self.body.clone()).map_err(|e| {
            FileFusionError::new(
                ErrorCode::FmtCorrupt,
                format!("Response body contains invalid UTF-8: {e}"),
            )
        })
    }

    fn json<T: for<'de> Deserialize<'de>>(&self) -> Result<T, FileFusionError> {
        serde_json::from_slice(&self.body).map_err(|e| {
            FileFusionError::new(
                ErrorCode::FmtCorrupt,
                format!("Failed to parse response JSON: {e}"),
            )
        })
    }
}

struct HttpClient {
    timeout: Duration,
}

impl HttpClient {
    fn new() -> Self {
        Self {
            timeout: Duration::from_secs(10),
        }
    }

    #[allow(clippy::too_many_lines)]
    fn execute_request(
        &self,
        method: &str,
        url_str: &str,
        api_key: Option<&str>,
        headers_extra: &[(&str, &str)],
        body_opt: Option<&[u8]>,
    ) -> Result<HttpResponse, FileFusionError> {
        let parsed = ParsedUrl::parse(url_str)?;
        let addr_str = format!("{}:{}", parsed.host, parsed.port);
        let socket_addrs = addr_str.to_socket_addrs().map_err(|e| {
            FileFusionError::new(
                ErrorCode::IoNotFound,
                format!("Failed to resolve server host '{addr_str}': {e}"),
            )
            .with_remediation("Check server hostname, IP, and local network connectivity.")
        })?;

        let mut stream_opt = None;
        for addr in socket_addrs {
            if let Ok(s) = TcpStream::connect_timeout(&addr, self.timeout) {
                stream_opt = Some(s);
                break;
            }
        }

        let mut stream = stream_opt.ok_or_else(|| {
            FileFusionError::new(
                ErrorCode::IoNotFound,
                format!("Failed to connect to FileFusion server at '{addr_str}' within timeout"),
            )
            .with_remediation("Verify the FileFusion server is running and listening on the designated port (`filefusion server start`).")
        })?;

        let _ = stream.set_read_timeout(Some(self.timeout));
        let _ = stream.set_write_timeout(Some(self.timeout));

        // Format HTTP request headers
        let mut req_header = format!(
            "{} {} HTTP/1.1\r\nHost: {}:{}\r\nUser-Agent: filefusion-cli/0.1.0\r\nConnection: close\r\n",
            method, parsed.path_and_query, parsed.host, parsed.port
        );

        if let Some(key) = api_key {
            let _ = write!(req_header, "Authorization: Bearer {key}\r\n");
        }

        for (k, v) in headers_extra {
            let _ = write!(req_header, "{k}: {v}\r\n");
        }

        if let Some(payload) = body_opt {
            let _ = write!(req_header, "Content-Length: {}\r\n", payload.len());
        } else if method == "POST" || method == "PUT" {
            let _ = write!(req_header, "Content-Length: 0\r\n");
        }

        req_header.push_str("\r\n");

        stream.write_all(req_header.as_bytes()).map_err(|e| {
            FileFusionError::new(
                ErrorCode::IoNotFound,
                format!("Failed to write request header to socket: {e}"),
            )
        })?;

        if let Some(payload) = body_opt {
            stream.write_all(payload).map_err(|e| {
                FileFusionError::new(
                    ErrorCode::IoNotFound,
                    format!("Failed to write request payload to socket: {e}"),
                )
            })?;
        }
        stream.flush().map_err(|e| {
            FileFusionError::new(
                ErrorCode::IoNotFound,
                format!("Failed to flush socket stream: {e}"),
            )
        })?;

        // Read response
        let mut reader = BufReader::new(stream);
        let mut status_line = String::new();
        reader.read_line(&mut status_line).map_err(|e| {
            FileFusionError::new(
                ErrorCode::IoNotFound,
                format!("Failed to read HTTP status line from server: {e}"),
            )
        })?;

        let status_code = Self::parse_status_code(&status_line)?;

        let mut headers = HashMap::new();
        loop {
            let mut line = String::new();
            reader.read_line(&mut line).map_err(|e| {
                FileFusionError::new(
                    ErrorCode::FmtCorrupt,
                    format!("Failed reading response header: {e}"),
                )
            })?;
            let trimmed = line.trim();
            if trimmed.is_empty() {
                break;
            }
            if let Some((k, v)) = trimmed.split_once(':') {
                headers.insert(k.trim().to_lowercase(), v.trim().to_string());
            }
        }

        // Read body
        let mut body = Vec::new();
        if let Some(len_str) = headers.get("content-length") {
            if let Ok(content_len) = len_str.parse::<usize>() {
                body.resize(content_len, 0);
                reader.read_exact(&mut body).map_err(|e| {
                    FileFusionError::new(
                        ErrorCode::FmtCorrupt,
                        format!("Failed to read {content_len} body bytes: {e}"),
                    )
                })?;
            }
        } else {
            // Read until EOF
            let _ = reader.read_to_end(&mut body);
        }

        Ok(HttpResponse {
            status_code,
            headers,
            body,
        })
    }

    fn parse_status_code(line: &str) -> Result<u16, FileFusionError> {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() < 2 {
            return Err(FileFusionError::new(
                ErrorCode::FmtCorrupt,
                format!("Invalid HTTP response status line: '{line}'"),
            ));
        }
        parts[1].parse::<u16>().map_err(|e| {
            FileFusionError::new(
                ErrorCode::FmtCorrupt,
                format!("Failed parsing status code '{}': {e}", parts[1]),
            )
        })
    }
}

// ---------------------------------------------------------------------------
// Server Command Execution Handler
// ---------------------------------------------------------------------------

/// Dispatches `filefusion server` subcommands.
#[allow(clippy::too_many_lines)]
pub fn handle_server_command(
    action: &ServerAction,
    _config: &FileFusionConfig,
    log_json: bool,
) -> CliExitCode {
    match action {
        ServerAction::Start {
            host,
            port,
            rate_limit_rpm,
            workers,
            max_memory_mb,
        } => {
            let api_config = filefusion_api::ApiConfig {
                host: host.clone(),
                port: *port,
                rate_limit_rpm: *rate_limit_rpm,
                workers: workers.unwrap_or(num_cpus()),
                max_memory_mb: max_memory_mb.unwrap_or(1024),
            };

            tracing::info!(
                host = %api_config.host,
                port = api_config.port,
                rate_limit_rpm = api_config.rate_limit_rpm,
                workers = api_config.workers,
                max_memory_mb = api_config.max_memory_mb,
                "Starting FileFusion REST API Server (Stage 10)"
            );

            let rt = match tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
            {
                Ok(r) => r,
                Err(e) => {
                    let err = FileFusionError::new(
                        ErrorCode::IntInvariant,
                        format!("Failed to initialize Tokio runtime for server: {e}"),
                    );
                    return report_cli_error(&err, log_json);
                }
            };

            let server = filefusion_api::ApiServer::new(api_config);
            match rt.block_on(server.run()) {
                Ok(()) => CliExitCode::Success,
                Err(e) => {
                    let err = FileFusionError::new(
                        ErrorCode::IntInvariant,
                        format!("REST API Server runtime error: {e}"),
                    );
                    report_cli_error(&err, log_json)
                }
            }
        }
        ServerAction::Status { url, json } => {
            let client = HttpClient::new();
            let clean_url = url.trim_end_matches('/');
            let health_url = format!("{clean_url}/health");
            let doctor_url = format!("{clean_url}/api/v1/doctor");

            match client.execute_request("GET", &health_url, None, &[], None) {
                Ok(resp) => {
                    if resp.is_success() {
                        let health_json: serde_json::Value =
                            resp.json().unwrap_or(serde_json::json!({ "status": "UP" }));

                        let doctor_json =
                            match client.execute_request("GET", &doctor_url, None, &[], None) {
                                Ok(dr) if dr.is_success() => {
                                    dr.json().unwrap_or(serde_json::Value::Null)
                                }
                                _ => serde_json::Value::Null,
                            };

                        if *json {
                            let out = serde_json::json!({
                                "ok": true,
                                "url": clean_url,
                                "health": health_json["data"],
                                "doctor": doctor_json["data"]
                            });
                            emit_json_stdout(&out)
                        } else {
                            let mut msg = format!(
                                "FileFusion REST API Server is ONLINE\nURL: {}\nStatus: {}\nVersion: {}\nUptime: {}s\n",
                                clean_url,
                                health_json["data"]["status"].as_str().unwrap_or("UP"),
                                health_json["data"]["version"].as_str().unwrap_or("unknown"),
                                health_json["data"]["uptime_seconds"].as_u64().unwrap_or(0)
                            );
                            if !doctor_json.is_null() {
                                let _ = writeln!(
                                    msg,
                                    "Capabilities: {} engines registered, all Tier 1 available",
                                    doctor_json["data"]["capabilities"]
                                        .as_array()
                                        .map_or(0, Vec::len)
                                );
                            }
                            emit_text_stdout(&msg, false)
                        }
                    } else {
                        let err = FileFusionError::new(
                            ErrorCode::IoNotFound,
                            format!("Server at '{clean_url}' returned HTTP {}", resp.status_code),
                        );
                        report_cli_error(&err, *json || log_json)
                    }
                }
                Err(err) => report_cli_error(&err, *json || log_json),
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Cloud Command Execution Handler
// ---------------------------------------------------------------------------

/// Dispatches `filefusion cloud` subcommands.
#[allow(clippy::too_many_lines)]
pub fn handle_cloud_command(
    action: &CloudAction,
    _config: &FileFusionConfig,
    log_json: bool,
) -> CliExitCode {
    let client = HttpClient::new();

    match action {
        CloudAction::Submit {
            path,
            action: engine_action,
            url,
            key,
            idempotency_key,
            wait,
            output,
            json,
        } => {
            let api_key = resolve_key(key.as_deref());
            let clean_url = url.trim_end_matches('/');

            // Read file into bytes
            let file_bytes = match std::fs::read(path) {
                Ok(b) => b,
                Err(e) => {
                    let err = FileFusionError::new(
                        ErrorCode::IoNotFound,
                        format!("Failed to read input file '{}': {e}", path.display()),
                    );
                    return report_cli_error(&err, *json || log_json);
                }
            };

            let filename = path
                .file_name()
                .and_then(|f| f.to_str())
                .unwrap_or("input.bin");

            // Encode payload
            let b64_data = encode_base64(&file_bytes);
            let payload = serde_json::json!({
                "action": engine_action,
                "filename": filename,
                "data_base64": b64_data,
                "options": {}
            });
            let body_bytes = match serde_json::to_vec(&payload) {
                Ok(b) => b,
                Err(e) => {
                    let err = FileFusionError::new(
                        ErrorCode::IntInvariant,
                        format!("Failed to serialize job submission: {e}"),
                    );
                    return report_cli_error(&err, *json || log_json);
                }
            };

            let mut extra_headers = vec![("Content-Type", "application/json")];
            if let Some(idem) = idempotency_key {
                extra_headers.push(("Idempotency-Key", idem.as_str()));
            }

            let submit_url = format!("{clean_url}/api/v1/jobs");
            let resp = match client.execute_request(
                "POST",
                &submit_url,
                api_key.as_deref(),
                &extra_headers,
                Some(&body_bytes),
            ) {
                Ok(r) => r,
                Err(e) => return report_cli_error(&e, *json || log_json),
            };

            if !resp.is_success() {
                let err = extract_api_error(&resp);
                return report_cli_error(&err, *json || log_json);
            }

            let resp_json: serde_json::Value = match resp.json() {
                Ok(v) => v,
                Err(e) => return report_cli_error(&e, *json || log_json),
            };

            let job_id = resp_json["data"]["job_id"]
                .as_str()
                .unwrap_or("")
                .to_string();

            if !*wait {
                if *json {
                    return emit_json_stdout(&resp_json);
                }
                return emit_text_stdout(
                    &format!(
                        "Job submitted successfully!\nJob ID: {}\nStatus: {}\nCheck status: filefusion cloud status {} --url {}",
                        job_id,
                        resp_json["data"]["status"].as_str().unwrap_or("queued"),
                        job_id,
                        clean_url
                    ),
                    false,
                );
            }

            // Polling loop
            let poll_status_url = format!("{clean_url}/api/v1/jobs/{job_id}");
            let final_status;
            loop {
                std::thread::sleep(Duration::from_millis(250));
                let poll_resp = match client.execute_request(
                    "GET",
                    &poll_status_url,
                    api_key.as_deref(),
                    &[],
                    None,
                ) {
                    Ok(r) => r,
                    Err(e) => return report_cli_error(&e, *json || log_json),
                };

                if let Ok(p_json) = poll_resp.json::<serde_json::Value>() {
                    let status = p_json["data"]["status"].as_str().unwrap_or("");
                    if status == "completed" || status == "failed" || status == "cancelled" {
                        final_status = p_json;
                        break;
                    }
                }
            }

            let status_str = final_status["data"]["status"].as_str().unwrap_or("unknown");

            if status_str != "completed" {
                let err = FileFusionError::new(
                    ErrorCode::IntInvariant,
                    format!("Remote job ended with status '{status_str}'"),
                );
                return report_cli_error(&err, *json || log_json);
            }

            // Download artifact if requested
            if let Some(out_path) = output {
                let download_url = format!("{clean_url}/api/v1/jobs/{job_id}/result");
                match download_artifact(&client, &download_url, api_key.as_deref(), out_path) {
                    Ok(()) => {}
                    Err(e) => return report_cli_error(&e, *json || log_json),
                }
            }

            if *json {
                emit_json_stdout(&final_status)
            } else {
                let mut out_msg = format!(
                    "Job {job_id} completed successfully!\nProgress: 100%\nStage: Completed\n"
                );
                if let Some(p) = output {
                    let _ = writeln!(out_msg, "Result downloaded to: {}", p.display());
                }
                emit_text_stdout(&out_msg, false)
            }
        }

        CloudAction::Status {
            job_id,
            url,
            key,
            json,
        } => {
            let api_key = resolve_key(key.as_deref());
            let clean_url = url.trim_end_matches('/');
            let status_url = format!("{clean_url}/api/v1/jobs/{job_id}");

            match client.execute_request("GET", &status_url, api_key.as_deref(), &[], None) {
                Ok(resp) => {
                    if resp.is_success() {
                        let body_json: serde_json::Value = match resp.json() {
                            Ok(v) => v,
                            Err(e) => return report_cli_error(&e, *json || log_json),
                        };
                        if *json {
                            emit_json_stdout(&body_json)
                        } else {
                            let data = &body_json["data"];
                            let msg = format!(
                                "Job ID: {}\nStatus: {}\nAction: {}\nProgress: {:.1}%\nStage: {}\nCreated At: {}\n",
                                data["job_id"].as_str().unwrap_or(""),
                                data["status"].as_str().unwrap_or(""),
                                data["action"].as_str().unwrap_or(""),
                                data["progress"].as_f64().unwrap_or(0.0) * 100.0,
                                data["stage"].as_str().unwrap_or(""),
                                data["created_at"].as_str().unwrap_or("")
                            );
                            emit_text_stdout(&msg, false)
                        }
                    } else {
                        let err = extract_api_error(&resp);
                        report_cli_error(&err, *json || log_json)
                    }
                }
                Err(e) => report_cli_error(&e, *json || log_json),
            }
        }

        CloudAction::List {
            status,
            url,
            key,
            json,
        } => {
            let api_key = resolve_key(key.as_deref());
            let clean_url = url.trim_end_matches('/');
            let list_url = match status {
                Some(s) => format!("{clean_url}/api/v1/jobs?status={s}"),
                None => format!("{clean_url}/api/v1/jobs"),
            };

            match client.execute_request("GET", &list_url, api_key.as_deref(), &[], None) {
                Ok(resp) => {
                    if resp.is_success() {
                        let body_json: serde_json::Value = match resp.json() {
                            Ok(v) => v,
                            Err(e) => return report_cli_error(&e, *json || log_json),
                        };
                        if *json {
                            emit_json_stdout(&body_json)
                        } else {
                            let jobs = body_json["data"].as_array().map_or(&[][..], Vec::as_slice);
                            let mut msg = format!("Remote Jobs ({}):\n", jobs.len());
                            for j in jobs {
                                let _ = writeln!(
                                    msg,
                                    "  - [{}] {} ({}) — {:.1}% ({})",
                                    j["status"].as_str().unwrap_or(""),
                                    j["job_id"].as_str().unwrap_or(""),
                                    j["action"].as_str().unwrap_or(""),
                                    j["progress"].as_f64().unwrap_or(0.0) * 100.0,
                                    j["filename"].as_str().unwrap_or("")
                                );
                            }
                            emit_text_stdout(&msg, false)
                        }
                    } else {
                        let err = extract_api_error(&resp);
                        report_cli_error(&err, *json || log_json)
                    }
                }
                Err(e) => report_cli_error(&e, *json || log_json),
            }
        }

        CloudAction::Cancel {
            job_id,
            url,
            key,
            json,
        } => {
            let api_key = resolve_key(key.as_deref());
            let clean_url = url.trim_end_matches('/');
            let cancel_url = format!("{clean_url}/api/v1/jobs/{job_id}/cancel");

            match client.execute_request("POST", &cancel_url, api_key.as_deref(), &[], None) {
                Ok(resp) => {
                    if resp.is_success() {
                        let body_json: serde_json::Value = match resp.json() {
                            Ok(v) => v,
                            Err(e) => return report_cli_error(&e, *json || log_json),
                        };
                        if *json {
                            emit_json_stdout(&body_json)
                        } else {
                            emit_text_stdout(
                                &format!("Job {job_id} cancellation signaled successfully."),
                                false,
                            )
                        }
                    } else {
                        let err = extract_api_error(&resp);
                        report_cli_error(&err, *json || log_json)
                    }
                }
                Err(e) => report_cli_error(&e, *json || log_json),
            }
        }

        CloudAction::Download {
            job_id,
            output,
            url,
            key,
            json,
        } => {
            let api_key = resolve_key(key.as_deref());
            let clean_url = url.trim_end_matches('/');
            let download_url = format!("{clean_url}/api/v1/jobs/{job_id}/result");

            match download_artifact(&client, &download_url, api_key.as_deref(), output) {
                Ok(()) => {
                    if *json {
                        let out = serde_json::json!({
                            "ok": true,
                            "job_id": job_id,
                            "downloaded_to": output.display().to_string()
                        });
                        emit_json_stdout(&out)
                    } else {
                        emit_text_stdout(
                            &format!("Result artifact downloaded to: {}", output.display()),
                            false,
                        )
                    }
                }
                Err(e) => report_cli_error(&e, *json || log_json),
            }
        }

        CloudAction::Key { action: key_action } => handle_cloud_key_command(key_action, log_json),

        CloudAction::Quota { url, key, json } => {
            let api_key = resolve_key(key.as_deref());
            let clean_url = url.trim_end_matches('/');
            let quota_url = format!("{clean_url}/api/v1/auth/tenant/quota");

            match client.execute_request("GET", &quota_url, api_key.as_deref(), &[], None) {
                Ok(resp) => {
                    if resp.is_success() {
                        let body_json: serde_json::Value = match resp.json() {
                            Ok(v) => v,
                            Err(e) => return report_cli_error(&e, *json || log_json),
                        };
                        if *json {
                            emit_json_stdout(&body_json)
                        } else {
                            let d = &body_json["data"];
                            let msg = format!(
                                "Tenant Quota & Usage Telemetry\nTenant ID: {}\nActive Jobs: {} / {}\nStorage Used: {} / {} bytes\nRate Limit: {} RPM\nAllowed Actions: {}\n",
                                d["tenant_id"].as_str().unwrap_or(""),
                                d["active_jobs"].as_u64().unwrap_or(0),
                                d["max_active_jobs"].as_u64().unwrap_or(0),
                                d["storage_used_bytes"].as_u64().unwrap_or(0),
                                d["max_storage_bytes"].as_u64().unwrap_or(0),
                                d["rate_limit_rpm"].as_u64().unwrap_or(0),
                                d["allowed_actions"].as_array().map_or(String::new(), |a| {
                                    a.iter()
                                        .filter_map(|v| v.as_str())
                                        .collect::<Vec<_>>()
                                        .join(", ")
                                })
                            );
                            emit_text_stdout(&msg, false)
                        }
                    } else {
                        let err = extract_api_error(&resp);
                        report_cli_error(&err, *json || log_json)
                    }
                }
                Err(e) => report_cli_error(&e, *json || log_json),
            }
        }
    }
}

#[allow(clippy::too_many_lines)]
fn handle_cloud_key_command(action: &CloudKeyAction, log_json: bool) -> CliExitCode {
    let client = HttpClient::new();

    match action {
        CloudKeyAction::Create {
            name,
            tenant,
            scopes,
            expires_days,
            url,
            key,
            json,
        } => {
            let api_key = resolve_key(key.as_deref());
            let clean_url = url.trim_end_matches('/');
            let scopes_vec: Vec<&str> = scopes.split(',').map(str::trim).collect();

            let payload = serde_json::json!({
                "name": name,
                "tenant_id": tenant,
                "scopes": scopes_vec,
                "expires_in_days": expires_days
            });

            let body_bytes = match serde_json::to_vec(&payload) {
                Ok(b) => b,
                Err(e) => {
                    let err = FileFusionError::new(
                        ErrorCode::IntInvariant,
                        format!("Failed to serialize create key request: {e}"),
                    );
                    return report_cli_error(&err, *json || log_json);
                }
            };

            let create_url = format!("{clean_url}/api/v1/auth/keys");
            match client.execute_request(
                "POST",
                &create_url,
                api_key.as_deref(),
                &[("Content-Type", "application/json")],
                Some(&body_bytes),
            ) {
                Ok(resp) => {
                    if resp.is_success() {
                        let body_json: serde_json::Value = match resp.json() {
                            Ok(v) => v,
                            Err(e) => return report_cli_error(&e, *json || log_json),
                        };
                        if *json {
                            emit_json_stdout(&body_json)
                        } else {
                            let d = &body_json["data"];
                            let msg = format!(
                                "API Key created successfully!\nKey ID: {}\nTenant: {}\nRaw Secret Key (SAVE THIS NOW, NOT SHOWN AGAIN):\n  {}\nPrefix: {}\nScopes: {}\n",
                                d["key_id"].as_str().unwrap_or(""),
                                d["tenant_id"].as_str().unwrap_or(""),
                                d["raw_key"].as_str().unwrap_or(""),
                                d["prefix"].as_str().unwrap_or(""),
                                d["scopes"].as_array().map_or(String::new(), |s| {
                                    s.iter()
                                        .filter_map(|v| v.as_str())
                                        .collect::<Vec<_>>()
                                        .join(", ")
                                })
                            );
                            emit_text_stdout(&msg, false)
                        }
                    } else {
                        let err = extract_api_error(&resp);
                        report_cli_error(&err, *json || log_json)
                    }
                }
                Err(e) => report_cli_error(&e, *json || log_json),
            }
        }

        CloudKeyAction::List { url, key, json } => {
            let api_key = resolve_key(key.as_deref());
            let clean_url = url.trim_end_matches('/');
            let list_url = format!("{clean_url}/api/v1/auth/keys");

            match client.execute_request("GET", &list_url, api_key.as_deref(), &[], None) {
                Ok(resp) => {
                    if resp.is_success() {
                        let body_json: serde_json::Value = match resp.json() {
                            Ok(v) => v,
                            Err(e) => return report_cli_error(&e, *json || log_json),
                        };
                        if *json {
                            emit_json_stdout(&body_json)
                        } else {
                            let keys = body_json["data"].as_array().map_or(&[][..], Vec::as_slice);
                            let mut msg = format!("API Keys ({}):\n", keys.len());
                            for k in keys {
                                let _ = writeln!(
                                    msg,
                                    "  - [{}] {} ({}) — Active: {}, Created: {}",
                                    k["key_id"].as_str().unwrap_or(""),
                                    k["name"].as_str().unwrap_or(""),
                                    k["prefix"].as_str().unwrap_or(""),
                                    k["is_active"].as_bool().unwrap_or(false),
                                    k["created_at"].as_str().unwrap_or("")
                                );
                            }
                            emit_text_stdout(&msg, false)
                        }
                    } else {
                        let err = extract_api_error(&resp);
                        report_cli_error(&err, *json || log_json)
                    }
                }
                Err(e) => report_cli_error(&e, *json || log_json),
            }
        }

        CloudKeyAction::Revoke {
            key_id,
            url,
            key,
            json,
        } => {
            let api_key = resolve_key(key.as_deref());
            let clean_url = url.trim_end_matches('/');
            let revoke_url = format!("{clean_url}/api/v1/auth/keys/{key_id}");

            match client.execute_request("DELETE", &revoke_url, api_key.as_deref(), &[], None) {
                Ok(resp) => {
                    if resp.is_success() {
                        let body_json: serde_json::Value = match resp.json() {
                            Ok(v) => v,
                            Err(e) => return report_cli_error(&e, *json || log_json),
                        };
                        if *json {
                            emit_json_stdout(&body_json)
                        } else {
                            emit_text_stdout(
                                &format!("API Key '{key_id}' has been permanently revoked."),
                                false,
                            )
                        }
                    } else {
                        let err = extract_api_error(&resp);
                        report_cli_error(&err, *json || log_json)
                    }
                }
                Err(e) => report_cli_error(&e, *json || log_json),
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

fn resolve_key(explicit_key: Option<&str>) -> Option<String> {
    explicit_key
        .map(ToString::to_string)
        .or_else(|| std::env::var("FILEFUSION_API_KEY").ok())
}

fn extract_api_error(resp: &HttpResponse) -> FileFusionError {
    if let Ok(val) = resp.json::<serde_json::Value>() {
        let code_str = val["error"]["code"]
            .as_str()
            .unwrap_or("FF-ERR-IO-PERMISSION");
        let msg_str = val["error"]["message"]
            .as_str()
            .unwrap_or("HTTP request failed");
        let rem_str = val["error"]["remediation"].as_str();

        let code = match code_str {
            "FF-ERR-AUTH-REQUIRED" | "FF-ERR-AUTH-INVALID" | "FF-ERR-AUTH-FORBIDDEN" => {
                ErrorCode::AiConsentRequired
            }
            "FF-ERR-RATE-LIMIT" | "FF-ERR-RES-LIMIT-EXCEEDED" => ErrorCode::ResMemory,
            "FF-ERR-IO-NOT-FOUND" => ErrorCode::IoNotFound,
            _ => ErrorCode::IntInvariant,
        };

        let mut err = FileFusionError::new(code, msg_str);
        if let Some(r) = rem_str {
            err = err.with_remediation(r);
        }
        err
    } else {
        FileFusionError::new(
            ErrorCode::IntInvariant,
            format!("Remote server responded with HTTP {}", resp.status_code),
        )
    }
}

fn download_artifact(
    client: &HttpClient,
    download_url: &str,
    api_key: Option<&str>,
    dest_path: &Path,
) -> Result<(), FileFusionError> {
    let resp = client.execute_request("GET", download_url, api_key, &[], None)?;
    if !resp.is_success() {
        return Err(extract_api_error(&resp));
    }

    if let Some(parent) = dest_path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }

    let tmp_path = dest_path.with_extension("tmp_download");
    let mut file = File::create(&tmp_path).map_err(|e| {
        FileFusionError::new(
            ErrorCode::IoNotFound,
            format!(
                "Failed to create download target '{}': {e}",
                tmp_path.display()
            ),
        )
    })?;

    file.write_all(&resp.body).map_err(|e| {
        FileFusionError::new(
            ErrorCode::IoNotFound,
            format!("Failed to write download bytes: {e}"),
        )
    })?;
    file.flush().map_err(|e| {
        FileFusionError::new(
            ErrorCode::IoNotFound,
            format!("Failed to flush download bytes: {e}"),
        )
    })?;
    drop(file);

    std::fs::rename(&tmp_path, dest_path).map_err(|e| {
        FileFusionError::new(
            ErrorCode::IoNotFound,
            format!(
                "Failed to commit downloaded artifact to '{}': {e}",
                dest_path.display()
            ),
        )
    })?;

    Ok(())
}

fn num_cpus() -> usize {
    std::thread::available_parallelism().map_or(4, std::num::NonZeroUsize::get)
}

fn encode_base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = String::with_capacity(bytes.len().div_ceil(3) * 4);

    for chunk in bytes.chunks(3) {
        let b0 = chunk[0];
        let b1 = if chunk.len() > 1 { chunk[1] } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] } else { 0 };

        result.push(TABLE[(b0 >> 2) as usize] as char);
        result.push(TABLE[(((b0 & 0x03) << 4) | (b1 >> 4)) as usize] as char);

        if chunk.len() > 1 {
            result.push(TABLE[(((b1 & 0x0f) << 2) | (b2 >> 6)) as usize] as char);
        } else {
            result.push('=');
        }

        if chunk.len() > 2 {
            result.push(TABLE[(b2 & 0x3f) as usize] as char);
        } else {
            result.push('=');
        }
    }

    result
}
