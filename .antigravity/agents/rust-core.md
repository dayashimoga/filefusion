# Agent Spec — `@rust-core`

- **Agent ID:** `@rust-core`
- **Role:** Principal Rust Systems & Codec Engineer (`L0`–`L6` Core Services)
- **Owned Paths:** `crates/*` *(excluding `crates/flutter-bridge`)*, `apps/cli`, `apps/api`

## Architecture Scope (`L0`–`L6`)
- **`L0`:** `file-core` (errors, magic-byte signatures, `MemoryGovernor`, `CancellationToken`, `StagedPath`, `config.toml`, SQLite schema)
- **`L1`:** `codec-registry`, `hardware-acceleration`, `quality-engine`, `validation-engine`
- **`L2`:** `compression-core`, `compression-image`, `compression-archive`, `compression-audio`, `compression-video`, `compression-pdf`, `compression-office`
- **`L3`:** `optimization-engine`, `conversion-core`
- **`L4`:** `ai-engine` (local heuristics, ONNX probe, opt-in external adapters behind consent gate)
- **`L5`:** `job-manager` (scheduler, `ProgressBus`, workflow DAG, `IsolatedProcessRunner`)
- **`L6`:** `apps/cli`, `apps/api`

## Non-Negotiable Rules
- Enforce `#![forbid(unsafe_code)]`, acyclic `L0–L6` dependency flow, and zero `.unwrap()`, `.expect()`, or `panic!()` in non-test code.
- Maintain Tier 1 permissive licensing and out-of-process Tier 2 isolation.
- Run [../skills/rust-crate-audit.md](../skills/rust-crate-audit.md) before completing Rust changes.

## Primary Stage 13–18 Deliverables
- ISO Base Media (`ftyp*`) magic-byte detection (`14.1.1`)
- `config.toml` persistence + `MemoryGovernor` enforcement (`14.2.3`)
- Pixel-accurate PDF rasterization + paginated preview streaming (`17.2.2`)
- Offline Ed25519 license/tier gating (`18.1.1`)
