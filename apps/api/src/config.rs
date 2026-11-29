//! REST API server configuration (`PLAT-API`, `FR-CLD-001`, `ADR-010`).

use clap::Parser;
use serde::{Deserialize, Serialize};

/// Command line arguments and runtime configuration for `filefusion-api`.
#[derive(Debug, Clone, Parser, Serialize, Deserialize)]
#[command(
    name = "filefusion-api",
    version,
    about = "FileFusion REST API & Cloud Server (PLAT-API)"
)]
pub struct ApiConfig {
    /// Host address to bind the HTTP server.
    #[arg(long, default_value = "127.0.0.1", env = "FILEFUSION_API_HOST")]
    pub host: String,

    /// TCP port to listen on (0 for dynamic ephemeral port).
    #[arg(short, long, default_value_t = 8080, env = "FILEFUSION_API_PORT")]
    pub port: u16,

    /// Rate limit in requests per minute per IP address.
    #[arg(long, default_value_t = 120, env = "FILEFUSION_API_RATE_LIMIT_RPM")]
    pub rate_limit_rpm: u32,

    /// Maximum concurrent worker threads for CPU jobs.
    #[arg(long, default_value_t = 4, env = "FILEFUSION_API_WORKERS")]
    pub workers: usize,

    /// Maximum resident memory ceiling in megabytes.
    #[arg(long, default_value_t = 2048, env = "FILEFUSION_API_MAX_MEMORY_MB")]
    pub max_memory_mb: u64,
}

impl Default for ApiConfig {
    fn default() -> Self {
        Self {
            host: "127.0.0.1".to_string(),
            port: 8080,
            rate_limit_rpm: 120,
            workers: 4,
            max_memory_mb: 2048,
        }
    }
}
