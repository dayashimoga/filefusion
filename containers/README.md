# FileFusion Container Deployment Guide (`ADR-010`)

This directory documents container packaging for the **FileFusion REST API Server (`apps/api`)** and **CLI (`apps/cli`)**.

---

## Architecture & Resource Budget (`ADR-010`, `NFR-OPS-001`)

- **Multi-Stage Build:** Multi-stage `Dockerfile` compiles release binaries with `rust:1.85-slim-bookworm` and produces a minimal, hardened `debian:bookworm-slim` runtime container (~120 MB).
- **Non-Root Hardening:** Runs as unprivileged service user `filefusion:filefusion` (UID 10001) with staging directory isolation.
- **Local Podman Budget:** Strictly operates under the **30 GB total storage budget** and 1 GB memory limit per `ADR-010` and `NFR-OPS-001`.
- **Healthcheck Probe:** Built-in active Docker/Podman healthcheck polling `GET /health` with 15s intervals.

---

## Quickstart with Podman

### 1. Build Container Image
```bash
podman build -t filefusion-api:latest -f Dockerfile .
```

### 2. Run Container Standalone
```bash
podman run -d \
  --name filefusion-api \
  -p 8080:8080 \
  --memory=1g \
  --cpus=2 \
  -e FILEFUSION_HOST=0.0.0.0 \
  -e FILEFUSION_PORT=8080 \
  -e FILEFUSION_WORKERS=4 \
  filefusion-api:latest
```

### 3. Run with Podman Compose
```bash
cd containers
podman-compose up -d
```

### 4. Verify Server Health
```bash
# Query healthcheck status
podman healthcheck run filefusion-api

# Query REST API health via host
curl http://localhost:8080/health

# Query REST API doctor diagnostics
curl http://localhost:8080/api/v1/doctor
```

### 5. Interacting via FileFusion CLI
```bash
# Query remote server status
filefusion server status --url http://localhost:8080

# Submit a remote job
filefusion cloud submit sample.txt --action inspect --url http://localhost:8080 --wait
```
