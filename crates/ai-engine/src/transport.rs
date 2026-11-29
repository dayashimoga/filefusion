//! HTTP transport layer for external AI model providers (`FR-AI-001`, `FR-AI-002`, `ADR-009`).
//!
//! Provides abstract and concrete HTTP transports:
//! - [`HttpTransport`]: Extensible interface for executing HTTP requests.
//! - [`MockHttpTransport`]: Deterministic in-memory transport for testing without network egress.
//! - [`TcpHttpTransport`]: Safe, pure-Rust HTTP/1.1 transport over standard TCP for local daemons.
//!
//! # Safety
//! Enforces `#![forbid(unsafe_code)]` and zero panics in production code paths.

use std::collections::HashMap;
use std::fmt;
use std::fmt::Write as _;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use file_core::{ErrorCode, FileFusionError, FileFusionResult};

/// HTTP request method.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpMethod {
    /// HTTP GET.
    Get,
    /// HTTP POST.
    Post,
}

impl fmt::Display for HttpMethod {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Get => write!(f, "GET"),
            Self::Post => write!(f, "POST"),
        }
    }
}

/// Outgoing HTTP request representation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpRequest {
    /// HTTP method.
    pub method: HttpMethod,
    /// Target URL string.
    pub url: String,
    /// HTTP headers as (Key, Value) pairs.
    pub headers: Vec<(String, String)>,
    /// Request body payload bytes.
    pub body: Vec<u8>,
    /// Timeout in milliseconds.
    pub timeout_ms: u64,
}

impl HttpRequest {
    /// Creates a new POST request with JSON content.
    #[must_use]
    pub fn post_json(url: impl Into<String>, body: Vec<u8>) -> Self {
        Self {
            method: HttpMethod::Post,
            url: url.into(),
            headers: vec![("Content-Type".to_string(), "application/json".to_string())],
            body,
            timeout_ms: 30_000,
        }
    }

    /// Appends an HTTP header to the request.
    #[must_use]
    pub fn with_header(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((key.into(), value.into()));
        self
    }

    /// Sets the request timeout in milliseconds.
    #[must_use]
    pub const fn with_timeout_ms(mut self, timeout_ms: u64) -> Self {
        self.timeout_ms = timeout_ms;
        self
    }
}

/// Incoming HTTP response representation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HttpResponse {
    /// HTTP status code (e.g. 200, 400, 401, 403, 404, 429, 500).
    pub status_code: u16,
    /// Response headers as (Key, Value) pairs.
    pub headers: Vec<(String, String)>,
    /// Response body payload bytes.
    pub body: Vec<u8>,
}

impl HttpResponse {
    /// Creates a new HTTP response with status code and body.
    #[must_use]
    pub fn new(status_code: u16, body: impl Into<Vec<u8>>) -> Self {
        Self {
            status_code,
            headers: Vec::new(),
            body: body.into(),
        }
    }

    /// Creates a successful 200 OK JSON response.
    #[must_use]
    pub fn ok_json(body: impl Into<Vec<u8>>) -> Self {
        Self {
            status_code: 200,
            headers: vec![("content-type".to_string(), "application/json".to_string())],
            body: body.into(),
        }
    }

    /// Returns the response body decoded as a UTF-8 string.
    ///
    /// # Errors
    /// Returns [`FileFusionError`] if response bytes are not valid UTF-8.
    pub fn text(&self) -> FileFusionResult<String> {
        String::from_utf8(self.body.clone()).map_err(|e| {
            FileFusionError::new(
                ErrorCode::FmtCorrupt,
                format!("Failed to decode HTTP response body as UTF-8: {e}"),
            )
        })
    }

    /// Returns `true` if the HTTP status code is in the 2xx range.
    #[must_use]
    pub const fn is_success(&self) -> bool {
        self.status_code >= 200 && self.status_code < 300
    }
}

/// Pluggable HTTP transport interface for executing external AI provider requests.
pub trait HttpTransport: Send + Sync + fmt::Debug {
    /// Executes an HTTP request and returns the resulting HTTP response.
    ///
    /// # Errors
    /// Returns a [`FileFusionError`] if connection fails, times out, or transport fails.
    fn execute(&self, request: &HttpRequest) -> FileFusionResult<HttpResponse>;
}

