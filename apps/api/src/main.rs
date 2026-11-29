//! FileFusion REST API Server binary (`apps/api` for `PLAT-API`, `FR-CLD-001`, `ADR-010`).

#![forbid(unsafe_code)]

use clap::Parser;
use filefusion_api::{ApiConfig, ApiServer};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,filefusion_api=debug"));

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .init();

    let config = ApiConfig::parse();

    tracing::info!(
        host = %config.host,
        port = config.port,
        rate_limit_rpm = config.rate_limit_rpm,
        workers = config.workers,
        max_memory_mb = config.max_memory_mb,
        "Initializing FileFusion REST API server"
    );

    let server = ApiServer::new(config);
    server.run().await
}
