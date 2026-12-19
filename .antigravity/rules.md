# FileFusion — Antigravity IDE Rules (Stages 13–19)

**Baseline:** Commit `bf3aec5` (`tag: stage-12.2.6`)  
**Scope:** Production GA (`v0.1.0` → `v1.0.0`) across Windows, macOS, Linux, Android, iOS, Web WASM, CLI, and REST API.  
**Authoritative Root Governance:** [AGENTS.md](../AGENTS.md) · [docs/PROGRESS.md](../docs/PROGRESS.md) · [docs/MODULE_BOUNDARIES.md](../docs/MODULE_BOUNDARIES.md) · [docs/CONTRACTS.md](../docs/CONTRACTS.md)

---

## 1. Execution Governance

1. **One Subphase at a Time (STRICT):** Execute exactly one subphase per turn. Never batch multiple subphases or auto-advance to the next phase or stage.
2. **Mandatory Halt Gate:** After completing a subphase, passing verification, updating `docs/PROGRESS.md`, and committing, output the structured 6-item completion report and **STOP** to wait for explicit user approval (e.g., `"Proceed to 13.1.2"`).
3. **Baseline Preservation:** Do not delete or break existing rules/skills under `.agents/`. New Stage 13–19 multi-agent orchestration specs live under `.antigravity/`.
4. **Progress Ledger Source of Truth:** Track active status in `docs/PROGRESS.md` (this repository stores the master ledger under `docs/`, not root).

## 2. Coding & Scope Rules

1. **Surgical Diffs Only:** Read only files listed in the active subphase's target paths. Prefer minimal targeted edits over full-file rewrites.
2. **No Fake Functionality:** Never ship stub buttons, mock processing labeled as real, hardcoded file outputs, or silent fallthroughs.
3. **Local-First & Zero-Upload:** Core inspection, compression, conversion, PDF, archive, repair, preview, ONNX inference, and 5-stage document restoration pipelines run 100% locally. Network/external AI providers remain disabled unless explicitly opted in through the consent gate.
4. **Conventional Commits:** Commit each completed subphase cleanly as:
   `feat(stage-<X.Y.Z>): <concise summary>` (or `fix(...)` / `chore(...)` / `docs(...)` where appropriate).
5. **Windows Shell Hygiene:** Local dev shells may run Windows PowerShell 5.1; use `;` with `$LASTEXITCODE` checks instead of `&&` or `||`.

## 3. Multi-Agent Ownership Routing

Delegate within declared path boundaries (specs created in Subphase `13.1.2`):

| Agent ID | Owned Paths |
| :--- | :--- |
| `@orchestrator` | Root docs, `docs/PROGRESS.md`, `.antigravity/` |
| `@rust-core` | `crates/*`, `apps/cli`, `apps/api` |
| `@ml-vision` | `crates/ai-engine`, `crates/conversion-core`, `crates/compression-pdf` |
| `@flutter-native` | `apps/desktop`, `apps/mobile`, `crates/flutter-bridge` |
| `@web-wasm` | `apps/web`, `packages/filefusion_wasm` |
| `@ui-ux-systems` | `packages/filefusion_ui`, `apps/web/src/lib/ui` |
| `@devops-qa` | `.github/workflows/*`, `scripts/*` |

## 4. Token & Context Discipline

Follow [workflows/token-guard.md](workflows/token-guard.md) on every subphase. Do not exceed the subphase's calibrated token cap without pausing to report current usage and request an override.