/// Mock HTTP transport for deterministic testing without WAN egress (`FR-LOC-001`).
#[derive(Debug, Default, Clone)]
pub struct MockHttpTransport {
    recorded_requests: Arc<Mutex<Vec<HttpRequest>>>,
    responses: Arc<Mutex<HashMap<String, HttpResponse>>>,
    default_response: Arc<Mutex<Option<HttpResponse>>>,
}

impl MockHttpTransport {
    /// Creates an empty mock HTTP transport.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a canned response for requests whose URL contains the specified substring.
    pub fn register_response(&self, url_pattern: impl Into<String>, response: HttpResponse) {
        if let Ok(mut map) = self.responses.lock() {
            map.insert(url_pattern.into(), response);
        }
    }

    /// Sets a fallback response for any request not matching registered URL patterns.
    pub fn set_default_response(&self, response: HttpResponse) {
        if let Ok(mut def) = self.default_response.lock() {
            *def = Some(response);
        }
    }

    /// Returns all requests recorded by this mock transport.
    #[must_use]
    pub fn recorded_requests(&self) -> Vec<HttpRequest> {
        self.recorded_requests
            .lock()
            .map(|guard| guard.clone())
            .unwrap_or_default()
    }

    /// Returns the most recently executed request.
    #[must_use]
    pub fn last_request(&self) -> Option<HttpRequest> {
        self.recorded_requests
            .lock()
            .ok()
            .and_then(|guard| guard.last().cloned())
    }

    /// Clears recorded requests.
    pub fn clear(&self) {
        if let Ok(mut reqs) = self.recorded_requests.lock() {
            reqs.clear();
        }
    }
}

impl HttpTransport for MockHttpTransport {
    fn execute(&self, request: &HttpRequest) -> FileFusionResult<HttpResponse> {
        if let Ok(mut reqs) = self.recorded_requests.lock() {
            reqs.push(request.clone());
        }

        if let Ok(map) = self.responses.lock() {
            for (pattern, resp) in map.iter() {
                if request.url.contains(pattern) {
                    return Ok(resp.clone());
                }
            }
        }

        if let Ok(def) = self.default_response.lock() {
            if let Some(resp) = &*def {
                return Ok(resp.clone());
            }
        }

        Err(FileFusionError::new(
            ErrorCode::IoNotFound,
            format!(
                "MockHttpTransport: No response registered for URL '{}'",
                request.url
            ),
        )
        .with_remediation(
            "Register a mock response in tests using `MockHttpTransport::register_response`.",
        ))
    }
}

/// Pure-Rust HTTP/1.1 transport over standard TCP stream for local endpoints (`Ollama`, `LocalAI`).
#[derive(Debug, Default, Clone)]
pub struct TcpHttpTransport;

impl TcpHttpTransport {
    /// Creates a new TCP HTTP transport.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// Parses URL into (host, port, `path_and_query`).
    fn parse_url(url: &str) -> FileFusionResult<(String, u16, String)> {
        let trimmed = url.trim();
        let without_proto = if let Some(rest) = trimmed.strip_prefix("http://") {
            rest
        } else if trimmed.starts_with("https://") {
            return Err(FileFusionError::new(
                ErrorCode::FmtUnsupported,
                "TcpHttpTransport only supports plaintext HTTP (use MockHttpTransport or HTTPS client for WAN)",
            )
            .with_remediation("Configure an unencrypted local endpoint or use a TLS-capable transport."));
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
                        ErrorCode::IoNotFound,
                        format!("Invalid port '{port_str}' in URL '{url}': {e}"),
                    )
                })?;
                (host.to_string(), port)
            }
            None => (authority.to_string(), 80),
        };

        Ok((host, port, path.to_string()))
    }
}

