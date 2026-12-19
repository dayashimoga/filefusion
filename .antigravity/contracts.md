# FileFusion — Global Engineering Contracts (Stages 13–19)

Every agent, subphase, and commit MUST satisfy all five contracts below before being marked complete.

---

## Contract 1 — Rust Safety & 7-Tier Acyclic Architecture (`L0`–`L6`)

- **Acyclic DAG:** Dependencies may only flow downward from higher tiers to lower tiers (`L6` → `L5` → … → `L0`), per [docs/MODULE_BOUNDARIES.md](../docs/MODULE_BOUNDARIES.md). No circular dependencies or upward imports.
- **Zero Unsafe Code:** Every Rust crate retains `#![forbid(unsafe_code)]`.
- **No Unchecked Panics:** Zero `.unwrap()`, `.expect()`, or `panic!()` in non-test Rust code. Use `?`, typed `FileFusionError`, `.unwrap_or*`, or explicit error mapping.
- **Bounded Resources:** Respect `MemoryGovernor` ceilings, streaming buffers, `<= 500 ms` cooperative cancellation, and `StagedPath` atomic output promotion.
- **Two-Tier License Isolation:** Tier 1 (`crates/*`) remains permissively licensed (`Apache-2.0 OR MIT` compatible). Copyleft/heavy external binaries (`FFmpeg`, `qpdf`, `Tesseract`, `LibreOffice`, `Pandoc`, `Calibre`, `7-Zip`) remain out-of-process Tier 2 adapters.

## Contract 2 — Offline-First & Zero-Upload Privacy

- All core file processing, ONNX inference, and 5-stage document restoration execute 100% locally with zero mandatory cloud calls, telemetry, or accounts.
- External AI/API adapters remain strictly opt-in behind default-disabled privacy and cost consent gates (`FR-AI-002`, `ADR-009`).
- Magic-byte verification, spoofing warnings, path-traversal guards, XML XXE protections, and decompression-bomb limits must remain enforced.

## Contract 3 — Zero-Regression Verification Gate

Before marking a subphase complete, run and pass the applicable verification suites (substituting `;` + `$LASTEXITCODE` on Windows PowerShell 5.1):

- **Rust:**
  ```powershell
  cargo fmt --all -- --check; if ($LASTEXITCODE -ne 0) { exit 1 }
  cargo clippy --workspace --all-targets -- -D warnings; if ($LASTEXITCODE -ne 0) { exit 1 }
  cargo test --workspace --locked; if ($LASTEXITCODE -ne 0) { exit 1 }
  ```
- **Flutter:**
  ```powershell
  dart format --output=none --set-exit-if-changed --line-length=120 packages/filefusion_ui apps/desktop apps/mobile; if ($LASTEXITCODE -ne 0) { exit 1 }
  flutter analyze packages/filefusion_ui apps/desktop apps/mobile; if ($LASTEXITCODE -ne 0) { exit 1 }
  # Run flutter test in packages/filefusion_ui, apps/desktop, apps/mobile
  ```
- **Web (when `apps/web` or `packages/filefusion_wasm` is touched):**
  ```powershell
  pnpm --dir apps/web check; if ($LASTEXITCODE -ne 0) { exit 1 }
  pnpm --dir apps/web build; if ($LASTEXITCODE -ne 0) { exit 1 }
  ```

*(Docs-only subphases that modify zero source files must still verify link/diff integrity and report explicitly if code suites were run or deferred.)*

## Contract 4 — Scoped Token & Diff Discipline

- Read only files inside the active subphase's target paths using bounded line ranges.
- Prefer surgical targeted edits (`edit_file`) over full-file rewrites.
- Never paste full lockfiles or verbose compiler/test logs into context; summarize pass/fail counts and failing excerpts only.
- Enforce the subphase's assigned **Max Token Cap** per [workflows/token-guard.md](workflows/token-guard.md).

## Contract 5 — One-Subphase-at-a-Time Completion Gate

- Execute **exactly one subphase** per turn.
- Update `docs/PROGRESS.md` immediately upon completion (Status, Commit SHA, Files Changed, Verification Output, Estimated Tokens/Time Used).
- Commit cleanly on `main` (or the active feature branch once established in `13.2.2`).
- **STOP and WAIT** for explicit user confirmation before starting the next subphase.
