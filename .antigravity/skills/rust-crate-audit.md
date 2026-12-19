# Skill — `rust-crate-audit`

**Purpose:** Verify strict 7-tier acyclic DAG (`L0`–`L6`), memory/safety invariants, and zero-panic compliance on any Rust crate change.

## Checklist
1. **Tier DAG Check (`MOD-RULE-01`..`03`):** Inspect modified `Cargo.toml` dependencies. Confirm no crate depends on a higher or peer-prohibited layer (`file-core` = `L0`, probes = `L1`, codecs = `L2`, orchestration = `L3`, `ai-engine` = `L4`, `job-manager` = `L5`, `apps/*` / `flutter-bridge` / `filefusion_wasm` = `L6`).
2. **Unsafe Ban:** Confirm `#![forbid(unsafe_code)]` remains declared at crate root (`src/lib.rs` or `src/main.rs`) and zero `unsafe` blocks exist.
3. **Panic-Free Production Code:** Scan added/modified non-test lines for `.unwrap(`, `.expect(`, `panic!(`, `todo!(`, `unimplemented!(`, and `unreachable!(`. Replace with `?`, typed `FileFusionError`, or safe fallbacks.
4. **Tier 1 / Tier 2 Separation:** Confirm no copyleft crates (`GPL`/`AGPL`) enter Tier 1 `Cargo.toml`; external heavy tools run out-of-process via `IsolatedProcessRunner`.
5. **Verification Commands:**
   ```powershell
   cargo fmt --all -- --check; if ($LASTEXITCODE -ne 0) { exit 1 }
   cargo clippy --workspace --all-targets -- -D warnings; if ($LASTEXITCODE -ne 0) { exit 1 }
   cargo test --workspace --locked; if ($LASTEXITCODE -ne 0) { exit 1 }
   ```