impl HttpTransport for TcpHttpTransport {
    #[allow(clippy::too_many_lines)]
    fn execute(&self, request: &HttpRequest) -> FileFusionResult<HttpResponse> {
        let (host, port, path) = Self::parse_url(&request.url)?;
        let addr_str = format!("{host}:{port}");
        let socket_addrs = addr_str.to_socket_addrs().map_err(|e| {
            FileFusionError::new(
                ErrorCode::IoNotFound,
                format!("Failed to resolve AI provider host '{addr_str}': {e}"),
            )
            .with_remediation("Verify the local AI daemon (Ollama / LocalAI) is running on the specified host and port.")
        })?;

        let timeout = Duration::from_millis(request.timeout_ms);
        let mut stream = None;
        for addr in socket_addrs {
            if let Ok(s) = TcpStream::connect_timeout(&addr, timeout) {
                stream = Some(s);
                break;
            }
        }

        let mut stream = stream.ok_or_else(|| {
            FileFusionError::new(
                ErrorCode::IoNotFound,
                format!("Could not connect to AI endpoint at '{addr_str}' within timeout"),
            )
            .with_remediation(
                "Verify local AI service is running and listening on the designated port.",
            )
        })?;

        let _ = stream.set_read_timeout(Some(timeout));
        let _ = stream.set_write_timeout(Some(timeout));

        // Format HTTP/1.1 request wire payload
        let mut req_wire = format!(
            "{} {} HTTP/1.1\r\nHost: {}:{}\r\nContent-Length: {}\r\nConnection: close\r\n",
            request.method,
            path,
            host,
            port,
            request.body.len()
        );

        for (k, v) in &request.headers {
            let _ = write!(req_wire, "{k}: {v}\r\n");
        }
        req_wire.push_str("\r\n");

        stream.write_all(req_wire.as_bytes()).map_err(|e| {
            FileFusionError::new(
                ErrorCode::IoNotFound,
                format!("Failed to write HTTP request headers to '{addr_str}': {e}"),
            )
        })?;

        if !request.body.is_empty() {
            stream.write_all(&request.body).map_err(|e| {
                FileFusionError::new(
                    ErrorCode::IoNotFound,
                    format!("Failed to write HTTP request body to '{addr_str}': {e}"),
                )
            })?;
        }
        stream.flush().map_err(|e| {
            FileFusionError::new(
                ErrorCode::IoNotFound,
                format!("Failed to flush HTTP request to '{addr_str}': {e}"),
            )
        })?;

        // Read HTTP response
        let mut reader = BufReader::new(stream);
        let mut status_line = String::new();
        reader.read_line(&mut status_line).map_err(|e| {
            FileFusionError::new(
                ErrorCode::IoNotFound,
                format!("Failed to read HTTP status line from '{addr_str}': {e}"),
            )
        })?;

        // Parse HTTP status line: "HTTP/1.1 200 OK"
        let parts: Vec<&str> = status_line.split_whitespace().collect();
        if parts.len() < 2 {
            return Err(FileFusionError::new(
                ErrorCode::FmtCorrupt,
                format!("Malformed HTTP status line received: '{status_line}'"),
            ));
        }

        let status_code: u16 = parts[1].parse().map_err(|e| {
            FileFusionError::new(
                ErrorCode::FmtCorrupt,
                format!("Failed to parse HTTP status code from '{}': {e}", parts[1]),
            )
        })?;

        // Read response headers
        let mut headers = Vec::new();
        let mut content_length = None;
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
                break; // Blank line marks end of headers
            }

            if let Some((k, v)) = trimmed.split_once(':') {
                let key = k.trim().to_lowercase();
                let val = v.trim().to_string();
                if key == "content-length" {
                    content_length = val.parse::<usize>().ok();
                }
                headers.push((key, val));
            }
        }

        // Read body payload
        let mut body = Vec::new();
        if let Some(len) = content_length {
            body.resize(len, 0);
            reader.read_exact(&mut body).map_err(|e| {
                FileFusionError::new(
                    ErrorCode::FmtCorrupt,
                    format!("Failed reading exact {len} bytes of response body: {e}"),
                )
            })?;
        } else {
            reader.read_to_end(&mut body).map_err(|e| {
                FileFusionError::new(
                    ErrorCode::FmtCorrupt,
                    format!("Failed reading response body to EOF: {e}"),
                )
            })?;
        }

        Ok(HttpResponse {
            status_code,
            headers,
            body,
        })
    }
}
