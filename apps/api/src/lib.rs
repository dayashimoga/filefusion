//! FileFusion REST API Server library (`apps/api` for `PLAT-API`, `FR-CLD-001`, `ADR-010`).

#![forbid(unsafe_code)]

pub mod auth;
pub mod config;
pub mod jobs;
pub mod middleware;
pub mod models;
pub mod routes;
pub mod state;

use std::net::SocketAddr;

use axum::Router;
use axum::middleware::from_fn;
use file_core::FileFusionConfig;
use job_manager::JobManager;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;

pub use auth::{ApiKeyStore, AuthenticatedTenant};

pub use config::ApiConfig;
pub use jobs::{JobRecord, JobRegistry};
pub use middleware::{RateLimiter, TokenBucketRateLimiter, TokenBucketVerdict};
pub use models::*;
pub use routes::openapi::ApiDoc;
pub use state::AppState;

/// Constructs the complete configured Axum application with all routes and middleware layers.
pub fn build_app(state: AppState) -> Router {
    let rate_limit_layer =
        axum::middleware::from_fn_with_state(state.clone(), middleware::rate_limit_middleware);
    let auth_layer =
        axum::middleware::from_fn_with_state(state.clone(), middleware::auth_middleware);

    routes::create_router()
        .with_state(state)
        .layer(auth_layer)
        .layer(rate_limit_layer)
        .layer(from_fn(middleware::request_id_middleware))
        .layer(from_fn(middleware::security_headers_middleware))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
}

/// Standalone REST API server instance.
pub struct ApiServer {
    config: ApiConfig,
    state: AppState,
}

impl ApiServer {
    /// Creates a new API server from configuration.
    pub fn new(config: ApiConfig) -> Self {
        let mut core_cfg = FileFusionConfig::default();
        core_cfg.limits.max_workers = config.workers;
        core_cfg.limits.max_memory_mb = config.max_memory_mb;
        let job_manager = JobManager::from_config(&core_cfg);
        let state = AppState::new(config.clone(), job_manager);
        Self { config, state }
    }

    /// Returns a cloned reference to the application state.
    pub fn state(&self) -> AppState {
        self.state.clone()
    }

    /// Builds the configured Axum router.
    pub fn into_router(self) -> Router {
        build_app(self.state)
    }

    /// Runs the HTTP server using an existing bound TCP listener (useful for tests with ephemeral ports).
    pub async fn run_with_listener(
        self,
        listener: tokio::net::TcpListener,
    ) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let local_addr = listener.local_addr()?;
        tracing::info!(addr = %local_addr, "FileFusion REST API server listening");
        let app = build_app(self.state);
        axum::serve(listener, app).await?;
        Ok(())
    }

    /// Binds to configured host and port, listening until shutdown signal is received.
    pub async fn run(self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        let addr: SocketAddr = format!("{}:{}", self.config.host, self.config.port).parse()?;
        let listener = tokio::net::TcpListener::bind(addr).await?;
        tracing::info!(%addr, "Binding FileFusion REST API server");

        let app = build_app(self.state);

        axum::serve(listener, app)
            .with_graceful_shutdown(shutdown_signal())
            .await?;

        tracing::info!("FileFusion REST API server shutdown cleanly");
        Ok(())
    }
}

/// Listens for OS termination signals (Ctrl+C / SIGINT / SIGTERM) for graceful shutdown.
pub async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            sig.recv().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
