# syntax=docker/dockerfile:1
# ----------------------------------------------------------------------------
# FileFusion — Universal File Intelligence, Transformation & Optimization
# Stage 10 Multi-Stage Production Container (`PLAT-API`, `PLAT-CLI`, `ADR-010`)
# ----------------------------------------------------------------------------

# ----------------------------------------------------------------------------
# Stage 1: Build stage (compile Rust workspace release binaries)
# ----------------------------------------------------------------------------
FROM rust:1.85-slim-bookworm AS builder

WORKDIR /usr/src/filefusion

# Install minimal build prerequisites
RUN apt-get update && apt-get install -y --no-install-recommends \
    pkg-config \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# Copy workspace source files
COPY Cargo.toml Cargo.lock ./
COPY crates/ crates/
COPY apps/ apps/
COPY packages/ packages/

# Build optimized release binaries for REST API server and CLI client
RUN cargo build --release --locked -p filefusion-api -p filefusion-cli

# ----------------------------------------------------------------------------
# Stage 2: Runtime stage (minimal, hardened non-root container)
# ----------------------------------------------------------------------------
FROM debian:bookworm-slim AS runtime

LABEL maintainer="FileFusion Team <support@filefusion.dev>"
LABEL org.opencontainers.image.title="FileFusion Server & CLI"
LABEL org.opencontainers.image.description="High-performance file transformation, compression, and document intelligence REST API"
LABEL org.opencontainers.image.licenses="Apache-2.0 OR MIT"

# Install runtime utilities (curl for container healthcheck probe, ca-certificates for TLS)
RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    curl \
    && rm -rf /var/lib/apt/lists/*

# Create dedicated non-root service user and group (UID 10001)
RUN groupadd -g 10001 filefusion && \
    useradd -u 10001 -g filefusion -s /sbin/nologin -M filefusion

# Prepare application and temporary staging directories with strict permissions
RUN mkdir -p /var/lib/filefusion/staging /etc/filefusion && \
    chown -R filefusion:filefusion /var/lib/filefusion /etc/filefusion && \
    chmod 750 /var/lib/filefusion /var/lib/filefusion/staging

# Copy compiled binaries from builder stage
COPY --from=builder /usr/src/filefusion/target/release/filefusion-api /usr/local/bin/filefusion-api
COPY --from=builder /usr/src/filefusion/target/release/filefusion /usr/local/bin/filefusion

# Security: run exclusively as unprivileged non-root user
USER filefusion:filefusion

# Default runtime configuration environment
ENV FILEFUSION_HOST=0.0.0.0 \
    FILEFUSION_PORT=8080 \
    FILEFUSION_STAGING_DIR=/var/lib/filefusion/staging \
    RUST_LOG=info,filefusion_api=debug

# Expose HTTP REST API port
EXPOSE 8080

# Active container healthcheck probe against REST API /health
HEALTHCHECK --interval=15s --timeout=3s --start-period=5s --retries=3 \
    CMD curl -f http://localhost:8080/health || exit 1

# Default entrypoint starts the FileFusion REST API server
ENTRYPOINT ["filefusion-api"]
CMD ["--host", "0.0.0.0", "--port", "8080"]
